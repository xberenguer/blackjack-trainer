#!/usr/bin/env python3
"""Independent bank decoder and comparison with exact audited aggregates.

This verifier does not import the packer's encoder, normalization or index maps.
It also checks all675 endpoint values against the previously published CSV.
"""
import csv
from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path
import struct
import zlib

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]

def quantile_cents(hundredths):return 100000+round(Fraction(hundredths,100))

def main():
    provenance=json.loads((HERE/'provenance.json').read_text())
    for name,path in [('audit-inputs.json.zlib',HERE/'audit-inputs.json.zlib'),('reference_studies_data.bin',ROOT/'src/reference_studies_data.bin'),('reference-points.bin.zlib',HERE/'reference-points.bin.zlib'),('import_reference.py',HERE/'import_reference.py')]:
        assert hashlib.sha256(path.read_bytes()).hexdigest()==provenance['sha256'][name],name
    raw=zlib.decompress((ROOT/'src/reference_studies_data.bin').read_bytes())
    assert hashlib.sha256(raw).hexdigest()==provenance['sha256']['unpacked_bank']
    magic,version,curves,records,fields,payload_len=struct.unpack_from('<4sHHHHI',raw)
    assert (magic,version,curves,records,fields)==(b'BJSR',1,135,120,7)
    mapping=raw[16:151];offsets=struct.unpack_from('<121I',raw,151);payload_at=16+135+121*4+675*16
    legacy_end=payload_at+payload_len
    assert offsets[0]==0 and offsets[-1]==payload_len and legacy_end==provenance['legacy_bytes']
    archive=json.loads(zlib.decompress((HERE/'audit-inputs.json.zlib').read_bytes()))
    sources={}
    for case in archive['cases']:
        sources[case['area'],case['id']]=({(r[0],r[1]):r[2:] for r in case['aggregates']},{(r[0],r[1]):r[2:] for r in case['distributions']})
    grid=sorted({h*i//50 for h in [100,1000,10000,100000,1000000] for i in range(51)})
    short=[n for n in grid if n<=10000]
    long=sorted({h*i//50 for h in [100000,1000000] for i in range(51)})
    old={}
    with (ROOT/'docs/data/long-run-extended-summary.csv').open() as f:
        for row in csv.DictReader(f):old[int(row['profile_id']),int(row['decks']),int(row['base_cents']),row['plan'],int(row['horizon'])]=row
    checked=0;ci=0
    for profile in [0,1,3,4,5]:
        for decks in [1,6,8]:
            for base in [500,1000,2500]:
                for pi,plan in enumerate(['basic_flat','hilo_flat','hilo_ramp']):
                    rec=mapping[ci];blob=raw[payload_at+offsets[rec]:payload_at+offsets[rec+1]];pos=0
                    def uv():
                        nonlocal pos
                        value=shift=0
                        while True:
                            byte=blob[pos];pos+=1;value|=(byte&127)<<shift
                            if byte<128:return value
                            shift+=7;assert shift<=63
                    schedule=short+long if profile==0 else grid
                    decoded=[]
                    for f in range(7):
                        values=[];previous=0
                        while len(values)<len(schedule):
                            token=uv()
                            if token==0:
                                length=uv();assert length>0;values.extend([previous]*length)
                            else:
                                token-=1;previous+=token//2 if token%2==0 else -(token//2)-1;values.append(previous)
                        assert len(values)==len(schedule);decoded.append(values)
                    assert pos==len(blob)
                    for hi,h in enumerate([100,1000,10000,100000,1000000]):
                        area='short-production' if profile==0 and h<=10000 else 'production'
                        cid=f'{decks}d-{base//100}'+('' if area=='short-production' else f'-profile{profile}')
                        agg,dist=sources[area,cid]
                        for i in range(51):
                            n=h*i//50
                            j=(short.index(n) if h<=10000 else len(short)+long.index(n)) if profile==0 else grid.index(n)
                            samples,total,squares,actual=agg[pi,n];dn,*d=dist[pi,n]
                            assert samples==dn
                            payout=base//(10 if profile==5 else 2)
                            values=[100000+round(Fraction(decoded[k][j]*payout,den)) for k,den in enumerate([10,4,2,4,10])]
                            assert values==[quantile_cents(v) for v in d[:5]]
                            assert decoded[5][j]==100000+round(Fraction(total,samples))
                            assert decoded[6][j]==d[5]
                            if i==50:
                                actual2,stopped,ahead,se=struct.unpack_from('<QHHI',raw,16+135+121*4+(ci*5+hi)*16)
                                variance=(Fraction(squares)-Fraction(total*total,samples))/(samples-1)
                                assert (actual2,stopped,ahead,se)==(actual,d[5],d[6],round(math.sqrt(float(variance)/samples)))
                                baseline=old[profile,decks,base,plan,h]
                                assert values==[round(float(baseline[f'p{p}_balance_cents'])) for p in [10,25,50,75,90]]
                                assert decoded[5][j]==round(float(baseline['mean_balance_cents']))
                            checked+=1
                    ci+=1
    assert (ci,checked)==(135,675*51)
    print(f'PASS {checked} reference checkpoints: all quantiles, means, stop counts;675 endpoint metadata groups and prior published values')
    paired_bytes=(HERE/'paired-inputs.json.zlib').read_bytes()
    assert hashlib.sha256(paired_bytes).hexdigest()==provenance['paired']['snapshot_sha256']
    assert hashlib.sha256((HERE/'paired-points.bin.zlib').read_bytes()).hexdigest()==provenance['paired']['oracle_sha256']
    paired=json.loads(zlib.decompress(paired_bytes))
    assert raw[legacy_end:legacy_end+8]==b'BJBR\x01\x33\x07\x04'
    pair_offsets=struct.unpack_from('<5I',raw,legacy_end+8+4*14)
    pair_payload=legacy_end+8+4*14+5*4
    assert pair_offsets[0]==0 and pair_payload+pair_offsets[-1]==len(raw)
    assert all(a<b for a,b in zip(pair_offsets,pair_offsets[1:]))
    runs={(run['starting_bankroll_cents'],run['round_limit']):run for run in paired['metadata']['runs']}
    pair_checked=0
    for graph,(h,start) in enumerate((h,s) for h in (10000,100000) for s in (100000,1000000)):
        original=[r for r in paired['points'] if r['starting_bankroll_cents']==start and r['round_limit']==h]
        assert len(original)==129
        blob=raw[pair_payload+pair_offsets[graph]:pair_payload+pair_offsets[graph+1]]
        decoded=[];pos=0
        def paired_uv():
            nonlocal pos
            value=shift=0
            while True:
                byte=blob[pos];pos+=1;value|=(byte&127)<<shift
                if byte<128:return value
                shift+=7;assert shift<=63
        for field in range(7):
            values=[];previous=0
            while len(values)<51:
                token=paired_uv()
                if token==0:
                    run=paired_uv();assert run>0;values.extend([previous]*run)
                else:
                    token-=1;previous+=token//2 if token%2==0 else -(token//2)-1;values.append(previous)
            assert len(values)==51;decoded.append(values)
        assert pos==len(blob)
        for i in range(51):
            index=128*i//50;point=original[index]
            assert point['round']==h*index//128
            values=[start+round(Fraction(decoded[k][i]*250,den)) for k,den in enumerate([10,4,2,4,10])]
            assert values==[round(Fraction(point['exact_r7_cents'][key])) for key in ['p10_cents','p25_cents','median_cents','p75_cents','p90_cents']]
            assert start+decoded[5][i]==round(Fraction(point['sum_cents'],1000))==point['mean_balance_cents']
            assert decoded[6][i]==point['below_minimum']
            pair_checked+=1
        actual,ahead,se=struct.unpack_from('<QHI',raw,legacy_end+8+graph*14)
        end=original[-1];run=runs[start,h]
        variance=(Fraction(end['sum_squares_cents2'])-Fraction(end['sum_cents']**2,1000))/999
        assert (actual,ahead,se)==(run['actual_rounds'],end['ahead'],round(math.sqrt(float(variance)/1000)))
        assert decoded[6][-1]==run['stopped_sessions']
    assert pair_checked==204
    print('PASS 204 matched-bankroll checkpoints: exact fresh N1000 R7/means/stops and all4 endpoint metadata groups')

if __name__=='__main__':main()

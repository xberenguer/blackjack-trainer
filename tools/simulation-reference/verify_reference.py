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
    assert offsets[0]==0 and offsets[-1]==payload_len and payload_at+payload_len==len(raw)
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

if __name__=='__main__':main()

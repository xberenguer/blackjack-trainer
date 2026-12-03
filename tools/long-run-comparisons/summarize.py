#!/usr/bin/env python3
"""Validate native session replay and export small firmware arrays and public data."""
from collections import defaultdict
import csv
from decimal import Decimal
from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RESULTS = ROOT/'results'
HORIZONS = [1000,2000,5000,10000]
PLANS = ['basic_flat','hilo_flat','hilo_ramp']
QUANTILES = [10,25,50,75,90]
START = 100000

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f))

def quantile100(values, p):
    position = Fraction((len(values)-1)*p,100)
    lo = int(position)
    hi = min(lo+1,len(values)-1)
    return int((Fraction(values[lo])+(values[hi]-values[lo])*(position-lo))*100)

def cents(integer_hundredths):
    return int(round(Fraction(integer_hundredths,100)))

def main():
    metadata = json.loads((RESULTS/'metadata.json').read_text())
    assert len(metadata['cases']) == 9 and metadata.get('completed_utc')
    metadata['ramp'] = 'EXAMPLE spread [1,2,4,8,12] base units at signed integer Hi-Lo true-count bands <=0,+1,+2,+3,+4 or higher. Clamp to affordable whole base units and $500 table maximum.'
    metadata['audit_baseline']['path'] = 'results-fan.json'
    export = {'metadata':metadata,'scenarios':[]}
    means=[];risk=[];quantiles=[];rounds_means=[];profit=[]
    all_summary=[];all_points=[]
    for case in metadata['cases']:
        folder=RESULTS/case['name']
        sample={}
        for row in rows(folder/'final-checkpoints.csv'):
            sample[row['mode'],int(row['round_opportunity'])]=row
        points={}
        for row in rows(folder/'final-distribution.csv'):
            points[row['mode'],int(row['round_opportunity'])]=row
        endings=defaultdict(list)
        for row in rows(folder/'final-endings.csv'):
            endings[row['mode'],int(row['round_opportunity'])].append((int(row['net_cents']),int(row['actual_rounds'])))
        for plan in PLANS:
            scenario={'id':f'{case["name"]}-{plan}','decks':case['decks'],'base_cents':case['base_cents'],'plan':plan,
                'play_policy':'Single-deck basic strategy; no playing or insurance indices' if case['decks']==1 else ('Basic strategy' if plan=='basic_flat' else 'BJA2018 shoe indices'),
                'balance_quantiles_cents':[],'horizons':[]}
            for horizon in range(0,10001,200):
                row=points[plan,horizon]
                q=[int(row[f'p{p}_net_cent_hundredths']) for p in QUANTILES]
                scenario['balance_quantiles_cents'].append([START+cents(v) for v in q])
                all_points.append({'decks':case['decks'],'base_cents':case['base_cents'],'plan':plan,'round_opportunity':horizon,**{f'p{p}_balance_cents':str(Decimal(START)+Decimal(v)/100) for p,v in zip(QUANTILES,q)}})
            for horizon in HORIZONS:
                original=endings[plan,horizon];values=sorted(v for v,_ in original); n=len(values)
                assert n==10000
                source=sample[plan,horizon]
                assert sum(values)==int(source['net_sum_cents'])
                assert sum(v*v for v in values)==int(source['net_square_sum_cents2'])
                assert sum(r for _,r in original)==int(source['actual_rounds_sum'])
                distribution=points[plan,horizon]
                for p in QUANTILES:
                    assert quantile100(values,p)==int(distribution[f'p{p}_net_cent_hundredths'])
                below=sum(v+START<case['base_cents'] for v in values)
                assert below==int(distribution['below_minimum'])
                assert sum(v>0 for v in values)==int(distribution['above_start'])
                mean=sum(values)/n
                variance=float((Fraction(sum(v*v for v in values))-Fraction(sum(values)**2,n))/(n-1))
                standard_error=math.sqrt(variance/n)
                summary={'decks':case['decks'],'base_cents':case['base_cents'],'plan':plan,
                    'round_opportunity':horizon,'samples':n,'mean_net_cents':mean,
                    'mean_net_95_normal_cents':[mean-1.96*standard_error,mean+1.96*standard_error],
                    'mean_standard_error_cents':standard_error,'mean_actual_rounds':sum(r for _,r in original)/n,
                    'cannot_fund_base_count':below,'cannot_fund_base_percent':below/n*100,
                    'above_start_count':sum(v>0 for v in values),'at_start_count':sum(v==0 for v in values),
                    'stopped_before_horizon_count':sum(r<horizon for _,r in original),
                    **{f'p{p}_balance_cents':START+quantile100(values,p)/100 for p in QUANTILES}}
                scenario['horizons'].append(summary);all_summary.append(summary)
            quantiles.append(scenario['balance_quantiles_cents'])
            means.append([round(h['mean_net_cents']) for h in scenario['horizons']])
            risk.append([round(h['cannot_fund_base_percent']*100) for h in scenario['horizons']])
            profit.append([h['above_start_count'] for h in scenario['horizons']])
            rounds_means.append([round(h['mean_actual_rounds']*100) for h in scenario['horizons']])
            export['scenarios'].append(scenario)
        if case['decks']==1:
            for h in HORIZONS: assert endings['basic_flat',h]==endings['hilo_flat',h], '1D count display must not alter play'
    old=json.loads((ROOT.parents[1]/'docs/data/results-fan.json').read_text())
    audit=[]
    for scenario in export['scenarios']:
        if scenario['decks']!=6 or scenario['base_cents']!=500: continue
        reference=next(row for row in old['series'] if row['id']==scenario['plan'])
        for i,point in enumerate(scenario['balance_quantiles_cents']):
            oldi=i*10
            expected=[round(Decimal(str(reference[key][oldi]))*100) for key in ['p10_balance_dollars','p25_balance_dollars','median_balance_dollars','p75_balance_dollars','p90_balance_dollars']]
            assert point==expected,(scenario['id'],i,point,expected)
        for summary in scenario['horizons']:
            reference_h=reference['horizons'][str(summary['round_opportunity'])]
            assert abs(summary['mean_net_cents']/100-reference_h['mean_net_dollars'])<1e-8
            assert summary['cannot_fund_base_count']==reference_h['below_minimum']
            assert summary['above_start_count']==reference_h['above_start']
            assert summary['mean_actual_rounds']==reference_h['mean_actual_rounds']
        audit.append(scenario['id'])
    export['metadata']['status'] = 'PASS native public-action replay, independent endpoint checks and exact audited baseline replay'
    export['validation']={'status':'PASS','session_replays':270000,'endpoints_checked':108,'quantiles':1377,
        'one_deck_flat_basic_and_counted_flat_identical':True,
        'audited_baseline_unchanged_and_exactly_replayed':audit,
        'baseline_sha256':hashlib.sha256((ROOT.parents[1]/'docs/data/results-fan.json').read_bytes()).hexdigest()}
    destination=ROOT/'export';destination.mkdir(exist_ok=True)
    (destination/'long-run-comparisons.json').write_text(json.dumps(export,indent=2)+'\n')
    for name,data in [('long-run-summary.csv',all_summary),('long-run-quantiles.csv',all_points)]:
        fields=list(data[0]);
        with (destination/name).open('w') as f:
            w=csv.DictWriter(f,fieldnames=fields,lineterminator='\n');w.writeheader();w.writerows(data)
    generated='// Generated from audited native public-action replay. Do not edit values.\n'
    generated+='// Scenarios: (deck_index*3+base_index)*3+plan; decks[1,6,8], bases[500,1000,2500].\n'
    for name,ty,value in [('SAMPLES_PER_PLAN','usize',10000),('DECKS','[u8;3]',[1,6,8]),('BASE_CENTS','[i32;3]',[500,1000,2500]),('HORIZONS','[usize;4]',HORIZONS),('BALANCE_CENTS','[[[i32;5];51];27]',quantiles),('MEAN_NET_CENTS','[[i32;4];27]',means),('BELOW_BASE_BP','[[u16;4];27]',risk),('ABOVE_START_BP','[[u16;4];27]',profit),('MEAN_ROUNDS_HUNDREDTHS','[[u32;4];27]',rounds_means)]:
        kind='static' if name=='BALANCE_CENTS' else 'const'
        generated+=f'pub {kind} {name}: {ty} = {json.dumps(value,separators=(",",":"))};\n'
    (destination/'long_run_ev_scenarios.rs').write_text(generated)
    native=27*51*5*4+27*4*(4+2+2+4)+3+12+4*8+8
    (destination/'verification.json').write_text(json.dumps({'status':'PASS','native_data_bytes_estimate':native,'source_json_bytes':(destination/'long-run-comparisons.json').stat().st_size,**export['validation']},indent=2)+'\n')
    print(json.dumps(export['validation'],indent=2));print('Native numeric data bytes',native)

if __name__=='__main__': main()

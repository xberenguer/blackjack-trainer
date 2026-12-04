#!/usr/bin/env python3
"""Recompute all endpoint statistics from individual native session endings."""
import argparse
from collections import defaultdict
import csv
from fractions import Fraction
import hashlib
import json
from pathlib import Path

def read(path):
    with path.open() as f:return list(csv.DictReader(f))

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('replay_root',type=Path);args=parser.parse_args()
    checked=0
    for area in ['production','short-production']:
        folder=args.replay_root/area
        if not (folder/'metadata.json').exists():continue
        metadata=json.loads((folder/'metadata.json').read_text());assert metadata.get('completed_utc')
        n=metadata['samples_per_curve']
        for case in metadata['cases']:
            for name,digest in case['files'].items():assert hashlib.sha256((folder/name).read_bytes()).hexdigest()==digest,name
            location=folder/case['id'];groups=defaultdict(list)
            for row in read(location/'final-endings.csv'):groups[row['mode'],int(row['round_opportunity'])].append(row)
            aggregates={(r['mode'],int(r['round_opportunity'])):r for r in read(location/'final-checkpoints.csv')}
            distributions={(r['mode'],int(r['round_opportunity'])):r for r in read(location/'final-distribution.csv')}
            expected=15 if area=='production' else 9
            assert len(groups)==expected
            for key,rows in groups.items():
                assert len(rows)==n and {int(r['session']) for r in rows}==set(range(1,n+1))
                values=sorted(int(r['net_cents']) for r in rows);a=aggregates[key];d=distributions[key]
                assert sum(values)==int(a['net_sum_cents'])
                assert sum(v*v for v in values)==int(a['net_square_sum_cents2'])
                assert sum(int(r['actual_rounds']) for r in rows)==int(a['actual_rounds_sum'])
                assert sum(v+100000<case['base_cents'] for v in values)==int(d['below_minimum'])
                assert sum(v>0 for v in values)==int(d['above_start'])
                assert all(int(r['actual_rounds'])==key[1] or int(r['net_cents'])+100000<case['base_cents'] for r in rows)
                for p in [10,25,50,75,90]:
                    lo,rem=divmod((n-1)*p,100)
                    q=values[lo]*100+(values[min(lo+1,n-1)]-values[lo])*rem
                    assert q==int(d[f'p{p}_net_cent_hundredths'])
                checked+=1
    assert checked
    print(f'PASS {checked} endpoint groups recomputed from individual endings')

if __name__=='__main__':main()

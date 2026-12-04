#!/usr/bin/env python3
"""Explicit full native replay; default import does not invoke this costly step."""
import argparse
import datetime
import hashlib
import json
from pathlib import Path
import platform
import subprocess
import time

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
FILES=['src/rules.rs','src/cards.rs','src/engine.rs','src/counting.rs','src/strategy.rs','src/deviations.rs','src/wager_practice.rs']

def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def hashes(): return {name:digest(ROOT/name) for name in FILES}
def now(): return datetime.datetime.now(datetime.timezone.utc).isoformat()

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--quick',action='store_true',help='one16-session short smoke case; never importable as audited production')
    args=parser.parse_args()
    # Bind the recorded source hashes to a freshly checked Cargo build rather
    # than trusting that a previously built executable is still current.
    subprocess.run(['cargo','build','--release','--manifest-path',str(HERE/'Cargo.toml')],check=True)
    target=json.loads(subprocess.check_output(['cargo','metadata','--manifest-path',str(HERE/'Cargo.toml'),'--format-version','1','--no-deps'],text=True))['target_directory']
    original=hashes()
    for area,samples,runner in [('production',1000,'reference-long'),('short-production',10000,'reference-short')]:
        if args.quick and area=='production': continue
        binary=Path(target)/'release'/runner
        if not binary.exists(): parser.error('Build both reference binaries first; see README.md')
        out=args.output/area
        if (out/'metadata.json').exists(): parser.error(f'Refusing to overwrite completed/progress metadata: {out}')
        out.mkdir(parents=True,exist_ok=True)
        metadata={'schema':1,'status':'RUNNING','samples_per_curve':16 if args.quick else samples,
            'numeric_sources_sha256':original,'runner_binary_sha256':digest(binary),
            'runner_source_sha256':digest(HERE/('src/main.rs' if area=='production' else 'src/bin/short_replay.rs')),
            'dependency_lock_sha256':digest(HERE/'Cargo.lock'),
            'compiler':subprocess.check_output(['rustc','--version'],text=True).strip(),
            'host_architecture':platform.machine(),'master_seed':20261202,'starting_bankroll_cents':100000,
            'table_maximum_cents':50000,'reloads':False,'started_utc':now(),'cases':[],
            'quick_smoke_only':args.quick,'wager_rounding':'Affordable whole base units, preserved reference policy.'}
        cases=([(0,6,500)] if args.quick else [(p,d,b) for p in ([0,1,3,4,5] if area=='production' else [0]) for d in [1,6,8] for b in [500,1000,2500]])
        for profile,decks,base in cases:
            assert hashes()==original,'Numeric source changed during replay'
            cid=f'{decks}d-{base//100}'+(f'-profile{profile}' if area=='production' else '')
            arguments=[str(binary),str(metadata['samples_per_curve']),str(out/cid),str(decks),str(base)]
            if area=='production':arguments.append(str(profile))
            start=time.perf_counter()
            with (out/f'{cid}.log').open('w') as log:subprocess.run(arguments,stdout=log,stderr=subprocess.STDOUT,check=True)
            assert hashes()==original,'Numeric source changed during replay'
            metadata['cases'].append({'id':cid,'profile_id':profile,'decks':decks,'base_cents':base,
                'seconds':time.perf_counter()-start,'files':{str(p.relative_to(out)):digest(p) for p in sorted((out/cid).glob('final-*.csv'))}})
            (out/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
            print(f'{area}: {len(metadata["cases"])}/{len(cases)} completed {cid}',flush=True)
        metadata['status']='COMPLETE native replay; independently validate before import'
        metadata['completed_utc']=now()
        (out/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')

if __name__=='__main__': main()

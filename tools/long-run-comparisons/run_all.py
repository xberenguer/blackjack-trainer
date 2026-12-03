#!/usr/bin/env python3
"""Replay exact native game sessions for the 27 declared comparison scenarios."""
from pathlib import Path
import datetime
import hashlib
import json
import platform
import subprocess
import time

ROOT = Path(__file__).resolve().parent
GAME = ROOT.parents[1]
FILES = ['src/rules.rs', 'src/cards.rs', 'src/engine.rs', 'src/counting.rs',
         'src/strategy.rs', 'src/deviations.rs', 'src/wager_practice.rs']

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def hashes():
    return {name: digest(GAME / name) for name in FILES}

def main():
    samples = 10000
    snapshot = hashes()
    out = ROOT / 'results'
    out.mkdir(exist_ok=True)
    metadata = {
        'schema': 1, 'engine_version': '0.12.13 candidate',
        'engine_numeric_sources_sha256': snapshot,
        'runner_sha256': digest(ROOT / 'src/main.rs'),
        'master_seed': 20261202, 'samples_per_plan': samples,
        'maximum_round_opportunities': 10000, 'checkpoint_step': 200,
        'horizons': [1000, 2000, 5000, 10000],
        'starting_bankroll_cents': 100000,
        'base_bets_cents': [500, 1000, 2500], 'decks': [1, 6, 8],
        'plans': ['basic_flat', 'hilo_flat', 'hilo_ramp'],
        'table_minimum': 'Equals selected base bet; no session reloads.',
        'table_maximum_cents': 50000,
        'stopping_rule': 'Stop when bankroll is below the selected base bet. Carry that ending bankroll into every later opportunity checkpoint.',
        'ramp': 'Original game EXAMPLE spread [1,2,4,8,12] base units at signed integer true-count bands <=0,+1,+2,+3,+4 or higher. Clamp to affordable whole base units and $500 table maximum.',
        'insurance': 'Basic declines; named Hi-Lo shoe plans take at integer true count >=3 when affordable; single-deck plans all decline because no single-deck indices are validated.',
        'single_deck': 'Solo only; requested 75 percent, reserve-limited actual marker20 of52 cards (38.46 percent). Basic total policy for all play decisions. Hi-Lo plans use no playing or insurance indices; counted ramp changes bets only.',
        'shoe_games': '6/8 decks, H17, DAS, late surrender, 3:2, US peek,75 percent marker, one unexposed burn, solo. Hi-Lo uses the declared BJA2018 shoe indices.',
        'player_cut': 'One of17 offered positions drawn with the game RNG. Single-deck margins10, multi-deck margins52.',
        'quantiles': 'R7 linear percentiles computed exactly as hundredths of a cent; native i32 cent export rounds to nearest cent ties to even.',
        'mean_interval': '1.96 times empirical sample standard deviation divided by sqrt(n), normal-reference interval for the mean, not a prediction interval or guarantee.',
        'audit_baseline': {'path': 'results-fan.json', 'sha256': digest(GAME/'docs/data/results-fan.json')},
        'host_architecture': platform.machine(),
        'rustc': subprocess.check_output(['rustc','--version'],text=True).strip(),
        'started_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'cases': [],
    }
    start = time.perf_counter()
    for decks in metadata['decks']:
        for base in metadata['base_bets_cents']:
            assert hashes() == snapshot, 'Numeric engine sources changed during run'
            name = f'{decks}d-{base//100}'
            directory = out/name
            began = time.perf_counter()
            with (out/f'{name}.log').open('w') as log:
                subprocess.run([str(ROOT/'target/release/blackjack-01213-long-run'),str(samples),str(directory),str(decks),str(base)],stdout=log,stderr=subprocess.STDOUT,check=True)
            case = {'name': name, 'decks': decks, 'base_cents': base, 'seconds': time.perf_counter()-began,
                    'files': {str(p.relative_to(out)):digest(p) for p in sorted(directory.glob('final-*.csv'))}}
            metadata['cases'].append(case)
            print(f'Completed {name}, {case["seconds"]:.2f}s, total {time.perf_counter()-start:.2f}s',flush=True)
            (out/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
    assert hashes() == snapshot
    metadata['seconds'] = time.perf_counter()-start
    metadata['completed_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    metadata['status'] = 'PASS native public-action replay and invariants; baseline comparison pending'
    (out/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')

if __name__ == '__main__':
    main()

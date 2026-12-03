#!/usr/bin/env python3
"""Import factual decision fixtures from the published Wizard of Odds calculator.

The engine does not execute or import this source at runtime. Re-run explicitly
when auditing a source update, then review the fixture diff. No dependency on the
trainer's recommendation implementation. Only US peek columns are imported.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import urllib.request

URL = 'https://wizardofodds.com/games/blackjack/strategy/calculator/'
ROOT = Path(__file__).resolve().parents[1]


def extract(html, soft17, das, surrender):
    found = re.search(r'var\s+' + soft17.upper() + r'_0\s*=\s*(\[.*?\]);', html, re.S)
    if not found:
        raise ValueError('Published single-deck array not found')
    raw = json.loads(re.sub(r'//[^\n]*', '', found[1]))
    if len(raw) != 36 or any(len(row) != 12 for row in raw):
        raise ValueError('Published table shape changed')
    out = []
    for index, row in enumerate(raw):
        category, value = ('hard', index + 5) if index < 17 else (
            ('soft', index - 17 + 13) if index < 26 else ('pair', index - 26 + 2))
        cells = []
        for code in row[:10]:
            if code[0] == 'Q':
                code = 'P' if das else {'H': 'H', 'S': 'S', 'D': 'DH'}[code[1]]
            if code[0] == 'R' and not surrender:
                code = code[1:]
            if code not in ('H', 'S', 'P', 'DH', 'DS', 'RH', 'RS', 'RP'):
                raise ValueError(code)
            cells.append(code)
        out.append((category, value, cells))
    # The accompanying single-deck strategy article specifies the unresplittable
    # ace fallback explicitly. No single-deck soft-12 row is in the calculator.
    out.insert(17, ('soft', 12, ['H', 'H', 'H', 'DH', 'DH', 'H', 'H', 'H', 'H', 'H']))
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--html', type=Path, help='Use an already downloaded source snapshot')
    args = parser.parse_args()
    raw = args.html.read_bytes() if args.html else urllib.request.urlopen(URL).read()
    html = raw.decode('utf-8')
    digest = hashlib.sha256(raw).hexdigest()
    for soft17 in ('h17', 's17'):
        for das in (False, True):
            for surrender in (False, True):
                name = f'strategy-1d-{soft17}-{"das" if das else "nodas"}-{"ls" if surrender else "nols"}.csv'
                lines = [f'# Published single-deck US-peek decisions from {URL}',
                         f'# Source HTML SHA256 {digest}',
                         '# Soft12 ace fallback from https://wizardofodds.com/games/blackjack/strategy/1-deck/',
                         '# H hit; S stand; P split; DH/DS double otherwise hit/stand; RH/RS/RP surrender otherwise hit/stand/split.',
                         'type,hand,2,3,4,5,6,7,8,9,10,A']
                lines += [','.join([category, str(value), *cells]) for category, value, cells in extract(html, soft17, das, surrender)]
                (ROOT / 'tests/data' / name).write_text('\n'.join(lines) + '\n')
                print(name)


if __name__ == '__main__':
    main()

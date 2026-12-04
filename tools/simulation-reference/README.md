# Audited reference studies

The original catalog contains 675 v0.12.14 reference graphs: five rule profiles, three pack
sizes, three base wagers, three play/bet policies and five session limits.
They are separate from the current configurable simulator in `tools/simulator`.

Every original catalog graph begins with $1,000. The selected base is also the table minimum;
the maximum is $500. Sessions stop below the minimum and retain their settled
balance at later checkpoints. The bet ramp is 1,2,4,8,12 units at truncated
integer Hi-Lo counts <=0,+1,+2,+3,>=+4. Six/eight-deck games use the declared
BJA 2018 shoe indices, 75% marker, US peek and an unseen burn. One deck uses
basic plays, declines insurance and has the reserve-limited 20/52 marker.
Affordable reference wagers round down to whole base units. This is represented
explicitly by `Config.wager_increment = base_unit`. The custom simulator defaults
to the engine's $5 increments and can set this parameter to match a reference.
The increment is part of the recorded model: at a $10/$25 base, different
increments can change affordable bets and later results near a low bankroll.

Profile 0 (H17/DAS/LS/3:2) uses 10,000 sessions for the 100/1,000/10,000-round
graphs and a separate 1,000-session cohort for the 100,000/1,000,000 graphs.
Other profiles use 1,000 sessions throughout. The fixed master seed is
20261202. Each graph, including all its intermediate points, uses one cohort.
Zooming a graph must keep that cohort; changing horizons may change cohorts.

## Reimport the audited checkpoint snapshot

From the repository root, these commands take seconds and do not replay games:

```sh
python3 -m venv /tmp/blackjack-reference-tools
/tmp/blackjack-reference-tools/bin/python -m pip install zopfli==0.4.3
/tmp/blackjack-reference-tools/bin/python tools/simulation-reference/import_reference.py
python3 tools/simulation-reference/verify_reference.py
cargo test --test reference_studies
```

Zopfli is needed only when regenerating the firmware bank. Its version is
checked by the importer, with 50 iterations, block splitting enabled and a
15-block limit. This produces a standard zlib stream; the generated sizes and
hashes are recorded in `provenance.json`. The old records are physically ordered
by plan/profile/deck/base for better dictionary reuse. The public mapping keeps
all 675 original graph identities and their values unchanged.
The encoder takes about one second locally; firmware keeps its existing safe
miniz decoder and host-owned output buffer. `provenance.json` records the exact
recipe and compressed/unpacked hashes. Verification and firmware builds do not
require the Python compression dependency.

`audit-inputs.json.zlib` contains the original exact native sums, sums of
squares, actual-round sums, five R7 quantiles in hundredths of a cent, stopping
and ahead counts at every recorded checkpoint. Its metadata preserves source,
runner and raw result-file hashes from all 54 completed replay cases. Individual
session endings are intentionally not duplicated in this snapshot; the full
replay below regenerates them. The preserved raw cohorts were independently
checked against individual endings before import.

The importer writes the firmware bank, generated sizes, direct fixed-width
checkpoint oracle, endpoint CSV and `provenance.json`. It verifies exact payout
normalization before encoding and does not interpolate or extrapolate.

## Reproduce the native games

This is a substantial optional replay: long surviving sessions can reach one
million rounds. It is not required for routine import or UI development.

```sh
cargo build --release --manifest-path tools/simulation-reference/Cargo.toml
python3 tools/simulation-reference/replay.py --output /absolute/path/to/replayed-studies
python3 tools/simulation-reference/verify_replay.py /absolute/path/to/replayed-studies
/tmp/blackjack-reference-tools/bin/python tools/simulation-reference/import_reference.py --capture /absolute/path/to/replayed-studies
```

`replay.py` accepts `--quick` for a separate 16-session smoke run. Quick results
cannot replace the audited bank. The runner depends on the repository's own
game core through `path = "../.."`, uses only public engine actions and exposed
card faces, and records the current source/binary hashes. It preserves the
original session seed algorithm and generation policies. Numerical source
hashes are checked before and after every case. Reproduction with changed
engine sources is a new study and must be reviewed before replacing references.

To capture existing completed original outputs, pass their root (containing
`production/metadata.json` and `short-production/metadata.json`) to `--capture`.
Every original final CSV hash is checked before its aggregates are imported.

## Precision and inspectable points

Firmware retains all five cent-rounded quantiles, the average balance and exact
stopping count at 51 recorded checkpoints per graph. Endpoint metadata also
retains the ahead count, standard error rounded to cents and total actual
rounds. Intermediate standard errors and ahead counts are explicitly unavailable
(`None`) in firmware; they remain available in the snapshot and oracle.
R7 quantiles and means round to nearest cent, ties to even. These pointwise
outcome bands are not confidence intervals for the mean or whole-path bounds.

## Matched bankroll comparison

Four additional graphs use a separate fresh 1,000-session cohort at both
10,000- and 100,000-round limits, with starting balances of $1,000 and $10,000.
All four use the same first 1,000 session seeds, six decks, H17/DAS/LS/3:2,
a 75% marker, $5 minimum/$500 table maximum, and a fixed $5 unit with
1,2,4,8,12 wagers ($5–$60). There are no reloads. Starting bankroll is the only
changed model input within each pair. Funding-dependent actions can change later
card consumption, so paired seeds do not promise identical subsequent hands.
This is a fixed-ramp comparison, not an optimized staking recommendation.

`paired-inputs.json.zlib` preserves all 129 exact shared-Runner aggregate
checkpoints per graph, including integer sums/squares, exact R7 fractions,
stops, ahead counts, source and runner hashes, commands and raw CSV hashes.
Independent Python arithmetic checked all 516,000 underlying session balances.
Firmware stores 51 actual checkpoints per graph, taking original indices
`floor(128*i/50)` for `i=0..50`. Their exact round numbers are
`floor(horizon*floor(128*i/50)/128)`; they are not interpolated onto the old
catalog's uniform grid. The independent `paired-points.bin.zlib` oracle checks
all 204 displayed points. Precision and endpoint-only SE/ahead availability
match the catalog.

The paired payload is appended to the same compressed bank and uses the existing
decoder and host-owned buffer. `SCENARIO_COUNT` remains 45 for the original
catalog. Only `comparison_selection` selects reserved IDs 45/46, and those IDs
accept counted bets with horizon indices 2/3 only. `scenario_choices` continues
to describe only the original catalog. `comparison_bounds` returns the common
band/mean extent of both bankrolls at the chosen horizon.
`comparison_change_bounds` instead computes the shared gain/loss extent after
subtracting each report's own starting bankroll. It does not subtract one
selected bankroll from a common absolute-balance range.

The paired snapshot came from the unchanged numerical core at commit
`4134ecd78aa94e944cb64df7b6974b841aafd1dd`. To refresh it from a completed matched
study folder containing the raw outputs and its independent verifier:

```sh
/tmp/blackjack-reference-tools/bin/python tools/simulation-reference/import_reference.py --capture-paired /absolute/path/to/completed-paired-study
```

The capture checks the raw output hashes and reruns that folder's independent
verifier before storing aggregates. Routine imports use the checked-in snapshot
and require no game replay. The original 675-point oracle and endpoint CSV
remain unchanged; these new reports never replace the 10,000-session short
catalog cohort.

The mean and median answer different questions. Default six-deck/$5 spread at
10,000 rounds has average balance $1,536.93 and median $1,040. At 100,000 rounds
the mean is $4,195.33 while the median is $2.50: 620 of 1,000 sessions stopped.
Hi-Lo flat is not assumed profitable, and 6:5 rules can overwhelm this bet ramp.

## Bank format BJSR1

The zlib stream inflates into host-owned storage. Its 16-byte little-endian
header contains magic `BJSR`, version, 135 curves, 120 unique records, seven
fields and record-payload length. It is followed by 135 one-byte record IDs,
121 u32 relative record offsets, 675 endpoint records (`u64 actual rounds`,
`u16 stopped`, `u16 ahead`, `u32 SE cents`), then the field-major record data.

Each field uses delta/zigzag unsigned LEB128 tokens. Token zero plus a positive
run length repeats the previous value; other tokens subtract one then zigzag
decode the delta. Five quantiles are exact payout-normalized net values: payout
GCD is base/2 for 3:2 or base/10 for 6:5; denominators are 10,4,2,4,10. Multiply
the stored value by GCD/denominator, round ties to even, then add $1,000. The
other fields are mean balance in cents and exact stopped-session count.

Profile-0 records contain 141 short-cohort checkpoints followed by 96 long-cohort
checkpoints; other records contain the common 231-point schedule. Checkpoints
are unions of the 51 evenly spaced indices for each horizon. Quantiles in this
format reproduce every one of the 172,125 prior displayed cent values exactly.
Only recorded checkpoints are inspectable; line drawing does not create new
simulated numeric observations.

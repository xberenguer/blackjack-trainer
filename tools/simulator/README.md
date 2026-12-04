# Actual configurable Monte Carlo

This native CLI runs the shared allocation-free Rust simulation runner used by
the device and browser. It deals the real engine, applies bankroll-dependent
legal actions, observes exposed cards, and carries stopped balances forward.
It does not scale precomputed data or resample monetary increments.

From the repository root:

```sh
cargo run --release --manifest-path tools/simulator/Cargo.toml -- \
  --plan hilo-ramp --rounds 12345 --sessions 512 --bankroll 123400 \
  --decks 6 --profile 0 --minimum 500 --base 1500 --maximum 45000 --wager-increment 500 \
  --ramp 1,3,6,9,15 --penetration 75 --seed 20261202 \
  --samples samples.csv > summary.csv
```

All monetary inputs are integer cents. Supported deck counts and named rule
profiles are those validated by `Rules`; profile IDs are 0 H17/DAS/LS/3:2,
1 S17/DAS/LS/3:2, 2 eight-deck H17 shape, 3 no surrender, 4 no DAS,
5 H17/DAS/LS/6:5. `--decks` independently controls 1, 6 or 8 decks. Solo
one-deck play uses its basic strategy without shoe playing/insurance indices.

Rounds accept any integer from 1 through 100,000,000; sessions accept 1–1024.
Bankroll accepts exact cents from zero through the engine's initial funding
limit. Base unit is separate from the table minimum. Wagers are clipped to the
table maximum and available bankroll, rounded down by `--wager-increment`
(default 500 cents). The step is a positive multiple of $5 and must divide the
minimum, maximum and base. Historical references use a step equal to their base;
set that explicitly when reproducing those $10/$25 cohorts. No reloads
occur. A session stops below its table minimum, including at its initial state.
One-deck cut markers at or before the initial burn are rejected, because they
cannot deal a round (requested penetration 1–3%).

CSV stdout contains actual checkpoint indices, rounded mean/R7 percentiles,
sample standard error and an approximate normal 95% Monte Carlo interval for
the mean. These intervals describe sampling error, not individual paths or
guarantees. One-session standard error/interval fields are empty. Stopped and
ahead fields are session counts, not rounded percentages. Stderr records the
complete configuration, seed, engine version, actual rounds, work units and
native elapsed time. Archive the source commit and output hashes for a study.

The optional `--samples` file includes exact session seeds and each raw balance,
so statistics can be independently reproduced. A chart has at most 129 real
checkpoints, including its endpoints; it does not store every round. The
optional `--window 120,136` recomputes a finer exact window from the same cohort
while still playing every session through the original configured horizon.
`--chunk 1` and `--chunk 4096` produce identical numerical results. Changing
`--publish` changes only cooperative summary frequency. Neither changes seeds.

Large horizons can require substantial time, particularly on ESP32. The CLI
never silently reduces requested sessions or rounds. Native speed does not
establish on-device throughput or input/audio responsiveness.

Run core validation with `cargo test --test simulation_runner` and
`cargo test --lib simulation::tests`. No network, USB or live-game state is used.

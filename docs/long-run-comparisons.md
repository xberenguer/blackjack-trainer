# Compare rules, decks, wagers and session lengths

[Blackjack Trainer mini wiki](wiki.md)

The **675 original catalog studies** on this page each start with **$1,000** and use the trainer engine. **Expected results** first opens a 100-round example. Tap **Blue/Left** for practical **Suggested setups**, **Useful info** and **All setups**. The [six-page lesson](bankroll-risk.md) explains long-run bankroll risk, average and median; the separate [matched bankroll comparison](bankroll-comparison.md) keeps bets fixed while starting money changes. To compare the three playing/betting plans, open **Compare & simulate** and choose a plan at the setup shown.

**Table & length** selects **100, 1,000, 10,000, 100,000 or 1,000,000 rounds**, **1, 6 or 8 decks**, a **$5, $10 or $25** base and five rule presets; **Show this plan** opens it. The suggested examples use six decks and a $5 base; the first opens at 100 rounds. Opening the bankroll comparison leaves that selection intact. Check the round limit and sample count before comparing graphs; select 100,000 rounds to match the longer matched study. **Explore graph → Inspect graph** enables round-cursor controls, while **Your simulation** accepts custom numeric inputs. [Full controls](long-run-ev-guide.md)

The H17, DAS, late surrender, 3:2 preset uses 10,000 sessions per plan at the three shortest round limits and 1,000 at the two longest. Every other preset uses 1,000 per plan at all five limits. Each chart uses one cohort throughout. [All 675 outcomes](data/long-run-extended-summary.csv)

The base bet is also the table minimum in these simulations. A $25-base session stops when it cannot make another $25 bet. An ending balance of $15 is therefore below the base bet, while still containing $15. There are no reloads and stopped balances remain in every later checkpoint.

**Median finish** is the middle ending balance. The inner chart band contains the middle 50 percent of balances and the outer band the middle 80 percent at each checkpoint. Open **Understand results** for **Average net**, the average gain or loss from the $1,000 start, and the shares that finished above the start or could no longer fund the selected base bet.

## Three plans

- **Basic flat** follows the declared deck-specific basic strategy and wagers one base unit.
- **Hi-Lo flat** keeps that fixed wager. At six and eight decks it uses the named BJA 2018 shoe playing and insurance indices. At one deck it keeps single-deck basic plays and declines insurance, so it matches Basic flat exactly.
- **Counted spread** wagers 1, 2, 4, 8 or 12 base units at integer true counts of 0 or lower, +1, +2, +3 or +4 and higher. Six- and eight-deck play uses the named shoe indices. One-deck play uses basic strategy with counted bets and no playing or insurance indices.

All bets are limited by the bankroll and the $500 table maximum, in whole base units. The spread ranges from $5–$60, $10–$120 or $25–$300 before bankroll limits apply. It never lowers a wager below the chosen base to keep a session going.

## Read the deck comparison carefully

The 10,000-round tables below use H17, double after split, late surrender, 3:2 blackjack, US peek and solo play. Six- and eight-deck shoes use a 75 percent marker. The single deck uses its separate published basic strategy and a marker at card 20 of 52, about 38 percent. That reserves enough cards to finish a round without recycling discards. The differences include shuffle depths and the named play policies as well as the number of decks.

A larger base changes both the bankroll risk and which sessions survive to later rounds. The $25 results are separate native replays, rather than multiplying the $5 results. One-deck count-spread results describe this particular early-shuffle simulator and do not validate any single-deck playing index.

## Finishes after up to 10,000 rounds

### 1 deck

| Base | Plan | Average net | Median finish | Below base |
| ---: | --- | ---: | ---: | ---: |
| $5 | Basic flat | −$48.03 | $942.50 | 9.78% |
| $5 | Basic + count, flat | −$48.03 | $942.50 | 9.78% |
| $5 | Basic + counted spread | +$1,050.32 | $1,551.25 | 44.34% |
| $10 | Basic flat | −$72.15 | $692.50 | 41.48% |
| $10 | Basic + count, flat | −$72.15 | $692.50 | 41.48% |
| $10 | Basic + counted spread | +$1,324.03 | $5.00 | 67.52% |
| $25 | Basic flat | −$91.02 | $12.50 | 75.19% |
| $25 | Basic + count, flat | −$91.02 | $12.50 | 75.19% |
| $25 | Basic + counted spread | +$1,427.60 | $12.50 | 86.27% |

### 6 decks

| Base | Plan | Average net | Median finish | Below base |
| ---: | --- | ---: | ---: | ---: |
| $5 | Basic flat | −$261.29 | $720.00 | 17.34% |
| $5 | Hi-Lo flat | −$216.34 | $778.75 | 15.43% |
| $5 | Hi-Lo counted spread | +$536.93 | $1,040.00 | 45.23% |
| $10 | Basic flat | −$386.68 | $5.00 | 54.48% |
| $10 | Hi-Lo flat | −$328.20 | $5.00 | 51.86% |
| $10 | Hi-Lo counted spread | +$649.11 | $5.00 | 69.18% |
| $25 | Basic flat | −$477.30 | $12.50 | 83.40% |
| $25 | Hi-Lo flat | −$414.82 | $12.50 | 81.75% |
| $25 | Hi-Lo counted spread | +$755.96 | $12.50 | 86.75% |

### 8 decks

| Base | Plan | Average net | Median finish | Below base |
| ---: | --- | ---: | ---: | ---: |
| $5 | Basic flat | −$274.45 | $705.00 | 17.64% |
| $5 | Hi-Lo flat | −$248.50 | $737.50 | 17.13% |
| $5 | Hi-Lo counted spread | +$279.70 | $827.50 | 45.50% |
| $10 | Basic flat | −$408.31 | $5.00 | 56.05% |
| $10 | Hi-Lo flat | −$374.75 | $5.00 | 54.80% |
| $10 | Hi-Lo counted spread | +$337.58 | $5.00 | 69.83% |
| $25 | Basic flat | −$527.87 | $12.50 | 84.97% |
| $25 | Hi-Lo flat | −$457.14 | $12.50 | 83.06% |
| $25 | Hi-Lo counted spread | +$313.81 | $12.50 | 87.92% |

For example, six-deck Basic flat at $5 finished at a median $720 and fell below $5 in 17.34 percent of sessions. At a $25 base, the median was $12.50 and 83.40 percent could not fund another $25 bet. The counted $25 spread gained $755.96 on average while 86.75 percent ended below its base bet. A small share of large wins can lift an average even when most sessions stop.

## Data and reproducibility

[Current simulation endpoint data](data/long-run-extended-summary.csv) includes 675 combinations of rules, decks, starting bets, plans and round limits. The published firmware stores the chart values to the nearest cent. An independent decoder verified all 675 charts and 172,125 balance values against the simulation. [Verification report](data/long-run-extended-verification.json)

The [earlier 27-plan dataset](data/long-run-summary.csv), [checkpoints](data/long-run-quantiles.csv), [source hashes](data/long-run-comparisons.json) and [verification report](data/long-run-comparisons-verification.json) include the original 2,000- and 5,000-round benchmarks. The extended replay verified the earlier session endings and balance checkpoints for the default rules before packing the current charts. [Original six-deck $5 simulation](data/results-fan.json)

<details>
<summary>Reproduce the earlier 27-plan benchmark</summary>

Build and run the separate tool from the repository root. The run writes individual session endings and exact aggregate CSVs under its own results folder. It does not play a device, alter a saved game or supply hidden-card input to advice.

```sh
cargo build --release --manifest-path tools/long-run-comparisons/Cargo.toml
python3 tools/long-run-comparisons/run_all.py
python3 tools/long-run-comparisons/summarize.py
```

The recorded run took 191.9 seconds on the stated native host. It used 270,000 session replays with paired starting seeds across plans. Validation recomputed endpoint aggregates, standard errors, stopping counts and percentiles from individual session endings. Source hashes identify the numerical engine files used for the benchmark.

</details>

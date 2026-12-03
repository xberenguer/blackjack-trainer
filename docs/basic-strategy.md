# Basic strategy

[Blackjack Trainer mini wiki](wiki.md)

Use these tables to choose a play from your cards and the dealer's face-up card. They match the default table with **six decks, dealer hits soft 17, blackjack pays 3:2, double after split and late surrender**.

On either device, open **Charts & guide → Read a chart** for step-by-step examples. **Strategy charts** covers 1, 6 and 8 decks and all five rules presets. Hold Blue or Left on a chart to see larger rows and the key. [Full strategy charts](full-strategy-charts.md)

Look for a pair first. If your cards are not a pair, use the soft table when an ace still counts as 11, or the hard table otherwise. Dealer `10` includes 10, jack, queen and king. `A` means ace.

For example, a 10 and a 6 against dealer 10 is hard 16. Find row **16** and column **10** in the hard table. **R/H** means surrender if it is available, otherwise hit. Surrender returns half your wager.

The game allows up to four hands. Split aces receive one final card and cannot be split again or doubled. Any 21 normally resolves automatically, and an original two-card ace plus a ten-valued card is blackjack.

| StickS3 hard 9–13 | Waveshare hard 9–13 |
| --- | --- |
| <img src="media/reference/basic-hard-sticks3.png" alt="Native StickS3 basic strategy chart for hard totals 9 through 13" width="240"> | <img src="media/reference/basic-hard-waveshare.png" alt="Native Waveshare basic strategy chart for hard totals 9 through 13" width="300"> |

These are native application renders for the 240 × 135 StickS3 and 466 × 466 Waveshare displays.

## Action key

| Code | Read it as |
| --- | --- |
| H | Hit and take another card. |
| S | Stand and take no more cards. |
| D/H (native Dh) | Double if legal, otherwise hit. Double adds the same wager and takes one final card. |
| D/S (native Ds) | Double if legal, otherwise stand. |
| P | Split if legal. If blocked, use the hard or soft total table and its fallbacks. |
| R/H (native Rh) | Late surrender if legal, otherwise hit. |
| R/S (native Rs) | Late surrender if legal, otherwise stand. |
| R/P/H (native Rp) | Surrender if legal, otherwise split if legal, otherwise hit. This is 8,8 against ace under H17. |

Doubling needs two cards and enough chips for the extra wager. DAS allows doubling after an ordinary split. Surrender is available only on the original two-card hand after the dealer has checked for blackjack. It is unavailable after a hit or split. With three or more cards, use the hard or soft row with doubling and surrender unavailable.

## Hard totals

| Your hand | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | A |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4 | H | H | H | H | H | H | H | H | H | H |
| 5 | H | H | H | H | H | H | H | H | H | H |
| 6 | H | H | H | H | H | H | H | H | H | H |
| 7 | H | H | H | H | H | H | H | H | H | H |
| 8 | H | H | H | H | H | H | H | H | H | H |
| 9 | H | D/H | D/H | D/H | D/H | H | H | H | H | H |
| 10 | D/H | D/H | D/H | D/H | D/H | D/H | D/H | D/H | H | H |
| 11 | D/H | D/H | D/H | D/H | D/H | D/H | D/H | D/H | D/H | D/H |
| 12 | H | H | S | S | S | H | H | H | H | H |
| 13 | S | S | S | S | S | H | H | H | H | H |
| 14 | S | S | S | S | S | H | H | H | H | H |
| 15 | S | S | S | S | S | H | H | H | R/H | R/H |
| 16 | S | S | S | S | S | H | H | R/H | R/H | R/H |
| 17 | S | S | S | S | S | S | S | S | S | R/S |
| 18 | S | S | S | S | S | S | S | S | S | S |
| 19 | S | S | S | S | S | S | S | S | S | S |
| 20 | S | S | S | S | S | S | S | S | S | S |

## Soft totals

| Your hand | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | A |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A,A* | H | H | H | H | D/H | H | H | H | H | H |
| A,2 | H | H | H | D/H | D/H | H | H | H | H | H |
| A,3 | H | H | H | D/H | D/H | H | H | H | H | H |
| A,4 | H | H | D/H | D/H | D/H | H | H | H | H | H |
| A,5 | H | H | D/H | D/H | D/H | H | H | H | H | H |
| A,6 | H | D/H | D/H | D/H | D/H | H | H | H | H | H |
| A,7 | D/S | D/S | D/S | D/S | D/S | S | S | H | H | H |
| A,8 | S | S | S | S | D/S | S | S | S | S | S |
| A,9 | S | S | S | S | S | S | S | S | S | S |

## Pairs

| Your hand | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | A |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2,2 | P | P | P | P | P | P | H | H | H | H |
| 3,3 | P | P | P | P | P | P | H | H | H | H |
| 4,4 | H | H | H | P | P | H | H | H | H | H |
| 5,5 | D/H | D/H | D/H | D/H | D/H | D/H | D/H | D/H | H | H |
| 6,6 | P | P | P | P | P | H | H | H | H | H |
| 7,7 | P | P | P | P | P | P | H | H | H | H |
| 8,8 | P | P | P | P | P | P | P | P | P | R/P/H |
| 9,9 | P | P | P | P | P | S | P | P | S | S |
| 10,10 | S | S | S | S | S | S | S | S | S | S |
| A,A | P | P | P | P | P | P | P | P | P | P |

`A,A*` in the soft table is the soft 12 fallback when aces cannot split. Use the pair table first. This row does not apply to the final card on split aces. Hard 4 is the fallback for 2,2 when splitting is unavailable.

## Details that matter

- Split 8,8 against 9 or 10 when splitting is legal. If splitting is blocked, the hard 16 row may instead surrender. Against an ace, H17 uses surrender, then split, then hit as those options become unavailable.
- Against an ace, H17 surrenders hard 15 and hard 17 when legal. Without surrender, hit 15 and stand on 17. Hard 16 surrenders against 9, 10 and ace.
- Soft 18 doubles against 2–6, stands against 7–8 and hits against 9–ace. Stand if its double is unavailable. Soft 19 doubles against 6 and otherwise stands. Its no-double fallback is also stand.
- Basic strategy declines insurance, including on player blackjack. Count-based insurance and deviations are covered separately in the mini wiki.
- These tables are specifically for the default H17/DAS/LS profile. S17, no-DAS and no-surrender profiles change some decisions. The chart on each device follows the currently selected profile.
- The basic chart uses totals and legal actions. It does not change with the count or remaining card composition. The separate action-EV feature uses its own stated model.

<details>
<summary>Generation, downloadable chart data and validation</summary>

[CSV rows](basic-strategy.csv) · [JSON cells and conditional action masks](basic-strategy.json)

Regenerate the guide and machine-readable CSV and JSON from this checkout with the following command.

```sh
cargo run --release --manifest-path docs/strategy-reference-generator/Cargo.toml --target-dir .build/strategy-reference -- docs
```

The exporter invokes the actual Rust strategy engine. It validated **2188160** chart and engine comparisons across two-card faces, three-card ranks, longer ace-rich hands, split restrictions, bankroll and hand limits, all 32 action masks, and all six supported profiles. Native round text is checked against the circular display bounds. The independent existing strategy suite passed another **10,058,880** chart comparisons.

The owning sources are [`src/strategy.rs`](../src/strategy.rs), [`src/engine.rs`](../src/engine.rs) and [`src/rules.rs`](../src/rules.rs).

</details>

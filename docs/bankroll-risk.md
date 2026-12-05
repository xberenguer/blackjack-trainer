# Bankroll & risk

Open **Charts & guide → Expected results**, tap **Blue/Left** for **Suggested setups**, then choose **Useful info → Bankroll & risk**. The six-page lesson explains bankroll, median, average and session length using fixed long-run examples. These are separate from the short session you selected, your playing balance and your custom simulation.

| Control | In the presentation |
| --- | --- |
| Grey on StickS3 / Right on Waveshare | Next page |
| Blue / Left | Suggested setups |
| Hold Blue / Left | Chart menu |
| Hold Grey / Right | Topics |

Grey/Right advances through all six pages and wraps to the first. **Back** in Suggested setups returns to the same lesson page. **Topics → Bankroll & risk** restarts the lesson. **Back to graph** in the chart menu returns to your selected detailed study.

## What the six pages show

1. **Bankroll changes risk.** With the same $5–$60 target bets and up to 100,000 rounds, **620 of 1,000** sessions starting at $1,000 stopped below $5; **7 of 1,000** starting at $10,000 stopped. The bars show actual session counts.
2. **Median: middle finish.** Sort the 1,000 ending balances from smallest to largest. The two middle entries were both **$2.50**. This is money left, not a $2.50 profit.
3. **Average versus middle.** The same sessions averaged **$4,195.33 left**: add all their ending money and divide by 1,000. Large winning sessions pull this number above the median.
4. **The $1,000 balance graph.** Gold is the average balance; blue dashes are the median. Shaded bands show the middle 50% and 80% at each stored round.
5. **The $10,000 balance graph.** It uses the same scale, bets, rules and session seeds. The average finish was **$17,455.03** and the median **$17,355**. More money lets the plan absorb larger losses without stopping.
6. **Longer play, more risk.** Starting at $1,000, **447 of 1,000** sessions stopped within 10,000 rounds; **620 of 1,000** stopped within 100,000. No money is added after stopping.

All presentation money values are **ending balances, including the starting money**. Neither graph line is one player's path. Bands describe the spread at each checkpoint, rather than a promise about one whole session.

## Why can the median be $2.50?

For the $1,000 start and 100,000-round limit:

| Money left | Sessions | Positions when sorted |
| ---: | ---: | --- |
| $0 | 313 | 1–313 |
| $2.50 | 307 | 314–620 |
| $5 or more | 380 | 621–1,000 |

The middle two entries, numbers **500 and 501**, both sit in the $2.50 group. That makes the median $2.50. A session below the $5 minimum stops and keeps its remaining balance in later graph points. Half-bet surrender and 3:2 blackjack payouts can leave half a $5 unit.

The average uses all 1,000 balances, including large winners. An average finish of $4,195.33 is a **$3,195.33 average gain** from the $1,000 start; the median finish is a **$997.50 loss**. Both statements describe the same sessions. Read average, median and stopping frequency together.

## All six screens

| Page | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| 1. Bankroll and stopped sessions | <a href="media/reference/suggested-story-1-sticks3.png"><img src="media/reference/suggested-story-1-sticks3.png" alt="StickS3 actual stopped-session counts for two starting bankrolls" width="280"></a> | <a href="media/reference/suggested-story-1-waveshare.png"><img src="media/reference/suggested-story-1-waveshare.png" alt="Waveshare actual stopped-session counts for two starting bankrolls" width="280"></a> |
| 2. Find the middle finish | <a href="media/reference/suggested-story-2-sticks3.png"><img src="media/reference/suggested-story-2-sticks3.png" alt="StickS3 sorted 313 zero, 307 at $2.50 and 380 playable endings" width="280"></a> | <a href="media/reference/suggested-story-2-waveshare.png"><img src="media/reference/suggested-story-2-waveshare.png" alt="Waveshare sorted ending balances and middle two results" width="280"></a> |
| 3. Average versus median | <a href="media/reference/suggested-story-3-sticks3.png"><img src="media/reference/suggested-story-3-sticks3.png" alt="StickS3 average $4195.33 left and median $2.50 left" width="280"></a> | <a href="media/reference/suggested-story-3-waveshare.png"><img src="media/reference/suggested-story-3-waveshare.png" alt="Waveshare total ending money divided by 1000 defines average" width="280"></a> |
| 4. Start with $1,000 | <a href="media/reference/suggested-story-4-sticks3.png"><img src="media/reference/suggested-story-4-sticks3.png" alt="StickS3 $1000 starting balance fan graph" width="280"></a> | <a href="media/reference/suggested-story-4-waveshare.png"><img src="media/reference/suggested-story-4-waveshare.png" alt="Waveshare $1000 ending-balance distribution over time" width="280"></a> |
| 5. Start with $10,000 | <a href="media/reference/suggested-story-5-sticks3.png"><img src="media/reference/suggested-story-5-sticks3.png" alt="StickS3 $10000 starting balance on the same graph scale" width="280"></a> | <a href="media/reference/suggested-story-5-waveshare.png"><img src="media/reference/suggested-story-5-waveshare.png" alt="Waveshare $10000 ending-balance distribution on the shared scale" width="280"></a> |
| 6. Compare session lengths | <a href="media/reference/suggested-story-6-sticks3.png"><img src="media/reference/suggested-story-6-sticks3.png" alt="StickS3 447 versus 620 stopped sessions at different round limits" width="280"></a> | <a href="media/reference/suggested-story-6-waveshare.png"><img src="media/reference/suggested-story-6-waveshare.png" alt="Waveshare actual stopped-session counts for 10000 and 100000 rounds" width="280"></a> |

[Native screenshot provenance](media/reference/suggested-setups-manifest.json)

## Why a $5 minimum does not mean small risk

The example wagers $5/$10/$20/$40/$60 according to the visible count. A $1,000 bankroll contains **200 minimum $5 bets**, but only **16 complete $60 bets, with $40 left**. Doubling a $60 hand requires $120 in total; splitting also requires more chips.

A $60 initial wager uses **6% of $1,000**, but **20% of $300**. Those are shares of the bankroll, not probabilities of losing it. This example keeps its dollar unit fixed as money falls; it does not calculate a new unit for a chosen risk target. Low funds can also prevent a double or split.

## Explore or compare your own inputs

Hold Blue/Left for **Compare & simulate** or **Explore graph**. The [detailed matched graphs](bankroll-comparison.md) show gain/loss from the start; the presentation graphs show money left. The original catalog and custom simulations show ending balances. Check the labelled units.

For your own comparison, change **Your simulation → Session → Starting balance**, keeping wagers, rules, round limit, seed and sample count fixed. Run the new cohort, then read average, median and the share below the table minimum together. [Inputs, zoom and detailed controls](long-run-ev-guide.md)

The worked study uses six decks, H17, DAS, late surrender, 3:2 blackjack, a 75% marker, and 1,000 starting shuffle seeds. H17 means the dealer hits soft 17. These are observed results for that setup: a stopping count applies to the chosen length, not automatically to lifetime risk of ruin. More capital does not improve an unfavorable game's edge, and no simulation promises profit. [Matched data and provenance](bankroll-comparison.md#what-stays-the-same)

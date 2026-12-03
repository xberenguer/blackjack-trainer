# What happens to $1,000 over time?

[Blackjack Trainer mini wiki](wiki.md)

For one, six, or eight decks and $5, $10, or $25 starting bets, see the [comparisons across decks and wagers](long-run-comparisons.md).

Open **Session → Reports → Long-run EV** to compare three ways of playing the default Blackjack Trainer table. On StickS3, Grey changes the strategy and Blue changes the round limit. On Waveshare, Right changes the strategy and Left changes the limit.

![Comparison of bankroll paths, using the same simulation as the device charts](media/reference/long-run-bankroll.png)

### On the devices

![Long-run EV report for all three strategies on StickS3](media/reference/long-run-sticks3.png)

![Long-run EV report for all three strategies on Waveshare](media/reference/long-run-waveshare.png)

## Read the chart

- **Starting line** marks the $1,000 each player begins with. Read the balance scale on the right and follow rounds from left to right.
- **Median** shows the middle balance at each point. Half the sessions ended that checkpoint at or below it, and half at or above it.
- **Middle 50%** is the inner band. About half the simulated balances fell in this range at each checkpoint.
- **Middle 80%** is the outer band. About one session in ten was lower, and one in ten was higher.
- **Average net** shows the average gain or loss from $1,000. **Below $5** shows how often a player ran out of enough money to make the minimum bet.

## Compare the same table three ways

All figures below use up to **10,000 rounds**, starting with **$1,000**.

| How you play | Median ending balance | Average gain or loss | Finished above $1,000 | Fell below $5 |
| --- | ---: | ---: | ---: | ---: |
| Basic strategy, flat $5 | $720.00 | −$261.29 | 31.56% | 17.34% |
| Hi-Lo plays, flat $5 | $778.75 | −$216.34 | 34.49% | 15.43% |
| Hi-Lo plays, $5–$60 bets | $1,040.00 | +$536.93 | 50.32% | 45.23% |

The $5–$60 strategy gained $537 on average, while the middle finish gained $40. Larger winning sessions pulled the average up. Half the ending balances were between $2.50 and $2,832.50. Nearly half the sessions fell under the table minimum.

The middle finish also depends on how long you play. Use the round button to compare the same simulation at shorter limits.

| Up to | Basic, flat $5 | Hi-Lo, flat $5 | Hi-Lo, $5–$60 |
| ---: | ---: | ---: | ---: |
| 1,000 rounds | $971.25 | $977.50 | $1,075.00 |
| 2,000 rounds | $947.50 | $957.50 | $1,145.00 |
| 5,000 rounds | $867.50 | $885.00 | $1,227.50 |
| 10,000 rounds | $720.00 | $778.75 | $1,040.00 |

## Try the same bet ramp in the trainer

Open **Training → Practice → Bet sizing → Bet ramp** to see the example used in the simulation. Before the deal, a true count of +2 calls for four $5 units, or $20. The two Hi-Lo strategies use the same count-based playing decisions. Only the $5–$60 strategy changes its starting wager.

![The trainer's Example Unit Ramp screen](media/reference/bet-ramp.png)

| True count before the deal | 0 or lower | +1 | +2 | +3 | +4 or higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Example wager | $5 | $10 | $20 | $40 | $60 |

Each strategy used the trainer’s game engine with the same 10,000 starting shuffle seeds, six decks, dealer hits soft 17, 3:2 blackjack, double after split, late surrender, and a 75% cut marker. Each session ended at its round limit or when the balance dropped below $5. It kept that ending balance in subsequent checkpoints, with no reloads. The results describe these game rules and this example bet ramp.

## Simulation data

[Download the audited simulation results and provenance](data/results-fan.json). The JSON includes the rules, fixed simulation seed, engine revision, source hashes, percentile method and balance checkpoints behind these charts. Percentile bands describe balances at each checkpoint rather than confidence intervals for the mean or a guarantee for an entire path.

The device previews are native application renders. The comparison plot uses the same audited simulation data.

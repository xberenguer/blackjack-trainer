# What happens to $1,000 over time?

[Blackjack Trainer mini wiki](wiki.md)

Compare one, six, or eight decks, $5, $10, or $25 starting bets, and the five supported rule presets. [Comparisons across decks, wagers and rules](long-run-comparisons.md)

1. Open **Charts & guide → Expected results**.
2. Tap **Grey** or **Right** to change how the player plays and bets. Tap **Blue** or **Left** to change the maximum rounds per session.
3. Hold **Blue** or **Left** for **Simulation Setup** to choose decks, starting bet and table rules.
4. Open **Guide & details**. Tap Grey or Right from **Use this graph** through **Read the lines**, **Worked example**, **Outcomes** and **Assumptions**. The example follows your selected setup and round limit. Tap Blue or Left to go back.

![Comparison of bankroll paths, using the same simulation as the device charts](media/reference/long-run-bankroll.png)

## On the devices

| Screen | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| Hi-Lo spread graph | <a href="media/reference/long-run-sticks3.png"><img src="media/reference/long-run-sticks3.png" alt="StickS3 Hi-Lo spread graph" width="280"></a> | <a href="media/reference/long-run-waveshare.png"><img src="media/reference/long-run-waveshare.png" alt="Waveshare Hi-Lo spread graph" width="280"></a> |
| Simulation Setup | <a href="media/reference/simulation-setup-sticks3.png"><img src="media/reference/simulation-setup-sticks3.png" alt="StickS3 Simulation Setup" width="280"></a> | <a href="media/reference/simulation-setup-waveshare.png"><img src="media/reference/simulation-setup-waveshare.png" alt="Waveshare Simulation Setup" width="280"></a> |
| Read the lines | <a href="media/reference/simulation-reading-sticks3.png"><img src="media/reference/simulation-reading-sticks3.png" alt="StickS3 Read the lines" width="280"></a> | <a href="media/reference/simulation-reading-waveshare.png"><img src="media/reference/simulation-reading-waveshare.png" alt="Waveshare Read the lines" width="280"></a> |
| Worked example | <a href="media/reference/simulation-example-sticks3.png"><img src="media/reference/simulation-example-sticks3.png" alt="StickS3 Worked example" width="280"></a> | <a href="media/reference/simulation-example-waveshare.png"><img src="media/reference/simulation-example-waveshare.png" alt="Waveshare Worked example" width="280"></a> |
| Outcomes | <a href="media/reference/long-run-sticks3-details.png"><img src="media/reference/long-run-sticks3-details.png" alt="StickS3 Outcomes" width="280"></a> | <a href="media/reference/long-run-waveshare-details.png"><img src="media/reference/long-run-waveshare-details.png" alt="Waveshare Outcomes" width="280"></a> |

## Read the chart

- **Starting line** marks the $1,000 each player begins with. Read the balance scale on the right and follow rounds from left to right.
- **Median** shows the middle balance at each point. It is the midpoint when you sort all sessions by their balance at that round.
- **Middle 50%** is the inner band. About 5 in 10 simulated balances fell in this range at each checkpoint.
- **Middle 80%** is the outer band. About 8 in 10 simulated balances fell in this range at each checkpoint.
- In **Outcomes**, **Average net** shows the average gain or loss from $1,000. **Ran below $5** shows how often a player ran out of enough money to make the $5 minimum bet. The report uses the minimum you've selected.

## Compare the same table three ways

All figures below use up to **10,000 rounds**, starting with **$1,000**.

| How you play | Median ending balance | Average gain or loss | Finished above $1,000 | Fell below $5 |
| --- | ---: | ---: | ---: | ---: |
| Basic strategy, flat $5 | $720.00 | −$261.29 | 31.56% | 17.34% |
| Hi-Lo plays, flat $5 | $778.75 | −$216.34 | 34.49% | 15.43% |
| Hi-Lo plays, $5–$60 bets | $1,040.00 | +$536.93 | 50.32% | 45.23% |

The $5–$60 strategy gained $537 on average, while the middle finish gained $40. Larger winning sessions pulled the average up. Half the ending balances were between $2.50 and $2,832.50. Nearly half the sessions fell under the table minimum.

Tap the round button to compare limits of 100, 1,000, 10,000, 100,000 and 1,000,000 rounds per simulated session. The rule set in the table above uses 10,000 sessions at the three shortest limits and 1,000 at the two longest limits. The other rule sets use 1,000 sessions at every limit.

## Try the same bet ramp in the trainer

Open **Charts & guide → Betting guide** and page to **Example bet ramp** to see the wagers used in the simulation. **Training → Practice → Bet sizing** lets you practice them. Before the deal, a true count of +2 calls for four $5 units, or $20. The two Hi-Lo strategies use the same count-based playing decisions. Only the $5–$60 strategy changes its starting wager.

![The trainer's Example Unit Ramp screen](media/reference/bet-ramp.png)

| True count before the deal | 0 or lower | +1 | +2 | +3 | +4 or higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Example wager | $5 | $10 | $20 | $40 | $60 |

Each strategy used the trainer’s game engine with the same 10,000 starting shuffle seeds, six decks, dealer hits soft 17, 3:2 blackjack, double after split, late surrender, and a 75% cut marker. Each session ended at its round limit or when the balance dropped below $5. It kept that ending balance in subsequent checkpoints, with no reloads. The results describe these game rules and this example bet ramp.

## Simulation data

[Download the audited simulation results and provenance](data/results-fan.json). The JSON includes the rules, fixed simulation seed, engine revision, source hashes, percentile method and balance checkpoints behind these charts. Percentile bands describe balances at each checkpoint rather than confidence intervals for the mean or a guarantee for an entire path.

The device previews are native application renders. The comparison plot uses the same audited simulation data.

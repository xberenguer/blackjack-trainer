# Full basic strategy charts

[Player wiki](wiki.md)

Open **Reference → Full strategy chart**. Each screen contains hard totals, soft totals, and pairs for one table. The first chart uses the active deck count and rules. **Grey** on StickS3 or **Right** on Waveshare goes back one chart. **Blue** or **Left** goes forward. Hold Grey or Right to return to Reference. Browsing these charts leaves the table rules and the current round alone.

Turn the StickS3 so its Blue button is at the top while reading. On Waveshare, hold the device with both buttons at the top as usual.

| StickS3 | Waveshare 1.75C |
| :---: | :---: |
| <a href="media/full-charts/stick-6d-h17.png"><img src="media/full-charts/stick-6d-h17.png" alt="Full six-deck H17 basic strategy chart in native StickS3 portrait" width="260"></a> | <a href="media/full-charts/round-6d-h17.png"><img src="media/full-charts/round-6d-h17.png" alt="Full six-deck H17 basic strategy chart on the native Waveshare circle" width="260"></a> |

Read pairs first. For other hands, use a soft row when an ace counts as 11 and a hard row otherwise. The headings list the dealer’s upcard. **H** means hit, **S** stand, **P** split, **D** double, and **R** surrender. The extra lowercase letter gives the fallback if the main move is unavailable. For example, **Dh** means double if allowed, otherwise hit. **Rp** means surrender first, then split if allowed, otherwise hit. **A,A*** is the soft total to use if a pair of aces cannot be split. **Reference → Chart key** explains each code.

Check the rules along the top before using a chart. **H17** means the dealer hits soft 17, **S17** means the dealer stands, **DAS** means double after split and **LS** means late surrender. The final ratio is the payout for a natural blackjack.

## Choose the deck count

On the opening **Cut the Shoe** screen, hold Blue or Left. Grey or Right changes the deck count and Blue or Left confirms. You can then cut the selected pack.

| StickS3 | Waveshare 1.75C |
| :---: | :---: |
| <img src="media/full-charts/stick-decks-1.png" alt="One deck selected on StickS3" width="180"> | <img src="media/full-charts/round-decks-1.png" alt="One deck selected on Waveshare" width="180"> |

## All 15 charts

| Decks | Table rules | StickS3 | Waveshare |
| --- | --- | :---: | :---: |
| 1 | H17 · DAS · LS · 3:2 | [Chart](media/full-charts/stick-1d-h17.png) | [Chart](media/full-charts/round-1d-h17.png) |
| 6 | H17 · DAS · LS · 3:2 | [Chart](media/full-charts/stick-6d-h17.png) | [Chart](media/full-charts/round-6d-h17.png) |
| 8 | H17 · DAS · LS · 3:2 | [Chart](media/full-charts/stick-8d-h17.png) | [Chart](media/full-charts/round-8d-h17.png) |
| 1 | S17 · DAS · LS · 3:2 | [Chart](media/full-charts/stick-1d-s17.png) | [Chart](media/full-charts/round-1d-s17.png) |
| 6 | S17 · DAS · LS · 3:2 | [Chart](media/full-charts/stick-6d-s17.png) | [Chart](media/full-charts/round-6d-s17.png) |
| 8 | S17 · DAS · LS · 3:2 | [Chart](media/full-charts/stick-8d-s17.png) | [Chart](media/full-charts/round-8d-s17.png) |
| 1 | H17 · DAS · No surrender · 3:2 | [Chart](media/full-charts/stick-1d-no-surrender.png) | [Chart](media/full-charts/round-1d-no-surrender.png) |
| 6 | H17 · DAS · No surrender · 3:2 | [Chart](media/full-charts/stick-6d-no-surrender.png) | [Chart](media/full-charts/round-6d-no-surrender.png) |
| 8 | H17 · DAS · No surrender · 3:2 | [Chart](media/full-charts/stick-8d-no-surrender.png) | [Chart](media/full-charts/round-8d-no-surrender.png) |
| 1 | H17 · No DAS · LS · 3:2 | [Chart](media/full-charts/stick-1d-no-das.png) | [Chart](media/full-charts/round-1d-no-das.png) |
| 6 | H17 · No DAS · LS · 3:2 | [Chart](media/full-charts/stick-6d-no-das.png) | [Chart](media/full-charts/round-6d-no-das.png) |
| 8 | H17 · No DAS · LS · 3:2 | [Chart](media/full-charts/stick-8d-no-das.png) | [Chart](media/full-charts/round-8d-no-das.png) |
| 1 | H17 · DAS · LS · 6:5 | [Chart](media/full-charts/stick-1d-six-five.png) | [Chart](media/full-charts/round-1d-six-five.png) |
| 6 | H17 · DAS · LS · 6:5 | [Chart](media/full-charts/stick-6d-six-five.png) | [Chart](media/full-charts/round-6d-six-five.png) |
| 8 | H17 · DAS · LS · 6:5 | [Chart](media/full-charts/stick-8d-six-five.png) | [Chart](media/full-charts/round-8d-six-five.png) |

Each image comes from the native application renderer. The labels and action cells follow the game’s strategy engine and are checked against its legal-action fallbacks. See [basic strategy](basic-strategy.md) for the default chart in text and [table rules](TABLE_RULES.md) for the available conditions.

For a worked introduction to reading the rules before choosing a move, see [What If You Played Blackjack Perfectly?](https://www.youtube.com/watch?v=6MegkBSfAro). The examples use six decks without surrender, so some cells differ from the trainer’s default chart.

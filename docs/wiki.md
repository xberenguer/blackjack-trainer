# Blackjack Trainer player guide

The trainer deals play-money blackjack. Start with $1,000 and a $5 bet, then use the same table to learn basic strategy, practice Hi-Lo, and compare how different bets change the risk.

| Learn | Look up | Practice |
| --- | --- | --- |
| [Play your first hand](#play-your-first-hand) | [Basic strategy charts](basic-strategy.md) | [Four training modes](#four-training-modes) |
| [Read the table](#read-the-table) | [Hi-Lo, the bet ramp, and deviations](counting.md) | [Count and bet drills](#practice-without-losing-your-place) |
| [Understand your reports](#understand-your-reports) | [Bankroll graphs and the simulation](long-run-ev-guide.md) | [Find the charts on the device](#look-up-a-play) |

## Play your first hand

Hold Waveshare with both buttons on top. Left is the larger button.

| Where you are | StickS3 Grey / Waveshare Right | StickS3 Blue / Waveshare Left |
| --- | --- | --- |
| Cut the shoe | Move the cut | Accept it |
| Burn notice | Keep the notice visible | Continue and deal |
| Your turn | Hit | Stand |
| Insurance offered | Switch between decline and take | Confirm your choice |
| Single-hand result | Change the bet | Deal again |
| Split-hand results | Review the next hand | Deal again |
| Menu | Move to the next row | Open the highlighted row |

Press Blue or Left twice from the opening cut to deal your first hand. The dealer burns one unseen card between those presses. Later, the cut card marks when the dealer will finish the round and shuffle the next shoe.

Hold Grey or Right after the opening cut to open the menu. Legal Double, Split, and Surrender choices appear there during your turn. Hold the same button to go back. Hold Blue or Left to cycle training modes.

## Read the table

Your cards sit below the dealer’s cards. Number cards use their rank, face cards count as 10, and an ace counts as 11 while it fits without busting. A hand with an ace still counting as 11 is **soft**. A hand of more than 21 busts. A two-card ace plus a ten-valued card is **blackjack** on the initial unsplit hand. A **push** returns your bet when the totals tie.

| Choice | What happens |
| --- | --- |
| Hit | Take another card. |
| Stand | End your turn with the current hand. |
| Double | Add another wager of the same size and take exactly one card. |
| Split | Separate an eligible pair into two hands and fund a second wager. |
| Surrender | Give up an eligible opening hand and lose half the wager. |
| Insurance | When the dealer shows an ace, you can wager half your bet on dealer blackjack. It pays 2:1 profit when the dealer has it. |

The default table uses six decks, 3:2 blackjack, dealer hits soft 17, double after split, and late surrender. Hold Blue or Left on the opening **Cut the Shoe** screen to choose one, six, or eight decks. Tap Grey or Right to change the deck count and Blue or Left to confirm. **Table → Current rules** shows what is active. **Table → Shoe info** shows deck count and depth. A different table can change the correct move, so use the in-game basic chart for the table you selected.

[Table choices and bankroll](table-and-bankroll.md) explains the two cuts, the one-deck reserve, actual hand stakes, whole-round totals and how these practice settings compare with real table information.

## Look up a play

Hold Grey or Right, then open **Charts & guide → Read a chart**. Tap Grey or Right to move through the lessons. Tap Blue or Left to open the table’s [Strategy charts](full-strategy-charts.md). On a chart, Grey or Right goes back and Blue or Left goes forward. Hold Blue or Left to switch between the full chart and six-row close-ups with the action key. Hold Grey or Right to return to Charts & guide.

Read a [basic strategy chart](basic-strategy.md) by finding your hand on the left and the dealer’s upcard across the top. The chart key explains conditional choices and the backup play if an action is unavailable. An eligible pair gets its own chart row. If splitting is unavailable, use the appropriate total.

| Screen | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| Read a chart | <a href="media/reference/chart-reading-sticks3.png"><img src="media/reference/chart-reading-sticks3.png" alt="StickS3 Read a chart" width="280"></a> | <a href="media/reference/chart-reading-waveshare.png"><img src="media/reference/chart-reading-waveshare.png" alt="Waveshare Read a chart" width="280"></a> |
| Worked example for hard 16 | <a href="media/reference/chart-worked-hand-sticks3.png"><img src="media/reference/chart-worked-hand-sticks3.png" alt="StickS3 Worked example for hard 16" width="280"></a> | <a href="media/reference/chart-worked-hand-waveshare.png"><img src="media/reference/chart-worked-hand-waveshare.png" alt="Waveshare Worked example for hard 16" width="280"></a> |

## Four training modes

| Mode | What the trainer shows |
| --- | --- |
| Off | Regular blackjack with game information and no coaching. |
| Test | You play the hand first. The review appears after settlement. |
| Coach | The trainer pauses a mistaken choice so you can keep it or use the recommended action. |
| Guide | Shows the recommended move, its reason, and both counts by default. |

At **Coach Check**, **Use best action** is first and selected: press Blue or Left once to apply it. Grey or Right selects **Play my choice**. The original answer remains recorded either way.

**Training → Strategy** chooses **Basic** or **Hi-Lo**. Mode controls when advice appears. Strategy controls what that advice is. Hi-Lo is the default policy. **Training → Live counts** lets you set the count display separately for regular play and Guide.

| StickS3 Guide | Waveshare Guide |
| --- | --- |
| <img src="media/reference/guide-sticks3.png" alt="StickS3 showing Guide advice on the table" width="300"> | <img src="media/reference/guide-waveshare.png" alt="Waveshare showing Guide advice on the table" width="300"> |

## Practice without losing your place

Under **Training → Practice**, use **Counting** for running count, estimated decks, or true count. Both buttons submit a count answer. **Bet sizing** practices the example wager before a deal. **Deviations** teaches count thresholds for particular hands in independent drills. The [Hi-Lo reference](counting.md) covers all three.

Under **Training → Progress**, review accuracy and first answers by skill. Attempts made with assistance are tracked separately. Under **Training → Advice & EV**, you can inspect the advice or estimated value of the legal actions on the current decision.

## Understand your reports

| Report | What it answers |
| --- | --- |
| Session → Reports → Net history | How did your last settled rounds go? Adding virtual chips stays out of the net line. |
| Training → Advice & EV → Action EV | How do the game’s modelled action values compare in this decision? |
| Charts & guide → Expected results | How did different betting and playing plans affect simulated balances under the same rules? |

**Expected results** starts with a **100-round / $1,000** example. **Grey/Right** shows the next graph; **Blue/Left** opens **Suggested setups** with practical session lengths, the matched bankroll comparison, custom editing and useful information. **Back** returns to the current graph or lesson page.

**Useful info → Bankroll & risk** opens a [six-page lesson](bankroll-risk.md): risk bars, the sorted middle finish, average versus median, two ending-balance fan graphs, and shorter versus longer sessions. Grey/Right advances; Blue/Left opens Setup. This deliberately long-run example explains why a $2.50 median finish can coexist with a $4,195.33 average finish.

Hold **Blue/Left** for deeper chart tasks. **Understand results** opens the selected study’s numerical summary. **Compare & simulate** provides [matched bankroll graphs](bankroll-comparison.md), original [table and plan comparisons](long-run-comparisons.md), and custom inputs. **Explore graph → Inspect graph** enables stored-round inspection, zoom and detailed scales; in inspection or **YOUR RUN**, Blue/Left still moves to the previous stored round. The lesson leaves your selected study and custom run intact. [Detailed controls](long-run-ev-guide.md)

The screenshots in this guide are native application renders. [Artwork, font and audio provenance](asset-provenance.md) continues to apply to the rendered resources.

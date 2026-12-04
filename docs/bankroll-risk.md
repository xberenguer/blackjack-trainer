# Bankroll & risk

The table minimum tells you the smallest wager allowed. It does not tell you whether your bankroll fits the way you plan to bet.

On either device, open **Charts & guide → Expected results**. Hold Blue/Left, choose **Understand results**, then press Blue/Left for **Topics → Bankroll & risk**. If the hold shortcut opens Compare or Explore, hold Grey/Right once to reach the four chart tasks. Grey/Right advances the four lesson pages; Blue/Left returns to Topics.

## 1. A $5 table can mean $60 bets

This lesson's recorded counting example starts with **$1,000** and uses **$5, $10, $20, $40 or $60 initial wagers**, according to the visible count. Its base unit stays at $5. The opening graph starts with $10,000; the next graph shows this $1,000 comparison at the same 100,000-round limit.

- $1,000 contains **200 minimum $5 bets**.
- It contains only **16 complete $60 bets, with $40 left**.
- Doubling a $60 hand needs **$120 in total**. Splitting also needs additional chips.

Flat $5 betting is a different plan. It has different results; it is not a substitute for checking the game's edge and the betting strategy.

## 2. The same wager can become much larger relative to your money

| Money remaining | A $60 initial bet uses |
| --- | ---: |
| $1,000 | 6% |
| $300 | 20% |

These are **shares of the bankroll**, not probabilities of losing it.

The example's count ramp keeps the same dollar unit after losses. Wagers still change with the count and are capped by available chips, but the simulation does not calculate a new unit to meet a bankroll-risk target. Low funds can also prevent a useful double or split.

Correct count-based decisions and bets sized to a chosen risk are separate questions. [CVCX's bankroll settings](https://www.qfit.com/tour207.htm) illustrate calculating a spread using both bankroll and a risk target. Our fixed example is not that optimization.

## 3. Why the median can finish at $2.50

The recorded **six-deck H17, 75% cut, $1,000 start, $5–$60 ramp** study contains 1,000 sessions of **up to 100,000 rounds**. H17 means the dealer hits soft 17:

| Outcome | Sessions |
| --- | ---: |
| Stopped at $0 | 313 |
| Stopped with $2.50 left | 307 |
| Still able to play at the end | 380 |

That puts the middle ending balance inside the stopped group. The **median finish is $2.50**, while large winning sessions lift the **average finish to $4,195.33**. Both include the starting money.

No new money is added. A session below the $5 minimum stops early and keeps its remaining balance at later graph points. The $2.50 remainder is real: 3:2 blackjack payouts and half-bet surrender can leave half a $5 unit.

This is one fixed betting setup under specified rules. It does not mean every counting strategy has a 62% chance of stopping. [Recorded results](data/long-run-extended-summary.csv) · [How to read the graphs](long-run-ev-guide.md)

## 4. Compare before drawing a conclusion

**Expected results** opens the worked comparison at **$10,000 / 100,000 rounds**. Tap Grey/Right once for $1,000 at the same limit. **Compare & simulate → Bankroll $1k vs $10k** returns to that first graph. Both sides use the same target betting plan. [See both devices and the results](bankroll-comparison.md)

1. Open **Compare & simulate → Your simulation → Session** and change **Starting balance**.
2. Keep wagers, rules, round limit, seed and sample count the same.
3. Run the comparison. Read **average, median and the percentage below the table minimum together**.
4. Choose a growth and risk objective before changing the wagers. A bigger average alone does not establish a suitable setup.

More capital does not improve an unfavorable game's edge. A shorter session or a smaller wager also does not guarantee a profit. The reported stopping percentage applies to the chosen simulation length; it is not automatically a lifetime risk-of-ruin estimate.

## On the devices

Each lesson page fits on one screen. Grey/Right advances; Blue/Left returns to Topics.

| Page | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| 1. Table minimum and bet spread | <a href="media/reference/bankroll-risk-1-sticks3.png"><img src="media/reference/bankroll-risk-1-sticks3.png" alt="StickS3 minimum bets versus maximum bets" width="280"></a> | <a href="media/reference/bankroll-risk-1-waveshare.png"><img src="media/reference/bankroll-risk-1-waveshare.png" alt="Waveshare minimum bets versus maximum bets" width="280"></a> |
| 2. Wager as a share of the bankroll | <a href="media/reference/bankroll-risk-2-sticks3.png"><img src="media/reference/bankroll-risk-2-sticks3.png" alt="StickS3 fixed wager and declining bankroll" width="280"></a> | <a href="media/reference/bankroll-risk-2-waveshare.png"><img src="media/reference/bankroll-risk-2-waveshare.png" alt="Waveshare fixed wager and declining bankroll" width="280"></a> |
| 3. Why the median can be nearly empty | <a href="media/reference/bankroll-risk-3-sticks3.png"><img src="media/reference/bankroll-risk-3-sticks3.png" alt="StickS3 original recorded study and stopping outcomes" width="280"></a> | <a href="media/reference/bankroll-risk-3-waveshare.png"><img src="media/reference/bankroll-risk-3-waveshare.png" alt="Waveshare original recorded study and stopping outcomes" width="280"></a> |
| 4. Compare one input at a time | <a href="media/reference/bankroll-risk-4-sticks3.png"><img src="media/reference/bankroll-risk-4-sticks3.png" alt="StickS3 steps to compare bankroll risk" width="280"></a> | <a href="media/reference/bankroll-risk-4-waveshare.png"><img src="media/reference/bankroll-risk-4-waveshare.png" alt="Waveshare steps to compare bankroll risk" width="280"></a> |

[Native screenshot provenance](media/reference/bankroll-risk-manifest.json)

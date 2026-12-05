# Read Expected results

[Blackjack Trainer mini wiki](wiki.md)

Open **Charts & guide → Expected results** for a recorded **100-round example starting with $1,000**, using six decks and the $5-base Hi-Lo counted-bet plan. Gold is the average ending balance; blue dashes are the median. Each graph states its plan, round limit and sample count.

## Quick controls and suggested setups

| Where you are | Grey on StickS3 / Right on Waveshare | Blue / Left |
| --- | --- | --- |
| Complete recorded graph | Next graph | Suggested setups |
| Six-page Bankroll & risk lesson | Next page, wrapping after page six | Suggested setups |
| Explicit POINTS inspection or YOUR RUN | Next stored round | Previous stored round |
| A menu | Next choice | Select choice |

Hold **Blue/Left** for the deeper chart menu. On the lesson, hold **Grey/Right** for Topics. In Suggested setups, **Back** returns to the same graph or lesson page without changing its report, cursor or custom draft.

| Suggested choice | What it opens |
| --- | --- |
| 100 rounds / $1,000 | A short recorded session example |
| 1,000 rounds / $1,000 | The same table and betting plan over a longer session |
| 10,000 rounds / $1,000 | A longer recorded example with the same start |
| Compare $1k / $10k | Matched 10,000-round studies at the same bets; Grey/Right switches starting bankroll |
| Edit your simulation | Custom inputs; editing keeps the current results |
| Useful info | Results, graph explanations and the six-page Bankroll & risk lesson |
| All setups | The full recorded-study and comparison choices |
| Back | The view you left |

On an ordinary recorded graph, Grey/Right cycles contrasting playing/betting plans. The quick examples stay at practical lengths through 10,000 rounds. Longer studies remain in All setups. Blue/Left opens Setup rather than reversing the graph order. Computed **YOUR RUN** graphs retain round inspection; bare taps never replace a custom run.

## Understand the results or explore further

Hold **Blue/Left** for four tasks:

| Choice | What it does |
| --- | --- |
| Understand results | Opens the selected study’s summary: average, median, share below minimum and sample count. Blue/Left opens Topics. |
| Compare & simulate | Opens three plan choices, the matched bankroll study, Table & length, or Your simulation. |
| Explore graph | Opens stored-round inspection, zoom, go to a round, Scale & bands, and Round details. |
| Back to graph | Shows your selected detailed study. |

**Useful info → Bankroll & risk** opens the [six-page lesson](bankroll-risk.md). Its fixed long-run examples explain why the middle two finishes can both be **$2.50**, while the average is **$4,195.33** after up to 100,000 rounds. Those are ending balances, including the start. The lesson leaves the selected study, custom inputs and custom run intact; its 100,000-round figures do not change when you choose a short setup.

Suggested setups opens the 10,000-round bankroll comparison; **All setups → Bankroll $1k vs $10k** opens the 100,000-round comparison. In either, Grey/Right switches bankrolls at the same limit. The [matched detailed bankroll graphs](bankroll-comparison.md) show **gain/loss from the starting money**; Details retain explicitly labelled ending balances. The original catalog and custom graphs show ending balances. Original-catalog plans use the setup selected in **Table & length**. Keep that setup fixed when comparing plans.

**Explore graph → Inspect graph** changes taps to the next or previous stored round. Zoom and go-to also enter inspection. **Browse graphs** returns to complete examples, keeping the inspection cursor and window for later.

After a Compare or Explore action, hold Blue/Left to reopen the same group at the same choice. The footer names **COMPARE** or **EXPLORE**. Hold Grey/Right in the group to return to the four tasks. Menus have a dim, partly clipped preview of the next hidden choice.

## Read the graph

- **Gold: average.** Add the outcomes and divide by the number of sessions. A few large wins can pull it above the median.
- **Blue dashes: median.** The middle outcome at that round. Neither line is one player's path.
- **Dark band: middle 80%.** The lighter inner band contains the middle 50% of outcomes at each checkpoint.
- **Dashed grey reference:** the starting balance, or $0 on a gain/loss graph, when it lies within the scale.
- **White strip below the detailed graph:** the visible part of the run; the gold tick marks the selected round.

Read the labelled units: **balance** includes starting money; **gain/loss** subtracts it. The presentation fan graphs use the same balance scale for both bankrolls. Outcome bands describe the spread at each checkpoint. They are not confidence intervals for the average or a promise about one complete session.

**Scale & bands → Focus average / median** makes the lines easier to see when a wide band flattens them. **Above view** or **Below view** warns when data extends outside that scale. **Fit all outcomes** restores automatic scaling. Gain/loss graphs use **Maximum loss** and **Maximum gain**; balance graphs use **Lower balance** and **Upper balance**. **Keep scale across plans** preserves a scale within the same units; switching units resets it. **Reset graph** resets both axes.

The **PAIRED**, **EXAMPLES**, **POINTS** or **YOUR RUN** badge gives the completed sample count. A detailed graph's header shows its round limit or selected stored round. **SAME SCALE**, **AUTO**, **MANUAL** or **LOCKED** describes its scale.

## Enter your own inputs

Tap **Blue/Left → Edit your simulation**, or use **Compare & simulate → Your simulation** in the deeper chart menu. The custom draft starts at **128 sessions, 1,000 rounds each**, separately from the recorded study currently displayed.

| Menu | What you can change |
| --- | --- |
| Session | Rounds per session, from 1 to 100,000,000; starting balance |
| Betting | Basic/Hi-Lo plan, base unit, table minimum/maximum, five count-ramp multipliers and bet increment |
| Table | 1, 6 or 8 decks, supported rule preset and cut marker |
| Sampling | 1–1,024 sessions and the replay seed |

Select a number to open its digit editor. **Grey/Right** moves through the digits, then **Save** and **Cancel**. **Blue/Left** changes the highlighted digit or activates Save/Cancel. Hold Grey/Right to cancel. Wagers and bet increments use $5 steps; the base, minimum and maximum must also fit the selected bet increment. Invalid inputs show an error. One-deck cut settings must be at least 4%; their effective depth can still be capped by the simulator reserve.

Choose **Run simulation** to compute a new cohort with the trainer’s game engine. Editing inputs alone leaves the displayed results intact. **Current run** appears while a custom run is active. On its progress screen, hold Blue/Left for controls: pause/resume, **Stop and keep results**, or **Update results now**. Updating displays newly completed sessions and continues the run. An unfinished session never enters the displayed cohort. Leaving the simulation pauses custom work; returning continues it. Private saved games do not retain unfinished simulation work.

Zoom changes the view, not the simulation’s rules, seed, sample count or round limit. **More points here (replay)** replays a custom run with more checkpoints inside the visible range. A refined window can end before the full run limit: **AT ROUND …** labels its balance summary, while the cohort page separately labels whole-run stopping totals.

## Recorded studies

**Compare & simulate** provides all **675** original combinations: three plans, five round limits (100 through 1,000,000), three deck counts, three bases ($5/$10/$25) and five rule presets. The three plan choices open instantly. In **Table & length**, choose **Show this plan** after changing the setup. **Use setup for your run** creates an editable draft using those rules and wagers with 128 custom sessions. Recorded cohorts keep their original sample counts and results. If a custom run is active, opening a recorded example asks whether to keep that run first; **Keep current run** is the default. [Comparisons across decks, wagers and rules](long-run-comparisons.md)

## On the devices

| Screen | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| First 100-round graph | <a href="media/reference/suggested-opening-sticks3.png"><img src="media/reference/suggested-opening-sticks3.png" alt="StickS3 first short-session graph" width="280"></a> | <a href="media/reference/suggested-opening-waveshare.png"><img src="media/reference/suggested-opening-waveshare.png" alt="Waveshare first short-session graph" width="280"></a> |
| Suggested setups | <a href="media/reference/suggested-setups-sticks3.png"><img src="media/reference/suggested-setups-sticks3.png" alt="StickS3 session length and starting bankroll suggestions" width="280"></a> | <a href="media/reference/suggested-setups-waveshare.png"><img src="media/reference/suggested-setups-waveshare.png" alt="Waveshare session length and starting bankroll suggestions" width="280"></a> |
| Custom inputs and useful info | <a href="media/reference/suggested-options-sticks3.png"><img src="media/reference/suggested-options-sticks3.png" alt="StickS3 lower Suggested Setups choices and Back" width="280"></a> | <a href="media/reference/suggested-options-waveshare.png"><img src="media/reference/suggested-options-waveshare.png" alt="Waveshare lower Suggested Setups choices and Back" width="280"></a> |
| Explicit stored-round inspection | <a href="media/reference/suggested-inspect-sticks3.png"><img src="media/reference/suggested-inspect-sticks3.png" alt="StickS3 POINTS mode retains previous-round control" width="280"></a> | <a href="media/reference/suggested-inspect-waveshare.png"><img src="media/reference/suggested-inspect-waveshare.png" alt="Waveshare POINTS mode retains previous-round control" width="280"></a> |

[All six lesson pages](bankroll-risk.md#all-six-screens) · [Native screenshot provenance](media/reference/suggested-setups-manifest.json)

## Compare the same table three ways

This original-catalog comparison uses up to **10,000 rounds**, starting with **$1,000**, and **10,000 sessions per plan**. Select that setup in **Compare & simulate → Table & length** before comparing the three plans. It is separate from the 1,000-session bankroll comparison.

| How you play | Median ending balance | Average gain or loss | Finished above $1,000 | Fell below $5 |
| --- | ---: | ---: | ---: | ---: |
| Basic strategy, flat $5 | $720.00 | −$261.29 | 31.56% | 17.34% |
| Hi-Lo plays, flat $5 | $778.75 | −$216.34 | 34.49% | 15.43% |
| Hi-Lo plays, $5–$60 bets | $1,040.00 | +$536.93 | 50.32% | 45.23% |

The $5–$60 strategy gained $537 on average, while the middle finish gained $40. Larger winning sessions pulled the average up. Half the ending balances were between $2.50 and $2,832.50. Nearly half the sessions fell under the table minimum.

In **Compare & simulate → Table & length**, change **Round limit** to compare 100, 1,000, 10,000, 100,000 and 1,000,000 rounds per simulated session. The rule set in the table above uses 10,000 sessions at the three shortest limits and 1,000 at the two longest limits. The other rule sets use 1,000 sessions at every limit.

## Why can the line fall over 100,000 rounds?

Counting does not make every session profitable. Flat Hi-Lo bets can still face a house edge. Count-sized bets can raise the average, while a small bankroll still runs out in many sessions. Once a balance falls below the table minimum, it remains stopped at later checkpoints.

The recorded six-deck, $5-base, 100,000-round study used 1,000 sessions:

| Plan | Average balance | Median balance | Below the $5 minimum |
| --- | ---: | ---: | ---: |
| Basic flat $5 | $110.13 | $2.50 | 92.90% |
| Hi-Lo flat $5 | $168.96 | $2.50 | 89.80% |
| Hi-Lo $5–$60 | $4,195.33 | $2.50 | 62.00% |

The counted-bet plan’s blue median falls to $2.50 while its gold average reaches $4,195.33. Those are the same sessions: a smaller share of large winners lifts the average while most stop below the minimum. [Recorded endpoint data](data/long-run-extended-summary.csv)

For one deck, the simulator uses basic playing decisions without playing or insurance count indices; the count can still size bets. Its reserve for long split rounds caps effective cut depth at 38%. That is a simulator protection, not a claim about typical casino penetration. **Results**, page 6, states these limits.

## Try the same bet ramp in the trainer

Open **Charts & guide → Betting guide** and page to **Example bet ramp** to see the wagers used in the simulation. **Training → Practice → Bet sizing** lets you practice them. Before the deal, a true count of +2 calls for four $5 units, or $20. The two Hi-Lo strategies use the same count-based playing decisions. Only the $5–$60 strategy changes its starting wager.

![The trainer's Example Unit Ramp screen](media/reference/bet-ramp.png)

| True count before the deal | 0 or lower | +1 | +2 | +3 | +4 or higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Example wager | $5 | $10 | $20 | $40 | $60 |

The three 10,000-round catalog plans above used the trainer’s game engine with the same 10,000 starting shuffle seeds, six decks, dealer hits soft 17, 3:2 blackjack, double after split, late surrender, and a 75% cut marker. Each session ended at its round limit or when the balance dropped below $5. It kept that ending balance in subsequent checkpoints, with no reloads. The presentation and matched bankroll comparison use their separately labelled 1,000-session study.

## Simulation data

[Original catalog simulation results and provenance](data/results-fan.json) include the rules, fixed simulation seed, engine revision, source hashes, percentile method and balance checkpoints. The matched comparison has its own [matched checkpoint data](data/bankroll-paired-points.csv) and [study provenance](data/bankroll-paired-provenance.json). Percentile bands describe the spread at each checkpoint rather than confidence intervals for the mean or a guarantee for an entire path.

The current device previews are native application renders. The [Suggested Setups manifest](media/reference/suggested-setups-manifest.json) identifies the capture driver, source hashes and image hashes, including the refreshed lesson controls. Earlier lesson, catalog and paired-graph captures retain their own historical images and manifests.

To reproduce the current native screenshots from this checkout, run:

```sh
python3 tools/capture_suggested_setups.py --output target/suggested-setups-captures
```

The [capture helper](../examples/suggested_setups_screens.rs) uses real buttons and the production simulation host. The [PNG wrapper](../tools/capture_suggested_setups.py) checks the source hashes, then verifies all 24 images against the published PNG and pixel hashes. It writes to the output folder without replacing the public gallery.

# Read Expected results

[Blackjack Trainer mini wiki](wiki.md)

The first opening of **Charts & guide → Expected results** shows a **six-page presentation**. It starts with actual stopped-session counts, explains median and average, then shows two actual balance graphs. [All six screens and the worked example](bankroll-risk.md)

- **Grey/Right:** next page. **Blue/Left:** previous page. The six pages wrap.
- **Hold Blue/Left:** chart menu. **Hold Grey/Right:** Topics.
- **Topics → Bankroll & risk:** restart the presentation.

Presentation values are **ending balances: money left, including the start**. In the $1,000 / 100,000-round example, the middle two of 1,000 finishes were both **$2.50**. The average was **$4,195.33**, calculated by adding all the ending balances and dividing by 1,000. The sorted picture shows why these differ: 313 sessions ended at $0, 307 at $2.50, and 380 at $5 or more. Large winners can lift the average while most sessions stop below the minimum.

The presentation uses fixed recorded examples. It leaves the live game, selected detailed study, custom inputs and custom run intact. Reopening an existing study keeps that study. To replay the presentation, open **Topics → Bankroll & risk**.

## Open a detailed graph

Hold **Blue/Left** for four tasks:

| Choice | What it does |
| --- | --- |
| Understand results | Opens the selected study's summary: average, median, share below minimum and sample count. Blue/Left opens Topics. |
| Compare & simulate | Opens the original three plan choices, the matched **Bankroll $1k vs $10k** study, **Table & length**, or **Your simulation**. |
| Explore graph | Opens stored-round inspection, zoom, go to a round, **Scale & bands**, and **Round details**. |
| Back to graph | Shows your selected detailed study. |

**Compare & simulate → Bankroll $1k vs $10k** opens the matched detailed graphs. Taps browse **$10k / 100k rounds → $1k / 100k → $10k / 10k → $1k / 10k**; Blue/Left reverses the order. This view shows **gain/loss from the starting money**, with a shared scale for each round limit. Its Details retain ending balances. [Matched bankroll comparison](bankroll-comparison.md)

The original catalog's three plans use the setup chosen in **Table & length**. Its initial setup is six decks, a $5 base and 10,000 rounds. Their graphs and custom graphs show **ending balances**. In the catalog, taps cycle counted bets, Basic flat, Hi-Lo flat and counted bets at the next supported length. At 1,000,000 rounds there are three graphs. Browsing the longer graph does not change the selected base length.

**Explore graph → Inspect graph** changes taps to the next or previous stored round. Zoom and go-to actions also enter inspection. **Browse graphs** returns to complete examples, retaining the inspection cursor and window for later. Custom **YOUR RUN** graphs keep round inspection; bare taps never replace a custom run.

After a Compare or Explore action, hold Blue/Left to reopen that same group at the same choice. The footer names **COMPARE** or **EXPLORE**. Hold Grey/Right in the group to return to the four tasks. Menus retain their dim, partly clipped preview of the next hidden choice.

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

Open **Compare & simulate → Your simulation**. The custom draft starts at **128 sessions, 1,000 rounds each**, separately from the recorded study currently displayed.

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
| Detailed $10,000 / 100,000-round gain/loss graph | <a href="media/reference/simulation-example-sticks3.png"><img src="media/reference/simulation-example-sticks3.png" alt="StickS3 detailed paired graph showing gain/loss" width="280"></a> | <a href="media/reference/simulation-example-waveshare.png"><img src="media/reference/simulation-example-waveshare.png" alt="Waveshare detailed paired graph showing gain/loss" width="280"></a> |
| Original catalog: $1,000 / 10,000 rounds | <a href="media/reference/long-run-sticks3.png"><img src="media/reference/long-run-sticks3.png" alt="StickS3 original-catalog average and median balances" width="280"></a> | <a href="media/reference/long-run-waveshare.png"><img src="media/reference/long-run-waveshare.png" alt="Waveshare original-catalog average and median balances" width="280"></a> |
| Basic flat bets, 10,000 rounds | <a href="media/reference/long-run-basic-sticks3.png"><img src="media/reference/long-run-basic-sticks3.png" alt="StickS3 Basic flat 10,000-round example" width="280"></a> | <a href="media/reference/long-run-basic-waveshare.png"><img src="media/reference/long-run-basic-waveshare.png" alt="Waveshare Basic flat 10,000-round example" width="280"></a> |
| Hi-Lo flat bets, 10,000 rounds | <a href="media/reference/long-run-flat-sticks3.png"><img src="media/reference/long-run-flat-sticks3.png" alt="StickS3 Hi-Lo flat 10,000-round example" width="280"></a> | <a href="media/reference/long-run-flat-waveshare.png"><img src="media/reference/long-run-flat-waveshare.png" alt="Waveshare Hi-Lo flat 10,000-round example" width="280"></a> |
| Counted bets, 100,000 rounds | <a href="media/reference/long-run-100k-sticks3.png"><img src="media/reference/long-run-100k-sticks3.png" alt="StickS3 counted 100,000-round example with 1,000 sessions" width="280"></a> | <a href="media/reference/long-run-100k-waveshare.png"><img src="media/reference/long-run-100k-waveshare.png" alt="Waveshare counted 100,000-round example with 1,000 sessions" width="280"></a> |
| Stored-round inspection | <a href="media/reference/simulation-inspect-sticks3.png"><img src="media/reference/simulation-inspect-sticks3.png" alt="StickS3 explicit POINTS cursor mode" width="280"></a> | <a href="media/reference/simulation-inspect-waveshare.png"><img src="media/reference/simulation-inspect-waveshare.png" alt="Waveshare explicit POINTS cursor mode" width="280"></a> |
| Four clear tasks | <a href="media/reference/simulation-actions-sticks3.png"><img src="media/reference/simulation-actions-sticks3.png" alt="StickS3 four Expected Results tasks" width="280"></a> | <a href="media/reference/simulation-actions-waveshare.png"><img src="media/reference/simulation-actions-waveshare.png" alt="Waveshare four Expected Results tasks" width="280"></a> |
| Three instant example plans | <a href="media/reference/simulation-compare-sticks3.png"><img src="media/reference/simulation-compare-sticks3.png" alt="StickS3 compare plans at the displayed table and length" width="280"></a> | <a href="media/reference/simulation-compare-waveshare.png"><img src="media/reference/simulation-compare-waveshare.png" alt="Waveshare compare plans at the displayed table and length" width="280"></a> |
| Next choice before wrapping | <a href="media/reference/menu-next-sticks3.png"><img src="media/reference/menu-next-sticks3.png" alt="StickS3 subtle partial next-item preview" width="280"></a> | <a href="media/reference/menu-next-waveshare.png"><img src="media/reference/menu-next-waveshare.png" alt="Waveshare subtle partial next-item preview" width="280"></a> |
| Your simulation inputs | <a href="media/reference/simulation-setup-sticks3.png"><img src="media/reference/simulation-setup-sticks3.png" alt="StickS3 Your Simulation" width="280"></a> | <a href="media/reference/simulation-setup-waveshare.png"><img src="media/reference/simulation-setup-waveshare.png" alt="Waveshare Your Simulation" width="280"></a> |
| Enter a number | <a href="media/reference/simulation-number-sticks3.png"><img src="media/reference/simulation-number-sticks3.png" alt="StickS3 numeric input" width="280"></a> | <a href="media/reference/simulation-number-waveshare.png"><img src="media/reference/simulation-number-waveshare.png" alt="Waveshare numeric input" width="280"></a> |
| Read average and median | <a href="media/reference/simulation-reading-sticks3.png"><img src="media/reference/simulation-reading-sticks3.png" alt="StickS3 Read Graph" width="280"></a> | <a href="media/reference/simulation-reading-waveshare.png"><img src="media/reference/simulation-reading-waveshare.png" alt="Waveshare Read Graph" width="280"></a> |
| Results | <a href="media/reference/long-run-sticks3-details.png"><img src="media/reference/long-run-sticks3-details.png" alt="StickS3 Results" width="280"></a> | <a href="media/reference/long-run-waveshare-details.png"><img src="media/reference/long-run-waveshare-details.png" alt="Waveshare Results" width="280"></a> |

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

The device previews are native application renders. The [image manifest](media/reference/manifest.json) and [paired-graph manifest](media/reference/bankroll-paired-manifest.json) record each refreshed image, source hashes and its capture driver. The [App capture example](../examples/simulation_app_screens.rs) reproduces the catalog and help gallery; the paired UI test captures the detailed bankroll graphs. The legacy `long_run_ev_screens` example forwards to the App workflow.

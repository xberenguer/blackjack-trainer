# Menus

After accepting the cut, hold **Grey** on StickS3 or **Right** on Waveshare to open the menu. Legal Double, Split and Surrender actions come first during a hand.

**Next:** tap Grey/right. **Select:** tap Blue/large left. **Back one level:** select the visible Back row; the parent selection is remembered. **Return to the game:** hold Grey/right from any menu level. Hold Blue/left at the table to change teaching modes without opening a menu.

A `>` opens another screen. A row showing a value, such as **Speed: Fast**, changes that value. Full menu labels are left-aligned, with one text size across each list. StickS3 shows up to five complete rows and Waveshare up to seven. A dim, partly clipped preview below them hints at the next hidden choice; the selected row stays whole. Tap through the list to reach later rows.

![Actual menu walkthrough](media/menus/menu-walk-round.gif)

*Earlier menu walkthrough. Use Back rows to retrace Settings → Sound → Categories; holding Right now returns directly to the game.*

## Main menu

| Entry | Purpose |
|---|---|
| Back to game | Return to the table, cut or review you left. |
| Bet | Choose a preset or custom bet between rounds. |
| Training | Teaching mode, strategy, count aids, practice, learning progress and advice. |
| Charts & guide | Charts, lessons, simulated results and controls. |
| Table | Configure the table or inspect its rules, shoe and revealed cards. |
| Session | Current financial results, reports, bankroll and starting a new session. |
| Settings | Device presentation, sound and speed. |

## Charts & guide

| Entry | What it opens |
|---|---|
| Strategy charts | Complete basic-strategy charts for all 15 deck and rules combinations. Hold Blue or Left to zoom or return to the overview. |
| Read a chart | Find the right row and read three example hands with the live table rules. Tap Blue or Left to open the chart. |
| Counting guide | Hi-Lo card tags, true count and a worked conversion. |
| Betting guide | Wager steps, the example ramp and insurance. |
| Count deviations | The index key and the Hi-Lo plays it explains. |
| Expected results | First opens a 100-round / $1,000 example. Grey/Right shows the next graph; Blue/Left opens Suggested setups, useful info and custom inputs. Hold Blue/Left for deeper chart tasks. Explicit Inspect and Your run graphs retain next/previous round controls. |
| Controls | Six pages of table buttons, menu controls, opening shortcuts and chart navigation. |
| Training modes | Off, Test, Coach and Guide; Guide shows the legal move, hand/dealer context, short dealer-card rules and optional counts. |

[Strategy charts](full-strategy-charts.md) · [Hi-Lo guide](counting.md) · [Read a bankroll graph](long-run-ev-guide.md)

In **Expected results**, tap Blue/Left for **Suggested setups**: 100, 1,000 or 10,000 rounds at a $1,000 start, a matched bankroll comparison, **Edit your simulation**, **Useful info**, **All setups** and **Back**. **Useful info → Bankroll & risk** opens the six-page [lesson](bankroll-risk.md). Grey/Right advances, Blue/Left opens Setup, and Back returns to the same page. Risk bars, sorted endings and actual balance graphs explain the average and median.

## Training

| Path | What it does |
|---|---|
| Mode | Off → Test → Coach → Guide. Hold Blue/left is the table shortcut. |
| Strategy | Basic or count-aware Hi-Lo; change between rounds. |
| Live counts | Separate Normal play and Guide mode HUD preferences: Off, RC, RC + TC. Count information is also available here. |
| Practice → Counting | Running count, remaining-deck estimate or true-count exercise. |
| Practice → Bet sizing | Optional automatic checkpoints, manual practice and the example bet ramp. |
| Practice → Deviations | Target, mix, rules and contextual Hi-Lo deviation practice. |
| Progress → Hand play / Counting / Bet sizing / Deviations | Accuracy and history for that learning activity. Scores are reached here rather than repeated throughout practice menus. |
| Progress → Reset training stats | Separate confirmation before clearing saved learning scores and histories. |
| Advice & EV | Hint, action EV and EV review. These retain their assistance rules and stated model limits. |

Guide lists specific dealer cases before **all others**; **Always** applies to the hand and legal actions shown. StickS3 places RC and TC together directly below BET. Coach keeps your first choice scored, shows a compact correction screen, and waits at the settled result for Blue/Left to open review. Its review uses each decision's saved rules and count.

## Table, session and settings

| Path | What it does |
|---|---|
| Table → Table setup | Presets, limits, dealer cut and other-seat settings. Apply changes between rounds. |
| Table → Current rules | Read the active table rules. |
| Table → Shoe info | Inspect depth, remaining cards and shuffle state; this is a count aid. |
| Table → Review cards | Inspect already revealed cards. |
| Session → Overview | Current bankroll, rounds, net and win/loss/push totals. Grey/right changes page. |
| Session → Reports | Session statistics, Net history, Round records, Decision accuracy, Decision EV, Decision history and About these reports. |
| Session → Bankroll | Balance details and virtual deposits of $1,000, $10,000 or $100,000 between rounds. Deposits are separate from winnings. |
| Session → New session | Confirm a fresh $1000 session and shoe. |
| Settings → Display | Brightness, screen orientation, background color and a live card-back preview on both models. |
| Settings → Sound | Master sound and volume. Categories and Test sounds each have their own submenu. |
| Settings → Speed | Fast or Normal; Fast remains the default. |
| Settings → Save/resume (browser) | Opt-in exact private resume. On both devices, settings and training scores last until restart. |

## Two different reset actions

| Action | Clears | Keeps |
|---|---|---|
| Session → New session | Current bankroll/session results and shoe; starts at $1000 with a fresh shoe. | Table/seating, presentation preferences and lifetime learning scores. |
| Training → Progress → Reset training stats | Hand/count/bet/deviation scores and learning histories. | Current bankroll, table, preferences and financial session reports. |

Both are available between hands and open with **Cancel selected**. Merely opening a confirmation erases nothing. New-session counting starts from the fresh shoe. There is no cash-out or “Color up & leave” action in normal navigation.

## Menu gallery

Earlier native menu captures on both display sizes, retained with their [capture-time provenance](menu-screens.json). The [Expected Results guide](long-run-ev-guide.md) shows the current task menus, numeric editor and next-choice preview.

### Main menu and Charts & guide

| Screen | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| Main menu | <a href="media/reference/menu-main-sticks3.png"><img src="media/reference/menu-main-sticks3.png" alt="StickS3 Main menu" width="280"></a> | <a href="media/reference/menu-main-waveshare.png"><img src="media/reference/menu-main-waveshare.png" alt="Waveshare Main menu" width="280"></a> |
| Charts & guide | <a href="media/reference/charts-guide-sticks3.png"><img src="media/reference/charts-guide-sticks3.png" alt="StickS3 Charts & guide" width="280"></a> | <a href="media/reference/charts-guide-waveshare.png"><img src="media/reference/charts-guide-waveshare.png" alt="Waveshare Charts & guide" width="280"></a> |

### Training

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Training on Stick](media/menus/stick/training.png)](media/menus/stick/native/training.png) | [![Training on Waveshare](media/menus/round/training.png)](media/menus/round/training.png) |

### Live counts

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Live counts on Stick](media/menus/stick/counts.png)](media/menus/stick/native/counts.png) | [![Live counts on Waveshare](media/menus/round/counts.png)](media/menus/round/counts.png) |

### Practice

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Practice on Stick](media/menus/stick/practice.png)](media/menus/stick/native/practice.png) | [![Practice on Waveshare](media/menus/round/practice.png)](media/menus/round/practice.png) |

### Counting practice

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Counting practice on Stick](media/menus/stick/count-practice.png)](media/menus/stick/native/count-practice.png) | [![Counting practice on Waveshare](media/menus/round/count-practice.png)](media/menus/round/count-practice.png) |

### Bet-sizing practice

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Bet-sizing practice on Stick](media/menus/stick/bet-practice.png)](media/menus/stick/native/bet-practice.png) | [![Bet-sizing practice on Waveshare](media/menus/round/bet-practice.png)](media/menus/round/bet-practice.png) |

### Deviation practice

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Deviation practice on Stick](media/menus/stick/deviation-practice.png)](media/menus/stick/native/deviation-practice.png) | [![Deviation practice on Waveshare](media/menus/round/deviation-practice.png)](media/menus/round/deviation-practice.png) |

### Progress

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Progress on Stick](media/menus/stick/progress.png)](media/menus/stick/native/progress.png) | [![Progress on Waveshare](media/menus/round/progress.png)](media/menus/round/progress.png) |

### Hand-play progress

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Hand-play progress on Stick](media/menus/stick/hand-progress.png)](media/menus/stick/native/hand-progress.png) | [![Hand-play progress on Waveshare](media/menus/round/hand-progress.png)](media/menus/round/hand-progress.png) |

### Advice and EV

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Advice and EV on Stick](media/menus/stick/advice.png)](media/menus/stick/native/advice.png) | [![Advice and EV on Waveshare](media/menus/round/advice.png)](media/menus/round/advice.png) |

### Table

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Table on Stick](media/menus/stick/table.png)](media/menus/stick/native/table.png) | [![Table on Waveshare](media/menus/round/table.png)](media/menus/round/table.png) |

### Session

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Session on Stick](media/menus/stick/session.png)](media/menus/stick/native/session.png) | [![Session on Waveshare](media/menus/round/session.png)](media/menus/round/session.png) |

### Session overview

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Session overview on Stick](media/menus/stick/session-overview.png)](media/menus/stick/native/session-overview.png) | [![Session overview on Waveshare](media/menus/round/session-overview.png)](media/menus/round/session-overview.png) |

### Bankroll

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Bankroll on Stick](media/menus/stick/bankroll.png)](media/menus/stick/native/bankroll.png) | [![Bankroll on Waveshare](media/menus/round/bankroll.png)](media/menus/round/bankroll.png) |

### Session reports

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Session Reports on StickS3](media/menus/stick/session-reports.png)](media/menus/stick/native/session-reports.png) | [![Session Reports on Waveshare](media/menus/round/session-reports.png)](media/menus/round/session-reports.png) |

### Settings

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Settings on Stick](media/menus/stick/settings.png)](media/menus/stick/native/settings.png) | [![Settings on Waveshare](media/menus/round/settings.png)](media/menus/round/settings.png) |

### Sound

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Sound on Stick](media/menus/stick/sound.png)](media/menus/stick/native/sound.png) | [![Sound on Waveshare](media/menus/round/sound.png)](media/menus/round/sound.png) |

### Sound categories

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Sound categories on Stick](media/menus/stick/categories.png)](media/menus/stick/native/categories.png) | [![Sound categories on Waveshare](media/menus/round/categories.png)](media/menus/round/categories.png) |

### Test sounds

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Test sounds on Stick](media/menus/stick/test-sounds.png)](media/menus/stick/native/test-sounds.png) | [![Test sounds on Waveshare](media/menus/round/test-sounds.png)](media/menus/round/test-sounds.png) |

### Display

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Display on Stick](media/menus/stick/display.png)](media/menus/stick/native/display.png) | [![Display on Waveshare](media/menus/round/display.png)](media/menus/round/display.png) |

### Card-back preview

Open **Settings → Display → Colors**. Tap Grey/Right to highlight **Card back**. Tap Blue/Left to cycle Gold, Red, Blue and Charcoal while looking at the card. Select **Back** to return to Display, or hold Grey/Right to return directly to the game. [See all colors on both devices](../README.md#display).

| StickS3 | Waveshare 1.75C |
| :---: | :---: |
| [![Charcoal card back preview on StickS3](media/colors/stick-card-back-charcoal.png)](media/colors/stick-card-back-charcoal.png) | [![Charcoal card back preview on Waveshare](media/colors/waveshare-card-back-charcoal.png)](media/colors/waveshare-card-back-charcoal.png) |

### Training modes: Off

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Training modes: Off on Stick](media/menus/stick/modes.png)](media/menus/stick/native/modes.png) | [![Training modes: Off on Waveshare](media/menus/round/modes.png)](media/menus/round/modes.png) |

### Training modes: Test

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Training modes: Test on Stick](media/menus/stick/modes-1.png)](media/menus/stick/native/modes-1.png) | [![Training modes: Test on Waveshare](media/menus/round/modes-1.png)](media/menus/round/modes-1.png) |

### Training modes: Coach

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Training modes: Coach on Stick](media/menus/stick/modes-2.png)](media/menus/stick/native/modes-2.png) | [![Training modes: Coach on Waveshare](media/menus/round/modes-2.png)](media/menus/round/modes-2.png) |

### Training modes: Guide

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Training modes: Guide on Stick](media/menus/stick/modes-3.png)](media/menus/stick/native/modes-3.png) | [![Training modes: Guide on Waveshare](media/menus/round/modes-3.png)](media/menus/round/modes-3.png) |

### New-session confirmation

| StickS3 | Waveshare 1.75C |
|---|---|
| [![New-session confirmation on Stick](media/menus/stick/new-session-confirm.png)](media/menus/stick/native/new-session-confirm.png) | [![New-session confirmation on Waveshare](media/menus/round/new-session-confirm.png)](media/menus/round/new-session-confirm.png) |

### Clear-training confirmation

| StickS3 | Waveshare 1.75C |
|---|---|
| [![Clear-training confirmation on Stick](media/menus/stick/reset-training-confirm.png)](media/menus/stick/native/reset-training-confirm.png) | [![Clear-training confirmation on Waveshare](media/menus/round/reset-training-confirm.png)](media/menus/round/reset-training-confirm.png) |

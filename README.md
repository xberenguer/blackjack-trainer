# Blackjack Trainer · Rust on StickS3, Waveshare and the web

<p>
  <a href="https://xn--sg8hhb.ws/flasher/?project=blackjack"><img src="docs/media/links/install.png" alt="Install Blackjack Trainer on M5Stack StickS3 or Waveshare 1.75C" width="218" height="48"></a>
  <a href="https://xberenguer.github.io/blackjack-trainer/"><img src="docs/media/links/play.png" alt="Play in your browser" width="220" height="48"></a>
</p>

For the implementation, start with the [Rust build guide](docs/BUILD.md) and [browser port](browser/README.md). Compare the same two-button interface in the [Blood edition](https://github.com/xberenguer/blackjack-trainer-blood).

To install, open the flasher in desktop Chrome or Edge and connect your device over USB. Choose **StickS3** or **Waveshare 1.75C**, then click **Install** on Blackjack Trainer.

Stardust Blackjack is a two-button blackjack simulator and trainer for the **M5Stack StickS3** and **Waveshare 1.75C round display**, with a browser version using the same Rust game and the Stick’s 240×135 interface. This illustrated guide assumes you already know regular blackjack and explains every app feature. Both hardware targets share this repository and release version.

**Current version 0.12.24.** Both devices start each boot with a fresh shoe, **$1,000**, the table minimum, and training **Off**. The defaults are **Hi-Lo · Fast · 20% volume**. Settings and training progress last until restart.

The [player wiki](docs/wiki.md) covers [basic strategy](docs/basic-strategy.md), [Hi-Lo counting](docs/counting.md), and [what long sessions can look like](docs/long-run-ev-guide.md). Open **Charts & guide** for [strategy charts](docs/full-strategy-charts.md), a counting guide and [Expected results](docs/long-run-ev-guide.md).

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/compare/stick-table.png"><img src="docs/media/compare/stick-table.png" alt="StickS3 showing the demonstration hand with a blue table and blue Stardust card back" width="300" /></a> | <a href="docs/media/compare/waveshare-table.png"><img src="docs/media/compare/waveshare-table.png" alt="Waveshare showing the same demonstration hand with a black table and red Stardust card back" width="300" /></a> |
| **240×135** · Grey and Blue controls | **466×466** · Right and Left controls |
| [StickS3 installation](docs/INSTALL.md#sticks3) · [StickS3 screen gallery](docs/SCREEN_GUIDE.md) | [Waveshare installation](docs/WAVESHARE.md#install-or-update) · [Waveshare screen gallery](docs/WAVESHARE.md#a-layout-for-the-circle) |

The screenshots show the usual StickS3 pairing of blue felt and blue Stardust backs. Waveshare opens with black felt and red Stardust backs. The other choices appear in the [color galleries](#display). Click a screenshot to enlarge it. The [menu gallery](docs/MENUS.md) compares both models throughout Settings and Training.

## Find a topic

- [Waveshare round guide](docs/WAVESHARE.md), [current menu gallery](docs/MENUS.md) and [Stick screen gallery](docs/SCREEN_GUIDE.md)
- [Controls and the menu](#two-buttons-different-contexts)
- [Modes, strategy, count display and scoring](#choose-teaching-policy-and-aids-separately)
- [Count practice](#count-practice-three-separate-skills), [wager practice](#wager-practice-example-ramp-arithmetic) and [deviation drills](#deviation-drills-focused-synthetic-decisions)
- [Action EV](#action-ev-and-ev-review)
- [Table, shoe, seating and manual wagers](#table-setup-shoe-and-manual-money-controls)
- [Session reports](#session-totals-and-analysis) and [long-run bankroll charts](#long-run-bankroll)
- [Settings](#settings-sound-display-speed-and-count-aids)
- [Save/resume and storage recovery](#save-and-resume)
- [Training paths](#three-suggested-training-paths) and [trainer glossary](#trainer-glossary)

## First installation and returning players

A normal boot starts a new game with **$1,000**, the table minimum selected, training **Off**, and a randomized player-cut position. Press **Blue twice** on StickS3 or the **large Left button twice** on Waveshare to accept the cut, then deal. The burn notice stays on screen until the second press.

New-install preferences are Hi-Lo strategy, Fast speed, sound on at 20%, all three sound categories enabled, full brightness, no screen flip, no tablemates, no automatic wager-practice prompts and resume off. The default table is six decks, H17, DAS, late surrender, 3:2 blackjack, $5–$500 limits and a 75% dealer marker. Normal count display is off; Guide has its own RC+TC display default.

The browser keeps your preferences and training scores between visits. On StickS3 and Waveshare each restart begins a fresh session with the device defaults. See [Save and resume](#save-and-resume) for browser checkpoints.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| 1. Accept or move the player cut | <a href="docs/media/screens/cut.png"><img src="docs/media/screens/cut.png" alt="StickS3 — 1. Accept or move the player cut" width="240" /></a> | <a href="docs/media/screens/waveshare/cut.png"><img src="docs/media/screens/waveshare/cut.png" alt="Waveshare — 1. Accept or move the player cut" width="240" /></a> |
| 2. Confirm the burn notice with Blue or Left | <a href="docs/media/screens/burn.png"><img src="docs/media/screens/burn.png" alt="StickS3 — 2. Confirm the burn notice with Blue" width="240" /></a> | <a href="docs/media/screens/waveshare/burn.png"><img src="docs/media/screens/waveshare/burn.png" alt="Waveshare — 2. Confirm the burn notice with Left" width="240" /></a> |

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/deal.gif"><img src="docs/media/deal.gif" alt="StickS3 — Two Blue presses into a hand at Fast speed" width="240" /></a> | <a href="docs/media/screens/waveshare/deal.gif"><img src="docs/media/screens/waveshare/deal.gif" alt="Waveshare — Two Left presses into a hand at Fast speed" width="240" /></a> |

*Blue on StickS3 or Left on Waveshare, twice into a hand — the actual Fast dealing sequence.*

## Why insurance appears automatically

The ace-up insurance prompt is an ordinary dealer-offered decision, not coaching; you need not request it first. [Palms' own guide, Insurance section](https://www.palms.com/blog/how-to-play-blackjack) describes that offer. Grey changes decline/take; Blue confirms the half-wager side bet if affordable, paying 2:1 profit on dealer blackjack. A ten-up peek has no insurance offer. Guide may additionally show a policy recommendation. The source supports this procedure, not a claim that our generic presets reproduce Palms' complete rules.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/screens/table-insurance.png"><img src="docs/media/screens/table-insurance.png" alt="StickS3 — The ace-up insurance choice appears on the table; Grey changes the choice and Blue confirms" width="240" /></a> | <a href="docs/media/screens/waveshare/table-insurance.png"><img src="docs/media/screens/waveshare/table-insurance.png" alt="Waveshare — The ace-up insurance choice appears on the table. Right changes the choice and Left confirms it" width="240" /></a> |

*The ace-up insurance choice appears on the table; Grey changes the choice and Blue confirms.*

In Guide, **DECLINE** and **YES $amount** remain visible at full size. StickS3 keeps **INSURE?** visible with the advice above the choices. Waveshare places the insurance advice below the choices. Grey or Right changes the highlighted choice, and Blue or Left confirms it. The recommendation does not choose for you.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Ordinary insurance | <a href="docs/media/insurance-off.png"><img src="docs/media/insurance-off.png" alt="StickS3 — Insurance without advice" width="240" /></a> | <a href="docs/media/screens/waveshare/insurance-off.png"><img src="docs/media/screens/waveshare/insurance-off.png" alt="Waveshare — Insurance without advice" width="240" /></a> |
| Guide: Decline selected | <a href="docs/media/insurance-guide-decline.png"><img src="docs/media/insurance-guide-decline.png" alt="StickS3 — Guide with Decline highlighted" width="240" /></a> | <a href="docs/media/screens/waveshare/insurance-guide-decline.png"><img src="docs/media/screens/waveshare/insurance-guide-decline.png" alt="Waveshare — Guide with Decline highlighted" width="240" /></a> |
| Guide: Yes selected | <a href="docs/media/insurance-guide-yes.png"><img src="docs/media/insurance-guide-yes.png" alt="StickS3 — Guide with Yes highlighted" width="240" /></a> | <a href="docs/media/screens/waveshare/insurance-guide-yes.png"><img src="docs/media/screens/waveshare/insurance-guide-yes.png" alt="Waveshare — Guide with Yes highlighted" width="240" /></a> |

*Each device uses one synthetic insurance hand across the three states. StickS3 shows A♥ against 5♣/2♣. Waveshare shows A♣ against 10♣/2♥.*

## Two buttons, different contexts

On StickS3, **Grey** moves and **Blue** selects. On Waveshare, **Right** is Grey and **Left** is Blue. A **tap** is a short press and release. A **hold** is about 0.85 seconds. Holds consume their release, so releasing after a menu/mode shortcut does not also hit, stand or select. Release both buttons after boot or a resume choice.

| Where you are | Grey tap | Blue tap |
|---|---|---|
| Player cut | Move cut position | Accept cut |
| Shoe-ready/burn notice | Keep the notice visible | Confirm and deal |
| Your ordinary playing turn | Hit | Stand |
| Insurance offer | Change the highlighted choice | Submit the highlighted insurance choice |
| Ready/single-hand result | Select wager | Deal next hand, or open a pending Coach review |
| Split-hand results | Review the next hand | Deal next hand, or open a pending Coach review |
| List/menu | Move to next row, wrapping at the end | Select/toggle the row |
| Most multi-page reports | Next page/category/history item | Return to the parent named in the footer |
| Count answer | Decrease the number | Increase the number |
| Volume or brightness editor | Lower level | Raise level |

On **Cut the Shoe** at startup, hold **Blue** on StickS3 or **Left** on Waveshare to select 1, 6 or 8 decks. Hold **Grey** on StickS3 or **Right** on Waveshare to change the volume. The first hold selects **100%** volume. Further holds alternate between **10% and 100%**. The percentage appears briefly and you hear a preview click when sound is enabled. A tap moves the cut marker.

After the opening cut, **hold Grey** to open the unified menu. From any menu level or auxiliary screen, hold **Grey/Right** to return directly to the game you left. Select the visible **Back** row to go up one level instead. Returning to the game cancels an unfinished exercise; reopening does not recover a scored first answer as an unanswered question.

At the table, **hold Blue** or **Left** to cycle **Off → Test → Coach → Guide → Off**. In the Volume editor, the same hold auditions a deal sound. Changing mode leaves any deferred Coach choice unplayed.

**Both buttons together submit only a count-answer quiz.** Wager and deviation exercises use menu choices and Blue. Outside a count quiz the chord has no play action, and both release tails are consumed.

The browser also supports **Left Arrow = Grey**, **Right Arrow = Blue**. Hold an arrow for the same shortcut. Focused buttons support Enter/Space. The canvas is the same 240×135 Rust interface; browser controls surround it.

Open **Charts & guide → Controls** for six pages on taps, holds, count quizzes, opening shortcuts and chart navigation. **Charts & guide → Training modes** explains Off, Test, Coach and Guide.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Tap controls on the device | <a href="docs/media/screens/controls-00.png"><img src="docs/media/screens/controls-00.png" alt="StickS3 — Tap controls on the device" width="240" /></a> | <a href="docs/media/screens/waveshare/controls-00.png"><img src="docs/media/screens/waveshare/controls-00.png" alt="Waveshare — Tap controls on the device" width="240" /></a> |
| Hold shortcuts and the four-mode cycle | <a href="docs/media/screens/controls-02.png"><img src="docs/media/screens/controls-02.png" alt="StickS3 — Hold shortcuts and the four-mode cycle" width="240" /></a> | <a href="docs/media/screens/waveshare/controls-02.png"><img src="docs/media/screens/waveshare/controls-02.png" alt="Waveshare — Hold shortcuts and the four-mode cycle" width="240" /></a> |

## Reading the table

The ordinary table emphasizes your cards, dealer's exposed card, chips, wager, turn and result. It deliberately keeps computed totals and reports out of the main view. The dealer's face-down hole and unseen burn are not shown in card reviews or counted before exposure.

During the initial deal, watch the visible sequence before acting. With tablemates, their initial hands are shown in turn. Later draws also get a readable display, including cards that would otherwise be hidden by switching split hands or advancing to the dealer/result. Play, count questions and advice wait until required faces have been displayed. Fast speed shortens pacing without skipping these faces. Returning from a menu restarts the current face's readable dwell.

The result stays visible before Test's automatic review. The table's displayed hand and a multi-hand result may differ; **Review cards** lets you inspect the exposed hands in sequence. A temporary mode footer confirms a mode change.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/screens/table-result.png"><img src="docs/media/screens/table-result.png" alt="StickS3 — Cards, bankroll, bet and result stay on the ordinary table; reports remain behind the menu" width="240" /></a> | <a href="docs/media/screens/waveshare/table-result.png"><img src="docs/media/screens/waveshare/table-result.png" alt="Waveshare — Cards, bankroll, bet and result stay on the ordinary table; reports remain behind the menu" width="240" /></a> |

*Cards, bankroll, bet and result stay on the ordinary table; reports remain behind the menu.*

### The main menu

Hold Grey. Legal **DOUBLE**, **SPLIT** and **SURRENDER** actions still appear first during a hand. The ordinary menu has seven entries:

| Entry | What it opens |
|---|---|
| Back to game | Return to the previous table/cut/review context. |
| Bet | Fixed or custom wager, between rounds. |
| Training | Teaching mode, strategy, practice, scores and advice on the live hand. |
| Charts & guide | Strategy charts, short lessons, simulated results and controls. |
| Table | Table setup, current rules, shoe information and card review. |
| Session | Current results, reports, bankroll and starting a new session. |
| Settings | Display, sound and speed. |

A **>** opens another screen. Toggles show their current value. Tap Grey to advance and wrap, tap Blue to select, or select **Back** to return one level with the parent row still selected. Hold Grey from any menu level to return to play. Menu labels are left-aligned and use one text size across each list. StickS3 shows up to five complete rows and Waveshare up to seven, with a dim, partly hidden preview of the next offscreen choice below them.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/reference/menu-main-sticks3.png"><img src="docs/media/reference/menu-main-sticks3.png" alt="StickS3 — Current grouped main menu" width="240" /></a> | <a href="docs/media/reference/menu-main-waveshare.png"><img src="docs/media/reference/menu-main-waveshare.png" alt="Waveshare — Current grouped main menu" width="240" /></a> |

[Menu map and galleries](docs/MENUS.md). Detailed galleries also include earlier versions.

## Choose teaching, policy and aids separately

These are independent settings:

| Setting | Question it answers | Where to change it |
|---|---|---|
| Mode | When should teaching or grading appear? | Training → Mode, or hold Blue. |
| Strategy | Which policy grades/recommends the action? | Training → Strategy, between rounds. |
| Count display | Should the table show RC or RC+TC? | Training → Live counts, with separate Normal play and Guide mode rows. |
| Action EV | What does the fixed mathematical model estimate? | Training → Advice & EV → Action EV or EV review. |

Choosing Hi-Lo does not automatically put a count on the ordinary table. Showing a count while Basic is selected does not turn Basic into Hi-Lo. EV is a separate model, not a count-driven prediction of the next card.

### Off: ordinary play

Off plays blackjack without recording live card-strategy decisions or pausing for automatic coaching. It is the normal boot mode. You can still inspect rules, manage wagers and open optional exercises. Off does not erase any lifetime scores.

Example: boot, Blue twice, Grey to hit or Blue to stand. Stay Off for an uninterrupted game.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/screens/table-player.png"><img src="docs/media/screens/table-player.png" alt="StickS3 — Off keeps the playing table free of advice and count aids by default" width="240" /></a> | <a href="docs/media/screens/waveshare/table-player.png"><img src="docs/media/screens/waveshare/table-player.png" alt="Waveshare — Off keeps the playing table free of advice and count aids by default" width="240" /></a> |

*Off keeps the playing table free of advice and count aids by default.*

### Test: answer first, review after the hand

Test records the first legal choice at each decision, then lets the hand continue. Once the round settles and its final cards have been shown, **ROUND REVIEW** opens automatically when there are decisions to review. Its first page gives correct/errors/assisted counts and the round net; Grey steps through the original decisions; Blue returns to the table. Reviews have no answer deadline.

Example: choose an action without opening a hint. At the end, compare your choice with the policy's choice. A wrong choice that happened to win still remains a mistake in the policy score.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| 1. Automatic after-round summary | <a href="docs/media/screens/round-review.png"><img src="docs/media/screens/round-review.png" alt="StickS3 — 1. Automatic after-round summary" width="240" /></a> | <a href="docs/media/screens/waveshare/round-review.png"><img src="docs/media/screens/waveshare/round-review.png" alt="Waveshare — 1. Automatic after-round summary" width="240" /></a> |
| 2. Grey advances to the recorded decision | <a href="docs/media/screens/round-review-decision.png"><img src="docs/media/screens/round-review-decision.png" alt="StickS3 — 2. Grey advances to the recorded decision" width="240" /></a> | <a href="docs/media/screens/waveshare/round-review-decision.png"><img src="docs/media/screens/waveshare/round-review-decision.png" alt="Waveshare — 2. Grey advances to the recorded decision" width="240" /></a> |

### Coach: stop before a mistaken move is executed

Coach records your first choice. A policy mistake opens **COACH CHECK before acting**. The recommended move appears in large text above your choice and a short dealer-card rule. **Use best action** is selected, so Blue applies it immediately. Grey selects **Play my choice** instead. Correct choices continue normally.

Using the correction does not replace the original grade. This lets you learn without turning a first-attempt mistake into a correct score. A mode change can leave the check without playing its deferred move; it does not silently accept that move.

When a Coach round has decisions to review, the result stays visible until you press **Blue/Left** for review. The review uses the hand, rules, legal actions and count saved when you made each decision. Counted rules name both RC and TC; a threshold also names the dealer card it applies to.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| 1. Original choice recorded before action | <a href="docs/media/learning-0.12.23/sticks3/coach-check.png"><img src="docs/media/learning-0.12.23/sticks3/coach-check.png" alt="StickS3 — 1. Original choice recorded before action" width="240" /></a> | <a href="docs/media/learning-0.12.23/waveshare/coach-check.png"><img src="docs/media/learning-0.12.23/waveshare/coach-check.png" alt="Waveshare — 1. Original choice recorded before action" width="240" /></a> |
| 2. Review the saved decision after the round | <a href="docs/media/learning-0.12.23/sticks3/coach-review.png"><img src="docs/media/learning-0.12.23/sticks3/coach-review.png" alt="StickS3 — Coach review using the decision’s saved rules and count" width="240" /></a> | <a href="docs/media/learning-0.12.23/waveshare/coach-review.png"><img src="docs/media/learning-0.12.23/waveshare/coach-review.png" alt="Waveshare — Coach review using the decision’s saved rules and count" width="240" /></a> |

### Guide: learn with advice visible

Guide shows the recommended legal move, your hand and dealer context, and dealer-card rules on the table. On StickS3, specific cases come first, followed by **all others**. **Always** means every dealer upcard for the hand and legal actions currently shown. Hi-Lo rules use the current exposed-card count. Guide's default count aid is RC+TC; on StickS3 those counts sit together directly below **BET**.

In Guide, each new split-hand card stays visible for **two seconds**, including at Fast speed. **DEALING** identifies this temporary card-reveal step; the normal action advice returns afterward. BUST, DOUBLE and 21 still identify those specific cases.

Guide records decisions as assisted when advice is visible, so it is a teaching mode rather than a way to raise unassisted accuracy.

For wager practice, open **Training → Practice → Bet sizing**. Its example ramp and questions remain separate from Guide's action-and-count display.

Example: use Guide to learn how the current policy treats a soft hand, then switch to Test and hide normal count aids when you want an independent attempt.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/learning-0.12.23/sticks3/table-guide.png"><img src="docs/media/learning-0.12.23/sticks3/table-guide.png" alt="StickS3 — Current Guide showing a recommendation, explanation and counts" width="240" /></a> | <a href="docs/media/learning-0.12.23/waveshare/table-guide.png"><img src="docs/media/learning-0.12.23/waveshare/table-guide.png" alt="Waveshare — Current Guide showing a recommendation, explanation and counts" width="240" /></a> |

*Current game-rendered examples. StickS3 uses short dealer-card rules and counts directly below BET; Waveshare retains its round table layout.*

### Basic and Hi-Lo strategies

**Basic** is the rule-specific basic-strategy policy. It responds to your exposed hand, the dealer upcard, the selected supported rules, legal actions and funding.

**Hi-Lo** starts with that Basic policy and applies the named published **BJA2018 Hi-Lo index policy**. It uses only exposed-card count information. Unindexed situations keep Basic; surrender/pair priority and action legality still matter. Insurance uses the published +3 threshold and actual affordability. This is a published policy implementation, not an exact optimizer for every remaining shoe composition.

Hi-Lo card tags are:

| Exposed face | Running-count change |
|---|---:|
| 2, 3, 4, 5, 6 | +1 |
| 7, 8, 9 | 0 |
| 10, J, Q, K, A | −1 |

**RC** is the sum of these tags for exposed faces. **TC** divides RC by physical undealt decks. The policy drops the fractional part **toward zero**: +5/2 = +2.5 uses +2; −1/2 = −0.5 uses 0. Some chart zero exceptions instead use strictly positive/negative RC. StickS3 Guide shows the integer TC; other count HUDs show a decimal, which can differ from the policy index. The unseen burn consumes physical cards without adding its hidden face to RC. See [count conventions and sources](docs/count-reference.md).

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Mode and Strategy are separate selections | <a href="docs/media/screens/training.png"><img src="docs/media/screens/training.png" alt="StickS3 — Mode and Strategy are separate selections" width="240" /></a> | <a href="docs/media/screens/waveshare/training.png"><img src="docs/media/screens/waveshare/training.png" alt="Waveshare — Mode and Strategy are separate selections" width="240" /></a> |
| A drill reference explains a particular count boundary | <a href="docs/media/screens/deviation-reference-00.png"><img src="docs/media/screens/deviation-reference-00.png" alt="StickS3 — A drill reference explains a particular count boundary" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-reference-00.png"><img src="docs/media/screens/waveshare/deviation-reference-00.png" alt="Waveshare — A drill reference explains a particular count boundary" width="240" /></a> |

### Count display and assistance

**Training → Live counts** has separate **Normal play** and **Guide mode** rows. Each cycles **OFF → RC → RC + TC**. Normal play is shared by Off/Test/Coach; Guide starts RC+TC and normal starts OFF. You can change either preference without switching modes.

Assistance is sticky for the relevant decision/checkpoint. Visible Guide advice/counts, a hint, live EV, relevant count information and answer references can mark an attempt assisted. Opening strategy/EV history during an unresolved live decision also marks that decision assisted. Shoe information reveals count-related depth information. Viewing a result/reference at the same count checkpoint affects later attempts at that checkpoint; cancelling/reopening does not remove that exposure.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Count info reveals the live checkpoint reference | <a href="docs/media/screens/count-info.png"><img src="docs/media/screens/count-info.png" alt="StickS3 — Count info reveals the live checkpoint reference" width="240" /></a> | <a href="docs/media/screens/waveshare/count-info.png"><img src="docs/media/screens/waveshare/count-info.png" alt="Waveshare — Count info reveals the live checkpoint reference" width="240" /></a> |
| Relevant help is retained as ASSISTED | <a href="docs/media/screens/count-history.png"><img src="docs/media/screens/count-history.png" alt="StickS3 — Relevant help is retained as ASSISTED" width="240" /></a> | <a href="docs/media/screens/waveshare/count-history.png"><img src="docs/media/screens/waveshare/count-history.png" alt="Waveshare — Relevant help is retained as ASSISTED" width="240" /></a> |

### Accuracy and first-answer rules

**Training → Progress → Hand play → Accuracy** shows overall, hard totals, soft totals, pairs and insurance. Grey changes category; Blue returns. The display's **Correct X / Y** uses **Y = unassisted correct + unassisted errors**. Assisted attempts are a separate count, excluded from that denominator. With no unassisted answers, there is no measured unassisted accuracy yet.

The first accepted submission is retained with its original hand, rules, policy, count context, action, assistance and available EV snapshot. Invalid inputs do not consume a valid first answer. A correction, replay, mode change or later reference cannot overwrite it. Training Off does not invent graded card choices. Results and scores measure different things.

**Training → Progress → Hand play → History** shows retained choices, recommendations and assistance. **Training → Advice & EV → Hint** gives advice during a fully revealed turn in a training mode and marks that decision assisted. Tap Blue or Left to return to the parent menu. Histories retain the most recent 128 attempts per exercise. Cumulative counters include older attempts. To clear training scores, use **Training → Progress → Reset training stats**.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Unassisted accuracy and assisted totals are separate | <a href="docs/media/screens/training-stats-00.png"><img src="docs/media/screens/training-stats-00.png" alt="StickS3 — Unassisted accuracy and assisted totals are separate" width="240" /></a> | <a href="docs/media/screens/waveshare/training-stats-00.png"><img src="docs/media/screens/waveshare/training-stats-00.png" alt="Waveshare — Unassisted accuracy and assisted totals are separate" width="240" /></a> |
| Review retains the original choice and recommendation | <a href="docs/media/screens/training-review.png"><img src="docs/media/screens/training-review.png" alt="StickS3 — Review retains the original choice and recommendation" width="240" /></a> | <a href="docs/media/screens/waveshare/training-review.png"><img src="docs/media/screens/waveshare/training-review.png" alt="Waveshare — Review retains the original choice and recommendation" width="240" /></a> |

## Count practice: three separate skills

Open **Training → Practice → Counting** after the visible deal/draw sequence finishes. The questions freeze the current public checkpoint, rather than allowing the shoe to move while you answer. They do not reveal hidden faces.

| Entry | Task and scoring |
|---|---|
| Running count | Enter the RC you have kept. Exact integer match. |
| Decks left | Compare a one-deck reference stack with the remaining stack; answer in half-deck steps. Answers within **0.5 deck of the physical remainder** are accepted. |
| True count | Use your RC and the **given half-deck divisor shown on the question**, then truncate toward zero. The expected integer uses that stated divisor. |
| Show count info | Reveal current RC, decimal physical TC and exact decks left; this is assistance. |
| Count accuracy | Overall and the three individual skill totals. |
| Count history | Original answers, reference values and assisted/correct/mistake labels. |
| Return | Back to Training. |

On an answer screen, Grey decreases, Blue increases, and **both buttons submit once**. The result shows your answer and the reference; deck results show actual decks and tolerance, TC results show the conversion. Grey on the result starts another question of the same kind; Blue returns to Count practice.

The current two-button count question has no dedicated Help row. **Show count info** is available from the practice menu before starting/reopening a quiz, and its relevant assistance remains attached to that checkpoint. Holding Grey cancels to the game. A new question token after cancellation does not erase checkpoint assistance or an already recorded answer.

Example: if the question gives 2.5 decks and you have kept RC +6, enter +2 because 6/2.5 = 2.4 and the fractional part is dropped. The count HUD can show a slightly different decimal when it uses the exact physical remainder.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/screens/count-practice.png"><img src="docs/media/screens/count-practice.png" alt="StickS3 — Choose the skill to check at the frozen public checkpoint" width="240" /></a> | <a href="docs/media/screens/waveshare/count-practice.png"><img src="docs/media/screens/waveshare/count-practice.png" alt="Waveshare — Choose the skill to check at the frozen public checkpoint" width="240" /></a> |

*Choose the skill to check at the frozen public checkpoint.*

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Enter the RC you kept; both buttons submit | <a href="docs/media/screens/count-answer-running.png"><img src="docs/media/screens/count-answer-running.png" alt="StickS3 — Enter the RC you kept; both buttons submit" width="240" /></a> | <a href="docs/media/screens/waveshare/count-answer-running.png"><img src="docs/media/screens/waveshare/count-answer-running.png" alt="Waveshare — Enter the RC you kept; both buttons submit" width="240" /></a> |
| The result preserves your answer and the reference | <a href="docs/media/screens/count-result-running.png"><img src="docs/media/screens/count-result-running.png" alt="StickS3 — The result preserves your answer and the reference" width="240" /></a> | <a href="docs/media/screens/waveshare/count-result-running.png"><img src="docs/media/screens/waveshare/count-result-running.png" alt="Waveshare — The result preserves your answer and the reference" width="240" /></a> |
| Deck estimation uses its own visual question | <a href="docs/media/screens/count-answer-decks.png"><img src="docs/media/screens/count-answer-decks.png" alt="StickS3 — Deck estimation uses its own visual question" width="240" /></a> | <a href="docs/media/screens/waveshare/count-answer-decks.png"><img src="docs/media/screens/waveshare/count-answer-decks.png" alt="Waveshare — Deck estimation uses its own visual question" width="240" /></a> |
| TC conversion supplies the divisor for this question | <a href="docs/media/screens/count-answer-true-count.png"><img src="docs/media/screens/count-answer-true-count.png" alt="StickS3 — TC conversion supplies the divisor for this question" width="240" /></a> | <a href="docs/media/screens/waveshare/count-answer-true-count.png"><img src="docs/media/screens/waveshare/count-answer-true-count.png" alt="Waveshare — TC conversion supplies the divisor for this question" width="240" /></a> |

## Wager practice: example ramp arithmetic

Open **Training → Practice → Bet sizing** between rounds. This exercise is independent of the card-strategy mode and starts with **Automatic questions: OFF**. Turn them on to receive a wager exercise before deals, or choose **Practice now** for one attempt. **Manual play / no score** always remains available.

The default **EXAMPLE PRACTICE POLICY** uses the table minimum as one unit:

| Truncated TC | Example units | At a $5 minimum, before caps |
|---|---:|---:|
| 0 or below | 1 | $5 |
| 1 | 2 | $10 |
| 2 | 4 | $20 |
| 3 | 8 | $40 |
| 4 or more | 12 | $60 |

The raw amount is capped by table maximum and bankroll, then rounded down to the $5 step. If you cannot fund the minimum, the reference is **NO BET / REFILL**. This teaches the named ramp, limits and arithmetic; it is not claimed to be an optimal bankroll policy or a prediction of advantage.

On **CHOOSE PRACTICE WAGER**, use the Add/Subtract $5/$25 rows and select **Submit**. **Cannot fund minimum** submits the no-bet/refill answer. **Show example answer** reveals help and marks assistance. **Manual play / no score** bypasses grading for that deal; **Cancel checkpoint** leaves the exercise.

The result freezes your first submitted amount and the reference, including count band and caps. Blue **plays your chosen wager**, even if it was the wrong exercise answer; it does not silently substitute the reference. For a submitted no-bet answer, Blue offers the refill path. Grey opens result options: play/refill, edit manual wager, another checkpoint, practice menu or reference. A changed bankroll/rule/shoe checkpoint invalidates an old offer instead of applying it to a new context.

**Wager accuracy** has overall, TC≤0, TC1, TC2, TC3, TC4+ and refill categories. **Wager history** preserves the submitted amount and original example evidence. **Example unit ramp** lets you cycle each band's units among 1/2/4/8/12 between rounds. Edited ramps remain examples, and their original values are frozen with each attempt. Manual/no-score bets do not become correct or incorrect exercise answers.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Choose a practice wager before submitting | <a href="docs/media/screens/wager-answer.png"><img src="docs/media/screens/wager-answer.png" alt="StickS3 — Choose a practice wager before submitting" width="240" /></a> | <a href="docs/media/screens/waveshare/wager-answer.png"><img src="docs/media/screens/waveshare/wager-answer.png" alt="Waveshare — Choose a practice wager before submitting" width="240" /></a> |
| Show example answer is explicit assistance | <a href="docs/media/screens/wager-help.png"><img src="docs/media/screens/wager-help.png" alt="StickS3 — Show example answer is explicit assistance" width="240" /></a> | <a href="docs/media/screens/waveshare/wager-help.png"><img src="docs/media/screens/waveshare/wager-help.png" alt="Waveshare — Show example answer is explicit assistance" width="240" /></a> |
| The original submitted wager remains recorded | <a href="docs/media/screens/wager-result-mistake.png"><img src="docs/media/screens/wager-result-mistake.png" alt="StickS3 — The original submitted wager remains recorded" width="240" /></a> | <a href="docs/media/screens/waveshare/wager-result-mistake.png"><img src="docs/media/screens/waveshare/wager-result-mistake.png" alt="Waveshare — The original submitted wager remains recorded" width="240" /></a> |
| Play chosen wager uses that submitted amount | <a href="docs/media/screens/wager-played-choice.png"><img src="docs/media/screens/wager-played-choice.png" alt="StickS3 — Play chosen wager uses that submitted amount" width="240" /></a> | <a href="docs/media/screens/waveshare/wager-played-choice.png"><img src="docs/media/screens/waveshare/wager-played-choice.png" alt="Waveshare — Play chosen wager uses that submitted amount" width="240" /></a> |

## Deviation drills: focused synthetic decisions

Open **Training → Practice → Deviations**. These are synthetic practice questions with an independent generator. They do not draw from or advance the live shoe. They always teach the named Hi-Lo index policy, even if live play is set to Basic or Off.

| Entry | Purpose |
|---|---|
| New question | Start a fresh original drill. |
| Target | Select one of 31 index targets or Mixed targets. |
| Boundary mix | Cycle MIXED, BELOW, AT or ABOVE a target boundary. |
| Rules | Cycle the supported practice profile independently of the live table. |
| Drill accuracy | Overall first/replay totals and individual target totals. |
| Replay missed | Replay a retained unassisted mistake; original accuracy is preserved. |
| Review attempts | Inspect retained original evidence. |
| Policy / original rules | Explain the named policy, conventions and fixed rule assumptions. |
| Return | Back to Training. |

The question shows your cards, dealer upcard, compact rule header and given RC/TC. Grey cycles legal action choices and **Original rules / count**, **Show reference (assisted)** and cancel options; Blue selects. Both-button submission is not used here. The three original-context pages supply fixed rules, count/divisor and funding/origin; given context is part of the question and is not itself help. Explicit reference viewing before answering marks the attempt assisted.

The reference compares Basic and policy actions, threshold direction, and legality/funding fallback. Results show your answer, the reference, threshold and original count. Grey starts another question; Blue returns to the drill menu. Review history has six pages per attempt: result, threshold reference, Basic/fallback, rules, count and funding/provenance. Replay counters are separate, so repeated practice cannot improve the original first-attempt record. Unsupported target/profile combinations are unavailable rather than replaced with a misleading question. Details: [deviation practice](docs/deviation-drills.md).

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Choose a legal move for the synthetic situation | <a href="docs/media/screens/deviation-question.png"><img src="docs/media/screens/deviation-question.png" alt="StickS3 — Choose a legal move for the synthetic situation" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-question.png"><img src="docs/media/screens/waveshare/deviation-question.png" alt="Waveshare — Choose a legal move for the synthetic situation" width="240" /></a> |
| Inspect the original context independently of the live shoe | <a href="docs/media/screens/deviation-context-00.png"><img src="docs/media/screens/deviation-context-00.png" alt="StickS3 — Inspect the original context independently of the live shoe" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-context-00.png"><img src="docs/media/screens/waveshare/deviation-context-00.png" alt="Waveshare — Inspect the original context independently of the live shoe" width="240" /></a> |
| Review the submitted choice and recommendation | <a href="docs/media/screens/deviation-result.png"><img src="docs/media/screens/deviation-result.png" alt="StickS3 — Review the submitted choice and recommendation" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-result.png"><img src="docs/media/screens/waveshare/deviation-result.png" alt="Waveshare — Review the submitted choice and recommendation" width="240" /></a> |
| Open the named index explanation | <a href="docs/media/screens/deviation-reference-00.png"><img src="docs/media/screens/deviation-reference-00.png" alt="StickS3 — Open the named index explanation" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-reference-00.png"><img src="docs/media/screens/waveshare/deviation-reference-00.png" alt="Waveshare — Open the named index explanation" width="240" /></a> |

<details>
<summary>See missed-question replay and its separate totals</summary>


| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Choose a retained missed drill | <a href="docs/media/screens/deviation-replay.png"><img src="docs/media/screens/deviation-replay.png" alt="StickS3 — Choose a retained missed drill" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-replay.png"><img src="docs/media/screens/waveshare/deviation-replay.png" alt="Waveshare — Choose a retained missed drill" width="240" /></a> |
| Replay totals stay separate from original attempts | <a href="docs/media/screens/deviation-replay-stats.png"><img src="docs/media/screens/deviation-replay-stats.png" alt="StickS3 — Replay totals stay separate from original attempts" width="240" /></a> | <a href="docs/media/screens/waveshare/deviation-replay-stats.png"><img src="docs/media/screens/waveshare/deviation-replay-stats.png" alt="Waveshare — Replay totals stay separate from original attempts" width="240" /></a> |

</details>

## Action EV and EV review

**Training → Advice & EV → Action EV** is available during a fully revealed player/insurance decision. It lists legal actions; Grey advances actions and Blue returns. Opening it reveals a current-decision aid. **EV review** browses frozen snapshots from recorded decisions; Grey advances history.

The screen's **Infinite-deck replacement** model estimates expected **net** return per original wager, including its stated action/funding assumptions. It also converts units to an expected chip amount using that original wager. A value of −0.10 units at $5 means an average modeled net of −$0.50 for that action, not a guaranteed loss of fifty cents on this hand. Higher net EV is better within this model, even when all available values are negative.

EV does not inspect future order, the hidden dealer hole or an exact remaining-shoe composition. It does not turn a Hi-Lo count into composition-dependent EV. Some split values are unavailable or partial, and are labeled rather than filled with zero. A policy recommendation and the replacement model may differ because they answer different questions. EV snapshots are captured silently for eligible graded decisions; **viewing** an aid, rather than silent capture, is what marks assistance.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Live Action EV labels the replacement model | <a href="docs/media/screens/action-ev-00.png"><img src="docs/media/screens/action-ev-00.png" alt="StickS3 — Live Action EV labels the replacement model" width="240" /></a> | <a href="docs/media/screens/waveshare/action-ev-00.png"><img src="docs/media/screens/waveshare/action-ev-00.png" alt="Waveshare — Live Action EV labels the replacement model" width="240" /></a> |
| EV review keeps the original snapshot and choice | <a href="docs/media/screens/ev-review.png"><img src="docs/media/screens/ev-review.png" alt="StickS3 — EV review keeps the original snapshot and choice" width="240" /></a> | <a href="docs/media/screens/waveshare/ev-review.png"><img src="docs/media/screens/waveshare/ev-review.png" alt="Waveshare — EV review keeps the original snapshot and choice" width="240" /></a> |

## Table setup, shoe and manual money controls

### Manual wagers and virtual funding

**Select wager** offers one, two, five and twenty table-minimum units, capped at the maximum, plus Custom wager and Return. The default $5 table keeps $5/$10/$25/$100. Custom wager adds or subtracts one or five minimum units before accepting. The engine still enforces legal limits and available chips. At a single-hand result, Grey opens wager selection; at split results, Grey reviews each hand. Blue deals with the selected amount. The displayed **BET** includes a double. Each split-hand draw stays visible for at least 0.9 seconds in Fast or 1.2 seconds in Normal before play moves on. Ordinary hands show one result; only splits add a combined **ROUND** total. An insured single hand shows combined **NET** with its separate **INS** contribution.

**Session → Bankroll** offers **Add $1000**, **Add $10,000** and **Add $100,000** between rounds. If there are too few chips for play, the refill screen still offers $1,000. Funding is recorded separately from gambling net: a $1,000 deposit is not a $1,000 win.

**Session → New session** asks before starting at $1,000 with a fresh shoe and clearing session reports. It keeps the current table/seating, preferences and lifetime training scores. **Training → Progress → Reset training stats** separately clears hand/count/bet/deviation scores and learning histories, keeping the current bankroll, table, preferences and financial session reports. Both default to **Cancel**, work between rounds, and are different from one another. There is no cash-out/“Color up & leave” step in the normal menu.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Choose a manual wager between rounds | <a href="docs/media/screens/wager.png"><img src="docs/media/screens/wager.png" alt="StickS3 — Choose a manual wager between rounds" width="240" /></a> | <a href="docs/media/screens/waveshare/wager.png"><img src="docs/media/screens/waveshare/wager.png" alt="Waveshare — Choose a manual wager between rounds" width="240" /></a> |
| Custom wager edits the amount before accepting | <a href="docs/media/screens/amount-edited.png"><img src="docs/media/screens/amount-edited.png" alt="StickS3 — Custom wager edits the amount before accepting" width="240" /></a> | <a href="docs/media/screens/waveshare/amount-edited.png"><img src="docs/media/screens/waveshare/amount-edited.png" alt="Waveshare — Custom wager edits the amount before accepting" width="240" /></a> |

<details>
<summary>See the funding and session-completion screens</summary>


| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Add virtual chips when needed | <a href="docs/media/screens/refill.png"><img src="docs/media/screens/refill.png" alt="StickS3 — Add virtual chips when needed" width="240" /></a> | <a href="docs/media/screens/waveshare/refill.png"><img src="docs/media/screens/waveshare/refill.png" alt="Waveshare — Add $1000 selected in the Bankroll menu" width="240" /></a> |
| Finish the session and choose whether to start again | <a href="docs/media/screens/summary.png"><img src="docs/media/screens/summary.png" alt="StickS3 — Finish the session and choose whether to start again" width="240" /></a> | <a href="docs/media/menus/round/new-session-confirm.png"><img src="docs/media/menus/round/new-session-confirm.png" alt="Waveshare — Confirm a new session" width="240" /></a> |

</details>

### Table profile and rules

Open **Table → Table setup** between rounds. Choose a preset, edit minimum/maximum in $5 steps, choose dealer cut depth, then **Apply profile**. Pending edits do not silently change the active rules before application. Presets are:

| Menu preset | Difference from the default |
|---|---|
| H17 / DAS / LS / 3:2 | Default. Dealer hits soft 17, double after split, late surrender, 3:2. |
| S17 / DAS / LS / 3:2 | Dealer stands on soft 17. |
| H17 / DAS / no surrender | No surrender. |
| H17 / no DAS / LS / 3:2 | No doubling after a split. |
| H17 / DAS / LS / 6:5 | Natural blackjack pays 6:5. |
| Six-deck high limit / H17 | $100 minimum, $10,000 maximum, 3:2, DAS, late surrender, 75% marker. |
| Six-deck high limit / S17 | Same high-limit example; dealer stands on soft 17. |

The first five rule presets keep your deck count, limits and marker. The two high-limit examples set six decks, their stated limits and marker; they add no money automatically. [High-limit setup and verified video details](docs/table-and-bankroll.md#private-and-high-limit-tables).

| StickS3 high-limit setup | Waveshare high-limit setup |
| :---: | :---: |
| <img src="docs/media/reference/high-limit-profile-sticks3.png" alt="Stick pending six-deck $100 to $10000 table" width="240"> | <img src="docs/media/reference/high-limit-profile-waveshare.png" alt="Round pending six-deck $100 to $10000 table" width="240"> |

On the opening **Cut the Shoe** screen, hold **Blue** on StickS3 or **Left** on Waveshare. Tap Grey or Right to cycle **1**, **6**, or **8** decks and tap Blue or Left to confirm. The game returns to the cut screen so you can make the cut. The [full chart gallery](docs/full-strategy-charts.md) shows each rules and deck combination.

The presets provide generic practice conditions. They use US hole-card/peek rules, any-two-card doubling, up to four hands, one-card split aces and no resplitting aces. Unsupported variations such as European no-hole-card, early surrender and side bets are not configurable. See [complete table conditions](docs/TABLE_RULES.md).

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Edit the pending table profile | <a href="docs/media/screens/profile.png"><img src="docs/media/screens/profile.png" alt="StickS3 — Edit the pending table profile" width="240" /></a> | <a href="docs/media/screens/waveshare/profile.png"><img src="docs/media/screens/waveshare/profile.png" alt="Waveshare — Edit the pending table profile" width="240" /></a> |
| Choose one of the supported generic presets | <a href="docs/media/screens/profile-preset.png"><img src="docs/media/screens/profile-preset.png" alt="StickS3 — Choose one of the supported generic presets" width="240" /></a> | <a href="docs/media/screens/waveshare/profile-preset.png"><img src="docs/media/screens/waveshare/profile-preset.png" alt="Waveshare — Choose one of the supported generic presets" width="240" /></a> |

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/screens/rules-00.png"><img src="docs/media/screens/rules-00.png" alt="StickS3 — Table rules displays the active conditions rather than silently assuming a casino preset" width="240" /></a> | <a href="docs/media/screens/waveshare/rules-00.png"><img src="docs/media/screens/waveshare/rules-00.png" alt="Waveshare — Table rules displays the active conditions rather than silently assuming a casino preset" width="240" /></a> |

*Table rules displays the active conditions rather than silently assuming a casino preset.*

### Player cut, dealer marker and shoe information

The movable **player cut** rotates the shuffled stack. A six- or eight-deck cut leaves at least 52 cards on either side. A one-deck cut leaves at least 10. The separate **dealer marker** tells the game when to shuffle after a finished round. The six- and eight-deck setting defaults to 75%. One-deck play is solo and caps the marker at 20 of 52 cards to keep a full round’s reserve. In one-deck play, Guide uses the one-deck basic chart and you can still track running and true count.

The **SHOE IS READY** notice follows a cut and an unseen burn. **Shoe information** reports the shoe number, physical dealt/remaining count, marker and shuffle state. Its information can assist count/deck exercises and a live decision.

If a very deep round exhausts undealt cards, the documented simulation procedure shuffles only discarded cards, keeps held cards excluded, burns one unseen card and starts a new count epoch. The active round finishes, then a full shuffle follows. It does not quietly recycle held cards. See [shoe procedure](docs/extra-seats-engine.md).

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Moving the player cut changes its position | <a href="docs/media/screens/cut-moved.png"><img src="docs/media/screens/cut-moved.png" alt="StickS3 — Moving the player cut changes its position" width="240" /></a> | <a href="docs/media/screens/waveshare/cut-moved.png"><img src="docs/media/screens/waveshare/cut-moved.png" alt="Waveshare — Moving the player cut changes its position" width="240" /></a> |
| Dealer marker depth is a separate setting | <a href="docs/media/screens/profile-depth.png"><img src="docs/media/screens/profile-depth.png" alt="StickS3 — Dealer marker depth is a separate setting" width="240" /></a> | <a href="docs/media/screens/waveshare/profile-depth.png"><img src="docs/media/screens/waveshare/profile-depth.png" alt="Waveshare — Dealer marker depth is a separate setting" width="240" /></a> |

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/screens/shoe-info.png"><img src="docs/media/screens/shoe-info.png" alt="StickS3 — Shoe information reveals depth and shuffle information and therefore counts as an aid" width="240" /></a> | <a href="docs/media/screens/waveshare/shoe-info.png"><img src="docs/media/screens/waveshare/shoe-info.png" alt="Waveshare — Shoe information reveals depth and shuffle information and therefore counts as an aid" width="240" /></a> |

*Shoe information reveals depth and shuffle information and therefore counts as an aid.*

### Optional tablemates and card reviews

**Table → Table setup → Other seats / your place** opens **TABLE SEATING**. Select 0–6 other seats, choose your place in the deal order, then **Apply seating / fresh shoe** between rounds. These virtual players use Basic strategy and flat minimum wagers; their chip ledgers are independent of yours. Zero extras keeps the shortest single-player flow.

Initial faces and later draws are presented before a dependent player decision/count question. The tablemate-turn display names seat/hand; it does not add a computed total to do your counting for you. **Review table cards** browses exposed hands across seats, including split hands and the exposed dealer cards. **Review cards** on the single-player path browses player/dealer groups, four cards per page. Grey advances; Blue returns. Reviews do not reveal a hidden hole or future cards.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/tablemates.gif"><img src="docs/media/tablemates.gif" alt="StickS3 — Other seats and their exposed cards are presented by the actual game" width="240" /></a> | <a href="docs/media/screens/waveshare/tablemates.gif"><img src="docs/media/screens/waveshare/tablemates.gif" alt="Waveshare — Other seats and their exposed cards are presented by the actual game" width="240" /></a> |

*Other seats and their exposed cards are presented by the actual game.*

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Choose other seats and the controlled player position | <a href="docs/media/screens/table-seats.png"><img src="docs/media/screens/table-seats.png" alt="StickS3 — Choose other seats and the controlled player position" width="240" /></a> | <a href="docs/media/screens/waveshare/table-seats.png"><img src="docs/media/screens/waveshare/table-seats.png" alt="Waveshare — Choose other seats and the controlled player position" width="240" /></a> |
| Review exposed hands across the table | <a href="docs/media/screens/seat-cards.png"><img src="docs/media/screens/seat-cards.png" alt="StickS3 — Review exposed hands across the table" width="240" /></a> | <a href="docs/media/screens/waveshare/seat-cards.png"><img src="docs/media/screens/waveshare/seat-cards.png" alt="Waveshare — Review exposed hands across the table" width="240" /></a> |

## Session totals and analysis

**Session → Overview** shows current bankroll, rounds and net, with more totals on the next page. **Reports** opens session analysis. **Bankroll → Balance details** shows chips/deposits/cashouts/net, then win/loss/push/round counts and committed stakes. The Bankroll menu's three deposit choices add virtual funds separately from gambling winnings. New session and Reset training stats have their own confirmations.

**Session analysis** describes the controlled player's settled rounds and first answers in the current session. It does not simulate future profit. Grey changes pages/categories/history inside a report; Blue returns to analysis.

| Analysis entry | What the pages mean |
|---|---|
| Session statistics | Summary money and stakes; round wins/losses/pushes and best/worst outcomes; observed mean/sample SD/streaks; a labeled IID-normal reference when enough observations exist. |
| Net history | Cumulative settled gambling net, excluding deposits and cashouts. |
| Round records | Recent immutable base wager, total stake/return and net/bankroll evidence. Double, split and insurance funding is included in round stake. |
| Decision accuracy | Session-only live hard/soft/pair/insurance scores plus separate wager categories. Synthetic drills have their own totals. |
| Decision EV | Frozen replacement-model differences for eligible **Basic-policy** first answers, separating assisted/unassisted samples and listing skips/unavailable evidence. |
| Decision history | Original live decision evidence, policy, count, chosen/best action, assistance and available model comparison. Corrections do not rewrite it. |
| About these reports | Scope of money, policy grades, model comparisons and descriptive uncertainty. |
| Back | Back to Session totals. |

A new session clears session reports, not lifetime trainer counters. Recent round/first-answer rings retain 128 entries; cumulative session aggregates continue past those rings. Tablemates' chips and deposits/cashouts do not inflate gambling net. Negative realized net/mean is red, positive is green, zero is gold.

The displayed normal-reference band is available from 30 settled observations and is explicitly descriptive. It is not a confidence interval establishing blackjack advantage, a risk-of-ruin forecast or proof of independence. Finite-shoe rounds and changing wager sizes are dependent. Hi-Lo choices are excluded from the Basic EV aggregate: a correct count index must not be called an error merely because the separate replacement model values it differently. Partial/missing snapshots remain unavailable. If a money-ledger consistency check fails, prior analysis is labeled partial/stopped rather than inventing more report data. See [analysis definitions](docs/SESSION_ANALYSIS.md).

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Session totals is the entry point for reports | <a href="docs/media/screens/session.png"><img src="docs/media/screens/session.png" alt="StickS3 — Session totals is the entry point for reports" width="240" /></a> | <a href="docs/media/screens/waveshare/session.png"><img src="docs/media/screens/waveshare/session.png" alt="Waveshare — Session totals is the entry point for reports" width="240" /></a> |
| Funding and gambling net remain distinct | <a href="docs/media/screens/bankroll-00.png"><img src="docs/media/screens/bankroll-00.png" alt="StickS3 — Funding and gambling net remain distinct" width="240" /></a> | <a href="docs/media/screens/waveshare/bankroll-00.png"><img src="docs/media/screens/waveshare/bankroll-00.png" alt="Waveshare — Funding and gambling net remain distinct" width="240" /></a> |
| Inspect settled session totals | <a href="docs/media/screens/analysis-summary-00.png"><img src="docs/media/screens/analysis-summary-00.png" alt="StickS3 — Inspect settled session totals" width="240" /></a> | <a href="docs/media/screens/waveshare/analysis-summary-00.png"><img src="docs/media/screens/waveshare/analysis-summary-00.png" alt="Waveshare — Inspect settled session totals" width="240" /></a> |
| View cumulative settled net | <a href="docs/media/screens/analysis-graph-00.png"><img src="docs/media/screens/analysis-graph-00.png" alt="StickS3 — View cumulative settled net" width="240" /></a> | <a href="docs/media/screens/waveshare/analysis-graph-00.png"><img src="docs/media/screens/waveshare/analysis-graph-00.png" alt="Waveshare — View cumulative settled net" width="240" /></a> |
| Session first-answer accuracy has its own pages | <a href="docs/media/screens/analysis-accuracy-00.png"><img src="docs/media/screens/analysis-accuracy-00.png" alt="StickS3 — Session first-answer accuracy has its own pages" width="240" /></a> | <a href="docs/media/screens/waveshare/analysis-accuracy-00.png"><img src="docs/media/screens/waveshare/analysis-accuracy-00.png" alt="Waveshare — Session first-answer accuracy has its own pages" width="240" /></a> |
| Hi-Lo choices are excluded from Basic model comparisons | <a href="docs/media/screens/analysis-costs-hilo-unavailable.png"><img src="docs/media/screens/analysis-costs-hilo-unavailable.png" alt="StickS3 — Hi-Lo choices are excluded from Basic model comparisons" width="240" /></a> | <a href="docs/media/screens/waveshare/analysis-costs-hilo-unavailable.png"><img src="docs/media/screens/waveshare/analysis-costs-hilo-unavailable.png" alt="Waveshare — Hi-Lo choices are excluded from Basic model comparisons" width="240" /></a> |

<details>
<summary>See the retained round and decision records</summary>


| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Review individual settled rounds | <a href="docs/media/screens/analysis-rounds-00.png"><img src="docs/media/screens/analysis-rounds-00.png" alt="StickS3 — Review individual settled rounds" width="240" /></a> | <a href="docs/media/screens/waveshare/analysis-rounds-00.png"><img src="docs/media/screens/waveshare/analysis-rounds-00.png" alt="Waveshare — Review individual settled rounds" width="240" /></a> |
| Review original decision evidence | <a href="docs/media/screens/analysis-decisions-00.png"><img src="docs/media/screens/analysis-decisions-00.png" alt="StickS3 — Review original decision evidence" width="240" /></a> | <a href="docs/media/screens/waveshare/analysis-decisions-00.png"><img src="docs/media/screens/waveshare/analysis-decisions-00.png" alt="Waveshare — Review original decision evidence" width="240" /></a> |

</details>

<a id="settings-sound-display-speed-and-count-aids"></a>

<a id="long-run-bankroll"></a>

### Expected results

Open **Charts & guide → Expected results** for a **100-round example starting with $1,000**. Gold shows the average ending balance; blue dashes show the median. The shaded bands show how widely the simulated sessions differ. These are recorded examples, separate from your playing balance.

**Grey/Right** shows the next graph. **Blue/Left** opens **Suggested setups**: 100, 1,000 or 10,000 rounds starting with $1,000, a $1,000 versus $10,000 bankroll comparison, custom inputs and useful explanations. Opening Setup keeps the current graph; **Back** returns to it. Each choice states its round limit and starting money.

**Useful info → Bankroll & risk** opens a six-page visual lesson on risk, average and median. Grey/Right advances; Blue/Left opens Setup. Its explicitly labelled long-run example explains why a **$2.50 median finish** can coexist with a **$4,195.33 average finish** after up to 100,000 rounds. These figures are money left, including the start. [See all six pages](docs/bankroll-risk.md)

Hold **Blue/Left** for the deeper chart menu. **Understand results** opens the selected study’s numerical summary. **Compare & simulate** provides plan comparisons and all 675 catalog examples; **Explore graph** provides zoom, scales, outcome bands and stored-round inspection. In explicit **POINTS** or **YOUR RUN** mode, taps move to the next or previous stored round. [Detailed controls and assumptions](docs/long-run-ev-guide.md)

**Edit your simulation** accepts rounds, bankroll, wagers, rules, repeats and seed. Editing the draft keeps the existing results; **Run simulation** computes a new cohort. Opening a recorded example while a custom run is active asks whether to keep that run first. The [matched bankroll graphs](docs/bankroll-comparison.md) show gain/loss; ordinary examples and the lesson show ending balances.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| 100 rounds / $1,000 start | <a href="docs/media/reference/suggested-opening-sticks3.png"><img src="docs/media/reference/suggested-opening-sticks3.png" alt="StickS3 100-round example with next graph and Setup controls" width="320" /></a> | <a href="docs/media/reference/suggested-opening-waveshare.png"><img src="docs/media/reference/suggested-opening-waveshare.png" alt="Waveshare 100-round example with next graph and Setup controls" width="320" /></a> |
| Suggested setups | <a href="docs/media/reference/suggested-setups-sticks3.png"><img src="docs/media/reference/suggested-setups-sticks3.png" alt="StickS3 suggested session lengths and bankroll comparison" width="320" /></a> | <a href="docs/media/reference/suggested-setups-waveshare.png"><img src="docs/media/reference/suggested-setups-waveshare.png" alt="Waveshare suggested session lengths and bankroll comparison" width="320" /></a> |

## Settings: sound, display and speed

Settings contains **Display, Sound, Speed and Back** on both devices. Funding is under Session → Bankroll. Live-count preferences are under Training → Live counts.

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/menus/stick/settings.png"><img src="docs/media/menus/stick/settings.png" alt="StickS3 — Settings groups Display, Sound and Speed before the less frequently changed options" width="240" /></a> | <a href="docs/media/menus/round/settings.png"><img src="docs/media/menus/round/settings.png" alt="Waveshare — Settings groups Display, Sound and Speed before the less frequently changed options" width="240" /></a> |

*Settings groups Display, Sound and Speed before the less frequently changed options.*

### Sound

**Sound** has **Master sound, Volume, Categories, Test sounds and Back**. Categories contains Menus/Cards/Results switches; Test sounds contains Deal/Win/Menu auditions. Master mute retains volume/category choices and also silences tests. Volume 0 is silent even with master on. Category toggles independently enable navigation/manual-chip sounds, deal/flip/shuffle sounds, and result/award sounds.

In **Volume**, Grey lowers and Blue raises. Steps are one percentage point through 0–10%, then multiples of 5 up to 100%. Both ends clamp. Hold Blue auditions a deal at that level; hold Grey returns to the game. Named tests and the editor audition intentionally bypass category toggles so you can hear a category you disabled, but respect master mute and zero volume. They never turn sound on automatically and do not reveal a training answer. New installs default 20%.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Master and category switches | <a href="docs/media/menus/stick/sound.png"><img src="docs/media/menus/stick/sound.png" alt="StickS3 — Master and category switches" width="240" /></a> | <a href="docs/media/menus/round/sound.png"><img src="docs/media/menus/round/sound.png" alt="Waveshare — Master and category switches" width="240" /></a> |
| Percentage volume with fine quiet steps | <a href="docs/media/screens/audio-volume.png"><img src="docs/media/screens/audio-volume.png" alt="StickS3 — Percentage volume with fine quiet steps" width="240" /></a> | <a href="docs/media/screens/waveshare/audio-volume.png"><img src="docs/media/screens/waveshare/audio-volume.png" alt="Waveshare — Percentage volume with fine quiet steps" width="240" /></a> |

| M5Stack StickS3 | Waveshare AMOLED 1.75C |
| :---: | :---: |
| <a href="docs/media/menus/stick/test-sounds.png"><img src="docs/media/menus/stick/test-sounds.png" alt="StickS3 — Named deal, win and menu tests are available without changing training mode" width="240" /></a> | <a href="docs/media/menus/round/test-sounds.png"><img src="docs/media/menus/round/test-sounds.png" alt="Waveshare — Named deal, win and menu tests are available without changing training mode" width="240" /></a> |

*Named deal, win and menu tests are available without changing training mode.*

### Display

Open **Settings → Display → Colors** to preview the table background and card back together. Tap **Grey** on StickS3 or **Right** on Waveshare to move between Background, Card back and Back. Tap **Blue** or **Left** to cycle the highlighted choice. Both choices update live and last until restart on the devices.

**Table backgrounds**

| Device | Black | Blue | Green | Red |
| --- | :---: | :---: | :---: | :---: |
| StickS3 | <a href="docs/media/colors/stick-background-black.png"><img src="docs/media/colors/stick-background-black.png" alt="StickS3 Black background preview" width="132" /></a> | <a href="docs/media/colors/stick-background-blue.png"><img src="docs/media/colors/stick-background-blue.png" alt="StickS3 Blue background preview" width="132" /></a> | <a href="docs/media/colors/stick-background-green.png"><img src="docs/media/colors/stick-background-green.png" alt="StickS3 Green background preview" width="132" /></a> | <a href="docs/media/colors/stick-background-red.png"><img src="docs/media/colors/stick-background-red.png" alt="StickS3 Red background preview" width="132" /></a> |
| Waveshare | <a href="docs/media/colors/waveshare-background-black.png"><img src="docs/media/colors/waveshare-background-black.png" alt="Waveshare Black background preview" width="132" /></a> | <a href="docs/media/colors/waveshare-background-blue.png"><img src="docs/media/colors/waveshare-background-blue.png" alt="Waveshare Blue background preview" width="132" /></a> | <a href="docs/media/colors/waveshare-background-green.png"><img src="docs/media/colors/waveshare-background-green.png" alt="Waveshare Green background preview" width="132" /></a> | <a href="docs/media/colors/waveshare-background-red.png"><img src="docs/media/colors/waveshare-background-red.png" alt="Waveshare Red background preview" width="132" /></a> |

**Card backs**

| Device | Gold | Red | Blue | Charcoal |
| --- | :---: | :---: | :---: | :---: |
| StickS3 | <a href="docs/media/colors/stick-card-back-gold.png"><img src="docs/media/colors/stick-card-back-gold.png" alt="StickS3 Gold card back preview" width="132" /></a> | <a href="docs/media/colors/stick-card-back-red.png"><img src="docs/media/colors/stick-card-back-red.png" alt="StickS3 Red card back preview" width="132" /></a> | <a href="docs/media/colors/stick-card-back-blue.png"><img src="docs/media/colors/stick-card-back-blue.png" alt="StickS3 Blue card back preview" width="132" /></a> | <a href="docs/media/colors/stick-card-back-charcoal.png"><img src="docs/media/colors/stick-card-back-charcoal.png" alt="StickS3 Charcoal card back preview" width="132" /></a> |
| Waveshare | <a href="docs/media/colors/waveshare-card-back-gold.png"><img src="docs/media/colors/waveshare-card-back-gold.png" alt="Waveshare Gold card back preview" width="132" /></a> | <a href="docs/media/colors/waveshare-card-back-red.png"><img src="docs/media/colors/waveshare-card-back-red.png" alt="Waveshare Red card back preview" width="132" /></a> | <a href="docs/media/colors/waveshare-card-back-blue.png"><img src="docs/media/colors/waveshare-card-back-blue.png" alt="Waveshare Blue card back preview" width="132" /></a> | <a href="docs/media/colors/waveshare-card-back-charcoal.png"><img src="docs/media/colors/waveshare-card-back-charcoal.png" alt="Waveshare Charcoal card back preview" width="132" /></a> |

In **Brightness**, Grey/Right lowers and Blue/Left raises the level by about 5 percentage points. The range runs from about 8% to 100%. Hold Grey/Right to return to the game. **Screen** rotates the display 180°.

### StickS3 startup colors

The StickS3 rolls a fresh felt and card-back pairing on each boot.

**75%** for blue felt and blue backs.

[![In-game preview of blue felt and blue card backs](docs/media/colors/startup-blue-on-blue.png)](docs/media/colors/startup-blue-on-blue.png)

**21%** split evenly across black felt with charcoal backs, red felt with red backs, and green felt with gold backs.

[![In-game previews of the three featured felt and card-back pairs](docs/media/colors/startup-three-featured-pairs.png)](docs/media/colors/startup-three-featured-pairs.png)

**3.6%** split evenly across the 12 other standard pairs.

[![In-game previews of all 12 other standard felt and card-back pairs](docs/media/colors/startup-other-standard-pairs.png)](docs/media/colors/startup-other-standard-pairs.png)

**0.4%** for a mystery color combination.

### Speed

**Speed** toggles only **Fast** or **Normal**. Fast is the new-install default and shortens automatic dealing/dealer/tablemate delays. It preserves the complete visible-card sequence and a minimum readable dwell. Reviews and count questions remain untimed, and hold thresholds are unchanged. Choose Normal if you want more time to watch each automatic stage. Sound/display controls do not change a grade.

| Screen | M5Stack StickS3 | Waveshare AMOLED 1.75C |
| --- | :---: | :---: |
| Fast is the new-install default | <a href="docs/media/menus/stick/settings.png"><img src="docs/media/menus/stick/settings.png" alt="StickS3 — Fast is the new-install default" width="240" /></a> | <a href="docs/media/menus/round/settings.png"><img src="docs/media/menus/round/settings.png" alt="Waveshare — Fast is the new-install default" width="240" /></a> |
| Normal remains selectable for slower automatic stages | <a href="docs/media/screens/settings-normal-speed.png"><img src="docs/media/screens/settings-normal-speed.png" alt="StickS3 — Normal remains selectable for slower automatic stages" width="240" /></a> | <a href="docs/media/screens/waveshare/settings-normal-speed.png"><img src="docs/media/screens/waveshare/settings-normal-speed.png" alt="Waveshare — Normal remains selectable for slower automatic stages" width="240" /></a> |

### Count preferences

**Training → Live counts** edits the two independent count preferences. [Detailed settings reference](docs/SETTINGS.md).

## Save and resume

**StickS3 and Waveshare** use a fresh session and device defaults at every boot. Sound, colors, rule changes and training scores are kept in RAM for that session. Earlier firmware's saved records are left on flash for rollback.

**Browser** preferences and scores stay in local site storage. Settings → Save/resume optionally offers a compatible checkpoint on the next visit when one is available. Select Resume to restore the table, exercise and session in progress.

### Storage errors and UNSAVED

The browser offers Retry or Start fresh without saving when saved data cannot be read or verified. [Resume and recovery details](docs/RESUME.md).

## Three suggested training paths

1. **Check the app's policy:** finish a hand, select Basic or Hi-Lo under Training → Strategy, then use Guide to inspect recommendations. This selects a grading policy, not a count-display preference.
2. **Measure independent decisions:** choose Test and keep normal count display OFF. Play without Hint/EV, then inspect Round review. A losing correct action remains correct; a winning policy mistake remains an error.
3. **Separate counting skills:** use Normal speed if wanted and maintain RC through visible faces. Check Running count, then Decks left, then True count. Use Deviation drills for individual policy boundaries and Wager practice for the example ramp. Help is tracked separately from independent accuracy.

## Trainer glossary

| Term | Meaning here |
|---|---|
| RC / TC | Exposed-card running count / count per physical undealt deck. |
| Index / deviation | A named published count boundary that can change the Basic recommendation. |
| Truncate toward zero | Drop fractional digits: −2.8 becomes −2, not −3. |
| Policy | The selected Basic or named Hi-Lo recommendation/grading rules, distinct from an EV model. |
| Count HUD | Optional on-table RC or RC+TC display; separate from policy selection. |
| Checkpoint / token | A fixed exercise context / its one-use question identity; reopening cannot erase help or first answers. |
| Assisted | An attempt exposed to relevant advice/count/reference aids; tracked separately from unassisted accuracy. |
| First answer | The original accepted choice and evidence, retained through corrections/replays. |
| EV / unit | Expected net under a specified model / a multiple of original wager in EV, or table minimum in wager practice. |
| Replacement model | A model using the same card distribution for each draw, rather than the exact live remaining composition. |
| SD / drawdown | Observed result dispersion / fall from a previous cumulative-net peak. |
| Public save / private resume | Preferences and lifetime progress / the optional complete bound live-session checkpoint. |

For screen-by-screen pictures, see [Screen guide](docs/SCREEN_GUIDE.md). For primary chart provenance and technical assumptions, see [strategy sources](docs/strategy-sources.md), [count reference](docs/count-reference.md), [table conditions](docs/TABLE_RULES.md) and [session analysis](docs/SESSION_ANALYSIS.md). This virtual-chip trainer does not promise a casino advantage.

## Rules and model scope

The default is six decks, H17, DAS, late surrender, 3:2 and $5–$500 limits, with a 75% dealer marker. All presets and restrictions are explicit in [Table rules](docs/TABLE_RULES.md); they are generic profiles rather than claims about a named casino's current offering.

[Table choices and bankroll](docs/table-and-bankroll.md) explains real table examples, the one-deck reserve, hand and round results, and the difference between a buy-in and a simulation bankroll.

Cards come from a finite shoe. Advice follows Basic or the named BJA2018 Hi-Lo policy using exposed information. EV is a separate **infinite-replacement** model; it does not inspect the hidden shoe or turn a count into exact composition-dependent EV. The example wager ramp is not a universal optimal betting system. [Count policy](docs/count-reference.md) · [EV and analysis](docs/SESSION_ANALYSIS.md).

## Build and validation

The shared game, renderer and hardware application are Rust. See [Build and validation](docs/BUILD.md), [firmware details](firmware/README.md), and [installation/update instructions](docs/INSTALL.md). Installation guidance distinguishes tested app-only updates from a first-install partition migration; the app binary is not a universal full-device image.

## Releases and verification

See the [current release](docs/RELEASE-0.12.24.md) and [release history](docs/ROADMAP.md).

Automated native, mathematical, browser and firmware checks are recorded separately from actual-device checks. The most common StickS3 startup colors are blue felt and blue backs. Fresh Waveshare installs use a black table with red card backs. [Device color defaults](docs/RELEASE-0.12.5.md). Earlier sound validation included user-confirmed audible deal and win cues on StickS3.

## Project and publication notes

This is an independent virtual-chip simulator, not an official casino or VideoPoker.com product. The current interface reuses source-derived materials with separate rights notices. Code metadata, inherited assets and their notices must not be treated as a single blanket license. [Attribution and asset provenance](docs/asset-provenance.md) · [Publication review](docs/PUBLISHING.md).

Private device dumps, player saves, local build caches and personal validation sessions are excluded. Third-party assets retain their owners' rights; publication does not turn those assets into MIT-licensed material. See the retained provenance and rights notices.

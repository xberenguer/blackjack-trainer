# Table choices and bankroll

The opening $1,000 balance, $5 minimum and $500 maximum are practice settings. They describe this trainer, rather than a standard Las Vegas table.

## Match the table

Check the posted blackjack payout, deck count, soft-17 rule, surrender, double-after-split rule and limits. A low minimum alone does not identify a good game.

For example, [Ellis Island advertises $5 blackjack with a $100 maximum on that table](https://www.ellisislandcasino.com/play). [El Cortez advertises 3:2 double-deck blackjack dealt face-up from a shoe](https://elcortezhotelcasino.com/gaming/table-games/). These are different games; neither establishes a universal Vegas default. Casino offerings can change.

The trainer supports **1, 6 and 8 decks**. It does not yet model a two-deck game. Use a supported setup with its matching strategy chart, rather than treating a six-deck chart as a substitute for double deck.

## Private and high-limit tables

A room's privacy does not specify its blackjack rules. Check the same table details: limits, decks, payout, soft 17, surrender and split/double rules.

[Red Rock's published high-limit room](https://redrockresort.com/play/table-games/high-limit-table-games/) lists **$100 minimum / $10,000 maximum for blackjack**, with double-deck and shoe games. Its [general instructions](https://redrockresort.com/play/table-games/table-games-how-to/) describe one-, two- and six-deck blackjack. [SAHARA advertises an eight-deck high-limit game](https://www.saharalasvegas.com/casino/table-games). High limit therefore does not mean a particular shoe size. Limits and availability can change; these pages were checked on December 4, 2026.

In the [Adin Ross / Dana White video at 2:10](https://www.youtube.com/watch?v=F53qMSnBqxs&t=130), the felt states **dealer hits soft 17** and **insurance pays 2:1**. Soft 17 includes A+6. The main blackjack payout, exact limits, deck count and other table rules are not established by that view. The insurance payout is separate from the payout on a natural blackjack. Current published casino limits do not establish the terms of that 2023 session.

### Set up a high-limit practice game

1. Finish the current round. Open **Table → Table setup → Choose preset**.
2. Choose the six-deck high-limit H17 or S17 example. Each sets a **$100 minimum, $10,000 maximum, 3:2 blackjack, double after split, late surrender and 75% dealer marker**. H17 hits soft 17; S17 stands. These are complete training examples, not a claim that every private table uses those rules.
3. Review the pending rules, limits and depth, then choose **Apply profile** and accept the new opening cut. Selecting a preset alone does not change the live game or add money.
4. On the shoe-ready notice, hold Grey/Right to open **Session → Bankroll** and add **$1,000, $10,000 or $100,000** in virtual chips. These choices add to the current balance and recorded buy-ins; they do not erase losses. Funding is available only between rounds.
5. Change the wager. Quick choices scale with the table minimum, up to its maximum. At a $100 minimum they are **$100, $200, $500 and $2,000**. The custom wager controls step by $100 or $500. The original $5 table keeps its $5/$10/$25/$100 quick choices.

Increasing the stakes does not create a better game or bankroll advantage. Use **Compare & simulate → Your simulation** to enter the actual bankroll, base wager, table limits and ramp. The recorded $1,000 / $5 examples remain their original studies; they are not rescaled into high-limit forecasts.

The current engine uses a US hole card and dealer peek, doubles on the first two cards, permits up to four split hands and gives split aces one card without resplitting. Other private-table arrangements need corresponding engine and strategy support. Double deck and additional split/double-rule combinations remain outside the supported setup.

| Screen | StickS3 | Waveshare |
| --- | :---: | :---: |
| Choose a high-limit example | <img src="media/reference/high-limit-preset-sticks3.png" alt="Stick high-limit preset picker" width="240"> | <img src="media/reference/high-limit-preset-waveshare.png" alt="Round high-limit preset picker" width="240"> |
| Review before applying | <img src="media/reference/high-limit-profile-sticks3.png" alt="Stick pending six-deck S17 profile" width="240"> | <img src="media/reference/high-limit-profile-waveshare.png" alt="Round pending six-deck S17 profile" width="240"> |
| Wagers follow the minimum | <img src="media/reference/high-limit-wager-sticks3.png" alt="Stick $100 minimum wager choices" width="240"> | <img src="media/reference/high-limit-wager-waveshare.png" alt="Round $100 minimum wager choices" width="240"> |
| Deposits remain separate | <img src="media/reference/high-limit-bankroll-sticks3.png" alt="Stick $111000 chips and deposits with zero net" width="240"> | <img src="media/reference/high-limit-bankroll-waveshare.png" alt="Round $111000 chips and deposits with zero net" width="240"> |

These are [native application captures](media/reference/high-limit-manifest.json) from actual menu actions, with the capture source and image hashes recorded.

## Two different cuts

- **Your opening cut** rotates the shuffled pack. It does not set when the next shuffle occurs.
- **The dealer's cut marker** sets the reshuffle depth. The default six-deck game puts it at 75%: about 4½ decks from a six-deck shoe. The current round finishes before the next shuffle.

The one-deck model reserves enough cards to finish the supported split/double sequences. That caps its marker at 20 of 52 cards, or **38%**. A short one-deck shoe is expected in this implementation; 38% is a safety limit, not a claim about typical casino penetration. Simulation results show both requested and actual depth. Deeper penetration can materially change counting results; compare runs with the same other inputs.

## Buy-in versus bankroll

A buy-in is the money put on the table. A bankroll is the total amount assigned to the strategy. They need not be equal; [Blackjack Apprenticeship explains this distinction and how rules, spread and bankroll affect risk](https://www.blackjackapprenticeship.com/recommended-blackjack-bankroll/).

Here, $1,000 is 200 $5 base units, but only 16 complete $60 bets, with $40 left, in the example counting ramp. This makes losing runs important to the result. Open **Compare & simulate → Bankroll $1k vs $10k** for a [matched starting-bankroll comparison](bankroll-comparison.md), or enter your own inputs. Read **average, median, outcome bands and below-minimum frequency together**.

“Below table minimum” means a simulated session stopped within the chosen round limit. It is not an estimate of lifetime risk of ruin. A positive average is also compatible with many losing or stopped sessions.

## Read each result

- **Double:** one additional card on that hand; its stake becomes twice the original stake. It remains one hand.
- **Split:** each hand has its own stake and result. At the result screen, Grey/Right cycles the hands; Blue/Left deals the next round.
- **BET:** the displayed hand's actual stake, including a double.
- **WIN / LOSS / PUSH:** the ordinary hand's result and net. A double remains one hand and one result.
- **ROUND:** shown only for splits; all hands and insurance combined. A winning split hand can appear alongside a negative whole-round total.
- **NET:** for an insured single hand, the combined result including insurance.
- **INS:** the separate insurance contribution. It is included in **NET**, or in **ROUND** for splits.

Session win/loss/push totals classify each completed round by its combined net. Four split hands still count as one round.

Each newly drawn split hand stays visible for at least **0.9 seconds in Fast** or **1.2 seconds in Normal** before the next hand or dealer takes over. Waveshare keeps that hand in the large central card area. Buttons pressed during a reveal do not carry into the next hand; hold Grey/Right to open the menu. Ordinary single-hand and dealer pacing stays the same.

## Guide numbers

Guide mode shows its best-action explanation and visible counts. Bet sizing stays in its separate practice menu. **Advice & EV → Action EV** adds expected net per original wager and its dollar equivalent.

That action-EV calculation uses an explicitly labelled **infinite-deck, count-free model**. It is a baseline comparison, not an exact prediction from the unseen cards. Hi-Lo decisions are graded separately; a valid count-based deviation is not labelled a mistake merely because it differs from the count-free model.

Use [Expected results](long-run-ev-guide.md) for repeated-session outcomes under the selected finite-shoe rules. Use your session report for what actually happened in your current game.

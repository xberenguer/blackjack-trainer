# Table choices and bankroll

The opening $1,000 balance, $5 minimum and $500 maximum are practice settings. They describe this trainer, rather than a standard Las Vegas table.

## Match the table

Check the posted blackjack payout, deck count, soft-17 rule, surrender, double-after-split rule and limits. A low minimum alone does not identify a good game.

For example, [Ellis Island advertises $5 blackjack with a $100 maximum on that table](https://www.ellisislandcasino.com/play). [El Cortez advertises 3:2 double-deck blackjack dealt face-up from a shoe](https://elcortezhotelcasino.com/gaming/table-games/). These are different games; neither establishes a universal Vegas default. Casino offerings can change.

The trainer supports **1, 6 and 8 decks**. It does not yet model a two-deck game. Use a supported setup with its matching strategy chart, rather than treating a six-deck chart as a substitute for double deck.

## Two different cuts

- **Your opening cut** rotates the shuffled pack. It does not set when the next shuffle occurs.
- **The dealer's cut marker** sets the reshuffle depth. The default six-deck game puts it at 75%: about 4½ decks from a six-deck shoe. The current round finishes before the next shuffle.

The one-deck model reserves enough cards to finish the supported split/double sequences. That caps its marker at 20 of 52 cards, or **38%**. A short one-deck shoe is expected in this implementation; 38% is a safety limit, not a claim about typical casino penetration. Simulation results show both requested and actual depth. Deeper penetration can materially change counting results; compare runs with the same other inputs.

## Buy-in versus bankroll

A buy-in is the money put on the table. A bankroll is the total amount assigned to the strategy. They need not be equal; [Blackjack Apprenticeship explains this distinction and how rules, spread and bankroll affect risk](https://www.blackjackapprenticeship.com/recommended-blackjack-bankroll/).

Here, $1,000 is 200 $5 base units, but only about 17 maximum $60 bets in the example counting ramp. This makes losing runs important to the result. To investigate it, run the same rules, seed and bet ramp with $1,000 and $5,000 starting balances. Read **average, median, outcome bands and below-minimum frequency together**.

“Below table minimum” means a simulated session stopped within the chosen round limit. It is not an estimate of lifetime risk of ruin. A positive average is also compatible with many losing or stopped sessions.

## Read each result

- **Double:** one additional card on that hand; its stake becomes twice the original stake. It remains one hand.
- **Split:** each hand has its own stake and result. At the result screen, Grey/Right cycles the hands; Blue/Left deals the next round.
- **BET:** the displayed hand's actual stake, including a double.
- **WIN / LOSS / PUSH:** the displayed hand's result and net.
- **ROUND:** all hands and insurance combined. A winning split hand can appear alongside a negative whole-round total.
- **INS:** the separate insurance net, where shown. Compact Guide results may use that space for wager guidance; **ROUND** still includes insurance.

Session win/loss/push totals classify each completed round by its combined net. Four split hands still count as one round.

## Guide numbers

Guide mode retains its best-action explanation, visible counts and example wager cue. **Advice & EV → Action EV** adds expected net per original wager and its dollar equivalent.

That action-EV calculation uses an explicitly labelled **infinite-deck, count-free model**. It is a baseline comparison, not an exact prediction from the unseen cards. Hi-Lo decisions are graded separately; a valid count-based deviation is not labelled a mistake merely because it differs from the count-free model.

Use [Expected results](long-run-ev-guide.md) for repeated-session outcomes under the selected finite-shoe rules. Use your session report for what actually happened in your current game.

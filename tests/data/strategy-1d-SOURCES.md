# Single-deck policy fixtures

The one-deck strategy is a distinct, published total-dependent US-peek policy. It does not calculate the exact value of an action from the remaining pack. Pair sevens retain the published pair exception against a ten and, under H17 with surrender, against an ace. The dealer peeks before a player decision, doubling any first two cards is allowed, split aces receive one card, aces cannot resplit and other pairs can reach four hands. These fixtures cover the currently offered table rule presets at one deck.

The primary reference is Michael Shackleford's [Wizard of Odds strategy calculator](https://wizardofodds.com/games/blackjack/strategy/calculator/), using its single-deck American columns with dealer peek. The independently published H17 and S17 decision arrays contain conditional DAS and surrender codes. The fixture importer resolves those codes for each selected rule set without invoking this trainer. Source HTML SHA256 is recorded in every CSV. These are factual play decisions, with a separate implementation in `src/strategy.rs`.

The calculator omits a soft-12 row. The accompanying [single-deck strategy article](https://wizardofodds.com/games/blackjack/strategy/1-deck/) supplies the unresplittable ace fallback of doubling against 5 or 6 when drawing is permitted, otherwise hitting. The actual game's split aces receive one card and cannot hit or double. The fallback row therefore describes an ordinary soft-12 decision with splitting unavailable, rather than permission to hit split aces.

The [single-deck S17 composition exceptions](https://wizardofodds.com/games/blackjack/appendix/3a/) and [H17 composition exceptions](https://wizardofodds.com/games/blackjack/appendix/3c/) explain why a total chart is not a composition-dependent optimum. The trainer deliberately uses its declared total-dependent policy beyond the initial hand. It does not claim that the six-deck BJA 2018 counting indices are single-deck indices.

## Reproduce and validate

Run `python3 tools/import_single_deck_strategy.py` to import a new primary-source snapshot. Review changed fixtures before accepting an upstream policy change. Run `cargo test --release --test single_deck` to check every combination of two physical card IDs, ten dealer ranks, all 32 action masks and ordinary or split hand status for every existing preset at one deck. Three-card totals and the chart interpreter are independently checked as well.

The six- and eight-deck fixtures are intentionally untouched. `cargo test --release --test strategy_chart` retains their existing exhaustive verification.

## Shoe policy

One deck is solo only. The physical cut can be placed from card 10 through card 42 using the same 17 selector positions. One unexposed card burns after the cut. The shuffle marker is the lower of the requested percentage and card 20, which displays as 38 percent after integer rounding down. A round starting before that marker has at least 33 cards left. The engine additionally requires the conservative 32-card round reserve.

The reserve follows the existing four-hand limit. Each player hand has a low ace-as-one sum at most 30 and the dealer at most 26. The combined budget is therefore at most 146. The 32 cheapest cards in a fresh standard pack sum to 144, while the cheapest 33 sum to 153. No allowed round can consume 33 cards. Previously discarded cards only reduce the inventory available to a round. A fresh-shoe bound therefore remains conservative. There is no mid-round shuffle or discard-rack recycling at one deck.

This reserve is intentionally conservative. A 75 percent requested penetration setting does not mean a single deck will be played to 75 percent before the next round. The actual marker and displayed effective penetration describe the implemented solo simulation. The existing six- and eight-deck marker, cut, shuffle and emergency-discard behavior is preserved.

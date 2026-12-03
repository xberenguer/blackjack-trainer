# Native long-run comparison replay

From the repository root run the three commands in [the player guide](../../docs/long-run-comparisons.md#data-and-reproducibility). Each of nine deck/base combinations produces 10,000 paired starting seeds across three plans. The native runner uses only public game actions and exposed faces. Advice has no future-shoe or hole input.

`run_all.py` builds no code itself. Build the nested Cargo package first. Its numerical source hashes must stay stable during a run. The four endpoints are 1,000, 2,000, 5,000 and 10,000 round opportunities. Each session has $1,000, no reload, selected base as its table minimum, a $500 maximum and the actual deck-specific shuffle policy.

`summarize.py` checks individual session endings against exact aggregates and recomputes R7 percentiles. It verifies all baseline six-deck $5 plans against the preserved `docs/data/results-fan.json`. Generated files appear under this tool's `export/`, separate from reviewed firmware constants and published docs. Review numerical changes before copying them into the product.

For a small local timing run use `target/release/blackjack-01213-long-run 64 benchmark/6d-5 6 500` from this directory after building. The summarizer expects the full approved 10,000-session production data, rather than the timing subset.

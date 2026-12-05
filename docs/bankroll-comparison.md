# Same bets, different bankrolls

Start with **$1,000 or $10,000**. Use the same **$5–$60 Hi-Lo target betting plan**, rules and 1,000 starting shuffle seeds. Compare up to **10,000 and 100,000 rounds**, without adding money.

![Gain and loss with two starting bankrolls](media/reference/paired-bankroll-change.png)

## On the devices

In **Charts & guide → Expected results**, tap **Blue/Left** for **Suggested setups**, then choose **Compare $1k / $10k**. It opens the **$10,000 start / 10,000-round** study. **Grey/Right** switches between the two starting bankrolls at the same round limit; **Blue/Left** returns to Setup. The comparison keeps the same bets and other conditions.

**All setups → Bankroll $1k vs $10k** opens the longer **100,000-round** matched study; Grey/Right still switches only the starting bankroll, keeping the round limit fixed. The deeper chart menu’s **Compare & simulate** reaches the same choice. The [six-page Bankroll & risk lesson](bankroll-risk.md) deliberately uses the longer 100,000-round example; its graphs show **ending balances**.

- **Gain/loss** starts at $0 on both graphs. +$500 means $500 gained; −$500 means $500 lost. Average and median use these same units.
- Both starts use the **same vertical scale** within each round limit. Blue bands show the middle 50% and 80% of outcomes.
- **Below $5** is the share of sessions that could no longer afford the minimum bet. Stopped balances remain in the statistics.

Hold Blue/Left for chart menus. If **Compare** or **Explore** opens, hold Grey/Right once to reach the four chart actions. Choose **Explore graph** for inspection, zoom and scale, or **Understand results** for Details. Details retain explicitly labelled **ending balances**, including the starting money. In **Scale & bands**, use **Maximum loss** and **Maximum gain** to set a gain/loss range.

| Example | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| $10,000 start; 10,000 rounds | <a href="media/reference/suggested-paired-large-sticks3.png"><img src="media/reference/suggested-paired-large-sticks3.png" alt="StickS3 $10,000 starting bankroll, 10,000 rounds" width="280"></a> | <a href="media/reference/suggested-paired-large-waveshare.png"><img src="media/reference/suggested-paired-large-waveshare.png" alt="Waveshare $10,000 starting bankroll, 10,000 rounds" width="280"></a> |
| $1,000 start; 10,000 rounds | <a href="media/reference/suggested-paired-small-sticks3.png"><img src="media/reference/suggested-paired-small-sticks3.png" alt="StickS3 $1,000 starting bankroll, 10,000 rounds" width="280"></a> | <a href="media/reference/suggested-paired-small-waveshare.png"><img src="media/reference/suggested-paired-small-waveshare.png" alt="Waveshare $1,000 starting bankroll, 10,000 rounds" width="280"></a> |

[Native screenshot provenance](media/reference/suggested-setups-manifest.json)

## What changed?

| Start | Round limit | Average gain/loss | Median gain/loss | Stopped below $5 |
| ---: | ---: | ---: | ---: | ---: |
| $10,000 | 100,000 | +$7,455.03 | +$7,355.00 | 0.7% (7/1,000) |
| $1,000 | 100,000 | +$3,195.33 | −$997.50 | 62% (620/1,000) |
| $10,000 | 10,000 | +$751.29 | +$783.75 | 0% (0/1,000) |
| $1,000 | 10,000 | +$522.34 | +$52.50 | 44.7% (447/1,000) |

More money lets the same betting plan absorb larger losing runs. It also lets a player fund doubles and splits that a smaller, depleted bankroll may no longer afford. **The $5 base unit stays fixed**; this example does not resize the unit to meet a risk target.

These are observed results for this setup. Zero stops in 1,000 sessions does not establish zero risk. Outcome bands show the spread at each checkpoint in the displayed units—gain/loss or ending balance—rather than one player's continuous path. The stopping percentage applies to the chosen round limit, not automatically to a lifetime of play.

## What stays the same?

Both sides use six decks, dealer hits soft 17, double after split, late surrender, 3:2 blackjack and a 75% cut marker. The target bets are $5/$10/$20/$40/$60 at true counts ≤0/+1/+2/+3/≥4. The table limits are $5–$500; available funds still cap wagers and additional stakes. Matching starting seeds pair the initial shuffles; funding-dependent decisions can later change card consumption.

All four graphs use the **same 1,000 session seeds**; 10,000 and 100,000 rounds are matched limits. Within each limit, only the starting bankroll changes. The original catalog's six-deck 10,000-round study uses 10,000 sessions, so its averages can differ slightly. All 675 original examples remain available, with their original data and sample counts. **Table & length** configures those examples; this bankroll comparison uses the fixed setup above. To compare flat and counted bets, keep the catalog's table, starting bankroll and round limit the same.

[Ending-balance view](media/reference/paired-bankroll-balance.png) · [Checkpoint data](data/bankroll-paired-points.csv) · [Study provenance](data/bankroll-paired-provenance.json) · [Bankroll lesson](bankroll-risk.md)

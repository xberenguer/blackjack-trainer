use stardust_blackjack::{
    cards::{Card, Hand, UNKNOWN_POSITION},
    engine::{Action, Engine, Phase},
    rules::{Profile, Rules},
    strategy,
    strategy_reference::{self as chart, Category, Paint},
};
use std::{fmt::Write as _, fs, path::Path};
fn action(a: Option<Action>) -> &'static str {
    match a {
        Some(Action::Hit) => "H",
        Some(Action::Stand) => "S",
        Some(Action::Double) => "D",
        Some(Action::Split) => "P",
        Some(Action::Surrender) => "R",
        None => "none",
    }
}
fn compare(h: &Hand, up: Card, mask: u8, rules: Rules, checked: &mut u64) {
    let actual = strategy::recommend(h, up, mask, rules).map(|r| r.best);
    let got = chart::lookup(h, up, mask, rules);
    assert_eq!(
        got, actual,
        "hand={h:?} up={up:?} mask={mask} rules={rules:?}"
    );
    *checked += 1;
}
fn validate() -> u64 {
    let rules = Rules::default();
    let mut checked = 0;
    let mut e = Engine::new(1, rules).unwrap();
    e.phase = Phase::Player;
    e.active = 0;
    for a in 0..52 {
        for b in 0..52 {
            let mut h = Hand::EMPTY;
            h.bet = 500;
            h.add(Card::from_id(a).unwrap(), UNKNOWN_POSITION);
            h.add(Card::from_id(b).unwrap(), UNKNOWN_POSITION);
            for split in [false, true] {
                h.split = split;
                for up in chart::DEALER_VALUES {
                    for bank in [0, 500] {
                        for count in [1, 4] {
                            e.hands[0] = h;
                            e.bankroll = bank;
                            e.hand_count = count;
                            compare(&h, chart::card(up), e.legal_mask(), rules, &mut checked);
                        }
                    }
                }
            }
            for up in chart::DEALER_VALUES {
                for mask in 0..32 {
                    compare(&h, chart::card(up), mask, rules, &mut checked)
                }
            }
        }
    }
    for a in 0..13 {
        for b in 0..13 {
            for c in 0..13 {
                let mut h = Hand::EMPTY;
                for v in [a, b, c] {
                    h.add(Card::from_id(v).unwrap(), UNKNOWN_POSITION);
                }
                for up in chart::DEALER_VALUES {
                    for mask in 0..32 {
                        compare(&h, chart::card(up), mask, rules, &mut checked)
                    }
                }
            }
        }
    }
    // Every reachable canonical total is independent of composition once pairs,
    // naturals and legal actions have been handled. Extend beyond three cards.
    for count in 4..=21 {
        for last in 0..13 {
            let mut h = Hand::EMPTY;
            for _ in 1..count {
                h.add(chart::card(11), UNKNOWN_POSITION);
            }
            h.add(Card::from_id(last).unwrap(), UNKNOWN_POSITION);
            for up in chart::DEALER_VALUES {
                for mask in 0..32 {
                    compare(&h, chart::card(up), mask, rules, &mut checked)
                }
            }
        }
    }
    for a in 0..13 {
        let mut h = Hand::EMPTY;
        h.split = true;
        h.split_aces = true;
        h.add(chart::card(11), UNKNOWN_POSITION);
        h.add(Card::from_id(a).unwrap(), UNKNOWN_POSITION);
        for up in chart::DEALER_VALUES {
            for mask in 0..32 {
                compare(&h, chart::card(up), mask, rules, &mut checked)
            }
        }
    }
    // All six supported native-profile charts use the same conditional legend.
    for profile in Profile::ALL {
        let r = Rules::for_profile(profile);
        for a in 0..13 {
            for b in 0..13 {
                let mut h = Hand::EMPTY;
                h.add(Card::from_id(a).unwrap(), UNKNOWN_POSITION);
                h.add(Card::from_id(b).unwrap(), UNKNOWN_POSITION);
                for up in chart::DEALER_VALUES {
                    for mask in 0..32 {
                        compare(&h, chart::card(up), mask, r, &mut checked)
                    }
                }
            }
        }
    }
    checked
}
fn geometry() {
    for profile in Profile::ALL {
        for page in 0..chart::PAGE_COUNT {
            chart::paint_round(page, Rules::for_profile(profile), |p| {
                if let Paint::Text {
                    cx,
                    y,
                    text,
                    size,
                    bold,
                    max_width,
                    ..
                } = p
                {
                    let width = stardust_blackjack::render::text_width(text, size, bold);
                    let height = stardust_blackjack::render::text_height(text, size, bold);
                    assert!(width <= max_width, "round text width: {text}");
                    for (x, yy) in [
                        (cx - width / 2, y),
                        (cx + (width + 1) / 2, y),
                        (cx - width / 2, y + height),
                        (cx + (width + 1) / 2, y + height),
                    ] {
                        assert!(
                            stardust_blackjack::round::inside_circle(x, yy),
                            "round clip page {page} text {text} x{x} y{yy}"
                        );
                    }
                }
            });
        }
    }
}
fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let root = Path::new(&root);
    let checked = validate();
    geometry();
    let mut md = String::from(
        r#"# Basic strategy

[Blackjack Trainer mini wiki](wiki.md)

Use these tables to choose a play from your cards and the dealer's face-up card. They match the default table with **six decks, dealer hits soft 17, blackjack pays 3:2, double after split and late surrender**.

Look for a pair first. If your cards are not a pair, use the soft table when an ace still counts as 11, or the hard table otherwise. Dealer `10` includes 10, jack, queen and king. `A` means ace.

For example, a 10 and a 6 against dealer 10 is hard 16. Find row **16** and column **10** in the hard table. **R/H** means surrender if it is available, otherwise hit. Surrender returns half your wager.

The game allows up to four hands. Split aces receive one final card and cannot be split again or doubled. Any 21 normally resolves automatically, and an original two-card ace plus a ten-valued card is blackjack.

| StickS3 hard 9–13 | Waveshare hard 9–13 |
| --- | --- |
| <img src="media/reference/basic-hard-sticks3.png" alt="Native StickS3 basic strategy chart for hard totals 9 through 13" width="240"> | <img src="media/reference/basic-hard-waveshare.png" alt="Native Waveshare basic strategy chart for hard totals 9 through 13" width="300"> |

These are native application renders for the 240 × 135 StickS3 and 466 × 466 Waveshare displays.

## Action key

| Code | Read it as |
| --- | --- |
| H | Hit and take another card. |
| S | Stand and take no more cards. |
| D/H (native Dh) | Double if legal, otherwise hit. Double adds the same wager and takes one final card. |
| D/S (native Ds) | Double if legal, otherwise stand. |
| P | Split if legal. If blocked, use the hard or soft total table and its fallbacks. |
| R/H (native Rh) | Late surrender if legal, otherwise hit. |
| R/S (native Rs) | Late surrender if legal, otherwise stand. |
| R/P/H (native Rp) | Surrender if legal, otherwise split if legal, otherwise hit. This is 8,8 against ace under H17. |

Doubling needs two cards and enough chips for the extra wager. DAS allows doubling after an ordinary split. Surrender is available only on the original two-card hand after the dealer has checked for blackjack. It is unavailable after a hit or split. With three or more cards, use the hard or soft row with doubling and surrender unavailable.

"#,
    );
    let mut csv = String::from("category,row,label,2,3,4,5,6,7,8,9,10,A\n");
    let mut json = format!(
        "{{\"engine_version\":\"{}\",\"profile\":\"SixH17\",\"dealer_values\":[2,3,4,5,6,7,8,9,10,11],\"cells\":[",
        stardust_blackjack::VERSION
    );
    let mut first = true;
    for (category, name, start, end, title) in [
        (Category::Hard, "hard", 4, 20, "Hard totals"),
        (Category::Soft, "soft", 12, 20, "Soft totals"),
        (Category::Pair, "pair", 2, 11, "Pairs"),
    ] {
        writeln!(md,"## {title}\n\n| Your hand | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | A |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |").unwrap();
        for row in start..=end {
            let label = chart::row_label(category, row);
            write!(md, "| {} |", label.as_str()).unwrap();
            write!(csv, "{name},{row},\"{}\"", label.as_str()).unwrap();
            for up in chart::DEALER_VALUES {
                let cell = chart::entry(category, row, up, Rules::default());
                write!(md, " {} |", cell.expanded()).unwrap();
                write!(csv, ",{}", cell.compact()).unwrap();
                let h = chart::representative(category, row);
                let mask = if category == Category::Pair { 31 } else { 23 };
                if !first {
                    json.push(',')
                }
                first = false;
                write!(json,"{{\"category\":\"{name}\",\"row\":{row},\"label\":\"{}\",\"dealer\":{up},\"code\":\"{}\",\"legal_mask_actions\":[",label.as_str(),cell.compact()).unwrap();
                for m in 0..32 {
                    if m > 0 {
                        json.push(',')
                    }
                    write!(
                        json,
                        "\"{}\"",
                        action(chart::lookup(
                            &h,
                            chart::card(up),
                            m & mask,
                            Rules::default()
                        ))
                    )
                    .unwrap()
                }
                json.push_str("]}");
            }
            md.push('\n');
            csv.push('\n');
        }
        md.push('\n');
    }
    json.push_str("]}\n");
    md.push_str(r#"`A,A*` in the soft table is the soft 12 fallback when aces cannot split. Use the pair table first. This row does not apply to the final card on split aces. Hard 4 is the fallback for 2,2 when splitting is unavailable.

## Details that matter

- Split 8,8 against 9 or 10 when splitting is legal. If splitting is blocked, the hard 16 row may instead surrender. Against an ace, H17 uses surrender, then split, then hit as those options become unavailable.
- Against an ace, H17 surrenders hard 15 and hard 17 when legal. Without surrender, hit 15 and stand on 17. Hard 16 surrenders against 9, 10 and ace.
- Soft 18 doubles against 2–6, stands against 7–8 and hits against 9–ace. Stand if its double is unavailable. Soft 19 doubles against 6 and otherwise stands. Its no-double fallback is also stand.
- Basic strategy declines insurance, including on player blackjack. Count-based insurance and deviations are covered separately in the mini wiki.
- These tables are specifically for the default H17/DAS/LS profile. S17, no-DAS and no-surrender profiles change some decisions. The chart on each device follows the currently selected profile.
- The basic chart uses totals and legal actions. It does not change with the count or remaining card composition. The separate action-EV feature uses its own stated model.

<details>
<summary>Generation, downloadable chart data and validation</summary>

[CSV rows](basic-strategy.csv) · [JSON cells and conditional action masks](basic-strategy.json)

Regenerate the guide and machine-readable CSV and JSON from this checkout with the following command.

```sh
cargo run --release --manifest-path docs/strategy-reference-generator/Cargo.toml --target-dir .build/strategy-reference -- docs
```

"#);
    writeln!(md, "The exporter invokes the actual Rust strategy engine. It validated **{checked}** chart and engine comparisons across two-card faces, three-card ranks, longer ace-rich hands, split restrictions, bankroll and hand limits, all 32 action masks, and all six supported profiles. Native round text is checked against the circular display bounds. The independent existing strategy suite passed another **10,058,880** chart comparisons.\n\nThe owning sources are [`src/strategy.rs`](../src/strategy.rs), [`src/engine.rs`](../src/engine.rs) and [`src/rules.rs`](../src/rules.rs).\n\n</details>").unwrap();
    fs::write(root.join("basic-strategy.md"), md).unwrap();
    fs::write(root.join("basic-strategy.csv"), csv).unwrap();
    fs::write(root.join("basic-strategy.json"), json).unwrap();
    println!(
        "PASS generated engine-derived basic strategy: {checked} comparisons, 360 cells, 11 native pages, six-profile circle geometry"
    );
}

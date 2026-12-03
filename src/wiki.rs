//! Small, read-only lessons built from the live chart rules and simulation data.
use crate::{
    canvas::Canvas,
    full_strategy_chart::{Clip, Paint},
    render::{Align, Renderer, TextStyle, text_height, text_width},
    rules::Rules,
    strategy_reference::{self, Category, Cell},
    text::Text,
    widgets::{BG, GOLD, MUTED, WHITE},
};
use core::fmt::Write;

pub(crate) const CHART_PAGES: usize = 8;
pub(crate) struct Page {
    pub title: &'static str,
    pub context: Text<96>,
    pub rows: [Text<96>; 6],
}
impl Page {
    fn new(title: &'static str, rules: Rules) -> Self {
        let mut out = Self {
            title,
            context: Text::new(),
            rows: core::array::from_fn(|_| Text::new()),
        };
        let _ = write!(
            out.context,
            "{}D {} {} {} {}:{}",
            rules.decks,
            if rules.hit_soft_17 { "H17" } else { "S17" },
            if rules.double_after_split {
                "DAS"
            } else {
                "NO DAS"
            },
            if rules.late_surrender { "LS" } else { "NO LS" },
            rules.blackjack_numerator,
            rules.blackjack_denominator
        );
        out
    }
    fn lines(mut self, lines: [&str; 6]) -> Self {
        for (out, line) in self.rows.iter_mut().zip(lines) {
            let _ = out.write_str(line);
        }
        self
    }
}
fn example(
    rules: Rules,
    category: Category,
    row: u8,
    up: u8,
    title: &'static str,
    hand: &str,
) -> Page {
    let mut out = Page::new(title, rules);
    let cell = strategy_reference::entry(category, row, up, rules);
    let _ = write!(out.rows[0], "You: {hand}. Dealer: {up}.");
    let _ = write!(
        out.rows[1],
        "Use {} row {}, column {up}.",
        match category {
            Category::Hard => "Hard",
            Category::Soft => "Soft",
            Category::Pair => "Pairs",
        },
        strategy_reference::row_label(category, row).as_str()
    );
    let _ = write!(out.rows[2], "The cell says {}.", cell.compact());
    let (action, fallback) = match cell {
        Cell::Hit => ("Hit: take another card.", "Look up the new hand again."),
        Cell::Stand => (
            "Stand: take no more cards.",
            "Wait for the dealer to finish.",
        ),
        Cell::DoubleHit => (
            "Double if legal and affordable.",
            "If blocked: Hit instead.",
        ),
        Cell::DoubleStand => (
            "Double if legal and affordable.",
            "If blocked: Stand instead.",
        ),
        Cell::Split => (
            "Split if legal and affordable.",
            "If blocked: use its Hard/Soft row.",
        ),
        Cell::SurrenderHit => ("Surrender if it is offered.", "If blocked: Hit instead."),
        Cell::SurrenderStand => ("Surrender if it is offered.", "If blocked: Stand instead."),
        Cell::SurrenderSplitHit => ("Surrender; if blocked, Split.", "If both are blocked: Hit."),
    };
    let _ = out.rows[3].write_str(action);
    let _ = out.rows[4].write_str(fallback);
    let reason = match (category, cell) {
        (Category::Hard, Cell::SurrenderHit | Cell::SurrenderStand) => {
            "On average, surrender loses less."
        }
        (Category::Hard, Cell::Hit) => "On average, Hit loses less than Stand.",
        (Category::Soft, Cell::DoubleHit | Cell::DoubleStand) => {
            "Dealer 6 is weak. You cannot bust."
        }
        (Category::Soft, Cell::Stand) => "18 is strong against a dealer 6.",
        (Category::Pair, Cell::Split) => "Two 8s play better than one 16.",
        _ => "Use the rules printed above.",
    };
    let _ = out.rows[5].write_str(reason);
    out
}
pub(crate) fn chart_page(page: usize, rules: Rules) -> Page {
    match page % CHART_PAGES {
        0 => Page::new("READ A STRATEGY CHART", rules).lines([
            "1. Match the chart to your table.",
            "2. Pick Pairs, Soft or Hard.",
            "3. Find your hand's row.",
            "4. Find the dealer's upcard column.",
            "5. Do what the cell says.",
            "After a Hit, look up the new hand.",
        ]),
        1 => Page::new("WHICH ROW?", rules).lines([
            "Pair: two equal-value cards.",
            "Soft: an Ace still counts as 11.",
            "Hard: everything else.",
            "8+8: Pairs. A+7: Soft 18.",
            "10+6: Hard 16.",
            "10, J, Q and K all count as 10.",
        ]),
        2 => example(rules, Category::Hard, 16, 10, "EXAMPLE: HARD 16", "10+6"),
        3 => example(rules, Category::Soft, 18, 6, "EXAMPLE: SOFT 18", "A+7"),
        4 => example(rules, Category::Pair, 8, 6, "EXAMPLE: A PAIR", "8+8"),
        5 => Page::new("MATCH THE RULES", rules).lines([
            "D = number of decks.",
            "H17: dealer hits soft 17.",
            "S17: dealer stands on soft 17.",
            "DAS: doubling after a split.",
            "LS: surrender after peek; lose half.",
            "NO DAS / NO LS: not offered.",
        ]),
        6 => Page::new("BLACKJACK PAYOUT", rules).lines([
            "A + a ten-value card = blackjack.",
            "Only the first two unsplit cards.",
            "3:2: $15 profit on a $10 bet.",
            "6:5: $12 profit on a $10 bet.",
            "A split-hand 21 win pays 1:1.",
            "Both blackjack: Push (bet back).",
        ]),
        _ => Page::new("WHEN A MOVE IS BLOCKED", rules).lines([
            "Capital letter: first choice.",
            "Small letter: fallback move.",
            "Dh: Double; otherwise Hit.",
            "Ds: Double; otherwise Stand.",
            "Rh/Rs: Surrender, else Hit/Stand.",
            "Rp: Surrender, else Split, else Hit.",
        ]),
    }
}

pub(crate) fn paint_chart<F: for<'a> FnMut(Paint<'a>)>(
    page: usize,
    rules: Rules,
    round: bool,
    mut emit: F,
) {
    let lesson = chart_page(page, rules);
    let (width, height, cx) = if round {
        (466, 466, 233)
    } else {
        (240, 135, 120)
    };
    emit(Paint::Rect {
        x: 0,
        y: 0,
        w: width,
        h: height,
        color: BG,
    });
    let mut title = Text::<96>::new();
    let _ = write!(
        title,
        "{}  {}/{}",
        lesson.title,
        page % CHART_PAGES + 1,
        CHART_PAGES
    );
    let mut text = |y: i32,
                    s: &str,
                    mut size: u8,
                    color: u16,
                    bold: bool,
                    max_width: i32,
                    line_height: i32| {
        while size > 9
            && (text_width(s, size, bold) > max_width || text_height(s, size, bold) > line_height)
        {
            size -= 1;
        }
        emit(Paint::Text {
            cx,
            y,
            text: s,
            size,
            color,
            bold,
            max_width,
            clip: Clip {
                x: cx - max_width / 2,
                y,
                w: max_width,
                h: line_height,
            },
        });
    };
    text(
        if round { 58 } else { 2 },
        title.as_str(),
        if round { 24 } else { 14 },
        GOLD,
        true,
        if round { 310 } else { 224 },
        if round { 28 } else { 17 },
    );
    text(
        if round { 104 } else { 21 },
        lesson.context.as_str(),
        if round { 16 } else { 9 },
        MUTED,
        false,
        if round { 350 } else { 224 },
        if round { 20 } else { 11 },
    );
    for (index, line) in lesson.rows.iter().enumerate() {
        text(
            if round {
                150 + index as i32 * 33
            } else {
                36 + index as i32 * 13
            },
            line.as_str(),
            if round { 22 } else { 12 },
            WHITE,
            false,
            if round { 350 } else { 224 },
            if round { 28 } else { 13 },
        );
    }
    text(
        if round { 400 } else { 124 },
        if round {
            "RIGHT: PAGE   LEFT: CHART"
        } else {
            "GREY: PAGE   BLUE: CHART"
        },
        if round { 16 } else { 10 },
        MUTED,
        false,
        if round { 280 } else { 224 },
        if round { 20 } else { 11 },
    );
}
pub(crate) fn draw_chart(page: usize, rules: Rules, frame: &mut Canvas, renderer: &mut Renderer) {
    paint_chart(page, rules, false, |command| match command {
        Paint::Rect { x, y, w, h, color } => frame.rect(x, y, w, h, color),
        Paint::Text {
            cx,
            y,
            text,
            size,
            color,
            bold,
            ..
        } => {
            renderer.text(
                frame,
                (cx, y),
                text,
                TextStyle {
                    size,
                    color,
                    bold,
                    align: Align::Center,
                },
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_chart_lessons_fit_both_screens_without_cutting_a_line() {
        for profile in crate::app::STRATEGY_PRESETS {
            for decks in crate::app::SHOE_DECKS {
                let rules = Rules::for_profile(profile).with_decks(decks).unwrap();
                for page in 0..CHART_PAGES {
                    for round in [false, true] {
                        let mut rows = 0;
                        paint_chart(page, rules, round, |command| {
                            if let Paint::Text {
                                cx,
                                y,
                                text,
                                size,
                                bold,
                                clip,
                                ..
                            } = command
                            {
                                assert!(text.is_ascii());
                                let width = text_width(text, size, bold);
                                let height = text_height(text, size, bold);
                                assert!(
                                    width <= clip.w && height <= clip.h,
                                    "page{page}/{round}: {text}"
                                );
                                assert!(y + height <= if round { 466 } else { 135 });
                                if round {
                                    let x = cx - width / 2;
                                    for yy in y..y + height {
                                        for xx in x..x + width {
                                            assert!(
                                                crate::round::inside_circle(xx, yy),
                                                "{text}: {xx},{yy}"
                                            );
                                        }
                                    }
                                }
                                if y >= if round { 150 } else { 36 }
                                    && y < if round { 400 } else { 121 }
                                {
                                    rows += 1;
                                }
                            }
                        });
                        assert_eq!(rows, 6);
                    }
                }
            }
        }
    }
    #[test]
    fn worked_hands_follow_the_selected_rules_instead_of_static_advice() {
        for profile in crate::app::STRATEGY_PRESETS {
            for decks in crate::app::SHOE_DECKS {
                let rules = Rules::for_profile(profile).with_decks(decks).unwrap();
                for (page, category, row, up) in [
                    (2, Category::Hard, 16, 10),
                    (3, Category::Soft, 18, 6),
                    (4, Category::Pair, 8, 6),
                ] {
                    let lesson = chart_page(page, rules);
                    let expected = strategy_reference::entry(category, row, up, rules);
                    let mut cell = Text::<32>::new();
                    let _ = write!(cell, "The cell says {}.", expected.compact());
                    assert_eq!(lesson.rows[2].as_str(), cell.as_str());
                    assert!(lesson.rows.iter().all(|line| !line.as_str().is_empty()));
                    if !rules.late_surrender {
                        assert!(!lesson.rows[3].as_str().contains("Surrender"));
                    }
                }
            }
        }
    }
}

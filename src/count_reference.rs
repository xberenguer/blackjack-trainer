//! Read-only Hi-Lo mini reference. Index rows and the example ramp come from
//! the exact policy used in play; browsing cannot see or modify a live shoe.
use crate::{
    canvas::Canvas,
    deviations::{self, Index, Kind, Threshold},
    engine::Action,
    render::{Align, Renderer, TextStyle},
    round::{RoundCanvas, RoundRenderer},
    text::{Cash, Text},
    wager_practice::Policy,
    widgets::{BG, GOLD, MUTED, WHITE},
};
use core::fmt::Write;

pub const COUNTS_START: usize = 0;
pub const BET_RAMP_START: usize = 3;
pub const DEVIATIONS_START: usize = 6;
const FOUNDATION_PAGES: usize = 7;
pub const PAGES: usize = FOUNDATION_PAGES + deviations::INDICES.len().div_ceil(4);
pub const fn page_count(round: bool) -> usize {
    FOUNDATION_PAGES
        + deviations::INDICES
            .len()
            .div_ceil(if round { 8 } else { 4 })
}
const GREEN: u16 = crate::canvas::rgb(71, 238, 151);
const RED: u16 = crate::canvas::rgb(255, 91, 108);

fn heading(page: usize) -> &'static str {
    match page {
        0 => "HI-LO CARD TAGS",
        1 => "TRUE COUNT",
        2 => "COUNT CONVERSION",
        3 => "BET SIZING STEPS",
        4 => "EXAMPLE BET RAMP",
        5 => "INSURANCE",
        6 => "HI-LO INDEX KEY",
        _ => "HI-LO PLAY INDICES",
    }
}
fn hint(page: usize) -> &'static str {
    match page {
        0 => "High RC: more high cards remain",
        1 => "Game indices use actual undealt cards",
        2 => "RC counts cards; TC adjusts for depth",
        3 => "Example ramp; you choose the wager",
        4 => "Example only; not an optimal bet policy",
        5 => "6/8 decks: +3 index; 1 deck: Basic",
        6 => "BJA 2018 H17/S17 index policy",
        _ => "Apply surrender before hard-total indices",
    }
}
pub(crate) fn topic_bounds(page: usize, round: bool) -> (usize, usize) {
    if page < BET_RAMP_START {
        (COUNTS_START, BET_RAMP_START)
    } else if page < DEVIATIONS_START {
        (BET_RAMP_START, DEVIATIONS_START - BET_RAMP_START)
    } else {
        (DEVIATIONS_START, page_count(round) - DEVIATIONS_START)
    }
}

fn foundation_row(page: usize, row: usize) -> (Text<80>, Text<40>, u16) {
    let mut left = Text::new();
    let mut right = Text::new();
    let mut color = WHITE;
    match page {
        0 => {
            let (a, b) = match row {
                0 => ("2 3 4 5 6", "+1"),
                1 => ("7 8 9", "0"),
                2 => ("10 J Q K A", "-1"),
                3 => ("New shoe: RC starts at 0", ""),
                _ => ("Count exposed faces only", ""),
            };
            let _ = write!(left, "{a}");
            let _ = write!(right, "{b}");
            color = if row == 0 {
                GREEN
            } else if row == 2 {
                RED
            } else {
                WHITE
            };
        }
        1 => {
            let (a, b) = match row {
                0 => ("TC", "RC / decks left"),
                1 => ("Decks left", "Undealt / 52"),
                2 => ("Indices truncate toward 0", ""),
                3 => ("+2.9 -> +2   -2.9 -> -2", ""),
                _ => ("Unseen burn / hole: no tag", ""),
            };
            let _ = write!(left, "{a}");
            let _ = write!(right, "{b}");
        }
        2 => {
            let (a, b) = match row {
                0 => ("RC +6 / 3 decks", "TC +2"),
                1 => ("RC +6 / 2 decks", "TC +3"),
                2 => ("RC +6 / 1.5 decks", "TC +4"),
                3 => ("RC -5 / 2 decks", "-2.5"),
                _ => ("-2.5 truncates to", "Index -2"),
            };
            let _ = write!(left, "{a}");
            let _ = write!(right, "{b}");
        }
        3 => {
            let line = [
                "Before each deal: read whole TC.",
                "Get units from the next page.",
                "Bet = table minimum x units.",
                "+2 with a $5 minimum = $20.",
                "Cap at table limit and your funds.",
            ][row];
            let _ = left.write_str(line);
        }
        4 => {
            let label = ["TC <= 0", "TC +1", "TC +2", "TC +3", "TC >= +4"][row];
            let units = Policy::EXAMPLE.units[row];
            let _ = write!(left, "{label}  {units}u");
            let _ = write!(right, "{}", Cash(i64::from(units) * 500, false));
        }
        5 => match row {
            0 => {
                let _ = write!(left, "Take if TC >= {:+}", deviations::INSURANCE_INDEX);
            }
            1 => {
                let _ = write!(left, "Below index: decline");
            }
            2 => {
                let _ = write!(left, "Only when affordable");
            }
            3 => {
                let _ = write!(left, "Basic strategy: decline");
            }
            _ => {
                let _ = write!(left, "Same H17 / S17 index");
            }
        },
        _ => {
            let text = match row {
                0 => "H = H17 only; S = S17 only",
                1 => "S19 = soft19; LS16 = hard16",
                2 => "LS rows need legal surrender",
                3 => "Otherwise basic, unless else shown",
                _ => "Only take legal listed actions",
            };
            let _ = write!(left, "{text}");
        }
    }
    (left, right, color)
}
fn index_labels(
    row: Index,
) -> (
    Text<12>,
    Text<8>,
    Text<16>,
    &'static str,
    &'static str,
    Text<32>,
) {
    let mut hand = Text::new();
    let mut up = Text::new();
    let mut gate = Text::new();
    match row.kind {
        Kind::Pair(_) => {
            let _ = write!(hand, "T,T");
        }
        Kind::Soft(n) => {
            let _ = write!(hand, "S{n}");
        }
        Kind::Hard(n) => {
            let _ = write!(hand, "H{n}");
        }
        Kind::Surrender(n) => {
            let _ = write!(hand, "LS{n}");
        }
    }
    if row.up == 11 {
        let _ = write!(up, "A");
    } else {
        let _ = write!(up, "{}", row.up);
    }
    match row.condition {
        Threshold::AtLeast(n) => {
            let _ = write!(gate, "TC>={n:+}");
        }
        Threshold::AtMost(n) => {
            let _ = write!(gate, "TC<={n:+}");
        }
        Threshold::PositiveRunning => {
            let _ = write!(gate, "RC>0");
        }
        Threshold::NegativeRunning => {
            let _ = write!(gate, "RC<0");
        }
    }
    let play = action(row.play);
    let rules = match row.gate {
        1 => "H",
        2 => "S",
        _ => "",
    };
    let mut otherwise = Text::new();
    if let Some(other) = row.otherwise {
        let _ = write!(otherwise, "else {}", action(other));
    } else {
        let _ = write!(otherwise, "else basic");
    }
    (hand, up, gate, play, rules, otherwise)
}
fn action(a: Action) -> &'static str {
    match a {
        Action::Hit => "Hit",
        Action::Stand => "Stand",
        Action::Double => "Double",
        Action::Split => "Split",
        Action::Surrender => "Surr.",
    }
}
#[allow(clippy::too_many_arguments)]
fn stick_label(
    c: &mut Canvas,
    r: &mut Renderer,
    x: i32,
    y: i32,
    s: &str,
    size: u8,
    color: u16,
    bold: bool,
    align: Align,
) {
    r.text(
        c,
        (x, y),
        s,
        TextStyle {
            size,
            bold,
            color,
            align,
        },
    );
}
pub fn paint_stick(page: usize, c: &mut Canvas, r: &mut Renderer) {
    let page = page % PAGES;
    c.clear(BG);
    stick_label(c, r, 8, 2, heading(page), 14, GOLD, true, Align::Left);
    let mut mark = Text::<12>::new();
    let _ = write!(mark, "{}/{}", page + 1, PAGES);
    stick_label(c, r, 232, 4, mark.as_str(), 10, MUTED, false, Align::Right);
    if page < FOUNDATION_PAGES {
        for row in 0..5 {
            let (left, right, color) = foundation_row(page, row);
            let y = 28 + row as i32 * 16;
            let mut size = 13;
            let limit = if right.as_str().is_empty() { 224 } else { 140 };
            while size > 10 && crate::render::text_width(left.as_str(), size, true) > limit {
                size -= 1;
            }
            stick_label(c, r, 8, y, left.as_str(), size, color, true, Align::Left);
            stick_label(c, r, 232, y, right.as_str(), 13, color, true, Align::Right);
        }
    } else {
        stick_label(c, r, 8, 22, "HAND", 8, MUTED, false, Align::Left);
        stick_label(c, r, 54, 22, "UP", 8, MUTED, false, Align::Left);
        stick_label(c, r, 85, 22, "COUNT", 8, MUTED, false, Align::Left);
        stick_label(c, r, 161, 22, "PLAY", 8, MUTED, false, Align::Left);
        let first = (page - FOUNDATION_PAGES) * 4;
        for (slot, row) in deviations::INDICES
            .iter()
            .copied()
            .skip(first)
            .take(4)
            .enumerate()
        {
            let (hand, up, gate, play, rules, other) = index_labels(row);
            let y = 33 + slot as i32 * 20;
            stick_label(c, r, 8, y, hand.as_str(), 13, WHITE, true, Align::Left);
            stick_label(c, r, 54, y, up.as_str(), 13, WHITE, true, Align::Left);
            stick_label(c, r, 85, y, gate.as_str(), 11, WHITE, true, Align::Left);
            stick_label(c, r, 161, y, play, 12, GOLD, true, Align::Left);
            stick_label(c, r, 231, y, rules, 9, MUTED, true, Align::Right);
            stick_label(
                c,
                r,
                85,
                y + 12,
                other.as_str(),
                8,
                MUTED,
                false,
                Align::Left,
            );
        }
    }
    stick_label(c, r, 120, 112, hint(page), 9, MUTED, false, Align::Center);
    c.rect(0, 122, 240, 13, crate::widgets::DARK);
    stick_label(
        c,
        r,
        120,
        124,
        "GREY: PREV  BLUE: NEXT",
        10,
        MUTED,
        false,
        Align::Center,
    );
}
pub fn paint_round(page: usize, c: &mut RoundCanvas, r: &RoundRenderer) {
    let pages = page_count(true);
    let page = page % pages;
    c.clear();
    r.text(c, 233, 51, heading(page), 24, GOLD, true, 350);
    let mut mark = Text::<16>::new();
    let _ = write!(mark, "{}/{}", page + 1, pages);
    r.text(c, 233, 83, mark.as_str(), 16, MUTED, false, 300);
    if page < FOUNDATION_PAGES {
        for row in 0..5 {
            let (left, right, color) = foundation_row(page, row);
            let y = 126 + row as i32 * 42;
            if right.as_str().is_empty() {
                r.text(c, 233, y, left.as_str(), 21, color, true, 390);
            } else {
                r.text(c, 168, y, left.as_str(), 21, color, true, 250);
                r.text(c, 351, y, right.as_str(), 21, color, true, 165);
            }
        }
    } else {
        r.text(c, 95, 111, "HAND", 13, MUTED, false, 80);
        r.text(c, 152, 111, "UP", 13, MUTED, false, 50);
        r.text(c, 230, 111, "COUNT", 13, MUTED, false, 110);
        r.text(c, 334, 111, "PLAY", 13, MUTED, false, 110);
        let first = (page - FOUNDATION_PAGES) * 8;
        for (slot, row) in deviations::INDICES
            .iter()
            .copied()
            .skip(first)
            .take(8)
            .enumerate()
        {
            let (hand, up, gate, play, rules, other) = index_labels(row);
            let y = 132 + slot as i32 * 27;
            r.text(c, 95, y, hand.as_str(), 18, WHITE, true, 85);
            r.text(c, 152, y, up.as_str(), 18, WHITE, true, 50);
            r.text(c, 230, y, gate.as_str(), 17, WHITE, true, 115);
            r.text(c, 334, y, play, 18, GOLD, true, 110);
            r.text(c, 395, y, rules, 12, MUTED, true, 30);
            r.text(c, 245, y + 16, other.as_str(), 10, MUTED, false, 150);
        }
    }
    r.text(c, 233, 363, hint(page), 16, MUTED, false, 360);
    r.text(
        c,
        233,
        398,
        "RIGHT: PREV  LEFT: NEXT",
        16,
        MUTED,
        false,
        300,
    );
    r.text(c, 233, 422, "HOLD RIGHT: GAME", 13, MUTED, false, 250);
}

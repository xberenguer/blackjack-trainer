//! Read-only, engine-derived total charts. No persistent state or bitmap assets.
use crate::{
    canvas::Canvas,
    cards::{Card, Hand, Outcome, UNKNOWN_POSITION},
    engine::Action,
    render::{Align, Renderer, TextStyle, text_width},
    rules::Rules,
    strategy,
    text::Text,
    widgets::{BG, DARK, GOLD, LINE, MUTED, PANEL, WHITE},
};
use core::fmt::Write;

pub const PAGE_COUNT: usize = 11;
pub const DEALER_VALUES: [u8; 10] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Category {
    Hard,
    Soft,
    Pair,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cell {
    Hit,
    Stand,
    DoubleHit,
    DoubleStand,
    Split,
    SurrenderHit,
    SurrenderStand,
    SurrenderSplitHit,
}
impl Cell {
    pub const fn compact(self) -> &'static str {
        match self {
            Self::Hit => "H",
            Self::Stand => "S",
            Self::DoubleHit => "Dh",
            Self::DoubleStand => "Ds",
            Self::Split => "P",
            Self::SurrenderHit => "Rh",
            Self::SurrenderStand => "Rs",
            Self::SurrenderSplitHit => "Rp",
        }
    }
    pub const fn expanded(self) -> &'static str {
        match self {
            Self::DoubleHit => "D/H",
            Self::DoubleStand => "D/S",
            Self::SurrenderHit => "R/H",
            Self::SurrenderStand => "R/S",
            Self::SurrenderSplitHit => "R/P/H",
            _ => self.compact(),
        }
    }
    pub const fn color(self) -> u16 {
        match self {
            Self::Hit => crate::canvas::rgb(87, 212, 255),
            Self::Stand => crate::canvas::rgb(114, 239, 151),
            Self::DoubleHit | Self::DoubleStand => GOLD,
            Self::Split => crate::canvas::rgb(229, 164, 255),
            _ => crate::canvas::rgb(255, 153, 136),
        }
    }
}
pub fn card(value: u8) -> Card {
    Card::from_id(if value == 1 || value == 11 {
        12
    } else {
        value - 2
    })
    .expect("chart rank")
}
pub fn representative(category: Category, row: u8) -> Hand {
    let mut h = Hand::EMPTY;
    let (a, b) = match category {
        Category::Pair => (row, row),
        Category::Soft => (11, row - 11),
        Category::Hard => {
            let a = 2.max(row.saturating_sub(10));
            (a, row - a)
        }
    };
    h.add(card(a), UNKNOWN_POSITION);
    h.add(card(b), UNKNOWN_POSITION);
    h
}
/// Cells invoke the actual rule-bound strategy, including all conditional
/// double/surrender choices. Hard/soft cells suppress pair splitting on purpose.
pub fn entry(category: Category, row: u8, up: u8, rules: Rules) -> Cell {
    let h = representative(category, row);
    let mask = if category == Category::Pair {
        31
    } else {
        31 & !Action::Split.bit()
    };
    let advice = strategy::recommend(&h, card(up), mask, rules).expect("valid chart decision");
    match advice.best {
        Action::Hit => Cell::Hit,
        Action::Stand => Cell::Stand,
        Action::Split => Cell::Split,
        Action::Double => {
            match strategy::recommend(&h, card(up), mask & !Action::Double.bit(), rules)
                .expect("double fallback")
                .best
            {
                Action::Stand => Cell::DoubleStand,
                _ => Cell::DoubleHit,
            }
        }
        Action::Surrender => {
            match strategy::recommend(&h, card(up), mask & !Action::Surrender.bit(), rules)
                .expect("surrender fallback")
                .best
            {
                Action::Stand => Cell::SurrenderStand,
                Action::Split => Cell::SurrenderSplitHit,
                _ => Cell::SurrenderHit,
            }
        }
    }
}
fn permitted(preferred: Action, mask: u8) -> Option<Action> {
    if mask & preferred.bit() != 0 {
        Some(preferred)
    } else {
        [
            Action::Stand,
            Action::Hit,
            Action::Double,
            Action::Split,
            Action::Surrender,
        ]
        .into_iter()
        .find(|a| mask & a.bit() != 0)
    }
}
fn resolve(cell: Cell, hand: &Hand, up: u8, mask: u8, rules: Rules) -> Option<Action> {
    let wanted = match cell {
        Cell::Hit => Action::Hit,
        Cell::Stand => Action::Stand,
        Cell::DoubleHit | Cell::DoubleStand => {
            if mask & Action::Double.bit() != 0 {
                Action::Double
            } else if cell == Cell::DoubleStand {
                Action::Stand
            } else {
                Action::Hit
            }
        }
        Cell::SurrenderHit | Cell::SurrenderStand | Cell::SurrenderSplitHit => {
            if mask & Action::Surrender.bit() != 0 {
                Action::Surrender
            } else if cell == Cell::SurrenderStand {
                Action::Stand
            } else if cell == Cell::SurrenderSplitHit && mask & Action::Split.bit() != 0 {
                Action::Split
            } else {
                Action::Hit
            }
        }
        Cell::Split => {
            if mask & Action::Split.bit() != 0 {
                Action::Split
            } else {
                let c = if hand.soft() {
                    Category::Soft
                } else {
                    Category::Hard
                };
                return resolve(
                    entry(c, hand.total() as u8, up, rules),
                    hand,
                    up,
                    mask,
                    rules,
                );
            }
        }
    };
    permitted(wanted, mask)
}
/// Reconstruct the chart's conditional legend for validation against live legal
/// states. Unlike entry(), this path resolves the printed code and fallback.
pub fn lookup(hand: &Hand, upcard: Card, legal: u8, rules: Rules) -> Option<Action> {
    if !rules.valid()
        || hand.count() < 2
        || hand.done
        || hand.outcome != Outcome::Pending
        || hand.total() > 21
        || hand.natural()
    {
        return None;
    }
    let mask = strategy::normalized_mask(hand, legal, rules);
    if mask == 0 {
        return None;
    }
    if hand.total() == 21 || hand.split_aces {
        return permitted(Action::Stand, mask);
    }
    let pair = hand.count() == 2 && hand.cards()[0].value() == hand.cards()[1].value();
    let category = if pair {
        Category::Pair
    } else if hand.soft() {
        Category::Soft
    } else {
        Category::Hard
    };
    let row = if pair {
        hand.cards()[0].value()
    } else {
        hand.total() as u8
    };
    resolve(
        entry(category, row, upcard.value(), rules),
        hand,
        upcard.value(),
        mask,
        rules,
    )
}
pub enum Paint<'a> {
    Rect {
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        color: u16,
    },
    Text {
        cx: i32,
        y: i32,
        text: &'a str,
        size: u8,
        color: u16,
        bold: bool,
        max_width: i32,
    },
}
#[allow(clippy::too_many_arguments)]
fn label<F: for<'a> FnMut(Paint<'a>)>(
    paint: &mut F,
    cx: i32,
    y: i32,
    text: &str,
    mut size: u8,
    color: u16,
    bold: bool,
    max_width: i32,
) {
    while size > 7 && text_width(text, size.min(24), bold) > max_width {
        size -= 1
    }
    paint(Paint::Text {
        cx,
        y,
        text,
        size,
        color,
        bold,
        max_width,
    });
}
pub fn page_rows(page: usize) -> Option<(Category, u8, u8)> {
    match page % PAGE_COUNT {
        0..=3 => {
            let first = 4 + (page as u8) * 5;
            Some((Category::Hard, first, 5.min(21 - first)))
        }
        4..=5 => {
            let first = 12 + ((page - 4) as u8) * 5;
            Some((Category::Soft, first, 5.min(21 - first)))
        }
        6..=7 => Some((Category::Pair, 2 + ((page - 6) as u8) * 5, 5)),
        _ => None,
    }
}
pub fn row_label(category: Category, row: u8) -> Text<12> {
    let mut s = Text::new();
    let _ = match category {
        Category::Hard => write!(s, "{row}"),
        Category::Soft => {
            if row == 12 {
                write!(s, "A,A*")
            } else {
                write!(s, "A,{}", row - 11)
            }
        }
        Category::Pair => {
            if row == 11 {
                write!(s, "A,A")
            } else {
                write!(s, "{row},{row}")
            }
        }
    };
    s
}
fn legend(page: usize, rules: Rules) -> [&'static str; 6] {
    match page % PAGE_COUNT {
        8 => [
            "H = Hit: take another card",
            "S = Stand: take no more cards",
            "Dh = Double; otherwise Hit",
            "Ds = Double; otherwise Stand",
            "Double takes exactly one card",
            "Need chips for the extra wager",
        ],
        9 => [
            "P = Split this same-value pair",
            "Pairs first; if blocked, use total",
            "A,A*: soft 12 if split is blocked",
            "Max four hands; no resplit aces",
            "Split aces: one card, no double",
            if rules.double_after_split {
                "DAS allows double on other splits"
            } else {
                "No DAS: no doubling after splits"
            },
        ],
        _ => [
            "Rh = Surrender; otherwise Hit",
            "Rs = Surrender; otherwise Stand",
            "Rp = Surrender, else Split, else Hit",
            "Rp: the H17 eights versus ace cell",
            "Surrender loses half, after peek",
            "Basic strategy: decline insurance",
        ],
    }
}
fn paint<F: for<'a> FnMut(Paint<'a>)>(page: usize, rules: Rules, round: bool, mut emit: F) {
    let page = page % PAGE_COUNT;
    let rows = page_rows(page);
    let name = match rows.map(|v| v.0) {
        Some(Category::Hard) => "HARD TOTALS",
        Some(Category::Soft) => "SOFT TOTALS",
        Some(Category::Pair) => "PAIRS",
        None => "CHART KEY",
    };
    let mut heading = Text::<48>::new();
    let _ = write!(heading, "{name}  {}/{}", page + 1, PAGE_COUNT);
    let mut profile = Text::<64>::new();
    let _ = write!(
        profile,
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
    let cx = if round { 233 } else { 120 };
    if !round {
        emit(Paint::Rect {
            x: 0,
            y: 0,
            w: 240,
            h: 135,
            color: BG,
        });
    }
    label(
        &mut emit,
        cx,
        if round { 52 } else { 1 },
        heading.as_str(),
        if round { 24 } else { 14 },
        GOLD,
        true,
        if round { 330 } else { 232 },
    );
    label(
        &mut emit,
        cx,
        if round { 87 } else { 19 },
        profile.as_str(),
        if round { 14 } else { 9 },
        MUTED,
        false,
        if round { 350 } else { 232 },
    );
    if !rules.valid() {
        label(
            &mut emit,
            cx,
            if round { 200 } else { 65 },
            "Unsupported table rules",
            12,
            WHITE,
            true,
            220,
        );
        return;
    }
    if let Some((category, first, count)) = rows {
        let (start, pitch, header, top, row_pitch, row_x) = if round {
            (108, 31, 133, 173, 36, 65)
        } else {
            (45, 20, 34, 48, 13, 18)
        };
        if round {
            emit(Paint::Rect {
                x: 40,
                y: 124,
                w: 386,
                h: 232,
                color: PANEL,
            });
        }
        label(
            &mut emit,
            row_x,
            header,
            "YOU",
            if round { 13 } else { 8 },
            MUTED,
            true,
            if round { 46 } else { 30 },
        );
        for (column, up) in DEALER_VALUES.into_iter().enumerate() {
            let mut text = Text::<4>::new();
            let _ = if up == 11 {
                write!(text, "A")
            } else {
                write!(text, "{up}")
            };
            label(
                &mut emit,
                start + column as i32 * pitch,
                header,
                text.as_str(),
                if round { 17 } else { 10 },
                MUTED,
                true,
                pitch - 2,
            );
        }
        for index in 0..count {
            let row = first + index;
            let y = top + i32::from(index) * row_pitch;
            if !round {
                emit(Paint::Rect {
                    x: 3,
                    y: y - 1,
                    w: 234,
                    h: 13,
                    color: if index % 2 == 0 { PANEL } else { DARK },
                });
            }
            let name = row_label(category, row);
            label(
                &mut emit,
                row_x,
                y,
                name.as_str(),
                if round { 17 } else { 10 },
                WHITE,
                true,
                if round { 56 } else { 31 },
            );
            for (column, up) in DEALER_VALUES.into_iter().enumerate() {
                let cell = entry(category, row, up, rules);
                label(
                    &mut emit,
                    start + column as i32 * pitch,
                    y,
                    cell.compact(),
                    if round { 18 } else { 11 },
                    cell.color(),
                    true,
                    pitch - 2,
                );
            }
        }
        let note = match category {
            Category::Hard => "Rh/Rs: surrender or H/S. Pairs first.",
            Category::Soft => "Dh/Ds: double or H/S. A,A*: no split.",
            Category::Pair => "P: split, else use total. Rp: R/P/H.",
        };
        label(
            &mut emit,
            cx,
            if round { 371 } else { 113 },
            note,
            if round { 13 } else { 7 },
            MUTED,
            false,
            if round { 340 } else { 232 },
        );
    } else {
        for (index, text) in legend(page, rules).into_iter().enumerate() {
            label(
                &mut emit,
                cx,
                if round {
                    145 + index as i32 * 37
                } else {
                    35 + index as i32 * 13
                },
                text,
                if round { 18 } else { 11 },
                WHITE,
                false,
                if round { 350 } else { 228 },
            );
        }
    }
    if !round {
        emit(Paint::Rect {
            x: 0,
            y: 121,
            w: 240,
            h: 14,
            color: LINE,
        });
    }
    label(
        &mut emit,
        cx,
        if round { 405 } else { 125 },
        if round {
            "RIGHT <   HOLD RIGHT: BACK   > LEFT"
        } else {
            "GREY <   HOLD GREY: BACK   > BLUE"
        },
        if round { 14 } else { 8 },
        MUTED,
        false,
        if round { 290 } else { 232 },
    );
}
pub fn draw_compact(page: usize, rules: Rules, frame: &mut Canvas, renderer: &mut Renderer) {
    paint(page, rules, false, |command| match command {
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
                    bold,
                    color,
                    align: Align::Center,
                },
            );
        }
    });
}
pub fn paint_round<F: for<'a> FnMut(Paint<'a>)>(page: usize, rules: Rules, paint: F) {
    self::paint(page, rules, true, paint)
}

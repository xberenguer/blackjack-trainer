//! Complete, read-only strategy sheet for the portrait StickS3 and round panel.
//! Cells come from the supported rule-bound strategy engine. No stored bitmap,
//! shoe access, mutable game state, allocator or duplicate strategy table.
use crate::{
    canvas::rgb,
    render::{text_height, text_width},
    rules::Rules,
    strategy_reference::{self, Category, Cell, DEALER_VALUES},
    text::Text,
};
use core::fmt::Write;

pub const PORTRAIT_WIDTH: i32 = 135;
pub const PORTRAIT_HEIGHT: i32 = 240;
pub const ROUND_SIZE: i32 = 466;
pub const MAX_ROWS: usize = 31;
pub const LEGEND: [&str; 3] = [
    "H HIT  S STAND  P SPLIT",
    "D DOUBLE  R SURRENDER",
    "h/s/p FALLBACK  A,A* NO SPLIT",
];
const BG: u16 = rgb(7, 11, 18);
const WHITE: u16 = rgb(235, 238, 239);
const BRIGHT: u16 = rgb(255, 255, 255);
const GOLD: u16 = rgb(223, 192, 116);
const MUTED: u16 = rgb(161, 172, 184);
const INK: u16 = rgb(11, 20, 26);
const DIVIDER: u16 = rgb(71, 82, 92);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clip {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Clip {
    pub const fn tuple(self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.w, self.h)
    }
    #[cfg(test)]
    pub fn contains(self, x: i32, y: i32) -> bool {
        self.w > 0
            && self.h > 0
            && x >= self.x
            && y >= self.y
            && x < self.x.saturating_add(self.w)
            && y < self.y.saturating_add(self.h)
    }
}

/// Intersection uses exclusive right/bottom bounds and never overflows.
pub fn clip_rect(rect: Clip, bounds: Clip) -> Option<Clip> {
    if rect.w <= 0 || rect.h <= 0 || bounds.w <= 0 || bounds.h <= 0 {
        return None;
    }
    let x = rect.x.max(bounds.x);
    let y = rect.y.max(bounds.y);
    let right = rect
        .x
        .saturating_add(rect.w)
        .min(bounds.x.saturating_add(bounds.w));
    let bottom = rect
        .y
        .saturating_add(rect.h)
        .min(bounds.y.saturating_add(bounds.h));
    (right > x && bottom > y).then_some(Clip {
        x,
        y,
        w: right - x,
        h: bottom - y,
    })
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
        clip: Clip,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Row {
    pub category: Category,
    pub first: u8,
    pub last: u8,
    pub cells: [Cell; 10],
}
impl Row {
    const EMPTY: Self = Self {
        category: Category::Hard,
        first: 0,
        last: 0,
        cells: [Cell::Hit; 10],
    };
    pub fn label(self) -> Text<16> {
        let mut out = Text::new();
        let _ = match self.category {
            Category::Hard if self.first != self.last && self.last == 20 && self.first >= 17 => {
                write!(out, "{}+", self.first)
            }
            Category::Hard if self.first != self.last => {
                write!(out, "{}-{}", self.first, self.last)
            }
            Category::Hard => write!(out, "{}", self.first),
            Category::Soft if self.first == 12 => write!(out, "A,A*"),
            Category::Soft if self.first != self.last => {
                write!(out, "A,{}-{}", self.first - 11, self.last - 11)
            }
            Category::Soft => write!(out, "A,{}", self.first - 11),
            Category::Pair if self.first == 11 => write!(out, "A,A"),
            Category::Pair => write!(out, "{},{}", self.first, self.first),
        };
        out
    }
}

pub struct Sheet {
    rows: [Row; MAX_ROWS],
    len: usize,
}
impl Sheet {
    pub fn new(rules: Rules) -> Option<Self> {
        if !rules.valid() {
            return None;
        }
        let mut out = Self {
            rows: [Row::EMPTY; MAX_ROWS],
            len: 0,
        };
        for (category, first, last) in [
            (Category::Hard, 4, 20),
            (Category::Soft, 12, 20),
            (Category::Pair, 2, 11),
        ] {
            for value in first..=last {
                let mut cells = [Cell::Hit; 10];
                for (column, up) in DEALER_VALUES.into_iter().enumerate() {
                    cells[column] = strategy_reference::entry(category, value, up, rules);
                }
                // Combine only designated adjacent labels whose full moves
                // and fallbacks agree against every dealer upcard.
                if out.len != 0 {
                    let previous = &mut out.rows[out.len - 1];
                    let approved_group = match category {
                        Category::Hard => {
                            (previous.first == 4 && value <= 8)
                                || (previous.first >= 17 && value >= 18)
                        }
                        Category::Soft => previous.first == 13 && value == 14,
                        Category::Pair => false,
                    };
                    if approved_group
                        && previous.category == category
                        && previous.last + 1 == value
                        && previous.cells == cells
                    {
                        previous.last = value;
                        continue;
                    }
                }
                if out.len == MAX_ROWS {
                    return None;
                }
                out.rows[out.len] = Row {
                    category,
                    first: value,
                    last: value,
                    cells,
                };
                out.len += 1;
            }
        }
        Some(out)
    }
    pub fn rows(&self) -> &[Row] {
        &self.rows[..self.len]
    }
}

pub(crate) const fn color(cell: Cell) -> u16 {
    match cell {
        Cell::Hit => rgb(107, 193, 151),
        Cell::Stand => rgb(205, 89, 83),
        Cell::DoubleHit | Cell::DoubleStand => rgb(221, 192, 110),
        Cell::Split => rgb(103, 151, 215),
        _ => rgb(190, 141, 200),
    }
}

fn round_clip(y: i32, h: i32) -> Clip {
    let mut left = 0;
    while left < 233
        && !(crate::round::inside_circle(left, y) && crate::round::inside_circle(left, y + h - 1))
    {
        left += 1;
    }
    Clip {
        x: left,
        y,
        w: ROUND_SIZE - 2 * left,
        h,
    }
}

struct Painter<F> {
    emit: F,
    bounds: Clip,
}
impl<F: for<'a> FnMut(Paint<'a>)> Painter<F> {
    fn rect(&mut self, rect: Clip, color: u16) {
        if let Some(Clip { x, y, w, h }) = clip_rect(rect, self.bounds) {
            (self.emit)(Paint::Rect { x, y, w, h, color });
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        cx: i32,
        y: i32,
        text: &str,
        mut size: u8,
        color: u16,
        bold: bool,
        clip: Clip,
    ) {
        let Some(clip) = clip_rect(clip, self.bounds) else {
            return;
        };
        while size > 7
            && (text_width(text, size, bold) > clip.w || text_height(text, size, bold) > clip.h)
        {
            size -= 1;
        }
        (self.emit)(Paint::Text {
            cx,
            y,
            text,
            size,
            color,
            bold,
            max_width: clip.w,
            clip,
        });
    }
    fn right_text(&mut self, right: i32, y: i32, text: &str, size: u8, clip: Clip) {
        let width = text_width(text, size, false);
        self.text(right - (width + 1) / 2, y, text, size, WHITE, false, clip);
    }
}

/// Emits portrait coordinates (135×240) on Stick and native 466×466 coordinates
/// on Round. The adapter applies the clip while rasterizing, then rotates the
/// completed portrait image once for the physical Stick display if required.
pub fn paint_rules<F: for<'a> FnMut(Paint<'a>)>(rules: Rules, round: bool, emit: F) {
    let bounds = Clip {
        x: 0,
        y: 0,
        w: if round { ROUND_SIZE } else { PORTRAIT_WIDTH },
        h: if round { ROUND_SIZE } else { PORTRAIT_HEIGHT },
    };
    let mut p = Painter { emit, bounds };
    p.rect(bounds, BG);
    let cx = if round { 233 } else { 67 };
    p.text(
        cx,
        if round { 24 } else { 1 },
        "BASIC STRATEGY",
        if round { 20 } else { 9 },
        GOLD,
        true,
        if round {
            round_clip(24, 24)
        } else {
            Clip {
                x: 2,
                y: 1,
                w: 131,
                h: 11,
            }
        },
    );
    let mut context = Text::<96>::new();
    if round {
        let _ = write!(
            context,
            "{} {}   {}   {}   {}   {}:{}",
            rules.decks,
            if rules.decks == 1 { "DECK" } else { "DECKS" },
            if rules.hit_soft_17 { "H17" } else { "S17" },
            if rules.double_after_split {
                "DAS"
            } else {
                "NO DAS"
            },
            if rules.late_surrender {
                "LATE SURRENDER"
            } else {
                "NO SURRENDER"
            },
            rules.blackjack_numerator,
            rules.blackjack_denominator
        );
    } else {
        let _ = write!(
            context,
            "{}D {} {} {} {}:{}",
            rules.decks,
            if rules.hit_soft_17 { "H17" } else { "S17" },
            if rules.double_after_split {
                "DAS"
            } else {
                "nDAS"
            },
            if rules.late_surrender { "LS" } else { "nLS" },
            rules.blackjack_numerator,
            rules.blackjack_denominator
        );
    }
    let _ = context.write_str(if round {
        "   HOLD LEFT: ZOOM"
    } else {
        "  HOLD B:ZOOM"
    });
    p.text(
        cx,
        if round { 45 } else { 12 },
        context.as_str(),
        if round { 10 } else { 7 },
        MUTED,
        false,
        if round {
            round_clip(45, 13)
        } else {
            Clip {
                x: 2,
                y: 12,
                w: 131,
                h: 9,
            }
        },
    );
    let Some(sheet) = Sheet::new(rules) else {
        p.text(
            cx,
            if round { 200 } else { 100 },
            "Unsupported rules",
            if round { 16 } else { 9 },
            BRIGHT,
            true,
            if round {
                round_clip(200, 20)
            } else {
                Clip {
                    x: 2,
                    y: 100,
                    w: 131,
                    h: 12,
                }
            },
        );
        return;
    };
    let (x, mut y, cw, rh, left, size, header_y) = if round {
        (109, 68, 26, 11, 107, 10, 57)
    } else if sheet.rows().len() > 30 {
        (30, 28, 10, 6, 26, 7, 20)
    } else {
        (30, 30, 10, 6, 26, 7, 22)
    };
    p.right_text(
        left,
        header_y,
        "YOU",
        size,
        Clip {
            x: 1,
            y: header_y,
            w: left,
            h: rh + 1,
        },
    );
    for (column, up) in DEALER_VALUES.into_iter().enumerate() {
        let mut label = Text::<4>::new();
        let _ = if up == 11 {
            write!(label, "A")
        } else {
            write!(label, "{up}")
        };
        let bx = x + column as i32 * cw;
        p.text(
            bx + (cw - 1) / 2,
            header_y,
            label.as_str(),
            size,
            WHITE,
            false,
            Clip {
                x: bx,
                y: header_y,
                w: cw - 1,
                h: rh + 1,
            },
        );
    }
    for (index, row) in sheet.rows().iter().enumerate() {
        let label = row.label();
        let label_left = if round { round_clip(y, rh).x } else { 1 };
        p.right_text(
            left,
            y + i32::from(round),
            label.as_str(),
            size,
            Clip {
                x: label_left,
                y,
                w: left + 1 - label_left,
                h: rh,
            },
        );
        for (column, cell) in row.cells.into_iter().enumerate() {
            let bx = x + column as i32 * cw;
            p.rect(
                Clip {
                    x: bx,
                    y,
                    w: cw - 1,
                    h: rh - 1,
                },
                color(cell),
            );
            p.text(
                bx + (cw - 1) / 2,
                y,
                cell.compact(),
                size,
                INK,
                false,
                Clip {
                    x: bx,
                    y,
                    w: cw - 1,
                    h: rh,
                },
            );
        }
        y += rh;
        if sheet
            .rows()
            .get(index + 1)
            .is_some_and(|next| next.category != row.category)
        {
            p.rect(
                Clip {
                    x,
                    y,
                    w: cw * 10 - 1,
                    h: 1,
                },
                DIVIDER,
            );
            y += if round { 2 } else { 1 };
        }
    }
    for (line, text) in LEGEND.into_iter().enumerate() {
        let yy = if round {
            413 + line as i32 * 11
        } else {
            216 + line as i32 * 8
        };
        let clip = if round {
            round_clip(yy, 12)
        } else {
            Clip {
                x: 2,
                y: yy,
                w: 131,
                h: 8,
            }
        };
        let size = match (round, line) {
            (true, 2) => 11,
            (true, _) => 12,
            _ => 8,
        };
        p.text(cx, yy, text, size, BRIGHT, true, clip);
    }
}

/// Both devices use the same six-row windows and three key pages. The round
/// display spends its extra pixels on larger type rather than different paging.
pub const ZOOM_PAGE_COUNT: usize = 9;
fn zoom_topic(page: usize) -> (Option<Category>, usize) {
    let page = page % ZOOM_PAGE_COUNT;
    if page >= 6 {
        return (None, page - 6);
    }
    (
        Some([Category::Hard, Category::Soft, Category::Pair][page / 2]),
        page % 2 * 6,
    )
}

pub fn paint_zoom<F: for<'a> FnMut(Paint<'a>)>(page: usize, rules: Rules, round: bool, emit: F) {
    let page = page % ZOOM_PAGE_COUNT;
    let bounds = Clip {
        x: 0,
        y: 0,
        w: if round { 466 } else { 240 },
        h: if round { 466 } else { 135 },
    };
    let mut p = Painter { emit, bounds };
    p.rect(bounds, BG);
    let cx = bounds.w / 2;
    let (category, first) = zoom_topic(page);
    let name = match category {
        Some(Category::Hard) => "HARD TOTALS",
        Some(Category::Soft) => "SOFT TOTALS",
        Some(Category::Pair) => "PAIRS",
        None => ["KEY: HIT / DOUBLE", "KEY: SPLITTING", "KEY: SURRENDER"][first],
    };
    let mut heading = Text::<64>::new();
    let _ = write!(heading, "{name}  {}/{}", page + 1, ZOOM_PAGE_COUNT);
    let title_y = if round { 52 } else { 1 };
    p.text(
        cx,
        title_y,
        heading.as_str(),
        if round { 24 } else { 14 },
        GOLD,
        true,
        if round {
            round_clip(title_y, 29)
        } else {
            Clip {
                x: 3,
                y: title_y,
                w: 234,
                h: 17,
            }
        },
    );
    let mut context = Text::<64>::new();
    let _ = write!(
        context,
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
    let context_y = if round { 87 } else { 19 };
    p.text(
        cx,
        context_y,
        context.as_str(),
        if round { 14 } else { 9 },
        MUTED,
        false,
        if round {
            round_clip(context_y, 18)
        } else {
            Clip {
                x: 3,
                y: context_y,
                w: 234,
                h: 11,
            }
        },
    );
    if let Some(category) = category {
        if let Some(sheet) = Sheet::new(rules) {
            let all = sheet.rows();
            let begin = all
                .iter()
                .position(|row| row.category == category)
                .unwrap_or(all.len());
            let end = all[begin..]
                .iter()
                .take_while(|row| row.category == category)
                .count()
                + begin;
            // A six-row zoom window overlaps the preceding page when needed,
            // keeping the type size and grid density consistent on the Stick.
            let first = first.min((end - begin).saturating_sub(6));
            let start = (begin + first).min(end);
            let end = (start + 6).min(end);
            let rows = &all[start..end];
            if !rows.is_empty() {
                let (x, cw, top, body_height, header_y, left) = if round {
                    (109, 31, 145, 220, 120, 106)
                } else {
                    (36, 20, 42, 72, 31, 33)
                };
                let rh = body_height / rows.len() as i32;
                let size = if round {
                    24.min(rh - 3) as u8
                } else if rh >= 17 {
                    13
                } else {
                    11
                };
                p.right_text(
                    left - 3,
                    header_y,
                    "YOU",
                    if round { 14 } else { 8 },
                    Clip {
                        x: if round { 40 } else { 1 },
                        y: header_y,
                        w: if round { left - 43 } else { left - 3 },
                        h: if round { 19 } else { 10 },
                    },
                );
                for (column, up) in DEALER_VALUES.into_iter().enumerate() {
                    let mut label = Text::<4>::new();
                    if up == 11 {
                        let _ = label.write_str("A");
                    } else {
                        let _ = write!(label, "{up}");
                    }
                    let bx = x + column as i32 * cw;
                    p.text(
                        bx + (cw - 1) / 2,
                        header_y,
                        label.as_str(),
                        if round { 17 } else { 10 },
                        WHITE,
                        false,
                        Clip {
                            x: bx,
                            y: header_y,
                            w: cw - 1,
                            h: if round { 20 } else { 11 },
                        },
                    );
                }
                for (index, row) in rows.iter().enumerate() {
                    let y = top + index as i32 * rh;
                    let row_label = row.label();
                    p.right_text(
                        left - 3,
                        y + (rh - i32::from(size)) / 2,
                        row_label.as_str(),
                        size,
                        Clip {
                            x: if round { 40 } else { 1 },
                            y,
                            w: if round { left - 43 } else { left - 3 },
                            h: rh - 1,
                        },
                    );
                    for (column, cell) in row.cells.into_iter().enumerate() {
                        let bx = x + column as i32 * cw;
                        p.rect(
                            Clip {
                                x: bx,
                                y,
                                w: cw - 1,
                                h: rh - 1,
                            },
                            color(cell),
                        );
                        p.text(
                            bx + (cw - 1) / 2,
                            y + (rh - i32::from(size)) / 2,
                            cell.compact(),
                            size,
                            INK,
                            false,
                            Clip {
                                x: bx,
                                y,
                                w: cw - 1,
                                h: rh - 1,
                            },
                        );
                    }
                }
            }
        }
    } else {
        for (index, line) in strategy_reference::legend(first + 8, rules)
            .into_iter()
            .enumerate()
        {
            let y = if round {
                145 + index as i32 * 37
            } else {
                34 + index as i32 * 13
            };
            p.text(
                cx,
                y,
                line,
                if round { 18 } else { 11 },
                WHITE,
                false,
                if round {
                    round_clip(y, 25)
                } else {
                    Clip {
                        x: 4,
                        y,
                        w: 232,
                        h: 13,
                    }
                },
            );
        }
    }
    for (index, line) in if round {
        [
            "RIGHT: PREV   LEFT: NEXT",
            "HOLD LEFT: FULL   HOLD RIGHT: BACK",
        ]
    } else {
        [
            "GREY: PREV   BLUE: NEXT",
            "HOLD BLUE: FULL   HOLD GREY: BACK",
        ]
    }
    .into_iter()
    .enumerate()
    {
        let y = if round {
            400 + index as i32 * 25
        } else {
            118 + index as i32 * 9
        };
        p.text(
            cx,
            y,
            line,
            if round { 13 } else { 8 },
            MUTED,
            false,
            if round {
                round_clip(y, 17)
            } else {
                Clip {
                    x: 4,
                    y,
                    w: 232,
                    h: 8,
                }
            },
        );
    }
}
pub fn draw_zoom(
    page: usize,
    rules: Rules,
    frame: &mut crate::canvas::Canvas,
    renderer: &mut crate::render::Renderer,
) {
    use crate::render::{Align, TextStyle};
    paint_zoom(page, rules, false, |command| match command {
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
    use crate::{
        engine::{Engine, Phase},
        rules::Profile,
        strategy,
    };

    fn every_combination() -> impl Iterator<Item = (Profile, Rules)> {
        crate::app::STRATEGY_PRESETS
            .into_iter()
            .flat_map(|profile| {
                crate::app::SHOE_DECKS.into_iter().map(move |decks| {
                    (
                        profile,
                        Rules::for_profile(profile).with_decks(decks).unwrap(),
                    )
                })
            })
    }

    #[test]
    fn every_supported_profile_preserves_every_engine_cell_and_fallback() {
        for (profile, rules) in every_combination() {
            let sheet = Sheet::new(rules).unwrap_or_else(|| panic!("{}D {profile:?}", rules.decks));
            assert!(sheet.rows().len() <= MAX_ROWS);
            let mut engine = Engine::new(1, rules).unwrap();
            engine.phase = Phase::Player;
            engine.active = 0;
            let mut covered = 0;
            for (category, first, last) in [
                (Category::Hard, 4, 20),
                (Category::Soft, 12, 20),
                (Category::Pair, 2, 11),
            ] {
                for value in first..=last {
                    let rows: std::vec::Vec<_> = sheet
                        .rows()
                        .iter()
                        .filter(|r| r.category == category && r.first <= value && r.last >= value)
                        .collect();
                    assert_eq!(rows.len(), 1);
                    let row = rows[0];
                    for (column, up) in DEALER_VALUES.into_iter().enumerate() {
                        assert_eq!(
                            row.cells[column],
                            strategy_reference::entry(category, value, up, rules)
                        );
                        let mut hand = strategy_reference::representative(category, value);
                        hand.bet = 500;
                        for split in [false, true] {
                            hand.split = split;
                            for chips in [0, 500] {
                                for hands in [1, 4] {
                                    engine.hands[0] = hand;
                                    engine.bankroll = chips;
                                    engine.hand_count = hands;
                                    let mask = engine.legal_mask();
                                    let expected = strategy::recommend(
                                        &hand,
                                        strategy_reference::card(up),
                                        mask,
                                        rules,
                                    )
                                    .map(|r| r.best);
                                    assert_eq!(
                                        strategy_reference::lookup(
                                            &hand,
                                            strategy_reference::card(up),
                                            mask,
                                            rules
                                        ),
                                        expected
                                    );
                                }
                            }
                        }
                    }
                    covered += 1;
                }
            }
            assert_eq!(covered, 36);
        }
    }

    #[test]
    fn approved_default_groups_and_ace_mark_are_present() {
        let sheet = Sheet::new(Rules::default()).unwrap();
        assert_eq!(sheet.rows().len(), 29);
        assert_eq!((sheet.rows()[0].first, sheet.rows()[0].last), (4, 8));
        assert!(sheet.rows().iter().any(|r| r.category == Category::Hard
            && r.first == 18
            && r.last == 20
            && r.label().as_str() == "18+"));
        let aa = sheet
            .rows()
            .iter()
            .find(|r| r.category == Category::Soft && r.first == 12)
            .unwrap();
        assert_eq!(aa.label().as_str(), "A,A*");
        assert_eq!(aa.cells[4], Cell::DoubleHit);
        assert!(sheet.rows().iter().any(|r| r.label().as_str() == "A,2-3"));
        let eights = sheet
            .rows()
            .iter()
            .find(|r| r.category == Category::Pair && r.first == 8)
            .unwrap();
        assert_eq!(eights.cells[9], Cell::SurrenderSplitHit);
    }

    #[test]
    fn single_deck_keeps_hard_eight_separate() {
        let sheet = Sheet::new(Rules::default().with_decks(1).unwrap()).unwrap();
        assert_eq!(sheet.rows().len(), 30);
        assert_eq!((sheet.rows()[0].first, sheet.rows()[0].last), (4, 7));
        assert_eq!((sheet.rows()[1].first, sheet.rows()[1].last), (8, 8));
    }

    #[test]
    fn every_profile_fits_both_native_screens_with_complete_legend() {
        for (profile, rules) in every_combination() {
            for round in [false, true] {
                let mut legend = 0;
                let mut codes = 0;
                paint_rules(rules, round, |event| match event {
                    Paint::Rect { x, y, w, h, .. } => {
                        assert!(x >= 0 && y >= 0 && w > 0 && h > 0);
                        assert!(x + w <= if round { 466 } else { 135 });
                        assert!(y + h <= if round { 466 } else { 240 });
                    }
                    Paint::Text {
                        cx,
                        y,
                        text,
                        size,
                        bold,
                        max_width,
                        clip,
                        color,
                    } => {
                        let w = text_width(text, size, bold);
                        let h = text_height(text, size, bold);
                        assert!(
                            w <= max_width,
                            "profile {profile:?} {text} width {w}/{max_width}"
                        );
                        let left = cx - w / 2;
                        for (x, yy) in [
                            (left, y),
                            (left + w - 1, y),
                            (left, y + h - 1),
                            (left + w - 1, y + h - 1),
                        ] {
                            assert!(
                                clip.contains(x, yy),
                                "profile {profile:?} round={round} {text} ({x},{yy}) clip={clip:?}"
                            );
                            if round {
                                assert!(
                                    crate::round::inside_circle(x, yy),
                                    "round {text} ({x},{yy})"
                                );
                            }
                        }
                        if LEGEND.contains(&text) {
                            assert!(bold);
                            assert_eq!(color, BRIGHT);
                            let expected_size = if round {
                                if legend == 2 { 11 } else { 12 }
                            } else {
                                8
                            };
                            assert_eq!(size, expected_size, "{text}");
                            legend += 1;
                        }
                        if color == INK {
                            codes += 1;
                            assert_eq!(size, if round { 10 } else { 7 });
                            assert!(y + h <= if round { 413 } else { 216 });
                        }
                    }
                });
                assert_eq!(legend, 3);
                assert_eq!(codes, Sheet::new(rules).unwrap().rows().len() * 10);
            }
        }
    }

    #[test]
    fn zoom_keeps_all_overview_rows_codes_colors_and_native_bounds() {
        for (_, rules) in every_combination() {
            for round in [false, true] {
                let mut seen = std::vec::Vec::new();
                for page in 0..ZOOM_PAGE_COUNT {
                    let (category, _) = zoom_topic(page);
                    let mut codes = 0;
                    paint_zoom(page, rules, round, |command| match command {
                        Paint::Rect { x, y, w, h, .. } => {
                            assert!(x >= 0 && y >= 0 && w > 0 && h > 0);
                            assert!(x + w <= if round { 466 } else { 240 });
                            assert!(y + h <= if round { 466 } else { 135 });
                        }
                        Paint::Text {
                            cx,
                            y,
                            text,
                            size,
                            color,
                            bold,
                            clip,
                            ..
                        } => {
                            let width = text_width(text, size, bold);
                            let height = text_height(text, size, bold);
                            let x = cx - width / 2;
                            assert!(
                                width <= clip.w && height <= clip.h,
                                "{round} {page}: {text}"
                            );
                            assert!(
                                x >= clip.x && x + width <= clip.x + clip.w,
                                "{round} {page}: {text} x{x} clip{clip:?}"
                            );
                            assert!(
                                y >= clip.y && y + height <= clip.y + clip.h,
                                "{round} {page}: {text} y{y} h{height} clip{clip:?}"
                            );
                            if round {
                                for yy in y..y + height {
                                    for xx in x..x + width {
                                        assert!(
                                            crate::round::inside_circle(xx, yy),
                                            "{text} {xx},{yy}"
                                        );
                                    }
                                }
                            }
                            if color == INK {
                                codes += 1;
                                assert!(size >= if round { 17 } else { 11 });
                            }
                            if let Some(category) = category {
                                if color == WHITE
                                    && y >= if round { 145 } else { 42 }
                                    && clip.x == if round { 40 } else { 1 }
                                {
                                    seen.push((category, std::string::String::from(text)));
                                }
                            }
                        }
                    });
                    if category.is_some() {
                        assert!(codes >= 60 && codes % 10 == 0);
                        if !round {
                            assert_eq!(codes, 60);
                        }
                    } else {
                        assert_eq!(codes, 0);
                    }
                }
                for row in Sheet::new(rules).unwrap().rows() {
                    assert!(
                        seen.iter()
                            .any(|(category, label)| *category == row.category
                                && label == row.label().as_str()),
                        "missing {:?} {} ({round})",
                        row.category,
                        row.label().as_str()
                    );
                    for cell in row.cells {
                        assert_eq!(color(cell), cell.color());
                    }
                }
            }
        }
    }

    #[test]
    fn clipping_handles_negative_empty_and_extreme_rectangles() {
        let bounds = Clip {
            x: 0,
            y: 0,
            w: 135,
            h: 240,
        };
        assert_eq!(
            clip_rect(
                Clip {
                    x: -4,
                    y: -3,
                    w: 10,
                    h: 8
                },
                bounds
            ),
            Some(Clip {
                x: 0,
                y: 0,
                w: 6,
                h: 5
            })
        );
        assert_eq!(
            clip_rect(
                Clip {
                    x: 134,
                    y: 239,
                    w: 10,
                    h: 10
                },
                bounds
            ),
            Some(Clip {
                x: 134,
                y: 239,
                w: 1,
                h: 1
            })
        );
        assert_eq!(
            clip_rect(
                Clip {
                    x: i32::MAX,
                    y: 0,
                    w: i32::MAX,
                    h: 1
                },
                bounds
            ),
            None
        );
        assert_eq!(
            clip_rect(
                Clip {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 1
                },
                bounds
            ),
            None
        );
    }
}

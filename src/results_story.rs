//! A six-page reading guide for the existing matched reference studies.
//! Figures are ending balances; the advanced charts keep their existing units.
use crate::{
    canvas::rgb,
    reference_studies::{self, Selection},
    render::{text_height, text_width},
    simulation::Report,
    simulation_chart::{self as chart, Bounds, Clip, Data, Money, Paint, Viewport},
    text::Text,
};
use core::fmt::Write;

pub(crate) const PAGES: u8 = 6;
const BG: u16 = rgb(3, 7, 14);
const WHITE: u16 = rgb(236, 241, 246);
const MUTED: u16 = rgb(170, 181, 196);
const TRACK: u16 = rgb(48, 64, 82);
const RED: u16 = rgb(255, 91, 108);
const AMBER: u16 = rgb(255, 175, 86);
const GOLD: u16 = chart::AVERAGE;
const BLUE: u16 = chart::MEDIAN;
const SESSIONS: u16 = 1_000;
// The independent raw-session audit is tools/simulation-reference/story-outcomes.json.
const ZERO_ENDINGS: u16 = 313;
const SMALL_ENDINGS: u16 = 307;
#[derive(Clone, Copy)]
struct Figure {
    mean: i64,
    median: i64,
    stopped: u16,
}
const FIGURES: [Figure; 4] = [
    Figure {
        mean: 152_234,
        median: 105_250,
        stopped: 447,
    },
    Figure {
        mean: 1_075_129,
        median: 1_078_375,
        stopped: 0,
    },
    Figure {
        mean: 419_533,
        median: 250,
        stopped: 620,
    },
    Figure {
        mean: 1_745_503,
        median: 1_735_500,
        stopped: 7,
    },
];

pub(crate) fn graph_selection(page: u8) -> Option<Selection> {
    match page {
        3 | 4 => reference_studies::comparison_selection(page == 4, 3).ok(),
        _ => None,
    }
}

type Emit<'e> = dyn for<'a> FnMut(Paint<'a>) + 'e;
pub(crate) fn paint<F: for<'a> FnMut(Paint<'a>)>(
    page: u8,
    round: bool,
    report: Option<&Report>,
    mut emit: F,
) {
    paint_inner(page % PAGES, round, report, &mut emit);
}

fn rect(out: &mut Emit<'_>, x: i32, y: i32, w: i32, h: i32, color: u16) {
    out(Paint::Rect { x, y, w, h, color });
}
#[allow(clippy::too_many_arguments)]
fn label(
    out: &mut Emit<'_>,
    round: bool,
    x: i32,
    y: i32,
    ry: i32,
    value: &str,
    mut size: u8,
    rsize: u8,
    color: u16,
    bold: bool,
    width: i32,
) {
    let (cx, y, mut width) = if round {
        size = rsize;
        (233 + (x - 120) * 3 / 2, ry, width * 3 / 2)
    } else {
        (x, y, width)
    };
    let height = (text_height(value, size, bold) + 3).min(if round { 466 } else { 135 } - y);
    if round {
        let mut left = 0;
        while left < 233
            && !(crate::round::inside_circle(left, y)
                && crate::round::inside_circle(left, y + height - 1))
        {
            left += 1;
        }
        width = width.min(2 * (cx - left).min(466 - left - cx));
    }
    while size > 9 && text_width(value, size, bold) > width {
        size -= 1;
    }
    let clip = Clip {
        x: cx - width / 2,
        y,
        w: width,
        h: height,
    };
    out(Paint::Text {
        cx,
        y,
        text: value,
        size,
        color,
        bold,
        max_width: width,
        clip,
    });
}
fn header(out: &mut Emit<'_>, round: bool, title: &str, subtitle: &str) {
    label(out, round, 120, 2, 44, title, 14, 24, WHITE, true, 224);
    label(out, round, 120, 20, 90, subtitle, 10, 18, MUTED, false, 224);
}
fn footer(out: &mut Emit<'_>, round: bool, page: u8) {
    let mut hint = Text::<64>::new();
    let _ = write!(
        hint,
        "{}/6  {}",
        page + 1,
        if round {
            "RIGHT NEXT  LEFT SETUP"
        } else {
            "GREY NEXT  BLUE SETUP"
        }
    );
    label(
        out,
        round,
        120,
        114,
        405,
        hint.as_str(),
        9,
        16,
        WHITE,
        false,
        224,
    );
    label(
        out,
        round,
        120,
        125,
        427,
        if round {
            "HOLD LEFT: MENU"
        } else {
            "HOLD BLUE: MENU"
        },
        9,
        14,
        MUTED,
        false,
        224,
    );
}
fn bar(out: &mut Emit<'_>, round: bool, y: i32, ry: i32, parts: &[(u16, u16)]) {
    let (x, y, width, height) = if round {
        (53, ry, 360, 26)
    } else {
        (8, y, 224, 10)
    };
    let mut total = 0;
    let mut left = 0;
    for &(count, color) in parts {
        total += i32::from(count);
        let right = width * total / i32::from(SESSIONS);
        rect(out, x + left, y, right - left, height, color);
        left = right;
    }
}
#[allow(clippy::too_many_arguments)]
fn risk(
    out: &mut Emit<'_>,
    round: bool,
    y: i32,
    ry: i32,
    by: i32,
    rby: i32,
    caption: &str,
    stopped: u16,
) {
    label(out, round, 63, y, ry, caption, 12, 21, WHITE, true, 110);
    let mut value = Text::<32>::new();
    let _ = write!(value, "{stopped} stopped");
    label(
        out,
        round,
        180,
        y,
        ry,
        value.as_str(),
        12,
        21,
        RED,
        true,
        110,
    );
    bar(
        out,
        round,
        by,
        rby,
        &[(stopped, RED), (SESSIONS - stopped, TRACK)],
    );
}

#[inline(never)]
fn paint_inner(page: u8, round: bool, report: Option<&Report>, out: &mut Emit<'_>) {
    if let Some(selection) = graph_selection(page)
        && let Some(report) = report.filter(|r| {
            r.point_count == 51
                && reference_studies::configuration(selection).ok() == Some(r.config)
                && r.completed_sessions == SESSIONS
        })
    {
        let data = StoryGraph(report);
        // Retain every axis label and the visible-range strip; only substitute
        // the two original navigation lines with presentation controls.
        chart::paint(&data, &Viewport::new(report.point_count), round, |p| {
            if !matches!(p, Paint::Text { y, .. } if y >= if round { 410 } else { 120 }) {
                out(p);
            }
        });
        let mut hint = Text::<64>::new();
        let _ = write!(
            hint,
            "{}/6  {}",
            page + 1,
            if round {
                "RIGHT NEXT  LEFT SETUP"
            } else {
                "GREY NEXT  BLUE SETUP"
            }
        );
        label(
            out,
            round,
            120,
            120,
            410,
            hint.as_str(),
            8,
            16,
            WHITE,
            false,
            224,
        );
        label(
            out,
            round,
            120,
            128,
            434,
            if round {
                "HOLD LEFT: MENU"
            } else {
                "HOLD BLUE: MENU"
            },
            8,
            13,
            MUTED,
            false,
            224,
        );
        return;
    }
    rect(
        out,
        0,
        0,
        if round { 466 } else { 240 },
        if round { 466 } else { 135 },
        BG,
    );
    match page {
        0 => {
            header(
                out,
                round,
                "BANKROLL CHANGES RISK",
                "Up to 100k rounds / 1,000 sessions",
            );
            risk(
                out,
                round,
                38,
                140,
                54,
                178,
                "Start $1,000",
                FIGURES[2].stopped,
            );
            risk(
                out,
                round,
                71,
                240,
                87,
                278,
                "Start $10,000",
                FIGURES[3].stopped,
            );
            label(
                out,
                round,
                120,
                100,
                340,
                "Same $5-$60 bets. Stop below $5.",
                10,
                18,
                WHITE,
                false,
                224,
            );
        }
        1 => {
            header(
                out,
                round,
                "MEDIAN: MIDDLE FINISH",
                "$1,000 start / 100k round limit",
            );
            let mut value = Text::<32>::new();
            let _ = write!(value, "{} LEFT", Money(FIGURES[2].median));
            label(
                out,
                round,
                120,
                36,
                137,
                value.as_str(),
                23,
                32,
                BLUE,
                true,
                224,
            );
            label(
                out,
                round,
                120,
                66,
                199,
                "Middle 2 of 1,000: $2.50 each.",
                11,
                19,
                WHITE,
                true,
                224,
            );
            bar(
                out,
                round,
                83,
                248,
                &[
                    (ZERO_ENDINGS, RED),
                    (SMALL_ENDINGS, AMBER),
                    (SESSIONS - ZERO_ENDINGS - SMALL_ENDINGS, TRACK),
                ],
            );
            let (cx, y, h) = if round { (233, 242, 38) } else { (120, 79, 18) };
            rect(out, cx - 1, y, 2, h, BLUE);
            for (x, name) in [(43, "313: $0"), (112, "307: $2.50"), (190, "380: $5+")] {
                label(out, round, x, 96, 293, name, 10, 18, WHITE, true, 60);
            }
        }
        2 => {
            header(
                out,
                round,
                "AVERAGE VS MIDDLE",
                "Both numbers are money left",
            );
            for (x, name, amount, color) in [
                (60, "AVERAGE LEFT", FIGURES[2].mean, GOLD),
                (180, "MEDIAN LEFT", FIGURES[2].median, BLUE),
            ] {
                label(out, round, x, 38, 144, name, 11, 18, color, true, 110);
                let mut value = Text::<32>::new();
                let _ = write!(value, "{}", Money(amount));
                label(
                    out,
                    round,
                    x,
                    55,
                    180,
                    value.as_str(),
                    21,
                    29,
                    color,
                    true,
                    110,
                );
            }
            label(
                out,
                round,
                120,
                84,
                270,
                "Average: total money / 1,000",
                11,
                19,
                WHITE,
                true,
                224,
            );
            label(
                out,
                round,
                120,
                100,
                318,
                "Big winners lift that number.",
                10,
                18,
                MUTED,
                false,
                224,
            );
        }
        5 => {
            header(
                out,
                round,
                "LONGER PLAY, MORE RISK",
                "$1,000 start / 1,000 sessions",
            );
            risk(
                out,
                round,
                38,
                140,
                54,
                178,
                "10k rounds",
                FIGURES[0].stopped,
            );
            risk(
                out,
                round,
                71,
                240,
                87,
                278,
                "100k rounds",
                FIGURES[2].stopped,
            );
            label(
                out,
                round,
                120,
                100,
                340,
                "No money added after stopping.",
                10,
                18,
                WHITE,
                false,
                224,
            );
        }
        _ => {
            header(out, round, "EXAMPLE GRAPH", "Same rules, bets and sessions");
            label(
                out,
                round,
                120,
                58,
                215,
                "Preparing recorded example...",
                13,
                22,
                WHITE,
                true,
                224,
            );
        }
    }
    footer(out, round, page);
}

struct StoryGraph<'a>(&'a Report);
impl Data for StoryGraph<'_> {
    fn len(&self) -> usize {
        self.0.point_count
    }
    fn point(&self, index: usize) -> chart::Point {
        let p = self.0.points[index];
        chart::Point {
            round: p.round,
            mean: p.mean,
            median: p.median,
            p10: p.p10,
            p25: p.p25,
            p75: p.p75,
            p90: p.p90,
        }
    }
    fn start_cents(&self) -> i64 {
        self.0.config.starting_bankroll
    }
    fn title(&self) -> &str {
        if self.start_cents() == 100_000 {
            "Start $1,000"
        } else {
            "Start $10,000"
        }
    }
    fn badge(&self) -> Option<(&str, u16)> {
        Some(("PAIRED", SESSIONS))
    }
    fn browse_mode(&self) -> bool {
        true
    }
    fn setup(&self) -> Option<(u8, i64, i64)> {
        Some((6, 500, self.start_cents()))
    }
    fn common_bounds(&self) -> Option<Bounds> {
        reference_studies::comparison_bounds(3)
            .ok()
            .map(|(a, b)| Bounds::new(a, b))
    }
    fn stopping(&self, index: usize) -> Option<(u16, u16)> {
        self.0
            .points()
            .get(index)
            .map(|p| (p.below_minimum, SESSIONS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{boxed::Box, vec};
    #[test]
    fn every_story_figure_matches_the_existing_reference_bank() {
        let mut storage = vec![0; reference_studies::UNPACKED_BYTES];
        let mut decoder = Box::new(reference_studies::DecompressorOxide::new());
        let bank = reference_studies::load_with_decoder(&mut storage, &mut decoder).unwrap();
        let mut report = Box::new(Report::EMPTY);
        for (i, figure) in FIGURES.iter().enumerate() {
            bank.fill_report(
                reference_studies::comparison_selection(i % 2 == 1, 2 + i / 2).unwrap(),
                &mut report,
            )
            .unwrap();
            let p = report.points[50];
            assert_eq!(
                (p.mean, p.median, p.below_minimum),
                (figure.mean, figure.median, figure.stopped)
            );
        }
        assert_eq!(ZERO_ENDINGS + SMALL_ENDINGS, FIGURES[2].stopped);
    }
    #[test]
    fn story_pages_use_complete_readable_text_and_shared_balance_units() {
        for round in [false, true] {
            for page in 0..PAGES {
                paint(page, round, None, |p| {
                    if let Paint::Text {
                        text,
                        size,
                        bold,
                        clip,
                        ..
                    } = p
                    {
                        assert!(text_width(text, size, bold) <= clip.w, "{page}: {text}");
                        assert!(text_height(text, size, bold) <= clip.h, "{page}: {text}");
                        assert!(
                            clip.x >= 0
                                && clip.y >= 0
                                && clip.x + clip.w <= if round { 466 } else { 240 }
                        );
                        assert!(
                            clip.y + clip.h <= if round { 466 } else { 135 },
                            "{page}: {text}"
                        );
                    }
                });
            }
        }
    }
}

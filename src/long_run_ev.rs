//! Draw-only comparison of simulated strategies. It never uses the live shoe or bankroll.
use crate::{
    app::App,
    canvas::rgb,
    render::{Align, TextStyle},
    text::{Cash, Text},
    widgets::{GOLD, MUTED, WHITE, Widgets},
};
use core::fmt::Write;

include!("long_run_ev_data.rs");

pub(crate) const METHODS: [&str; 3] = ["Basic flat $5", "Hi-Lo flat $5", "Hi-Lo $5-$60"];
pub(crate) const HORIZONS: [usize; 4] = [10000, 1000, 2000, 5000];
const ROUND_LABELS: [&str; 4] = ["10,000", "1,000", "2,000", "5,000"];
const SCALE_STEPS: [i32; 4] = [50000, 25000, 25000, 50000];
const START_CENTS: i32 = 100000;
const CHART_BACKGROUND: u16 = rgb(16, 25, 36);
const OUTER_BAND: u16 = rgb(34, 56, 80);
const INNER_BAND: u16 = rgb(62, 98, 137);
const START_LINE: u16 = rgb(183, 197, 212);
pub(crate) const LEGEND: [(&str, u16, bool); 4] = [
    ("Median", GOLD, true),
    ("Middle 80%", OUTER_BAND, false),
    ("Middle 50%", INNER_BAND, false),
    ("$1,000 start", START_LINE, true),
];

pub(crate) struct Report {
    method: usize,
    horizon: usize,
    points: &'static [[i32; 5]],
    low: i32,
    high: i32,
}

impl Report {
    pub(crate) fn new(method: usize, horizon: usize) -> Self {
        let end = HORIZONS[horizon] / 20;
        let step = SCALE_STEPS[horizon];
        let (low, high) = BALANCE_CENTS
            .iter()
            .flat_map(|row| row[..=end].iter().copied())
            .fold((START_CENTS, START_CENTS), |(low, high), point| {
                (low.min(point[0]), high.max(point[4]))
            });
        Self {
            method,
            horizon,
            points: &BALANCE_CENTS[method][..=end],
            low: low.div_euclid(step) * step,
            high: ((high + step - 1) / step).max(START_CENTS / step + 1) * step,
        }
    }

    pub(crate) fn method_name(&self) -> &'static str {
        METHODS[self.method]
    }

    pub(crate) fn rounds(&self) -> Text<32> {
        let mut text = Text::new();
        let _ = write!(text, "Up to {} rounds", ROUND_LABELS[self.horizon]);
        text
    }

    pub(crate) fn median(&self) -> Text<48> {
        let mut text = Text::new();
        let _ = write!(
            text,
            "Median finish {}",
            Balance(self.points[self.points.len() - 1][2]),
        );
        text
    }

    pub(crate) fn summary(&self) -> Text<64> {
        let rate = BELOW_MINIMUM_BP[self.method][self.horizon];
        let mut text = Text::new();
        let _ = write!(
            text,
            "Avg net {}  /  Ran below $5 {}.{:02}%",
            Cash(i64::from(MEAN_NET_CENTS[self.method][self.horizon]), true),
            rate / 100,
            rate % 100,
        );
        text
    }

    fn y(&self, value: i32, top: i32, height: i32) -> i32 {
        top + (self.high - value) * (height - 1) / (self.high - self.low)
    }

    pub(crate) fn plot(
        &self,
        (left, top, width, height): (i32, i32, i32, i32),
        mut rect: impl FnMut(i32, i32, i32, i32, u16),
    ) {
        rect(left, top, width, height, CHART_BACKGROUND);
        let start = self.y(START_CENTS, top, height);
        let dash = if width >= 260 { 4 } else { 2 };
        let thickness = if width >= 260 { 2 } else { 1 };
        let mut previous = start;
        for x in 0..width {
            let point = self.points[x as usize * (self.points.len() - 1) / (width - 1) as usize];
            let [p10, p25, p50, p75, p90] = point.map(|value| self.y(value, top, height));
            let column = left + x;
            rect(column, p90, 1, p10 - p90 + 1, OUTER_BAND);
            rect(column, p75, 1, p25 - p75 + 1, INNER_BAND);
            if x % (dash * 2) < dash {
                rect(column, start, 1, 1, START_LINE);
            }
            let median_bottom = (p50.max(previous) + thickness).min(top + height);
            rect(
                column,
                p50.min(previous),
                1,
                median_bottom - p50.min(previous),
                GOLD,
            );
            previous = p50;
        }
    }

    pub(crate) fn axes(
        &self,
        top: i32,
        height: i32,
        text_height: i32,
        mut label: impl FnMut(i32, &str),
    ) {
        for value in [self.high, START_CENTS, self.low] {
            let y = self.y(value, top, height);
            if value == START_CENTS && (y < top + text_height || y > top + height - text_height) {
                continue;
            }
            let mut tick = Text::<16>::new();
            let _ = write!(tick, "{}", Balance(value));
            label(
                (y - text_height / 2).clamp(top, top + height - text_height),
                tick.as_str(),
            );
        }
    }
}

struct Balance(i32);
impl core::fmt::Display for Balance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let dollars = self.0 / 100;
        if dollars >= 1000 {
            write!(f, "${},{:03}", dollars / 1000, dollars % 1000)?;
        } else {
            write!(f, "${dollars}")?;
        }
        if self.0 % 100 != 0 {
            write!(f, ".{:02}", self.0 % 100)?;
        }
        Ok(())
    }
}

pub(crate) fn draw_compact(app: &mut App) {
    let report = Report::new(app.selected, app.page);
    let mut w = Widgets {
        frame: &mut app.frame,
        renderer: &mut app.renderer,
    };
    w.frame.clear(crate::widgets::BG);
    w.label(
        (8, 2),
        "LONG-RUN EV",
        TextStyle {
            size: 14,
            bold: true,
            color: GOLD,
            align: Align::Left,
        },
    );
    w.label(
        (232, 4),
        report.method_name(),
        TextStyle {
            size: 12,
            bold: true,
            color: WHITE,
            align: Align::Right,
        },
    );
    w.label(
        (232, 19),
        report.rounds().as_str(),
        TextStyle {
            size: 9,
            bold: false,
            color: MUTED,
            align: Align::Right,
        },
    );
    w.label(
        (8, 18),
        report.median().as_str(),
        TextStyle {
            size: 13,
            bold: true,
            color: GOLD,
            align: Align::Left,
        },
    );
    w.label(
        (8, 34),
        report.summary().as_str(),
        TextStyle {
            size: 10,
            bold: false,
            color: MUTED,
            align: Align::Left,
        },
    );
    let (top, height) = (47, 60);
    report.plot((8, top, 179, height), |x, y, width, height, color| {
        w.frame.rect(x, y, width, height, color);
    });
    report.axes(top, height, 9, |y, tick| {
        w.label(
            (232, y),
            tick,
            TextStyle {
                size: 9,
                bold: false,
                color: MUTED,
                align: Align::Right,
            },
        );
    });
    for (index, (label, color, line)) in LEGEND.into_iter().enumerate() {
        let x = 8 + index as i32 * 56;
        w.frame
            .rect(x, 112 + i32::from(line), 7, if line { 2 } else { 5 }, color);
        w.label(
            (x + 11, 110),
            label,
            TextStyle {
                size: 8,
                bold: false,
                color: WHITE,
                align: Align::Left,
            },
        );
    }
    w.footer("GREY: STRATEGY   BLUE: ROUNDS");
}

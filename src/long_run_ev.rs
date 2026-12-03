//! Draw-only comparison of simulated strategies. It never uses the live shoe or bankroll.
use crate::{
    app::App,
    canvas::rgb,
    render::{Align, TextStyle, text_width},
    text::{Cash, Text},
    widgets::{DARK, GOLD, MUTED, WHITE, Widgets},
};
use core::fmt::Write;

include!("long_run_ev_data.rs");
#[path = "long_run_ev_scenarios.rs"]
#[allow(dead_code)] // Generated audit totals also remain available to the host tooling.
mod scenarios;

pub(crate) const DECKS: [u8; 3] = scenarios::DECKS;
pub(crate) const BASES: [i32; 3] = scenarios::BASE_CENTS;
pub(crate) const SCENARIO_COUNT: u8 = (DECKS.len() * BASES.len()) as u8;
pub(crate) const DEFAULT_SCENARIO: u8 = BASES.len() as u8;

pub(crate) fn scenario_choices(scenario: u8) -> (usize, usize) {
    let scene = usize::from(scenario);
    (scene / BASES.len(), scene % BASES.len())
}

pub(crate) fn change_scenario(scenario: u8, deck: bool) -> u8 {
    let (mut decks, mut base) = scenario_choices(scenario);
    if deck {
        decks = (decks + 1) % DECKS.len();
    } else {
        base = (base + 1) % BASES.len();
    }
    (decks * BASES.len() + base) as u8
}

pub(crate) const METHOD_COUNT: usize = 3;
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
    decks: u8,
    base: i32,
    mean: i32,
    below: u16,
    points: &'static [[i32; 5]],
    low: i32,
    high: i32,
}

impl Report {
    pub(crate) fn new(scenario: u8, method: usize, horizon: usize) -> Self {
        let (deck, base) = scenario_choices(scenario);
        let scenario_offset = usize::from(scenario) * METHOD_COUNT;
        let series = scenario_offset + method;
        let (all, mean, below): ([&[[i32; 5]]; METHOD_COUNT], i32, u16) = if scenario
            == DEFAULT_SCENARIO
        {
            let end = HORIZONS[horizon] / 20;
            (
                core::array::from_fn(|i| &BALANCE_CENTS[i][..=end]),
                MEAN_NET_CENTS[method][horizon],
                BELOW_MINIMUM_BP[method][horizon],
            )
        } else {
            let data_horizon =
                (horizon + scenarios::HORIZONS.len() - 1) % scenarios::HORIZONS.len();
            let end = scenarios::HORIZONS[data_horizon] / 200;
            (
                core::array::from_fn(|i| &scenarios::BALANCE_CENTS[scenario_offset + i][..=end]),
                scenarios::MEAN_NET_CENTS[series][data_horizon],
                scenarios::BELOW_BASE_BP[series][data_horizon],
            )
        };
        let step = SCALE_STEPS[horizon];
        let (low, high) = all
            .into_iter()
            .flatten()
            .fold((START_CENTS, START_CENTS), |(low, high), point| {
                (low.min(point[0]), high.max(point[4]))
            });
        Self {
            method,
            horizon,
            decks: DECKS[deck],
            base: BASES[base] / 100,
            mean,
            below,
            points: all[method],
            low: low.div_euclid(step) * step,
            high: ((high + step - 1) / step).max(START_CENTS / step + 1) * step,
        }
    }

    pub(crate) fn method_name(&self) -> Text<40> {
        let mut name = Text::new();
        let base = self.base;
        let _ = match (self.decks, self.method) {
            (_, 0) => write!(name, "Basic flat ${base}"),
            (1, 1) => write!(name, "Basic + count ${base}"),
            (1, _) => write!(name, "Counted ${base}-${}", base * 12),
            (_, 1) => write!(name, "Hi-Lo flat ${base}"),
            _ => write!(name, "Hi-Lo ${base}-${}", base * 12),
        };
        name
    }

    pub(crate) fn context(&self) -> Text<64> {
        let mut text = Text::new();
        let _ = write!(
            text,
            "{}D / ${} min / {}",
            self.decks,
            self.base,
            self.rounds().as_str()
        );
        text
    }

    fn compact_context(&self) -> Text<40> {
        let mut text = Text::new();
        let _ = write!(
            text,
            "{}D / {} rounds max",
            self.decks, ROUND_LABELS[self.horizon]
        );
        text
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
        let rate = self.below;
        let mut text = Text::new();
        let _ = write!(
            text,
            "Avg net {}  /  Below ${} {}.{:02}%",
            Cash(i64::from(self.mean), true),
            self.base,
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
    let report = Report::new(app.long_run_scenario, app.selected, app.page);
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
        report.method_name().as_str(),
        TextStyle {
            size: 12,
            bold: true,
            color: WHITE,
            align: Align::Right,
        },
    );
    let context = report.compact_context();
    let median = report.median();
    let mut context_size = 9;
    while context_size > 7
        && text_width(context.as_str(), context_size, false) + text_width(median.as_str(), 13, true)
            > 217
    {
        context_size -= 1;
    }
    w.label(
        (232, 19),
        context.as_str(),
        TextStyle {
            size: context_size,
            bold: false,
            color: MUTED,
            align: Align::Right,
        },
    );
    w.label(
        (8, 18),
        median.as_str(),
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
    w.frame.rect(0, 121, 240, 14, DARK);
    w.label(
        (120, 124),
        "GREY PLAN   BLUE ROUNDS   HOLD BLUE SETUP",
        TextStyle {
            size: 9,
            bold: false,
            color: MUTED,
            align: Align::Center,
        },
    );
}

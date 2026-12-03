//! Draw-only comparison of simulated strategies. It never uses the live shoe or bankroll.
use crate::{
    app::App,
    canvas::rgb,
    render::{Align, TextStyle, text_width},
    rules::{Profile, Rules},
    text::Text,
    widgets::{DARK, GOLD, MUTED, WHITE, Widgets},
};
use core::fmt::Write;

#[path = "long_run_ev_codec.rs"]
mod codec;
#[path = "packed_ev_data.rs"]
#[allow(dead_code)] // The standard error is retained in the generated data for audit.
mod data;

pub(crate) const DECKS: [u8; 3] = data::DECKS;
pub(crate) const BASES: [i32; 3] = data::BASE_CENTS;
pub(crate) const SCENARIO_COUNT: u8 =
    (data::RULE_PROFILE_IDS.len() * DECKS.len() * BASES.len()) as u8;
pub(crate) const DEFAULT_SCENARIO: u8 = BASES.len() as u8;

pub(crate) fn scenario_choices(scenario: u8) -> (usize, usize, usize) {
    let scene = usize::from(scenario);
    (
        scene / (BASES.len() * DECKS.len()),
        scene / BASES.len() % DECKS.len(),
        scene % BASES.len(),
    )
}

pub(crate) fn change_scenario(scenario: u8, row: usize) -> u8 {
    let (mut shape, mut deck, mut base) = scenario_choices(scenario);
    match row {
        0 => deck = (deck + 1) % DECKS.len(),
        1 => base = (base + 1) % BASES.len(),
        3 => shape = (shape + 1) % data::RULE_PROFILE_IDS.len(),
        _ => return scenario,
    }
    ((shape * DECKS.len() + deck) * BASES.len() + base) as u8
}

fn profile(shape: usize) -> Rules {
    Rules::for_profile(Profile::from_id(data::RULE_PROFILE_IDS[shape]).unwrap())
}

pub(crate) fn rule_label(shape: usize) -> Text<32> {
    let rules = profile(shape);
    let mut text = Text::new();
    let _ = write!(
        text,
        "{} {} {} {}:{}",
        if rules.hit_soft_17 { "H17" } else { "S17" },
        if rules.double_after_split {
            "DAS"
        } else {
            "nDAS"
        },
        if rules.late_surrender { "LS" } else { "nLS" },
        rules.blackjack_numerator,
        rules.blackjack_denominator,
    );
    text
}

pub(crate) const METHOD_COUNT: usize = 3;
pub(crate) const DETAIL_PAGES: usize = 5;
// Keep the first opening on the previously documented 10,000-round chart.
const HORIZON_ORDER: [usize; 5] = [2, 3, 4, 0, 1];
pub(crate) const HORIZON_COUNT: usize = HORIZON_ORDER.len();
const LEGACY_HORIZON_COUNT: usize = 4;
const SCALE_STEPS: [i32; 5] = [25000, 25000, 50000, 100000, 250000];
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

// The private checkpoint already stored the setup cursor with four horizons.
// Append the fifth without changing which plan the old values select.
pub(crate) fn encode_selection(plan: usize, horizon: usize) -> usize {
    if horizon < LEGACY_HORIZON_COUNT {
        plan * LEGACY_HORIZON_COUNT + horizon
    } else {
        METHOD_COUNT * LEGACY_HORIZON_COUNT + plan
    }
}

pub(crate) fn decode_selection(cursor: usize) -> (usize, usize) {
    if cursor < METHOD_COUNT * LEGACY_HORIZON_COUNT {
        (cursor / LEGACY_HORIZON_COUNT, cursor % LEGACY_HORIZON_COUNT)
    } else {
        (
            cursor - METHOD_COUNT * LEGACY_HORIZON_COUNT,
            LEGACY_HORIZON_COUNT,
        )
    }
}

pub(crate) struct Report {
    method: usize,
    horizon: usize,
    shape: usize,
    decks: u8,
    base: i32,
    samples: u16,
    mean: i32,
    below: u16,
    ahead: u16,
    mean_played: u32,
    points: [[i32; 8]; 51],
    low: i32,
    high: i32,
}

impl Report {
    pub(crate) fn new(scenario: u8, method: usize, page: usize) -> Option<Self> {
        let horizon = *HORIZON_ORDER.get(page)?;
        if scenario >= SCENARIO_COUNT || method >= METHOD_COUNT {
            return None;
        }
        let (shape, deck, base) = scenario_choices(scenario);
        let first = usize::from(scenario) * METHOD_COUNT;
        let series = first + method;
        let group = usize::from(shape != 0);
        let selected = data::HORIZON_POINT_MAPS[group][horizon].map(u16::from);
        let mut points = [[0; 8]; 51];
        let (mut low, mut high) = (START_CENTS, START_CENTS);
        // Use one scratch array for the shared scale, decoding the selected plan last.
        for offset in 1..=METHOD_COUNT {
            let curve = first + (method + offset) % METHOD_COUNT;
            let record = usize::from(*data::CURVE_RECORD.get(curve)?);
            let [begin, end] = data::RECORD_OFFSETS.get(record..record + 2)? else {
                return None;
            };
            let bytes = data::PACKED.get(*begin as usize..*end as usize)?;
            codec::decode_selected(
                bytes,
                usize::from(data::POINTS_BY_RULE[shape]),
                5,
                &selected,
                &mut points,
            )
            .ok()?;
            for point in &points {
                low = low.min(point[0]);
                high = high.max(point[4]);
            }
        }
        let step = SCALE_STEPS[horizon];
        Some(Self {
            method,
            horizon,
            shape,
            decks: DECKS[deck],
            base: BASES[base] / 100,
            samples: data::SAMPLES_BY_RULE_HORIZON[shape][horizon],
            mean: data::MEAN_BALANCE_CENTS[series][horizon] - START_CENTS,
            below: data::BELOW_BASE_BP[series][horizon],
            ahead: data::ABOVE_START_BP[series][horizon],
            mean_played: data::MEAN_ACTUAL_ROUNDS[series][horizon],
            points,
            low: low.div_euclid(step) * step,
            high: ((high + step - 1) / step).max(START_CENTS / step + 1) * step,
        })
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

    pub(crate) fn context(&self) -> Text<48> {
        let mut text = Text::new();
        let _ = write!(
            text,
            "{}D / {}",
            self.decks,
            rule_label(self.shape).as_str(),
        );
        text
    }

    pub(crate) fn cohort(&self) -> Text<64> {
        let mut text = Text::new();
        let _ = write!(
            text,
            "{} / {}",
            self.sessions().as_str(),
            self.limit().as_str(),
        );
        text
    }

    pub(crate) fn sessions(&self) -> Text<32> {
        let mut text = Text::new();
        let _ = write!(
            text,
            "{} simulated sessions",
            Grouped(u32::from(self.samples))
        );
        text
    }

    pub(crate) fn limit(&self) -> Text<40> {
        let mut text = Text::new();
        let _ = write!(text, "Up to {} each", self.endpoint().as_str());
        text
    }

    pub(crate) fn endpoint(&self) -> Text<24> {
        let mut text = Text::new();
        let _ = write!(text, "{} rounds", Grouped(data::HORIZONS[self.horizon]));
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

    pub(crate) fn reading_help(&self, page: usize) -> [Text<96>; 5] {
        let mut rows: [Text<96>; 5] = core::array::from_fn(|_| Text::new());
        if page == 2 {
            let end = self.points[self.points.len() - 1];
            let _ = write!(rows[0], "$1,000 start -> median {}", Balance(end[2]));
            let sign = if self.mean > 0 {
                "+"
            } else if self.mean < 0 {
                "-"
            } else {
                ""
            };
            let _ = write!(rows[1], "Average net {sign}{}", Balance(self.mean.abs()));
            let _ = write!(
                rows[2],
                "Middle 80%: {} to {}",
                Balance(end[0]),
                Balance(end[4])
            );
            let _ = write!(
                rows[3],
                "Stopped below ${}: {}",
                self.base,
                Percent(self.below)
            );
            let _ = rows[4].write_str("Big wins lift averages. Results vary.");
        } else if page == 1 {
            for (row, text) in rows.iter_mut().zip([
                "Gold = median (middle balance).",
                "Dark band: middle 8 in 10 balances.",
                "Light band: middle 5 in 10 balances.",
                "Dashed line = $1,000 start.",
                "Average net = total net / sessions.",
            ]) {
                let _ = row.write_str(text);
            }
        } else {
            for (row, text) in rows.iter_mut().zip([
                "GREY: choose the play / bet plan.",
                "BLUE: choose the round limit.",
                "Hold BLUE: decks, bets and rules.",
                "Across: rounds. Higher: more money.",
                "GREY on these pages: read more.",
            ]) {
                let _ = row.write_str(text);
            }
        }
        rows
    }

    pub(crate) fn details(&self, assumptions: bool) -> [Text<64>; 4] {
        let mut rows: [Text<64>; 4] = core::array::from_fn(|_| Text::new());
        if assumptions {
            let _ = write!(rows[0], "$1,000 start / No reloads");
            let _ = write!(rows[1], "${} minimum / $500 maximum", self.base);
            let _ = write!(rows[2], "Stop when balance drops below ${}", self.base);
            let (decks, pen) = if self.decks == 1 {
                ("1 deck", 38)
            } else {
                ("Shoe", 75)
            };
            let _ = write!(rows[3], "{decks} cut marker {pen}% / Solo play");
        } else {
            let sign = if self.mean < 0 {
                "-"
            } else if self.mean > 0 {
                "+"
            } else {
                ""
            };
            let _ = write!(rows[0], "Average net {sign}{}", Balance(self.mean.abs()));
            let _ = write!(rows[1], "Finished above start {}", Percent(self.ahead));
            let _ = write!(rows[2], "Ran below ${} {}", self.base, Percent(self.below));
            let _ = write!(
                rows[3],
                "Average rounds played {}",
                Grouped(self.mean_played)
            );
        }
        rows
    }

    fn y(&self, value: i32, top: i32, height: i32) -> i32 {
        top + (i64::from(self.high - value) * i64::from(height - 1)
            / i64::from(self.high - self.low)) as i32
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
            let span = (width - 1) as usize;
            let scaled = x as usize * (self.points.len() - 1);
            let left_index = scaled / span;
            let right_index = (left_index + 1).min(self.points.len() - 1);
            let fraction = (scaled % span) as i64;
            let [p10, p25, p50, p75, p90] = core::array::from_fn(|i| {
                let start = i64::from(self.points[left_index][i]);
                let end = i64::from(self.points[right_index][i]);
                let value = start + (end - start) * fraction / span as i64;
                self.y(value as i32, top, height)
            });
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
            let label_top = (y - text_height / 2).clamp(top, top + height - text_height);
            if value == START_CENTS
                && (label_top <= top + text_height
                    || label_top + text_height >= top + height - text_height)
            {
                continue;
            }
            let mut tick = Text::<16>::new();
            let _ = write!(tick, "{}", Balance(value));
            label(label_top, tick.as_str());
        }
    }
}

struct Balance(i32);
impl core::fmt::Display for Balance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let amount = self.0.unsigned_abs();
        write!(f, "${}", Grouped(amount / 100))?;
        if !amount.is_multiple_of(100) {
            write!(f, ".{:02}", amount % 100)?;
        }
        Ok(())
    }
}

struct Percent(u16);
impl core::fmt::Display for Percent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{:02}%", self.0 / 100, self.0 % 100)
    }
}

struct Grouped(u32);
impl core::fmt::Display for Grouped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 < 1000 {
            write!(f, "{}", self.0)
        } else {
            write!(f, "{},{:03}", Grouped(self.0 / 1000), self.0 % 1000)
        }
    }
}

fn label(w: &mut Widgets<'_>, x: i32, y: i32, s: &str, style: TextStyle, limit: i32) {
    let mut style = style;
    while style.size > 8 && text_width(s, style.size, style.bold) > limit {
        style.size -= 1;
    }
    w.label((x, y), s, style);
}

pub(crate) fn draw_compact(app: &mut App) {
    let details = app.view == crate::app::View::LongRunEvDetails;
    let (plan, horizon) = if details {
        decode_selection(app.page)
    } else {
        (app.selected, app.page)
    };
    let mut w = Widgets {
        frame: &mut app.frame,
        renderer: &mut app.renderer,
    };
    w.frame.clear(crate::widgets::BG);
    let Some(report) = Report::new(app.long_run_scenario, plan, horizon) else {
        w.title("SIMULATION", Some("Simulation data unavailable"), false);
        return;
    };
    if details {
        let selection = app.selected % DETAIL_PAGES;
        w.title(
            [
                "USE THIS GRAPH  1/5",
                "READ THE LINES  2/5",
                "WORKED EXAMPLE  3/5",
                "OUTCOMES  4/5",
                "ASSUMPTIONS  5/5",
            ][selection],
            None,
            false,
        );
        let mut context = Text::<96>::new();
        let _ = write!(
            context,
            "{} / {}",
            report.method_name().as_str(),
            report.context().as_str()
        );
        let cohort = report.cohort();
        for (y, text) in [(20, context.as_str()), (31, cohort.as_str())] {
            label(
                &mut w,
                8,
                y,
                text,
                TextStyle {
                    size: 9,
                    bold: false,
                    color: MUTED,
                    align: Align::Left,
                },
                224,
            );
        }
        if selection < 3 {
            for (row, text) in report.reading_help(selection).iter().enumerate() {
                label(
                    &mut w,
                    8,
                    46 + row as i32 * 14,
                    text.as_str(),
                    TextStyle {
                        size: 12,
                        bold: row == 0 && selection == 2,
                        color: if row == 0 && selection == 2 {
                            GOLD
                        } else {
                            WHITE
                        },
                        align: Align::Left,
                    },
                    224,
                );
            }
        } else {
            for (row, text) in report.details(selection == 4).iter().enumerate() {
                label(
                    &mut w,
                    8,
                    46 + row as i32 * 17,
                    text.as_str(),
                    TextStyle {
                        size: 13,
                        bold: row == 0,
                        color: if row == 0 { GOLD } else { WHITE },
                        align: Align::Left,
                    },
                    224,
                );
            }
        }
        w.footer("GREY: PAGE   BLUE: SETUP");
        return;
    }
    w.label(
        (8, 2),
        "SIMULATION",
        TextStyle {
            size: 14,
            bold: true,
            color: GOLD,
            align: Align::Left,
        },
    );
    label(
        &mut w,
        232,
        4,
        report.method_name().as_str(),
        TextStyle {
            size: 12,
            bold: true,
            color: WHITE,
            align: Align::Right,
        },
        122,
    );
    label(
        &mut w,
        8,
        18,
        report.cohort().as_str(),
        TextStyle {
            size: 10,
            bold: false,
            color: MUTED,
            align: Align::Left,
        },
        224,
    );
    let median = report.median();
    let context = report.context();
    let context_width = text_width(context.as_str(), 9, false);
    label(
        &mut w,
        8,
        32,
        median.as_str(),
        TextStyle {
            size: 13,
            bold: true,
            color: GOLD,
            align: Align::Left,
        },
        216 - context_width,
    );
    w.label(
        (232, 34),
        context.as_str(),
        TextStyle {
            size: 9,
            bold: false,
            color: MUTED,
            align: Align::Right,
        },
    );
    let (top, height) = (49, 50);
    report.plot((8, top, 169, height), |x, y, width, height, color| {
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
    for (x, text, align) in [
        (8, "0", Align::Left),
        (177, report.endpoint().as_str(), Align::Right),
    ] {
        w.label(
            (x, 100),
            text,
            TextStyle {
                size: 8,
                bold: false,
                color: MUTED,
                align,
            },
        );
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worked_examples_keep_the_selected_cohort_units_and_endpoints() {
        for scenario in 0..SCENARIO_COUNT {
            for method in 0..METHOD_COUNT {
                for horizon in 0..HORIZON_COUNT {
                    let report = Report::new(scenario, method, horizon).unwrap();
                    let lines = report.reading_help(2);
                    let end = report.points[report.points.len() - 1];
                    let mut expected = Text::<96>::new();
                    let _ = write!(
                        expected,
                        "Middle 80%: {} to {}",
                        Balance(end[0]),
                        Balance(end[4])
                    );
                    assert_eq!(lines[2].as_str(), expected.as_str());
                    assert!(
                        lines[0]
                            .as_str()
                            .contains(std::format!("{}", Balance(end[2])).as_str())
                    );
                    for (index, line) in lines.iter().enumerate() {
                        assert!(!line.as_str().is_empty() && line.as_str().len() < 95);
                        let mut size = 12;
                        while size > 8 && text_width(line.as_str(), size, index == 0) > 224 {
                            size -= 1;
                        }
                        assert!(
                            size >= 9,
                            "{}D {} {horizon}: {}",
                            report.decks,
                            method,
                            line.as_str()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn simulation_heading_and_plan_labels_do_not_collide() {
        for scenario in 0..SCENARIO_COUNT {
            for method in 0..METHOD_COUNT {
                let report = Report::new(scenario, method, 0).unwrap();
                let name = report.method_name();
                let mut size = 12;
                while size > 8 && crate::render::text_width(name.as_str(), size, true) > 122 {
                    size -= 1;
                }
                assert!(
                    8 + crate::render::text_width("SIMULATION", 14, true) + 8
                        <= 232 - crate::render::text_width(name.as_str(), size, true)
                );
            }
        }
    }

    #[test]
    fn all_native_graphs_use_one_cohort_and_share_the_plan_scale() {
        for scenario in 0..SCENARIO_COUNT {
            let (shape, _, _) = scenario_choices(scenario);
            for (page, &horizon) in HORIZON_ORDER.iter().enumerate() {
                let baseline = Report::new(scenario, 0, page).unwrap();
                for method in 0..METHOD_COUNT {
                    let report = Report::new(scenario, method, page).unwrap();
                    assert_eq!((report.low, report.high), (baseline.low, baseline.high));
                    assert_eq!(
                        report.samples,
                        data::SAMPLES_BY_RULE_HORIZON[shape][horizon]
                    );
                    assert_eq!(&report.points[0][..5], &[START_CENTS; 5]);
                    assert!(report.points.iter().all(|p| p[..5].is_sorted()));
                    assert!(
                        report
                            .points
                            .iter()
                            .all(|p| report.low <= p[0] && p[4] <= report.high)
                    );
                    for (height, px) in [(50, 9), (129, 15)] {
                        let mut last_end = -1;
                        report.axes(0, height, px, |top, _| {
                            assert!(top > last_end);
                            last_end = top + px;
                        });
                    }
                    let cursor = encode_selection(method, page);
                    assert_eq!(decode_selection(cursor), (method, page));
                }
            }
        }
        assert!(Report::new(SCENARIO_COUNT, 0, 0).is_none());
        assert!(Report::new(0, METHOD_COUNT, 0).is_none());
        assert!(Report::new(0, 0, HORIZON_COUNT).is_none());
    }

    #[test]
    fn default_values_and_million_round_cohort_keep_their_actual_units() {
        let spread = Report::new(DEFAULT_SCENARIO, 2, 0).unwrap();
        assert_eq!(spread.median().as_str(), "Median finish $1,040");
        assert_eq!(spread.details(false)[0].as_str(), "Average net +$536.93");
        assert_eq!(spread.details(false)[2].as_str(), "Ran below $5 45.23%");
        assert_eq!(
            spread.cohort().as_str(),
            "10,000 simulated sessions / Up to 10,000 rounds each"
        );
        let long = Report::new(DEFAULT_SCENARIO, 2, 2).unwrap();
        assert_eq!(
            long.cohort().as_str(),
            "1,000 simulated sessions / Up to 1,000,000 rounds each"
        );
        let single = Report::new(0, 2, 0).unwrap();
        assert_eq!(
            single.details(true)[3].as_str(),
            "1 deck cut marker 38% / Solo play"
        );
    }
}

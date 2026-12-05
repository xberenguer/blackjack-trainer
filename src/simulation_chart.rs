//! Allocation-free exploration of stored simulation checkpoints.
//!
//! Run assumptions belong to the data owner. This module changes only the
//! visible checkpoints, cursor, displayed bands and balance scale.
use crate::{
    canvas::rgb,
    render::{text_height, text_width},
    text::Text,
};
use core::fmt::Write;

pub const MAX_POINTS: usize = 129;
pub const AVERAGE: u16 = rgb(255, 213, 66);
pub const MEDIAN: u16 = rgb(105, 199, 255);
const BG: u16 = rgb(3, 7, 14);
const PLOT: u16 = rgb(14, 23, 34);
const OUTER: u16 = rgb(30, 49, 69);
const INNER: u16 = rgb(44, 73, 102);
const WHITE: u16 = rgb(236, 241, 246);
const MUTED: u16 = rgb(170, 181, 196);
const GRID: u16 = rgb(85, 101, 117);
const CURSOR: u16 = rgb(151, 163, 176);
const CLIPPED: u16 = rgb(255, 141, 107);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Point {
    pub round: u32,
    /// All balances, including the average, are integer cents.
    pub mean: i64,
    pub median: i64,
    pub p10: i64,
    pub p25: i64,
    pub p75: i64,
    pub p90: i64,
}

/// A report adapter returns one small checkpoint; the full report is borrowed.
pub trait Data {
    fn len(&self) -> usize;
    fn point(&self, index: usize) -> Point;
    fn start_cents(&self) -> i64;
    fn title(&self) -> &str;
    fn badge(&self) -> Option<(&str, u16)> {
        None
    }
    fn menu_label(&self) -> &str {
        "MENU"
    }
    fn browse_mode(&self) -> bool {
        false
    }
    fn setup(&self) -> Option<(u8, i64, i64)> {
        None
    }
    /// Paired studies share a balance scale; inspection can still override it.
    fn common_bounds(&self) -> Option<Bounds> {
        None
    }
    /// Observed sessions below the table minimum at the selected checkpoint.
    fn stopping(&self, _index: usize) -> Option<(u16, u16)> {
        None
    }
    fn changes(&self) -> bool {
        false
    }
    fn round_limit(&self) -> u32 {
        if self.is_empty() {
            0
        } else {
            self.point(self.len().min(MAX_POINTS) - 1).round
        }
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Window {
    pub first: u16,
    pub last: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bands {
    None,
    Middle80,
    Both,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bounds {
    pub low: i64,
    pub high: i64,
}
impl Bounds {
    pub fn new(a: i64, b: i64) -> Self {
        let (mut low, mut high) = (a.min(b), a.max(b));
        if low == high {
            let pad = (low.unsigned_abs() / 20).max(100).min(i64::MAX as u64) as i64;
            low = low.saturating_sub(pad);
            high = high.saturating_add(pad);
        }
        Self { low, high }
    }
    fn padded(self) -> Self {
        let pad = (self.high.wrapping_sub(self.low) as u64 / 20)
            .max(1)
            .min(i64::MAX as u64) as i64;
        Self::new(self.low.saturating_sub(pad), self.high.saturating_add(pad))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum YScale {
    Auto,
    /// Explicit common scale when comparing plans.
    Locked(Bounds),
    /// A user-selected scale. Out-of-view data is visibly marked.
    Focus(Bounds),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Viewport {
    pub window: Window,
    pub cursor: u16,
    pub bands: Bands,
    pub y_scale: YScale,
    history: [Window; 8],
    history_len: u8,
}
impl Default for Viewport {
    fn default() -> Self {
        Self::new(0)
    }
}
impl Viewport {
    pub const fn new(point_count: usize) -> Self {
        Self {
            window: Window {
                first: 0,
                last: if point_count == 0 {
                    0
                } else if point_count > MAX_POINTS {
                    (MAX_POINTS - 1) as u16
                } else {
                    (point_count - 1) as u16
                },
            },
            cursor: if point_count == 0 {
                0
            } else if point_count > MAX_POINTS {
                (MAX_POINTS - 1) as u16
            } else {
                (point_count - 1) as u16
            },
            bands: Bands::Both,
            y_scale: YScale::Auto,
            history: [Window { first: 0, last: 0 }; 8],
            history_len: 0,
        }
    }

    pub fn fit_all(&mut self, point_count: usize) {
        let bands = self.bands;
        let cursor = self.cursor;
        *self = Self::new(point_count);
        self.bands = bands;
        self.cursor = cursor.min(self.window.last);
    }

    pub fn normalize(&mut self, point_count: usize) {
        let end = point_count.min(MAX_POINTS).saturating_sub(1) as u16;
        self.window.last = self.window.last.min(end);
        self.window.first = self.window.first.min(self.window.last);
        self.cursor = self.cursor.min(end);
        self.ensure_visible(end);
    }

    fn ensure_visible(&mut self, end: u16) {
        let span = self.window.last - self.window.first;
        if self.cursor < self.window.first {
            self.window.first = self.cursor;
            self.window.last = self.cursor.saturating_add(span).min(end);
        } else if self.cursor > self.window.last {
            self.window.last = self.cursor;
            self.window.first = self.cursor.saturating_sub(span);
        }
    }

    pub fn move_cursor(&mut self, step: i32, point_count: usize) {
        self.normalize(point_count);
        let end = point_count.min(MAX_POINTS).saturating_sub(1) as u16;
        self.cursor = (i32::from(self.cursor).saturating_add(step)).clamp(0, i32::from(end)) as u16;
        self.ensure_visible(end);
    }

    pub fn select(&mut self, index: usize, point_count: usize) {
        self.normalize(point_count);
        self.cursor = index.min(point_count.min(MAX_POINTS).saturating_sub(1)) as u16;
        self.ensure_visible(point_count.min(MAX_POINTS).saturating_sub(1) as u16);
    }

    /// Chooses the nearest real checkpoint. The returned round is exact.
    pub fn go_to_round<D: Data + ?Sized>(&mut self, round: u32, data: &D) -> Option<u32> {
        let count = data.len().min(MAX_POINTS);
        if count == 0 {
            return None;
        }
        let mut best = 0;
        let mut distance = u32::MAX;
        for i in 0..count {
            let d = data.point(i).round.abs_diff(round);
            if d < distance {
                best = i;
                distance = d;
            }
        }
        self.select(best, count);
        Some(data.point(best).round)
    }

    /// Halves the checkpoint span while preserving the cursor's relative place.
    pub fn zoom_in(&mut self, point_count: usize) -> bool {
        self.normalize(point_count);
        let span = self.window.last - self.window.first;
        if span <= 1 {
            return false;
        }
        if usize::from(self.history_len) < self.history.len() {
            self.history[usize::from(self.history_len)] = self.window;
            self.history_len += 1;
        }
        let smaller = span.div_ceil(2);
        let offset = (u32::from(self.cursor - self.window.first) * u32::from(smaller)
            / u32::from(span)) as u16;
        let end = point_count.min(MAX_POINTS).saturating_sub(1) as u16;
        let first = self
            .cursor
            .saturating_sub(offset)
            .min(end.saturating_sub(smaller));
        self.window = Window {
            first,
            last: first + smaller,
        };
        true
    }

    /// Restores the exact earlier window unless cursor movement requires panning.
    pub fn zoom_out(&mut self, point_count: usize) -> bool {
        self.normalize(point_count);
        let end = point_count.min(MAX_POINTS).saturating_sub(1) as u16;
        if self.history_len > 0 {
            self.history_len -= 1;
            self.window = self.history[usize::from(self.history_len)];
            self.normalize(point_count);
            return true;
        }
        let span = self.window.last - self.window.first;
        if span >= end {
            return false;
        }
        let larger = span.max(1).saturating_mul(2).min(end);
        let offset = if span == 0 {
            0
        } else {
            (u32::from(self.cursor - self.window.first) * u32::from(larger) / u32::from(span))
                as u16
        };
        let first = self.cursor.saturating_sub(offset).min(end - larger);
        self.window = Window {
            first,
            last: first + larger,
        };
        true
    }

    pub fn pan(&mut self, checkpoints: i32, point_count: usize) {
        self.normalize(point_count);
        let end = point_count.min(MAX_POINTS).saturating_sub(1) as u16;
        let span = self.window.last - self.window.first;
        let first = (i32::from(self.window.first).saturating_add(checkpoints))
            .clamp(0, i32::from(end - span)) as u16;
        self.window = Window {
            first,
            last: first + span,
        };
        self.cursor = self.cursor.clamp(first, first + span);
    }

    pub fn auto_y(&mut self) {
        self.y_scale = YScale::Auto;
    }
    pub fn set_y_bounds(&mut self, low: i64, high: i64) {
        self.y_scale = YScale::Focus(Bounds::new(low, high));
    }
    pub fn lock_y(&mut self, low: i64, high: i64) {
        self.y_scale = YScale::Locked(Bounds::new(low, high));
    }
    /// Useful when a wide balance band hides the average/median near the start.
    pub fn focus_lines(&mut self, data: &dyn Data) {
        self.y_scale = YScale::Focus(fit_bounds(data, self, false));
    }
    pub fn bounds(&self, data: &dyn Data) -> Bounds {
        match self.y_scale {
            YScale::Auto => data.common_bounds().map_or_else(
                || fit_bounds(data, self, true),
                |bounds| {
                    let mut padded = bounds.padded();
                    if bounds.low >= 0 {
                        padded.low = padded.low.max(0);
                    }
                    padded
                },
            ),
            YScale::Locked(b) | YScale::Focus(b) => Bounds::new(b.low, b.high),
        }
    }
}

fn fit_bounds(data: &dyn Data, viewport: &Viewport, bands: bool) -> Bounds {
    if data.is_empty() {
        return Bounds::new(0, 100);
    }
    let mut view = *viewport;
    view.normalize(data.len());
    if data.browse_mode() {
        view.window = Window {
            first: 0,
            last: (data.len().min(MAX_POINTS) - 1) as u16,
        };
        view.cursor = view.window.last;
    }
    let first = data.point(usize::from(view.window.first));
    let (mut low, mut high) = (first.mean.min(first.median), first.mean.max(first.median));
    for index in view.window.first..=view.window.last {
        let p = data.point(usize::from(index));
        low = low.min(p.mean).min(p.median);
        high = high.max(p.mean).max(p.median);
        if bands && view.bands != Bands::None {
            low = low.min(p.p10);
            high = high.max(p.p90);
            if view.bands == Bands::Both {
                low = low.min(p.p25);
                high = high.max(p.p75);
            }
        }
    }
    let mut bounds = Bounds::new(low, high).padded();
    if low >= 0 {
        bounds.low = bounds.low.max(0);
    }
    bounds
}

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
    fn intersect(self, other: Self) -> Option<Self> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = self
            .x
            .saturating_add(self.w)
            .min(other.x.saturating_add(other.w));
        let bottom = self
            .y
            .saturating_add(self.h)
            .min(other.y.saturating_add(other.h));
        (right > x && bottom > y).then_some(Self {
            x,
            y,
            w: right - x,
            h: bottom - y,
        })
    }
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
pub struct Layout {
    pub width: i32,
    pub height: i32,
    pub plot: Clip,
}
pub const fn layout(round: bool) -> Layout {
    if round {
        Layout {
            width: 466,
            height: 466,
            plot: Clip {
                x: 42,
                y: 126,
                w: 382,
                h: 232,
            },
        }
    } else {
        Layout {
            width: 240,
            height: 135,
            plot: Clip {
                x: 8,
                y: 31,
                w: 224,
                h: 75,
            },
        }
    }
}

struct Painter<'a> {
    emit: &'a mut dyn for<'p> FnMut(Paint<'p>),
    bounds: Clip,
}
impl Painter<'_> {
    fn rect(&mut self, r: Clip, color: u16) {
        if let Some(r) = r.intersect(self.bounds) {
            (self.emit)(Paint::Rect {
                x: r.x,
                y: r.y,
                w: r.w,
                h: r.h,
                color,
            });
        }
    }
    fn clipped_rect(&mut self, r: Clip, color: u16, clip: Clip) {
        if let Some(r) = r.intersect(clip) {
            self.rect(r, color);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        cx: i32,
        y: i32,
        text: &str,
        mut size: u8,
        minimum: u8,
        color: u16,
        bold: bool,
        mut clip: Clip,
    ) {
        loop {
            let height = text_height(text, size, bold);
            let available = if self.bounds.w == 466 {
                clip.intersect(circle_text_clip(y, height))
            } else {
                Some(clip)
            };
            if let Some(available) = available
                && (size <= minimum
                    || (text_width(text, size, bold) <= available.w && height <= available.h))
            {
                clip = available;
                break;
            }
            if size <= minimum {
                return;
            }
            size -= 1;
        }
        let mut shortened = Text::<100>::new();
        let text = if text_width(text, size, bold) > clip.w {
            let mut end = 0;
            for (index, ch) in text.char_indices() {
                let next = index + ch.len_utf8();
                if next > 96 {
                    break;
                }
                if text_width(&text[..next], size, bold) + text_width("...", size, bold) + 2
                    > clip.w
                {
                    break;
                }
                end = next;
            }
            // A fixed title may be elided; numerical readouts have full-width
            // fallback rows and never need this path.
            let _ = shortened.write_str(&text[..end]);
            let _ = shortened.write_str("...");
            shortened.as_str()
        } else {
            text
        };
        let width = text_width(text, size, bold).min(clip.w);
        let cx = cx.clamp(clip.x + width / 2, clip.x + clip.w - (width + 1) / 2);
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
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn stroke(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: u16,
        thickness: i32,
        dotted: bool,
        clip: Clip,
    ) {
        let (left, right, from, to) = if x0 <= x1 {
            (x0, x1, y0, y1)
        } else {
            (x1, x0, y1, y0)
        };
        let span = (right - left).max(1);
        let mut previous = from;
        for x in left..=right {
            let y = from + (to - from) * (x - left) / span;
            if !dotted || (x - clip.x).rem_euclid(7) < 4 {
                self.clipped_rect(
                    Clip {
                        x,
                        y: y.min(previous),
                        w: 1,
                        h: (y - previous).abs() + thickness,
                    },
                    color,
                    clip,
                );
            }
            previous = y;
        }
    }
}

fn circle_text_clip(y: i32, height: i32) -> Clip {
    let mut left = 0;
    let inside = |x: i32, row: i32| {
        let dx = 2 * x + 1 - 466;
        let dy = 2 * row + 1 - 466;
        (0..466).contains(&row) && dx * dx + dy * dy <= 466 * 466
    };
    while left < 233 && !(inside(left, y) && inside(left, y + height - 1)) {
        left += 1;
    }
    Clip {
        x: left,
        y,
        w: 466 - 2 * left,
        h: height,
    }
}

/// Scales a fraction without overflowing even for the full signed i64 range.
fn ratio(mut numerator: u64, mut denominator: u64, pixels: i32) -> i32 {
    if denominator == 0 || pixels <= 0 {
        return 0;
    }
    numerator = numerator.min(denominator);
    while denominator > u64::MAX / pixels as u64 {
        numerator >>= 1;
        denominator >>= 1;
    }
    (numerator * pixels as u64 / denominator) as i32
}
#[inline(never)]
fn point_x(round: u32, first: u32, last: u32, plot: Clip) -> i32 {
    plot.x
        + ratio(
            u64::from(round.saturating_sub(first)),
            u64::from(last.saturating_sub(first)),
            plot.w - 1,
        )
}
#[inline(never)]
fn point_y(value: i64, bounds: Bounds, plot: Clip) -> i32 {
    let value = value.clamp(bounds.low, bounds.high);
    plot.y + plot.h
        - 1
        - ratio(
            value.wrapping_sub(bounds.low) as u64,
            bounds.high.wrapping_sub(bounds.low) as u64,
            plot.h - 1,
        )
}
fn band(p: &mut Painter<'_>, a: (i32, i32, i32), b: (i32, i32, i32), color: u16, clip: Clip) {
    let (x0, lo0, hi0) = a;
    let (x1, lo1, hi1) = b;
    let span = (x1 - x0).max(1);
    for x in x0..=x1 {
        let lo = lo0 + (lo1 - lo0) * (x - x0) / span;
        let hi = hi0 + (hi1 - hi0) * (x - x0) / span;
        p.clipped_rect(
            Clip {
                x,
                y: lo.min(hi),
                w: 1,
                h: (lo - hi).abs() + 1,
            },
            color,
            clip,
        );
    }
}

pub struct Money(pub i64);
impl core::fmt::Display for Money {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let value = self.0.unsigned_abs();
        if self.0 < 0 {
            f.write_str("-")?;
        }
        write!(f, "${}", Grouped(value / 100))?;
        if !value.is_multiple_of(100) {
            write!(f, ".{:02}", value % 100)?;
        }
        Ok(())
    }
}
struct ChartMoney(i64, bool);
impl core::fmt::Display for ChartMoney {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.1 && self.0 > 0 {
            f.write_str("+")?;
        }
        write!(f, "{}", Money(self.0))
    }
}
pub struct Grouped(pub u64);
impl core::fmt::Display for Grouped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 < 1000 {
            write!(f, "{}", self.0)
        } else {
            write!(f, "{},{:03}", Grouped(self.0 / 1000), self.0 % 1000)
        }
    }
}
struct AxisMoney(i64);
impl core::fmt::Display for AxisMoney {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let cents = self.0.unsigned_abs();
        if self.0 < 0 {
            f.write_str("-")?;
        }
        let (unit, suffix) = if cents >= 100_000_000_000 {
            (100_000_000_000, "B")
        } else if cents >= 100_000_000 {
            (100_000_000, "M")
        } else if cents >= 100_000 {
            (100_000, "k")
        } else {
            return write!(f, "${}", cents / 100);
        };
        let whole = cents / unit;
        let tenth = (cents % unit) * 10 / unit;
        if tenth == 0 {
            write!(f, "${whole}{suffix}")
        } else {
            write!(f, "${whole}.{tenth}{suffix}")
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Clipping {
    pub above: bool,
    pub below: bool,
}
pub fn clipping(data: &dyn Data, view: &Viewport) -> Clipping {
    if data.is_empty() {
        return Clipping::default();
    }
    let mut view = *view;
    view.normalize(data.len());
    let bounds = view.bounds(data);
    let mut flags = Clipping::default();
    for i in view.window.first..=view.window.last {
        let p = data.point(usize::from(i));
        let mut low = p.mean.min(p.median);
        let mut high = p.mean.max(p.median);
        if view.bands != Bands::None {
            low = low.min(p.p10);
            high = high.max(p.p90);
        }
        flags.below |= low < bounds.low;
        flags.above |= high > bounds.high;
    }
    flags
}

/// Native-coordinate commands. Text is borrowed only for the callback duration.
/// Connecting lines interpolate visually; cursor readouts always use real points.
pub fn paint<F: for<'a> FnMut(Paint<'a>)>(
    data: &dyn Data,
    viewport: &Viewport,
    round: bool,
    mut emit: F,
) {
    paint_inner(data, viewport, round, &mut emit);
}

// Keep one rasterizer for raw charts, the presentation, both display sizes and
// their callback types. Monomorphizing this body costs tens of KiB per caller.
#[inline(never)]
fn paint_inner(
    data: &dyn Data,
    viewport: &Viewport,
    round: bool,
    emit: &mut dyn for<'a> FnMut(Paint<'a>),
) {
    let layout = layout(round);
    let screen = Clip {
        x: 0,
        y: 0,
        w: layout.width,
        h: layout.height,
    };
    let mut p = Painter {
        emit,
        bounds: screen,
    };
    p.rect(screen, BG);
    if data.is_empty() {
        p.text(
            layout.width / 2,
            if round { 210 } else { 58 },
            "No checkpoints",
            if round { 22 } else { 12 },
            10,
            WHITE,
            false,
            screen,
        );
        return;
    }
    let mut view = *viewport;
    view.normalize(data.len());
    if data.browse_mode() {
        view.window = Window {
            first: 0,
            last: (data.len().min(MAX_POINTS) - 1) as u16,
        };
        view.cursor = view.window.last;
    }
    let point = data.point(usize::from(view.cursor));
    let first = data.point(usize::from(view.window.first)).round;
    let last = data.point(usize::from(view.window.last)).round;
    let mut plot = layout.plot;
    let mut round_label = Text::<40>::new();
    let _ = if data.browse_mode() {
        write!(
            round_label,
            "{} rounds",
            Grouped(u64::from(data.round_limit()))
        )
    } else {
        write!(round_label, "At round {}", Grouped(u64::from(point.round)))
    };
    let mut average = Text::<48>::new();
    let _ = write!(
        average,
        "{} {}",
        if round { "Average" } else { "Avg" },
        ChartMoney(point.mean, data.changes())
    );
    let mut median = Text::<48>::new();
    let _ = write!(
        median,
        "{} {}",
        if round { "Median" } else { "Med" },
        ChartMoney(point.median, data.changes())
    );
    if round {
        p.text(
            233,
            42,
            data.title(),
            24,
            17,
            WHITE,
            true,
            Clip {
                x: 87,
                y: 42,
                w: 292,
                h: 28,
            },
        );
        p.text(
            233,
            74,
            round_label.as_str(),
            19,
            16,
            MUTED,
            false,
            Clip {
                x: 60,
                y: 74,
                w: 346,
                h: 23,
            },
        );
        let wide =
            text_width(average.as_str(), 20, true) + text_width(median.as_str(), 20, true) + 24
                > 382;
        if wide {
            p.text(
                233,
                96,
                average.as_str(),
                17,
                13,
                AVERAGE,
                true,
                Clip {
                    x: 42,
                    y: 96,
                    w: 382,
                    h: 19,
                },
            );
            p.text(
                233,
                113,
                median.as_str(),
                17,
                13,
                MEDIAN,
                true,
                Clip {
                    x: 42,
                    y: 113,
                    w: 382,
                    h: 19,
                },
            );
            plot.y += 10;
            plot.h -= 10;
        } else {
            p.text(
                136,
                101,
                average.as_str(),
                20,
                17,
                AVERAGE,
                true,
                Clip {
                    x: 42,
                    y: 101,
                    w: 188,
                    h: 24,
                },
            );
            p.text(
                331,
                101,
                median.as_str(),
                20,
                17,
                MEDIAN,
                true,
                Clip {
                    x: 236,
                    y: 101,
                    w: 188,
                    h: 24,
                },
            );
        }
    } else {
        p.text(
            63,
            1,
            data.title(),
            11,
            9,
            WHITE,
            true,
            Clip {
                x: 8,
                y: 1,
                w: 110,
                h: 13,
            },
        );
        p.text(
            180,
            2,
            round_label.as_str(),
            10,
            9,
            MUTED,
            false,
            Clip {
                x: 123,
                y: 2,
                w: 109,
                h: 12,
            },
        );
        let mut readout = Text::<100>::new();
        let _ = write!(readout, "{}   {}", average.as_str(), median.as_str());
        if text_width(readout.as_str(), 10, true) <= 224 {
            let aw = text_width(average.as_str(), 11, true);
            let mw = text_width(median.as_str(), 11, true);
            let size = if aw + mw + 14 <= 224 { 11 } else { 10 };
            let aw = text_width(average.as_str(), size, true);
            let mw = text_width(median.as_str(), size, true);
            let left = 8 + (224 - aw - mw - 14) / 2;
            p.text(
                left + (aw + 1) / 2,
                17,
                average.as_str(),
                size,
                size,
                AVERAGE,
                true,
                Clip {
                    x: 8,
                    y: 17,
                    w: 224,
                    h: 13,
                },
            );
            p.text(
                left + aw + 14 + (mw + 1) / 2,
                17,
                median.as_str(),
                size,
                size,
                MEDIAN,
                true,
                Clip {
                    x: 8,
                    y: 17,
                    w: 224,
                    h: 13,
                },
            );
        } else {
            p.text(
                120,
                14,
                average.as_str(),
                10,
                9,
                AVERAGE,
                true,
                Clip {
                    x: 8,
                    y: 14,
                    w: 224,
                    h: 12,
                },
            );
            p.text(
                120,
                26,
                median.as_str(),
                10,
                9,
                MEDIAN,
                true,
                Clip {
                    x: 8,
                    y: 26,
                    w: 224,
                    h: 12,
                },
            );
            plot.y += 11;
            plot.h -= 11;
        }
    }
    let bounds = view.bounds(data);
    p.rect(plot, PLOT);
    let xy = |v: Point| {
        (
            point_x(v.round, first, last, plot),
            point_y(v.mean, bounds, plot),
            point_y(v.median, bounds, plot),
        )
    };
    if view.bands != Bands::None {
        let mut previous = data.point(usize::from(view.window.first));
        for i in view.window.first..=view.window.last {
            let now = data.point(usize::from(i));
            let ax = point_x(previous.round, first, last, plot);
            let bx = point_x(now.round, first, last, plot);
            band(
                &mut p,
                (
                    ax,
                    point_y(previous.p10, bounds, plot),
                    point_y(previous.p90, bounds, plot),
                ),
                (
                    bx,
                    point_y(now.p10, bounds, plot),
                    point_y(now.p90, bounds, plot),
                ),
                OUTER,
                plot,
            );
            if view.bands == Bands::Both {
                band(
                    &mut p,
                    (
                        ax,
                        point_y(previous.p25, bounds, plot),
                        point_y(previous.p75, bounds, plot),
                    ),
                    (
                        bx,
                        point_y(now.p25, bounds, plot),
                        point_y(now.p75, bounds, plot),
                    ),
                    INNER,
                    plot,
                );
            }
            previous = now;
        }
    }
    if data.start_cents() >= bounds.low && data.start_cents() <= bounds.high {
        let y = point_y(data.start_cents(), bounds, plot);
        for x in plot.x..plot.x + plot.w {
            if (x - plot.x) % 8 < 4 {
                p.rect(Clip { x, y, w: 1, h: 1 }, GRID);
            }
        }
    }
    let cursor_x = point_x(point.round, first, last, plot);
    for y in plot.y..plot.y + plot.h {
        if (y - plot.y) % 5 < 2 {
            p.rect(
                Clip {
                    x: cursor_x,
                    y,
                    w: 1,
                    h: 1,
                },
                CURSOR,
            );
        }
    }
    let mut previous = xy(data.point(usize::from(view.window.first)));
    for i in view.window.first..=view.window.last {
        let now = xy(data.point(usize::from(i)));
        p.stroke(
            previous.0,
            previous.1,
            now.0,
            now.1,
            AVERAGE,
            if round { 2 } else { 1 },
            false,
            plot,
        );
        p.stroke(
            previous.0,
            previous.2,
            now.0,
            now.2,
            MEDIAN,
            if round { 2 } else { 1 },
            true,
            plot,
        );
        previous = now;
    }
    let marker = if round { 7 } else { 5 };
    for (value, color, side) in [
        (point.mean, AVERAGE, marker),
        (point.median, MEDIAN, marker - 2),
    ] {
        if value >= bounds.low && value <= bounds.high {
            p.clipped_rect(
                Clip {
                    x: cursor_x - side / 2,
                    y: point_y(value, bounds, plot) - side / 2,
                    w: side,
                    h: side,
                },
                color,
                plot,
            );
        }
    }
    let axis_size = if round { 15 } else { 9 };
    for (value, y) in [
        (bounds.high, plot.y + 3),
        (bounds.low, plot.y + plot.h - if round { 18 } else { 11 }),
    ] {
        let mut label = Text::<32>::new();
        let _ = write!(label, "{}", AxisMoney(value));
        let width = text_width(label.as_str(), axis_size, false) + 6;
        let clip = Clip {
            x: plot.x + plot.w - width - 2,
            y,
            w: width,
            h: if round { 18 } else { 11 },
        };
        p.rect(clip, PLOT);
        p.text(
            clip.x + clip.w / 2,
            y,
            label.as_str(),
            axis_size,
            if round { 12 } else { 8 },
            MUTED,
            false,
            clip,
        );
    }
    let flags = clipping(data, &view);
    let balance_size = if round { 14 } else { 9 };
    let balance_label = if data.changes() {
        "Gain/loss"
    } else {
        "Balance"
    };
    let balance_clip = Clip {
        x: plot.x + 3,
        y: plot.y + 3,
        w: text_width(balance_label, balance_size, false) + 6,
        h: if round { 18 } else { 11 },
    };
    p.rect(balance_clip, PLOT);
    p.text(
        balance_clip.x + balance_clip.w / 2,
        balance_clip.y,
        balance_label,
        balance_size,
        balance_size,
        MUTED,
        false,
        balance_clip,
    );
    if let Some((source, sessions)) = data.badge() {
        let mut label = Text::<48>::new();
        let _ = write!(
            label,
            "{source} {} {}",
            Grouped(u64::from(sessions)),
            if sessions == 1 { "session" } else { "sessions" }
        );
        let size = if round { 14 } else { 9 };
        let width = text_width(label.as_str(), size, false) + 8;
        let clip = Clip {
            x: plot.x + (plot.w - width) / 2,
            y: plot.y + 3,
            w: width,
            h: if round { 18 } else { 11 },
        };
        p.rect(clip, PLOT);
        p.text(
            clip.x + clip.w / 2,
            clip.y,
            label.as_str(),
            size,
            size,
            MUTED,
            false,
            clip,
        );
    }
    if let Some((decks, unit, start)) = data.setup() {
        let mut label = Text::<64>::new();
        let stopping = data
            .stopping(usize::from(view.cursor))
            .filter(|&(_, n)| n > 0);
        if let Some((stopped, sessions)) = stopping {
            let tenths = u32::from(stopped) * 1_000 / u32::from(sessions);
            let _ = write!(label, "Hi-Lo $5-$60 / Below $5: {}", tenths / 10);
            if !tenths.is_multiple_of(10) {
                let _ = write!(label, ".{}", tenths % 10);
            }
            let _ = label.write_str("%");
        } else {
            let _ = write!(
                label,
                "{}D / {} unit / {} start",
                decks,
                Money(unit),
                Money(start)
            );
        }
        let size = if round { 14 } else { 9 };
        let width = text_width(label.as_str(), size, stopping.is_some()) + 6;
        let clip = Clip {
            x: plot.x + (plot.w - width) / 2,
            y: plot.y + if round { 22 } else { 14 },
            w: width,
            h: if round { 18 } else { 11 },
        };
        p.rect(clip, PLOT);
        p.text(
            clip.x + clip.w / 2,
            clip.y,
            label.as_str(),
            size,
            size,
            if stopping.is_some() { WHITE } else { MUTED },
            stopping.is_some(),
            clip,
        );
    }
    let scale = match view.y_scale {
        YScale::Auto if data.common_bounds().is_some() => "SAME SCALE",
        YScale::Auto => "AUTO",
        YScale::Locked(_) => "LOCKED",
        YScale::Focus(_) => "MANUAL",
    };
    let size = if round { 13 } else { 8 };
    let clip = Clip {
        x: plot.x + 3,
        y: plot.y + plot.h - if round { 17 } else { 10 },
        w: text_width(scale, size, false) + 4,
        h: if round { 17 } else { 10 },
    };
    p.rect(clip, PLOT);
    p.text(
        clip.x + clip.w / 2,
        clip.y,
        scale,
        size,
        size,
        MUTED,
        false,
        clip,
    );
    for (visible, y, label) in [
        (
            flags.above,
            plot.y
                + if data.setup().is_some() {
                    if round { 41 } else { 27 }
                } else if data.badge().is_some() {
                    if round { 23 } else { 16 }
                } else {
                    3
                },
            "Above view",
        ),
        (
            flags.below,
            plot.y + plot.h - if round { 18 } else { 11 },
            "Below view",
        ),
    ] {
        if visible {
            let size = if round { 14 } else { 9 };
            let width = text_width(label, size, true) + 8;
            let clip = Clip {
                x: plot.x + (plot.w - width) / 2,
                y,
                w: width,
                h: if round { 18 } else { 11 },
            };
            p.rect(clip, PLOT);
            p.text(
                clip.x + clip.w / 2,
                y,
                label,
                size,
                size,
                CLIPPED,
                true,
                clip,
            );
        }
    }
    let axis_y = if round { 365 } else { 108 };
    for (value, left) in [(first, true), (last, false)] {
        let mut label = Text::<24>::new();
        let _ = write!(label, "{}", Grouped(u64::from(value)));
        let clip = if round {
            Clip {
                x: 57,
                y: axis_y,
                w: 352,
                h: 19,
            }
        } else {
            Clip {
                x: 8,
                y: axis_y,
                w: 224,
                h: 11,
            }
        };
        let width = text_width(label.as_str(), if round { 15 } else { 9 }, false);
        let cx = if left {
            clip.x + (width + 1) / 2
        } else {
            clip.x + clip.w - width / 2
        };
        p.text(
            cx,
            axis_y,
            label.as_str(),
            if round { 15 } else { 9 },
            if round { 13 } else { 8 },
            MUTED,
            false,
            clip,
        );
    }
    // This bar locates the visible interval within the whole run, not progress.
    let bar = if round {
        Clip {
            x: 85,
            y: 391,
            w: 296,
            h: 4,
        }
    } else {
        Clip {
            x: 44,
            y: 117,
            w: 152,
            h: 2,
        }
    };
    p.rect(bar, GRID);
    let all_first = 0;
    let all_last = data.round_limit();
    let window_left = point_x(first, all_first, all_last, bar);
    let window_right = point_x(last, all_first, all_last, bar);
    p.rect(
        Clip {
            x: window_left,
            y: bar.y,
            w: (window_right - window_left + 1).max(2),
            h: bar.h,
        },
        WHITE,
    );
    let position = point_x(point.round, all_first, all_last, bar);
    p.rect(
        Clip {
            x: position,
            y: bar.y - 1,
            w: 1,
            h: bar.h + 2,
        },
        AVERAGE,
    );
    let mut footer = Text::<64>::new();
    let _ = if data.browse_mode() {
        footer.write_str(if round {
            "RIGHT NEXT  LEFT SETUP"
        } else {
            "GREY NEXT GRAPH  BLUE SETUP"
        })
    } else if round {
        write!(
            footer,
            "RIGHT NEXT / LEFT PREV {}",
            if data.browse_mode() { "GRAPH" } else { "ROUND" }
        )
    } else {
        write!(
            footer,
            "GREY NEXT {}  BLUE PREV {}",
            if data.browse_mode() { "GRAPH" } else { "ROUND" },
            if data.browse_mode() { "GRAPH" } else { "ROUND" }
        )
    };
    p.text(
        layout.width / 2,
        if round { 410 } else { 120 },
        footer.as_str(),
        if round { 16 } else { 8 },
        if round { 14 } else { 8 },
        MUTED,
        false,
        if round {
            Clip {
                x: 91,
                y: 410,
                w: 284,
                h: 22,
            }
        } else {
            Clip {
                x: 3,
                y: 120,
                w: 234,
                h: 8,
            }
        },
    );
    {
        let mut action = Text::<48>::new();
        let _ = write!(
            action,
            "HOLD {}: {}",
            if round { "LEFT" } else { "BLUE" },
            data.menu_label()
        );
        p.text(
            layout.width / 2,
            if round { 434 } else { 128 },
            action.as_str(),
            if round { 13 } else { 9 },
            if round { 12 } else { 8 },
            MUTED,
            false,
            if round {
                Clip {
                    x: 119,
                    y: 434,
                    w: 228,
                    h: 16,
                }
            } else {
                Clip {
                    x: 3,
                    y: 128,
                    w: 234,
                    h: 7,
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Study {
        points: [Point; MAX_POINTS],
        len: usize,
    }
    impl Study {
        fn new(len: usize) -> Self {
            let mut points = [Point::default(); MAX_POINTS];
            for (i, p) in points.iter_mut().enumerate().take(len) {
                *p = Point {
                    round: (i * i * 100) as u32,
                    mean: 100_000 + i as i64 * 100,
                    median: 100_000 - i as i64 * 100,
                    p10: 100_000 - i as i64 * 500,
                    p25: 100_000 - i as i64 * 200,
                    p75: 100_000 + i as i64 * 200,
                    p90: 100_000 + i as i64 * 800,
                };
            }
            Self { points, len }
        }
    }
    impl Data for Study {
        fn len(&self) -> usize {
            self.len
        }
        fn point(&self, i: usize) -> Point {
            self.points[i]
        }
        fn start_cents(&self) -> i64 {
            100_000
        }
        fn title(&self) -> &str {
            "Hi-Lo $5-$60"
        }
    }
    #[test]
    fn zoom_is_reversible_at_every_cursor_and_small_count() {
        for count in 0..=MAX_POINTS {
            for cursor in 0..count.max(1) {
                let mut view = Viewport::new(count);
                view.select(cursor, count);
                let original = view.window;
                let mut depth = 0;
                while view.zoom_in(count) {
                    depth += 1;
                    assert!(depth <= 8);
                }
                for _ in 0..depth {
                    assert!(view.zoom_out(count));
                }
                assert_eq!(view.window, original);
            }
        }
    }
    #[test]
    fn cursor_pans_without_changing_window_span() {
        let mut v = Viewport::new(129);
        v.select(64, 129);
        v.zoom_in(129);
        v.zoom_in(129);
        let span = v.window.last - v.window.first;
        for _ in 0..130 {
            v.move_cursor(1, 129);
            assert_eq!(v.window.last - v.window.first, span);
            assert!(v.cursor <= v.window.last);
        }
        assert_eq!(v.cursor, 128);
        for _ in 0..130 {
            v.move_cursor(-1, 129);
            assert_eq!(v.window.last - v.window.first, span);
            assert!(v.cursor >= v.window.first);
        }
        assert_eq!(v.cursor, 0);
    }
    #[test]
    fn fitting_restores_the_whole_run_without_moving_the_cursor() {
        let mut view = Viewport::new(129);
        view.select(40, 129);
        view.zoom_in(129);
        view.bands = Bands::Middle80;
        view.set_y_bounds(0, 1000);
        view.fit_all(129);
        assert_eq!(view.cursor, 40);
        assert_eq!(
            view.window,
            Window {
                first: 0,
                last: 128
            }
        );
        assert_eq!(view.bands, Bands::Middle80);
        assert_eq!(view.y_scale, YScale::Auto);
    }
    #[test]
    fn cursor_selects_only_actual_checkpoints() {
        let data = Study::new(10);
        let mut v = Viewport::new(10);
        assert_eq!(v.go_to_round(700, &data), Some(900));
        assert_eq!(v.go_to_round(250, &data), Some(100));
        assert_eq!(v.go_to_round(u32::MAX, &data), Some(8100));
    }
    #[test]
    fn auto_y_uses_only_visible_selected_data_and_shown_bands() {
        let mut data = Study::new(129);
        data.points[128].p90 = 9_000_000;
        let mut v = Viewport::new(129);
        let full = v.bounds(&data);
        v.select(0, 129);
        v.zoom_in(129);
        assert!(v.bounds(&data).high < full.high);
        let band = v.bounds(&data);
        v.bands = Bands::None;
        assert!(v.bounds(&data).high < band.high);
        v.lock_y(0, 9_000_000);
        v.zoom_in(129);
        assert_eq!(
            v.bounds(&data),
            Bounds {
                low: 0,
                high: 9_000_000
            }
        );
    }
    #[test]
    fn focus_marks_clipped_fans_explicitly() {
        let data = Study::new(129);
        let mut v = Viewport::new(129);
        v.focus_lines(&data);
        assert_eq!(
            clipping(&data, &v),
            Clipping {
                above: true,
                below: true
            }
        );
        v.auto_y();
        assert_eq!(clipping(&data, &v), Clipping::default());
    }
    #[test]
    fn extreme_and_constant_balances_scale_without_overflow() {
        let plot = layout(false).plot;
        for value in [i64::MIN, -1, 0, 1, i64::MAX] {
            let bounds = Bounds::new(value, value);
            assert!(bounds.low < bounds.high);
            let y = point_y(value, bounds, plot);
            assert!((plot.y..plot.y + plot.h).contains(&y));
        }
        let b = Bounds::new(i64::MIN, i64::MAX);
        assert_eq!(point_y(i64::MIN, b, plot), plot.y + plot.h - 1);
        assert_eq!(point_y(i64::MAX, b, plot), plot.y);
    }
    #[test]
    fn signed_money_and_full_i64_are_exact() {
        assert_eq!(std::format!("{}", Money(-12345)), "-$123.45");
        assert_eq!(
            std::format!("{}", Money(i64::MIN)),
            "-$92,233,720,368,547,758.08"
        );
    }
    #[test]
    fn native_plot_corners_fit_entire_round_circle() {
        let r = layout(true).plot;
        for x in [r.x, r.x + r.w - 1] {
            for y in [r.y, r.y + r.h - 1] {
                let dx = 2 * x + 1 - 466;
                let dy = 2 * y + 1 - 466;
                assert!(dx * dx + dy * dy <= 466 * 466);
            }
        }
    }
    #[test]
    fn native_text_fits_its_clip_and_the_round_circle() {
        let mut data = Study::new(129);
        for extreme in [false, true] {
            if extreme {
                for point in &mut data.points {
                    point.mean = i64::MAX;
                    point.median = i64::MIN;
                }
            }
            for round in [false, true] {
                paint(&data, &Viewport::new(129), round, |command| {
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
                        let w = text_width(text, size, bold);
                        let h = text_height(text, size, bold);
                        assert!(
                            w <= clip.w && h <= clip.h,
                            "{text} at {size}px exceeds {clip:?}"
                        );
                        assert!(
                            cx - w / 2 >= clip.x && cx + (w + 1) / 2 <= clip.x + clip.w,
                            "{text}"
                        );
                        if round {
                            for x in [cx - w / 2, cx + (w - 1) / 2] {
                                for y in [y, y + h - 1] {
                                    let dx = 2 * x + 1 - 466;
                                    let dy = 2 * y + 1 - 466;
                                    assert!(dx * dx + dy * dy <= 466 * 466, "{text}");
                                }
                            }
                        }
                    }
                });
            }
        }
    }
    #[test]
    fn paint_is_bounded_for_empty_zero_stopped_and_extreme_reports() {
        for len in [0, 1, 2, 129] {
            let mut data = Study::new(len);
            for variant in 0..3 {
                for point in data.points.iter_mut().take(len) {
                    if variant == 1 {
                        *point = Point {
                            round: point.round,
                            ..Point::default()
                        };
                    }
                    if variant == 2 {
                        point.mean = i64::MAX;
                        point.median = i64::MIN;
                        point.p10 = i64::MIN;
                        point.p25 = i64::MIN;
                        point.p75 = i64::MAX;
                        point.p90 = i64::MAX;
                    }
                }
                for round in [false, true] {
                    let size = layout(round);
                    paint(&data, &Viewport::new(len), round, |command| match command {
                        Paint::Rect { x, y, w, h, .. } => {
                            assert!(w > 0 && h > 0);
                            assert!(
                                x >= 0 && y >= 0 && x + w <= size.width && y + h <= size.height
                            );
                        }
                        Paint::Text { clip, .. } => {
                            assert!(
                                clip.x >= 0
                                    && clip.y >= 0
                                    && clip.x + clip.w <= size.width
                                    && clip.y + clip.h <= size.height
                            );
                        }
                    });
                }
            }
        }
    }
}

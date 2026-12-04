//! Pure native chart previews. Uses fresh deterministic engine simulations;
//! these are layout prototypes, not the published reference-study cohort.
#![allow(dead_code)]
pub use stardust_blackjack::{canvas, render, text};
#[path = "../src/assets.rs"]
mod assets;
#[path = "../src/simulation_chart.rs"]
mod chart;
use chart::{Clip, Data, Paint, Point, Viewport};
use simulation::{Config, Report, Runner, Workspace};
use stardust_blackjack::simulation;
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};

impl Data for Report {
    fn len(&self) -> usize {
        self.point_count
    }
    fn point(&self, index: usize) -> Point {
        let p = self.points[index];
        Point {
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
        self.config.starting_bankroll
    }
    fn title(&self) -> &str {
        "Hi-Lo $5-$60"
    }
}

fn simulate(rounds: u32, sessions: u16) -> Box<Report> {
    let config = Config {
        rounds,
        sessions,
        publish_every: sessions,
        ..Config::DEFAULT
    };
    let mut runner = Runner::new(config, None).expect("valid preview config");
    let mut samples = vec![0; runner.required_samples()];
    let mut scratch = vec![0; usize::from(sessions)];
    let mut staging = Box::new(Report::EMPTY);
    let mut published = Box::new(Report::EMPTY);
    let mut work = Workspace {
        samples: &mut samples,
        scratch: &mut scratch,
        staging: &mut staging,
    };
    loop {
        let progress = runner
            .step(&mut work, &mut published, 65_536)
            .expect("preview run");
        if progress.done() {
            break;
        }
    }
    eprintln!(
        "Prototype: {} sessions × up to {} rounds; {} checkpoints",
        sessions, rounds, published.point_count
    );
    published
}
struct Image {
    width: usize,
    height: usize,
    pixels: Vec<u16>,
}
impl Image {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
        }
    }
    fn blend(&mut self, x: i32, y: i32, color: u16, alpha: u8, clip: Clip) {
        if x < clip.x
            || y < clip.y
            || x >= clip.x + clip.w
            || y >= clip.y + clip.h
            || x < 0
            || y < 0
            || x >= self.width as i32
            || y >= self.height as i32
        {
            return;
        }
        if self.width == 466 {
            let dx = 2 * x + 1 - 466;
            let dy = 2 * y + 1 - 466;
            if dx * dx + dy * dy > 466 * 466 {
                return;
            }
        }
        let dest = self.pixels[y as usize * self.width + x as usize];
        let a = u32::from(alpha);
        let b = 255 - a;
        let r =
            (((u32::from(color) >> 11) & 31) * a + ((u32::from(dest) >> 11) & 31) * b + 127) / 255;
        let g =
            (((u32::from(color) >> 5) & 63) * a + ((u32::from(dest) >> 5) & 63) * b + 127) / 255;
        let blue = ((u32::from(color) & 31) * a + (u32::from(dest) & 31) * b + 127) / 255;
        self.pixels[y as usize * self.width + x as usize] = ((r << 11) | (g << 5) | blue) as u16;
    }
    fn command(&mut self, command: Paint<'_>) {
        match command {
            Paint::Rect { x, y, w, h, color } => {
                let clip = Clip {
                    x: 0,
                    y: 0,
                    w: self.width as i32,
                    h: self.height as i32,
                };
                for row in y..y + h {
                    for column in x..x + w {
                        self.blend(column, row, color, 255, clip);
                    }
                }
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
                let font = assets::Font::get(size, bold).unwrap();
                let mut min_x = 0;
                let mut min_y = 0;
                let mut max_x = 1;
                let mut cursor = 0;
                let mut previous = 0;
                for ch in text.bytes() {
                    cursor += font.kern(previous, ch);
                    let g = font.glyph(ch);
                    let gx = nearest_even(cursor + g.bx * 64);
                    min_x = min_x.min(gx);
                    min_y = min_y.min(g.by);
                    max_x = max_x.max(gx + g.width as i32);
                    cursor += g.advance;
                    previous = ch;
                }
                let left = cx - (max_x - min_x) / 2;
                cursor = 0;
                previous = 0;
                for ch in text.bytes() {
                    cursor += font.kern(previous, ch);
                    let g = font.glyph(ch);
                    let gx = left + nearest_even(cursor + g.bx * 64) - min_x;
                    let gy = y + g.by - min_y;
                    for j in 0..g.height {
                        for i in 0..g.width {
                            self.blend(
                                gx + i as i32,
                                gy + j as i32,
                                color,
                                font.alpha(g.offset + j * g.width + i),
                                clip,
                            );
                        }
                    }
                    cursor += g.advance;
                    previous = ch;
                }
            }
        }
    }
    fn write(&self, path: &Path) {
        let mut out = BufWriter::new(File::create(path).unwrap());
        writeln!(out, "P6\n{} {}\n255", self.width, self.height).unwrap();
        for &pixel in &self.pixels {
            out.write_all(&[
                (((pixel >> 11) & 31) * 255 / 31) as u8,
                (((pixel >> 5) & 63) * 255 / 63) as u8,
                ((pixel & 31) * 255 / 31) as u8,
            ])
            .unwrap();
        }
    }
}
fn nearest_even(fixed: i32) -> i32 {
    let q = fixed.div_euclid(64);
    let r = fixed.rem_euclid(64);
    q + i32::from(r > 32 || (r == 32 && q & 1 != 0))
}
fn capture(report: &Report, view: &Viewport, name: &str, root: &Path) {
    for round in [false, true] {
        let layout = chart::layout(round);
        let mut image = Image::new(layout.width as usize, layout.height as usize);
        chart::paint(report, view, round, |command| image.command(command));
        image.write(&root.join(format!(
            "{}-{name}.ppm",
            if round { "waveshare" } else { "sticks3" }
        )));
    }
}
fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/blackjack-simulation-chart-prototype".into());
    let root = Path::new(&path);
    fs::create_dir_all(root).unwrap();
    let default = simulate(10_000, 128);
    let view = Viewport::new(default.point_count);
    capture(&default, &view, "default-10k", root);
    let mut cursor = view;
    cursor.go_to_round(2_400, &*default);
    cursor.zoom_in(default.point_count);
    cursor.zoom_in(default.point_count);
    capture(&default, &cursor, "cursor-2400", root);
    let million = simulate(1_000_000, 32);
    let mut zoom = Viewport::new(million.point_count);
    zoom.go_to_round(250_000, &*million);
    for _ in 0..3 {
        zoom.zoom_in(million.point_count);
    }
    zoom.focus_lines(&*million);
    capture(&million, &zoom, "million-zoom", root);
}

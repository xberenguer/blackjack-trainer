//! Native accounting evidence; seed search is optional and never used in play.
#[allow(dead_code)]
#[path = "../tests/professional_workflows.rs"]
mod workflows;
fn main() {
    if let Some(path) = std::env::args().skip(1).find(|a| a != "--search") {
        capture(std::path::Path::new(&path));
        return;
    }
    let range = if std::env::args().any(|a| a == "--search") {
        1..1_000_000
    } else {
        30..31
    };
    for seed in range {
        if let Some(e) = workflows::four_hand_round(seed) {
            println!(
                "seed={seed} dealer={:?} bankroll={} total_stake={} total_return={} net={} insurance={}",
                e.dealer.cards(),
                e.bankroll,
                e.round_stake,
                e.round_return,
                e.round_net,
                e.insurance
            );
            for (i, h) in e.hands[..e.hand_count].iter().enumerate() {
                println!(
                    "hand={} cards={:?} total={} bet={} returned={} net={} outcome={:?} doubled={}",
                    i + 1,
                    h.cards(),
                    h.total(),
                    h.bet,
                    h.returned,
                    h.returned - h.bet,
                    h.outcome,
                    h.doubled
                );
            }
            return;
        }
    }
    panic!("No mixed fixture found");
}

fn capture(root: &std::path::Path) {
    use stardust_blackjack::{
        controls::{Event, Key},
        round::{HEIGHT, RoundCanvas, RoundRenderer, WIDTH},
        training::Mode,
    };
    std::fs::create_dir_all(root).unwrap();
    for round in [false, true] {
        let target = if round { "waveshare" } else { "sticks3" };
        let mut app = Box::new(workflows::result_app(round));
        let mut canvas = Box::new(RoundCanvas::EMPTY);
        let mut renderer = RoundRenderer::new();
        for guide in [false, true] {
            app.training.mode = if guide { Mode::Guide } else { Mode::Off };
            app.dirty = true;
            for hand in 0..4 {
                app.render();
                let (pixels, width, height) = if round {
                    renderer.render(&app, &mut canvas);
                    (canvas.pixels.as_slice(), WIDTH, HEIGHT)
                } else {
                    (app.frame.pixels.as_slice(), 240, 135)
                };
                ppm(
                    &root.join(format!(
                        "{target}-{}-hand{}.ppm",
                        if guide { "guide" } else { "normal" },
                        hand + 1
                    )),
                    pixels,
                    width,
                    height,
                );
                app.event(Event::Tap(Key::Grey));
            }
        }
        let mut single = Box::new(workflows::single_double_app(round));
        for guide in [false, true] {
            single.training.mode = if guide { Mode::Guide } else { Mode::Off };
            single.dirty = true;
            single.render();
            let (pixels, width, height) = if round {
                renderer.render(&single, &mut canvas);
                (canvas.pixels.as_slice(), WIDTH, HEIGHT)
            } else {
                (single.frame.pixels.as_slice(), 240, 135)
            };
            ppm(
                &root.join(format!(
                    "{target}-{}-single-double.ppm",
                    if guide { "guide" } else { "normal" }
                )),
                pixels,
                width,
                height,
            );
        }
    }
}
fn ppm(path: &std::path::Path, pixels: &[u16], width: usize, height: usize) {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    writeln!(out, "P6\n{width} {height}\n255").unwrap();
    for &c in pixels {
        out.write_all(&[
            (((c >> 11) & 31) * 255 / 31) as u8,
            (((c >> 5) & 63) * 255 / 63) as u8,
            ((c & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
}

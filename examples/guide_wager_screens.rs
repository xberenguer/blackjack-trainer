//! Capture the wager guidance reached with the same buttons used on each device.
use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    engine::Phase,
    round::{HEIGHT, RoundCanvas, RoundRenderer, WIDTH},
    training::Mode,
};
use std::{
    fs::{File, create_dir_all},
    io::{BufWriter, Write},
    path::Path,
};

const NEXT: Event = Event::Tap(Key::Grey);
const SELECT: Event = Event::Tap(Key::Blue);

fn ppm(path: &Path, pixels: &[u16], width: usize, height: usize) {
    let mut out = BufWriter::new(File::create(path).unwrap());
    writeln!(out, "P6\n{width} {height}\n255").unwrap();
    for &pixel in pixels {
        out.write_all(&[
            (((pixel >> 11) & 31) * 255 / 31) as u8,
            (((pixel >> 5) & 63) * 255 / 63) as u8,
            ((pixel & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
}

fn main() {
    let root = std::env::args().nth(1).expect("Screenshot directory");
    let root = Path::new(&root);
    create_dir_all(root).unwrap();
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();

    for (target, create) in [
        ("sticks3", App::new_sticks3 as fn(u64) -> App),
        ("waveshare", App::new_waveshare175c),
    ] {
        let mut app = Box::new(create(2));
        app.training.mode = Mode::Guide;
        app.event(SELECT);
        assert_eq!(app.view_name(), "Burn");
        for name in ["keep", "lower"] {
            app.render();
            let path = root.join(format!("{target}-{name}.ppm"));
            if app.round_display {
                renderer.render(&app, &mut frame);
                ppm(&path, &frame.pixels, WIDTH, HEIGHT);
            } else {
                ppm(&path, &app.frame.pixels, 240, 135);
            }
            if name == "keep" {
                app.event(NEXT);
                assert_eq!(app.view_name(), "Wager");
                app.event(NEXT);
                app.event(SELECT);
                assert_eq!(app.view_name(), "Table");
                assert_eq!(app.game.selected_bet, 1000);
            }
        }
        app.event(SELECT);
        for tick in 1..=60 {
            app.tick(tick * 750);
            if !app.is_busy() {
                match app.game.phase {
                    Phase::Player | Phase::Insurance => app.event(SELECT),
                    Phase::Result => break,
                    _ => {}
                }
            }
        }
        assert_eq!(app.game.phase, Phase::Result);
        assert!(!app.is_busy());
        app.render();
        let path = root.join(format!("{target}-result.ppm"));
        if app.round_display {
            renderer.render(&app, &mut frame);
            assert!(renderer.info.guide_wager_rect.2 > 0);
            ppm(&path, &frame.pixels, WIDTH, HEIGHT);
        } else {
            ppm(&path, &app.frame.pixels, 240, 135);
        }
    }
}

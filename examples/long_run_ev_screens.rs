//! Capture the native report reached with the same buttons used on each device.
use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    round::{HEIGHT, RoundCanvas, RoundRenderer, WIDTH},
};
use std::{
    fs::{File, create_dir_all},
    io::{BufWriter, Write},
    path::Path,
};

const NEXT: Event = Event::Tap(Key::Grey);
const SELECT: Event = Event::Tap(Key::Blue);
const BACK: Event = Event::Hold(Key::Grey);

fn choose(app: &mut App, label: &str) {
    for _ in 0..16 {
        if app.menu_item() == label {
            app.event(SELECT);
            return;
        }
        app.event(NEXT);
    }
    panic!("Could not reach {label} from {}", app.view_name());
}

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
    out.flush().unwrap();
}

fn capture(app: &mut App, frame: &mut RoundCanvas, renderer: &mut RoundRenderer, path: &Path) {
    app.render();
    if app.round_display {
        renderer.render(app, frame);
        ppm(path, &frame.pixels, WIDTH, HEIGHT);
    } else {
        ppm(path, &app.frame.pixels, 240, 135);
    }
}

fn main() {
    let root = std::env::args().nth(1).expect("Screenshot directory");
    let root = Path::new(&root);
    create_dir_all(root).unwrap();
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();

    for round in [false, true] {
        let (target, mut app) = if round {
            ("waveshare", Box::new(App::new_waveshare175c(334)))
        } else {
            ("sticks3", Box::new(App::new_sticks3(334)))
        };
        app.event(SELECT); // Confirm the cut before opening the in-game menu.
        app.event(BACK);
        for label in ["Charts & guide", "Expected results"] {
            choose(&mut app, label);
        }
        assert_eq!(app.view_name(), "LongRunEv");
        let saved_rounds = app.game.rounds;
        let saved_balance = app.game.bankroll;
        for (method, name) in ["basic-flat", "hi-lo-flat", "hi-lo-spread"]
            .iter()
            .enumerate()
        {
            assert_eq!(app.focus(), method);
            capture(
                &mut app,
                &mut frame,
                &mut renderer,
                &root.join(format!("{target}-{name}.ppm")),
            );
            app.event(NEXT);
        }
        app.render();
        let default = app.frame.pixels;
        for _ in 0..4 {
            app.event(SELECT);
            app.render();
            assert_ne!(default, app.frame.pixels);
        }
        app.event(SELECT);
        app.render();
        assert_eq!(default, app.frame.pixels);
        app.event(NEXT);
        app.event(NEXT);
        app.event(Event::Hold(Key::Blue));
        capture(
            &mut app,
            &mut frame,
            &mut renderer,
            &root.join(format!("{target}-setup.ppm")),
        );
        choose(&mut app, "Guide & details");
        for name in ["controls", "reading", "example", "outcomes", "assumptions"] {
            capture(
                &mut app,
                &mut frame,
                &mut renderer,
                &root.join(format!("{target}-{name}.ppm")),
            );
            app.event(NEXT);
        }
        app.event(SELECT);
        app.event(BACK);
        app.event(SELECT);
        app.event(SELECT);
        capture(
            &mut app,
            &mut frame,
            &mut renderer,
            &root.join(format!("{target}-one-million.ppm")),
        );
        app.event(BACK);
        assert_eq!(app.view_name(), "Reference");
        assert_eq!(app.menu_item(), "Expected results");
        assert_eq!(app.game.rounds, saved_rounds);
        assert_eq!(app.game.bankroll, saved_balance);
    }
}

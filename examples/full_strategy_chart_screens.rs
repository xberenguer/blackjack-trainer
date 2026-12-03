//! Capture full strategy charts via the native menu and physical raster orientation.
use stardust_blackjack::{
    app::App,
    canvas::{HEIGHT, WIDTH},
    controls::{Event, Key},
    round::{RoundCanvas, RoundRenderer},
    rules::Profile,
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
    for _ in 0..24 {
        if app.menu_item() == label {
            app.event(SELECT);
            return;
        }
        app.event(NEXT);
    }
    panic!("Missing menu item {label} in {}", app.view_name());
}

fn write_ppm(path: &Path, width: usize, height: usize, pixels: impl Iterator<Item = u16>) {
    let mut out = BufWriter::new(File::create(path).unwrap());
    writeln!(out, "P6\n{width} {height}\n255").unwrap();
    for pixel in pixels {
        let rgb = [
            (((pixel >> 11) & 31) * 255 / 31) as u8,
            (((pixel >> 5) & 63) * 255 / 63) as u8,
            ((pixel & 31) * 255 / 31) as u8,
        ];
        out.write_all(&rgb).unwrap();
    }
    out.flush().unwrap();
}

fn main() {
    let folder = std::env::args()
        .nth(1)
        .expect("Provide a screenshot folder");
    let folder = Path::new(&folder);
    create_dir_all(folder).unwrap();
    let mut round_frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    for round in [false, true] {
        let (board, mut app) = if round {
            ("round", Box::new(App::new_waveshare175c(334)))
        } else {
            ("stick", Box::new(App::new_sticks3(334)))
        };
        let mut capture = |app: &mut App, name: &str| {
            app.render();
            let path = folder.join(format!("{board}-{name}.ppm"));
            if round {
                renderer.render(app, &mut round_frame);
                write_ppm(&path, 466, 466, round_frame.pixels.iter().copied());
            } else if app.view_name() == "FullStrategyChart" {
                let pixels = &app.frame.pixels;
                let portrait = (0..WIDTH)
                    .flat_map(|y| (0..HEIGHT).map(move |x| pixels[x * WIDTH + WIDTH - 1 - y]));
                write_ppm(&path, HEIGHT, WIDTH, portrait);
            } else {
                write_ppm(&path, WIDTH, HEIGHT, app.frame.pixels.iter().copied());
            }
        };
        app.event(Event::Hold(Key::Blue));
        assert_eq!(app.view_name(), "OpeningDecks");
        app.event(NEXT);
        capture(&mut app, "decks-8");
        app.event(NEXT);
        capture(&mut app, "decks-1");
        app.event(BACK);
        assert_eq!(app.view_name(), "Cut");
        app.event(SELECT);
        app.event(BACK);
        choose(&mut app, "Reference");
        assert_eq!(app.menu_item(), "Full strategy chart");
        app.event(SELECT);
        assert_eq!(app.view_name(), "FullStrategyChart");
        assert_eq!(app.game.rules.profile, Profile::SixH17);
        app.event(NEXT);
        for label in ["h17", "s17", "no-surrender", "no-das", "six-five"] {
            for decks in [1, 6, 8] {
                capture(&mut app, &format!("{decks}d-{label}"));
                app.event(SELECT);
            }
        }
    }
}

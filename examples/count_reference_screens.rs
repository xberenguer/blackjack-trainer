//! Exercise reference browsing using real device controls, without changing play.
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
fn choose(a: &mut App, label: &str) {
    for _ in 0..32 {
        if a.menu_item() == label {
            a.event(Event::Tap(Key::Blue));
            return;
        }
        a.event(Event::Tap(Key::Grey));
    }
    panic!("missing {label} in {}", a.view_name())
}
fn ppm(p: &Path, pixels: &[u16], w: usize, h: usize) {
    let mut out = BufWriter::new(File::create(p).unwrap());
    writeln!(out, "P6\n{w} {h}\n255").unwrap();
    for &p in pixels {
        out.write_all(&[
            (((p >> 11) & 31) * 255 / 31) as u8,
            (((p >> 5) & 63) * 255 / 63) as u8,
            ((p & 31) * 255 / 31) as u8,
        ])
        .unwrap()
    }
    out.flush().unwrap()
}
fn main() {
    let root = std::env::args().nth(1).unwrap();
    let root = Path::new(&root);
    create_dir_all(root).unwrap();
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    for round in [false, true] {
        let (name, mut a) = if round {
            ("round", Box::new(App::new_waveshare175c(334)))
        } else {
            ("stick", Box::new(App::new_sticks3(334)))
        };
        a.event(Event::Tap(Key::Blue));
        let before = (
            a.game.bankroll,
            a.game.rounds,
            a.game.position,
            a.game.shoe_number,
        );
        a.event(Event::Hold(Key::Grey));
        choose(&mut a, "Reference");
        choose(&mut a, "Hi-Lo counts");
        assert_eq!(a.view_name(), "CountReference");
        let pages = if round { 10 } else { 14 };
        a.render();
        let first = a.frame.pixels;
        for page in 0..pages {
            a.render();
            if round {
                renderer.render(&a, &mut frame);
                ppm(
                    &root.join(format!("{name}-{page:02}.ppm")),
                    &frame.pixels,
                    WIDTH,
                    HEIGHT,
                )
            } else {
                ppm(
                    &root.join(format!("{name}-{page:02}.ppm")),
                    &a.frame.pixels,
                    240,
                    135,
                )
            }
            assert_eq!(
                before,
                (
                    a.game.bankroll,
                    a.game.rounds,
                    a.game.position,
                    a.game.shoe_number
                )
            );
            a.event(Event::Tap(Key::Blue));
        }
        a.render();
        assert_eq!(a.frame.pixels, first);
        a.event(Event::Tap(Key::Grey));
        a.render();
        assert_ne!(a.frame.pixels, first);
        a.event(Event::Hold(Key::Grey));
        assert_eq!(a.view_name(), "Reference");
        assert_eq!(
            before,
            (
                a.game.bankroll,
                a.game.rounds,
                a.game.position,
                a.game.shoe_number
            )
        );
    }
    println!("PASS: all24native referencepages; forward/back/wrap/exit; no live play mutation")
}

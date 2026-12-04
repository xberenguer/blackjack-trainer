//! Static menus and reading guide; live graphs use the App/Host capture tests.
use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    round::{RoundCanvas, RoundRenderer},
};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};
const B: Event = Event::Tap(Key::Blue);
const G: Event = Event::Tap(Key::Grey);
const HB: Event = Event::Hold(Key::Blue);
const HG: Event = Event::Hold(Key::Grey);
fn choose(a: &mut App, s: &str) {
    for _ in 0..32 {
        if a.menu_item() == s {
            a.event(B);
            return;
        }
        a.event(G);
    }
    panic!("missing {s} in {}", a.view_name());
}
fn save(folder: &Path, name: &str, a: &mut App, portrait: bool) {
    a.render();
    let (mut w, mut h) = (240, 135);
    let pixels: Vec<u16>;
    if a.round_display {
        let mut r = RoundRenderer::new();
        let mut f = Box::new(RoundCanvas::EMPTY);
        r.render(a, &mut f);
        pixels = f.pixels.to_vec();
        w = 466;
        h = 466;
    } else if portrait {
        w = 135;
        h = 240;
        let f = &a.frame.pixels;
        pixels = (0..240)
            .flat_map(|y| (0..135).map(move |x| f[x * 240 + 239 - y]))
            .collect();
    } else {
        pixels = a.frame.pixels.to_vec();
    }
    let mut out = BufWriter::new(fs::File::create(folder.join(format!("{name}.ppm"))).unwrap());
    write!(out, "P6\n{w} {h}\n255\n").unwrap();
    for p in pixels {
        out.write_all(&[
            (((p >> 11) & 31) * 255 / 31) as u8,
            (((p >> 5) & 63) * 255 / 63) as u8,
            ((p & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
}
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let dir = Path::new(&dir);
    fs::create_dir_all(dir).unwrap();
    for round in [false, true] {
        let mut a = Box::new(if round {
            App::new_waveshare175c(334)
        } else {
            App::new_sticks3(334)
        });
        let p = if round { "round" } else { "stick" };
        a.event(B);
        a.event(HG);
        save(dir, &format!("{p}-menu"), &mut a, false);
        choose(&mut a, "Charts & guide");
        save(dir, &format!("{p}-charts"), &mut a, false);
        choose(&mut a, "Strategy charts");
        save(dir, &format!("{p}-overview"), &mut a, true);
        a.event(HB);
        let mut page = 0;
        for (name, target) in [
            ("zoom-hard", 0),
            ("zoom-soft", 2),
            ("zoom-pairs", 4),
            ("zoom-key", 6),
        ] {
            while page < target {
                a.event(B);
                page += 1;
            }
            save(dir, &format!("{p}-{name}"), &mut a, false);
        }
        a.event(HB);
        save(dir, &format!("{p}-overview-return"), &mut a, true);
        a.event(HG);
        choose(&mut a, "Read a chart");
        save(dir, &format!("{p}-read-chart"), &mut a, false);
        a.event(G);
        a.event(G);
        save(dir, &format!("{p}-hand-example"), &mut a, false);
        a.event(HG);
        choose(&mut a, "Betting guide");
        save(dir, &format!("{p}-bet-steps"), &mut a, false);
        a.event(HG);
        choose(&mut a, "Expected results");
        a.event(G);
        a.event(G);
        save(dir, &format!("{p}-simulation"), &mut a, false);
        a.event(HB);
        choose(&mut a, "Understand results");
        a.event(B); // Topics
        choose(&mut a, "Read the graph");
        save(dir, &format!("{p}-graph-controls"), &mut a, false);
        a.event(G);
        save(dir, &format!("{p}-graph-reading"), &mut a, false);
        a.event(G);
        save(dir, &format!("{p}-graph-example"), &mut a, false);
        a.event(G);
        save(dir, &format!("{p}-graph-outcomes"), &mut a, false);
        a.event(G);
        save(dir, &format!("{p}-graph-assumptions"), &mut a, false);
    }
}

//! Reproduce the 0.12.22 Suggested Setups and lesson frames with real buttons.
//! Run tools/capture_suggested_setups.py to encode and verify the public PNGs.
use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    round::{RoundCanvas, RoundRenderer},
    simulation_runtime::HostStorage,
    simulation_ui::Menu,
};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};
#[path = "../firmware/src/simulation_host.rs"]
mod device_host;
const NEXT: Event = Event::Tap(Key::Grey);
const SELECT: Event = Event::Tap(Key::Blue);
const BACK: Event = Event::Hold(Key::Grey);
const ACTIONS: Event = Event::Hold(Key::Blue);
fn choose(app: &mut App, label: &str) {
    for _ in 0..40 {
        if app.menu_item() == label {
            app.event(SELECT);
            return;
        }
        app.event(NEXT);
    }
    panic!("missing {label}: {} / {}", app.view_name(), app.menu_item());
}
fn service(app: &mut App, host: &mut device_host::Host, now: &mut u32) {
    *now += 100;
    host.service(app, *now, 10000);
}
fn capture(app: &mut App, host: &device_host::Host, root: &Path, name: &str) {
    host.render(app);
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    let (pixels, w, h, device) = if app.round_display {
        host.render_round(&mut renderer, app, &mut frame);
        (&frame.pixels[..], 466, 466, "waveshare")
    } else {
        (&app.frame.pixels[..], 240, 135, "sticks3")
    };
    let mut out = BufWriter::new(File::create(root.join(format!("{device}-{name}.ppm"))).unwrap());
    writeln!(out, "P6\n{w} {h}\n255").unwrap();
    for &pixel in pixels {
        out.write_all(&[
            (((pixel >> 11) & 31) * 255 / 31) as u8,
            (((pixel >> 5) & 63) * 255 / 63) as u8,
            ((pixel & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
    fs::write(
        root.join(format!("{device}-{name}.rgb565")),
        pixels
            .iter()
            .flat_map(|p| p.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
fn actions(app: &mut App) {
    app.event(ACTIONS);
    for _ in 0..8 {
        if app.simulation.menu == Menu::Actions {
            return;
        }
        app.event(BACK);
    }
    panic!("no main actions");
}
fn main() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}
fn run() {
    let directory = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/suggested-setups-captures".into());
    let root = Path::new(&directory);
    fs::create_dir_all(root).unwrap();
    for round in [false, true] {
        let storage = Box::into_raw(Box::<HostStorage>::new_uninit()).cast::<HostStorage>();
        let mut host = unsafe { device_host::Host::from_storage(storage) };
        let mut app = Box::new(if round {
            App::new_waveshare175c(331)
        } else {
            App::new_sticks3(331)
        });
        let mut now = 0;
        app.event(SELECT);
        app.event(BACK);
        choose(&mut app, "Charts & guide");
        choose(&mut app, "Expected results");
        service(&mut app, &mut host, &mut now);
        assert_eq!(app.view_name(), "LongRunEv");
        assert_eq!(host.report().unwrap().config.rounds, 100);
        capture(&mut app, &host, root, "opening");
        let saved = *host.report().unwrap();
        let viewport = app.simulation.viewport;
        app.event(SELECT);
        assert_eq!(app.simulation.menu, Menu::Suggested);
        capture(&mut app, &host, root, "setups");
        for _ in 0..4 {
            app.event(NEXT);
        }
        capture(&mut app, &host, root, "options");
        for _ in 0..3 {
            app.event(NEXT);
        }
        capture(&mut app, &host, root, "wrap");
        choose(&mut app, "Back");
        service(&mut app, &mut host, &mut now);
        assert_eq!(*host.report().unwrap(), saved);
        assert_eq!(app.simulation.viewport, viewport);
        capture(&mut app, &host, root, "back");
        for name in ["basic-100", "flat-100", "counted-1000"] {
            app.event(NEXT);
            service(&mut app, &mut host, &mut now);
            capture(&mut app, &host, root, name);
        }
        for (label, name, rounds) in [
            ("1,000 rounds / $1,000", "thousand", 1000),
            ("10,000 rounds / $1,000", "ten-thousand", 10000),
        ] {
            app.event(SELECT);
            choose(&mut app, label);
            service(&mut app, &mut host, &mut now);
            assert_eq!(host.report().unwrap().config.rounds, rounds);
            capture(&mut app, &host, root, name);
        }
        app.event(SELECT);
        choose(&mut app, "Compare $1k / $10k");
        service(&mut app, &mut host, &mut now);
        assert_eq!(host.report().unwrap().config.rounds, 10000);
        capture(&mut app, &host, root, "paired-large");
        app.event(NEXT);
        service(&mut app, &mut host, &mut now);
        capture(&mut app, &host, root, "paired-small");
        app.event(SELECT);
        choose(&mut app, "Useful info");
        choose(&mut app, "Bankroll & risk");
        for page in 0..6 {
            service(&mut app, &mut host, &mut now);
            capture(&mut app, &host, root, &format!("story-{}", page + 1));
            if page == 3 {
                let raw = *host.report().unwrap();
                app.event(SELECT);
                capture(&mut app, &host, root, "story-setup");
                choose(&mut app, "Back");
                service(&mut app, &mut host, &mut now);
                assert_eq!(app.simulation.detail_page, 3);
                assert_eq!(*host.report().unwrap(), raw);
                capture(&mut app, &host, root, "story-back");
            }
            app.event(NEXT);
        }
        assert_eq!(app.simulation.detail_page, 0);
        actions(&mut app);
        capture(&mut app, &host, root, "actions");
        choose(&mut app, "Back to graph");
        actions(&mut app);
        choose(&mut app, "Explore graph");
        choose(&mut app, "Inspect graph");
        service(&mut app, &mut host, &mut now);
        capture(&mut app, &host, root, "inspect");
        let cursor = app.simulation.viewport.cursor;
        app.event(SELECT);
        assert!(app.simulation.viewport.cursor < cursor);
        actions(&mut app);
        choose(&mut app, "Explore graph");
        choose(&mut app, "Browse graphs");
        service(&mut app, &mut host, &mut now);
        app.event(SELECT);
        choose(&mut app, "Edit your simulation");
        capture(&mut app, &host, root, "inputs");
        app.event(BACK);
        choose(&mut app, "All setups");
        capture(&mut app, &host, root, "all-setups");
        choose(&mut app, "Bankroll $1k vs $10k");
        service(&mut app, &mut host, &mut now);
        assert_eq!(host.report().unwrap().config.rounds, 100000);
        capture(&mut app, &host, root, "paired-long");
        println!(
            "{}: all actual-button capture assertions passed",
            if round { "Waveshare" } else { "StickS3" }
        );
    }
}

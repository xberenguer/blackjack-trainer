//! Capture ordinary Guide play using the same buttons as both devices.
use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    engine::{Action, Phase},
    round::{HEIGHT, RoundCanvas, RoundRenderer, WIDTH},
    training::Mode,
};
use std::{
    fs::{File, create_dir_all},
    io::{BufWriter, Write},
    path::Path,
};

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

fn capture(app: &mut App, root: &Path, target: &str, state: &str) {
    app.dirty = true;
    app.render();
    let path = root.join(format!("{target}-{state}.ppm"));
    if app.round_display {
        let mut frame = Box::new(RoundCanvas::EMPTY);
        RoundRenderer::new().render(app, &mut frame);
        ppm(&path, &frame.pixels, WIDTH, HEIGHT);
    } else {
        ppm(&path, &app.frame.pixels, 240, 135);
    }
}

fn main() {
    let root = std::env::args().nth(1).expect("Screenshot directory");
    let root = Path::new(&root);
    create_dir_all(root).unwrap();
    for (target, create) in [
        ("sticks3", App::new_sticks3 as fn(u64) -> App),
        ("waveshare", App::new_waveshare175c),
    ] {
        let mut app = Box::new(create(7));
        app.training.mode = Mode::Guide;
        app.event(SELECT);
        assert_eq!(app.view_name(), "Burn");
        capture(&mut app, root, target, "burn");
        app.event(SELECT);
        for tick in 1..=5 {
            app.tick(tick * 200);
        }
        assert_eq!(app.game.phase, Phase::Player);
        assert!(app.game.legal(Action::Double));
        capture(&mut app, root, target, "player");
        app.event(Event::Hold(Key::Grey));
        assert_eq!(app.menu_item(), "DOUBLE");
        app.event(SELECT);
        for tick in 2..=6 {
            app.tick(tick * 1000);
        }
        assert_eq!(app.game.phase, Phase::Result);
        assert!(!app.is_busy());
        assert_eq!(app.game.hands[0].bet, 1000);
        assert_eq!(app.game.hand_count, 1);
        capture(&mut app, root, target, "result");
        println!(
            "{target}: seed7, player {:?}, dealer {:?}, stake {}, hand net {}, round net {}",
            app.game.hands[0].cards(), app.game.dealer.cards(), app.game.hands[0].bet,
            app.game.hands[0].returned - app.game.hands[0].bet, app.game.round_net,
        );
        let mut found_insurance = false;
        for seed in 0..100 {
            let mut insurance = Box::new(create(seed));
            insurance.training.mode = Mode::Guide;
            insurance.event(SELECT);
            insurance.event(SELECT);
            for tick in 1..=5 {
                insurance.tick(tick * 200);
            }
            if insurance.game.phase == Phase::Insurance {
                capture(&mut insurance, root, target, "insurance");
                println!("{target}: real insurance fixture seed{seed}");
                found_insurance = true;
                break;
            }
        }
        assert!(found_insurance, "Find an insurance prompt in genuine play");
    }
}

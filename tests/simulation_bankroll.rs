use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    round::{RoundCanvas, RoundRenderer},
    simulation::Report,
    simulation_ui::{Detail, Menu},
};

const NEXT: Event = Event::Tap(Key::Grey);
const SELECT: Event = Event::Tap(Key::Blue);
const BACK: Event = Event::Hold(Key::Grey);
const ACTIONS: Event = Event::Hold(Key::Blue);

fn choose(app: &mut App, wanted: &str) {
    for _ in 0..32 {
        if app.menu_item() == wanted {
            app.event(SELECT);
            return;
        }
        app.event(NEXT);
    }
    panic!("Missing {wanted}; at {}", app.menu_item());
}

fn capture(app: &mut App, page: u8) {
    app.render_with_simulation(&Report::EMPTY);
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    let (pixels, width, height, name) = if app.round_display {
        renderer.render_with_simulation(app, &Report::EMPTY, &mut frame);
        (&frame.pixels[..], 466, 466, "waveshare")
    } else {
        (&app.frame.pixels[..], 240, 135, "sticks3")
    };
    assert!(pixels.iter().any(|pixel| *pixel != pixels[0]));
    if let Some(root) = std::env::var_os("BLACKJACK_BANKROLL_PREVIEW_DIR") {
        use std::io::Write;
        let root = std::path::PathBuf::from(root);
        std::fs::create_dir_all(&root).unwrap();
        let mut out = std::io::BufWriter::new(std::fs::File::create(root.join(format!("{name}-bankroll-{}.ppm", page + 1))).unwrap());
        writeln!(out, "P6\n{width} {height}\n255").unwrap();
        for &pixel in pixels {
            out.write_all(&[
                (((pixel >> 11) & 31) * 255 / 31) as u8,
                (((pixel >> 5) & 63) * 255 / 63) as u8,
                ((pixel & 31) * 255 / 31) as u8,
            ]).unwrap();
        }
    }
}

#[test]
fn bankroll_is_first_topic_and_six_pages_navigate_without_starting_a_simulation() {
    std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(|| {
        for create in [App::new_sticks3, App::new_waveshare175c] {
            let mut app = Box::new(create(331));
            app.event(SELECT);
            app.event(BACK);
            choose(&mut app, "Charts & guide");
            choose(&mut app, "Expected results");
            let _ = app.simulation_request();
            let config = app.simulation.draft;
            let money = (app.game.bankroll, app.game.rounds, app.game.position);
            app.event(ACTIONS);
            choose(&mut app, "Understand results");
            assert_eq!(app.simulation.detail, Detail::Results);
            assert_eq!(app.simulation.detail_page, 0, "Initial summary is unchanged");
            app.event(SELECT);
            assert_eq!(app.simulation.menu, Menu::Learn);
            assert_eq!(app.menu_item(), "Bankroll & risk");
            app.event(SELECT);
            assert_eq!(app.simulation.detail, Detail::Bankroll);
            for page in 0..6 {
                assert_eq!(app.simulation.detail_page, page);
                capture(&mut app, page);
                app.event(NEXT);
            }
            assert_eq!(app.simulation.detail_page, 0, "Exactly six presentation pages wrap");
            app.event(SELECT);
            assert_eq!(app.simulation.menu, Menu::Suggested, "Blue opens Suggested Setups");
            assert!(app.simulation.command.is_none());
            choose(&mut app, "Back");
            assert_eq!(app.simulation.detail_page, 0, "Back preserves the presentation page");
            app.event(SELECT);
            assert_eq!(app.simulation.menu, Menu::Suggested);
            choose(&mut app, "Useful info");
            assert_eq!(app.simulation.menu, Menu::Learn);
            assert_eq!(app.menu_item(), "Bankroll & risk");
            app.event(SELECT);
            app.event(SELECT);
            choose(&mut app, "Useful info");
            assert_eq!(app.simulation.menu, Menu::Learn, "Useful info returns to the lesson topics");
            app.event(SELECT);
            app.event(ACTIONS);
            assert_eq!(app.simulation.menu, Menu::Actions);
            choose(&mut app, "Understand results");
            assert_eq!(app.simulation.detail, Detail::Results);
            assert_eq!(app.simulation.detail_page, 0);
            assert_eq!(app.simulation.draft, config);
            assert_eq!((app.game.bankroll, app.game.rounds, app.game.position), money);
            assert!(app.simulation_request().is_none(), "Lesson never starts or reloads a run");
        }
    }).unwrap().join().unwrap();
}

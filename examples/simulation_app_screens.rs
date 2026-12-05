//! Native App + controller + external report preview, with real button events.
use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies,
    round::{RoundCanvas, RoundRenderer},
    simulation::{Plan, Report},
    simulation_runtime::Runtime,
};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};
const NEXT: Event = Event::Tap(Key::Grey);
const SELECT: Event = Event::Tap(Key::Blue);
const BACK: Event = Event::Hold(Key::Grey);
const ACTIONS: Event = Event::Hold(Key::Blue);
fn choose(app: &mut App, label: &str) {
    for _ in 0..32 {
        if app.menu_item() == label {
            app.event(SELECT);
            return;
        }
        app.event(NEXT);
    }
    panic!("missing {label}: {}", app.menu_item());
}
fn main_actions(app: &mut App) {
    app.event(ACTIONS);
    while app.view_name() == "LongRunEvSetup"
        && app.simulation.menu != stardust_blackjack::simulation_ui::Menu::Actions
    {
        app.event(BACK);
    }
}
fn number(app: &mut App, wanted: u64) {
    let len = usize::from(app.simulation.editor.len);
    let desired = format!("{wanted:0len$}");
    for digit in desired.bytes() {
        for _ in 0..10 {
            let e = &app.simulation.editor;
            if e.digits[usize::from(e.focus)] == digit - b'0' {
                break;
            }
            app.event(SELECT);
        }
        app.event(NEXT);
    }
    app.event(SELECT);
}
fn service(app: &mut App, runtime: &mut Runtime<'_>) {
    let update = runtime
        .service(app.simulation_request(), app.simulation_active(), 10_000)
        .unwrap();
    app.simulation_publish_metadata(runtime.report(), runtime.origin());
    if let Some(p) = update.progress {
        app.simulation_progress(p);
    }
}
fn catalog(app: &mut App, runtime: &mut Runtime<'_>, rounds: u32) {
    main_actions(app);
    choose(app, "Compare & simulate");
    choose(app, "Table & length");
    for _ in 0..reference_studies::HORIZONS.len() {
        if reference_studies::HORIZONS[app.simulation.recorded.horizon] == rounds {
            break;
        }
        choose(app, "Round limit");
    }
    assert_eq!(
        reference_studies::HORIZONS[app.simulation.recorded.horizon],
        rounds
    );
    choose(app, "Show this plan");
    service(app, runtime);
    assert_eq!(runtime.report().config.rounds, rounds);
}
fn graph_shape(runtime: &Runtime<'_>, rounds: u32, plan: Plan) {
    let config = runtime.report().config;
    assert_eq!(config.rounds, rounds);
    assert_eq!(config.plan, plan);
    assert_eq!(config.starting_bankroll, 100_000);
}
fn capture(app: &mut App, runtime: &Runtime<'_>, root: &Path, name: &str) {
    app.render_with_simulation(runtime.report());
    let mut round = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    let (pixels, w, h) = if app.round_display {
        renderer.render_with_simulation(app, runtime.report(), &mut round);
        (&round.pixels[..], 466, 466)
    } else {
        (&app.frame.pixels[..], 240, 135)
    };
    let filename = format!(
        "{}-{name}.ppm",
        if app.round_display {
            "waveshare"
        } else {
            "sticks3"
        }
    );
    let mut out = BufWriter::new(File::create(root.join(filename)).unwrap());
    writeln!(out, "P6\n{w} {h}\n255").unwrap();
    for &pixel in pixels {
        out.write_all(&[
            (((pixel >> 11) & 31) * 255 / 31) as u8,
            (((pixel >> 5) & 63) * 255 / 63) as u8,
            ((pixel & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
}
pub fn main() {
    let output = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/blackjack-simulation-app".into());
    let root = Path::new(&output);
    fs::create_dir_all(root).unwrap();
    for round in [false, true] {
        let mut storage = vec![0; reference_studies::UNPACKED_BYTES];
        let mut decoder = Box::new(reference_studies::DecompressorOxide::new());
        let mut published = Box::new(Report::EMPTY);
        let mut staging = Box::new(Report::EMPTY);
        let mut runtime =
            Runtime::new(&mut storage, &mut decoder, &mut published, &mut staging).unwrap();
        let mut app = Box::new(if round {
            App::new_waveshare175c(331)
        } else {
            App::new_sticks3(331)
        });
        app.event(SELECT);
        app.event(BACK);
        for _ in 0..4 {
            app.event(NEXT);
        }
        capture(&mut app, &runtime, root, "menu-root-next");
        for _ in 0..2 {
            app.event(NEXT);
        }
        capture(&mut app, &runtime, root, "menu-root-wrap");
        choose(&mut app, "Settings");
        for _ in 0..3 {
            app.event(NEXT);
        }
        capture(&mut app, &runtime, root, "settings-next");
        app.event(NEXT);
        capture(&mut app, &runtime, root, "settings-wrap");
        app.event(BACK);
        choose(&mut app, "Charts & guide");
        choose(&mut app, "Expected results");
        service(&mut app, &mut runtime);
        // This driver captures the larger catalog/help gallery. The current
        // Suggested Setups and lesson gallery uses suggested_setups_screens.
        main_actions(&mut app);
        choose(&mut app, "Back to graph");
        service(&mut app, &mut runtime);
        graph_shape(&runtime, 100, Plan::HiLoRamp);
        capture(&mut app, &runtime, root, "graph");
        for (name, rounds, plan) in [
            ("opening-basic-100", 100, Plan::Basic),
            ("opening-hilo-flat-100", 100, Plan::HiLoFlat),
            ("opening-counted-1000", 1_000, Plan::HiLoRamp),
        ] {
            app.event(NEXT);
            service(&mut app, &mut runtime);
            graph_shape(&runtime, rounds, plan);
            capture(&mut app, &runtime, root, name);
        }
        catalog(&mut app, &mut runtime, 10_000);
        graph_shape(&runtime, 10_000, Plan::HiLoRamp);
        for (name, plan) in [
            ("browse-basic-10k", Plan::Basic),
            ("browse-hilo-flat-10k", Plan::HiLoFlat),
        ] {
            app.event(NEXT);
            service(&mut app, &mut runtime);
            graph_shape(&runtime, 10_000, plan);
            capture(&mut app, &runtime, root, name);
        }
        app.event(NEXT);
        service(&mut app, &mut runtime);
        graph_shape(&runtime, 10_000, Plan::HiLoRamp);
        catalog(&mut app, &mut runtime, 100_000);
        graph_shape(&runtime, 100_000, Plan::HiLoRamp);
        capture(&mut app, &runtime, root, "browse-counted-100k");
        catalog(&mut app, &mut runtime, 10_000);

        main_actions(&mut app);
        capture(&mut app, &runtime, root, "actions");
        choose(&mut app, "Understand results");
        capture(&mut app, &runtime, root, "summary");
        app.event(SELECT);
        capture(&mut app, &runtime, root, "topics");
        choose(&mut app, "Read the graph");
        for n in 1..=6 {
            capture(&mut app, &runtime, root, &format!("help-{n}"));
            app.event(NEXT);
        }
        app.event(SELECT);
        choose(&mut app, "Results");
        for n in 1..=6 {
            capture(&mut app, &runtime, root, &format!("results-{n}"));
            app.event(NEXT);
        }
        main_actions(&mut app);
        choose(&mut app, "Compare & simulate");
        capture(&mut app, &runtime, root, "compare");
        for (label, name) in [
            ("Basic, fixed bet", "plan-basic"),
            ("Hi-Lo, fixed bet", "plan-hilo-flat"),
            ("Hi-Lo, counted bets", "plan-counted"),
        ] {
            choose(&mut app, label);
            service(&mut app, &mut runtime);
            capture(&mut app, &runtime, root, name);
            main_actions(&mut app);
            choose(&mut app, "Compare & simulate");
        }
        app.event(BACK);
        choose(&mut app, "Explore graph");
        capture(&mut app, &runtime, root, "explore");
        choose(&mut app, "Zoom in");
        service(&mut app, &mut runtime);
        capture(&mut app, &runtime, root, "zoom");
        app.event(SELECT);
        service(&mut app, &mut runtime);
        capture(&mut app, &runtime, root, "cursor");
        main_actions(&mut app);
        choose(&mut app, "Explore graph");
        choose(&mut app, "Scale & bands");
        capture(&mut app, &runtime, root, "balance-scale");
        choose(&mut app, "Lower balance");
        capture(&mut app, &runtime, root, "balance-number");
        number(&mut app, 500);
        choose(&mut app, "Upper balance");
        number(&mut app, 2000);
        choose(&mut app, "Apply balance range");
        service(&mut app, &mut runtime);
        capture(&mut app, &runtime, root, "manual-balance");
        main_actions(&mut app);
        choose(&mut app, "Explore graph");
        choose(&mut app, "Scale & bands");
        choose(&mut app, "Fit all outcomes");
        service(&mut app, &mut runtime);
        main_actions(&mut app);
        choose(&mut app, "Compare & simulate");
        choose(&mut app, "Your simulation");
        capture(&mut app, &runtime, root, "inputs");
        choose(&mut app, "Session");
        choose(&mut app, "Rounds");
        capture(&mut app, &runtime, root, "number");
        app.event(BACK);
        app.event(BACK);
        choose(&mut app, "Betting");
        capture(&mut app, &runtime, root, "betting");
        for _ in 0..5 {
            app.event(NEXT);
        }
        capture(&mut app, &runtime, root, "simulation-next");
        while app.menu_item() != "Back" {
            app.event(NEXT);
        }
        capture(&mut app, &runtime, root, "simulation-wrap");
        app.event(BACK);
        app.event(BACK);
        choose(&mut app, "Table & length");
        choose(&mut app, "Decks");
        choose(&mut app, "Decks");
        choose(&mut app, "Show this plan");
        service(&mut app, &mut runtime);
        capture(&mut app, &runtime, root, "one-deck-graph");
        main_actions(&mut app);
        choose(&mut app, "Understand results");
        for _ in 0..5 {
            app.event(NEXT);
        }
        capture(&mut app, &runtime, root, "one-deck-model");
    }
}

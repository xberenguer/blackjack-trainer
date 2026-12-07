use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies::{self, Selection},
    simulation::{Config, Plan},
    simulation_runtime::{HostStorage, Origin},
    simulation_ui::{Detail, Menu},
};
#[path = "../firmware/src/simulation_host.rs"]
mod device_host;
#[path = "support/navigation.rs"]
mod navigation;
const BLUE: Event = Event::Tap(Key::Blue);
const GREY: Event = Event::Tap(Key::Grey);
const ACTIONS: Event = Event::Hold(Key::Blue);
const ROWS: [&str; 8] = [
    "100 rounds / $1,000",
    "1,000 rounds / $1,000",
    "10,000 rounds / $1,000",
    "Compare $1k / $10k",
    "Edit your simulation",
    "Useful info",
    "All setups",
    "Back",
];
fn run(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}
fn open(round: bool) -> (device_host::Host, Box<App>) {
    let storage = Box::into_raw(Box::<HostStorage>::new_uninit()).cast::<HostStorage>();
    // Test-owned stable storage outlives the owner; never aliased by an App.
    let mut host = unsafe { device_host::Host::from_storage(storage) };
    let mut app = Box::new(if round {
        App::new_waveshare175c(331)
    } else {
        App::new_sticks3(331)
    });
    app.event(BLUE);
    navigation::path(&mut app, &["Charts & guide", "Expected results"]);
    assert_eq!(app.view_name(), "LongRunEv");
    let pending = app.simulation.command;
    host.service(&mut app, 0, 0);
    assert_eq!(
        app.simulation.command, pending,
        "Audio-busy first opening retains its exact study request"
    );
    host.service(&mut app, 1, 64);
    (host, app)
}
fn assert_hub(app: &mut App) {
    assert_eq!(
        (app.view_name(), app.simulation.menu),
        ("LongRunEvSetup", Menu::Suggested)
    );
    let mut rows = Vec::new();
    for _ in 0..ROWS.len() {
        rows.push(app.menu_item().to_owned());
        app.event(GREY);
    }
    assert_eq!(rows, ROWS);
}
#[test]
fn short_opening_next_carousel_and_preset_limits_are_real_studies_on_both_boards() {
    run(|| {
        for round in [false, true] {
            let (mut host, mut app) = open(round);
            let opening = Selection {
                horizon: 0,
                ..Selection::DEFAULT
            };
            assert_eq!(
                app.simulation.metadata.map(|m| m.origin),
                Some(Origin::Recorded(opening))
            );
            let report = host.report().unwrap();
            assert_eq!(
                (
                    report.config.rounds,
                    report.config.starting_bankroll,
                    report.completed_sessions
                ),
                (100, 100_000, 10_000)
            );
            let live = (
                app.game.rng,
                app.game.position,
                app.game.rounds,
                app.game.bankroll,
            );
            let draft = app.simulation.draft;
            for (plan, horizon) in [
                (Plan::Basic, 0),
                (Plan::HiLoFlat, 0),
                (Plan::HiLoRamp, 1),
                (Plan::HiLoRamp, 0),
            ] {
                app.event(GREY);
                host.service(&mut app, 2, 1);
                assert_eq!(
                    app.simulation.metadata.map(|m| m.origin),
                    Some(Origin::Recorded(Selection {
                        plan,
                        horizon,
                        ..opening
                    }))
                );
            }
            for (label, horizon) in [(ROWS[1], 1), (ROWS[2], 2), (ROWS[0], 0)] {
                let before = *host.report().unwrap();
                let viewport = app.simulation.viewport;
                app.event(BLUE);
                assert_hub(&mut app);
                assert!(app.simulation.command.is_none());
                assert_eq!(*host.report().unwrap(), before);
                assert_eq!(app.simulation.viewport, viewport);
                assert_eq!(app.simulation.draft, draft);
                navigation::choose(&mut app, label);
                host.service(&mut app, 3, 1);
                assert_eq!(
                    app.simulation.metadata.map(|m| m.origin),
                    Some(Origin::Recorded(Selection { horizon, ..opening }))
                );
                assert_eq!(host.report().unwrap().completed_sessions, 10_000);
            }
            app.event(BLUE);
            navigation::choose(&mut app, ROWS[2]);
            host.service(&mut app, 4, 1);
            for plan in [Plan::Basic, Plan::HiLoFlat, Plan::HiLoRamp] {
                app.event(GREY);
                host.service(&mut app, 5, 1);
                assert_eq!(
                    app.simulation.metadata.map(|m| m.origin),
                    Some(Origin::Recorded(Selection {
                        plan,
                        horizon: 2,
                        ..opening
                    }))
                );
            }
            app.event(BLUE);
            navigation::choose(&mut app, ROWS[3]);
            host.service(&mut app, 6, 1);
            for large in [true, false, true, false, true] {
                assert_eq!(
                    app.simulation.metadata.map(|m| m.origin),
                    Some(Origin::Recorded(
                        reference_studies::comparison_selection(large, 2).unwrap()
                    ))
                );
                assert_eq!(host.report().unwrap().completed_sessions, 1_000);
                app.event(GREY);
                host.service(&mut app, 7, 1);
            }
            assert_eq!(app.simulation.draft, draft);
            assert_eq!(
                (
                    app.game.rng,
                    app.game.position,
                    app.game.rounds,
                    app.game.bankroll
                ),
                live
            );
        }
    });
}
#[test]
fn setup_and_nested_back_restore_the_exact_raw_graph_or_story_page_without_commands() {
    run(|| {
        for round in [false, true] {
            let (mut host, mut app) = open(round);
            let original = *host.report().unwrap();
            let viewport = app.simulation.viewport;
            let draft = app.simulation.draft;
            app.render_with_simulation(&original);
            let raw = app.frame.pixels;
            for row in [ROWS[4], ROWS[5], ROWS[6]] {
                app.event(BLUE);
                assert_hub(&mut app);
                navigation::choose(&mut app, row);
                navigation::choose(&mut app, "Back");
                assert_eq!(app.simulation.menu, Menu::Suggested);
                navigation::choose(&mut app, "Back");
                host.service(&mut app, 10, 0);
                assert_eq!(app.view_name(), "LongRunEv");
                assert!(app.simulation.command.is_none());
                assert_eq!(*host.report().unwrap(), original);
                assert_eq!(app.simulation.viewport, viewport);
                app.render_with_simulation(&original);
                assert_eq!(app.frame.pixels, raw);
            }
            app.event(BLUE);
            navigation::choose(&mut app, "Useful info");
            navigation::choose(&mut app, "Bankroll & risk");
            for page in 0..6 {
                assert!(app.simulation_presentation_active());
                assert_eq!(app.simulation.detail_page, page);
                host.service(&mut app, 20 + u32::from(page), 64);
                app.event(BLUE);
                assert_hub(&mut app);
                for row in [ROWS[4], ROWS[5], ROWS[6]] {
                    navigation::choose(&mut app, row);
                    navigation::choose(&mut app, "Back");
                    assert_eq!(app.simulation.menu, Menu::Suggested);
                }
                navigation::choose(&mut app, "Back");
                assert!(app.simulation_presentation_active());
                assert_eq!(app.simulation.detail_page, page);
                assert!(app.simulation.command.is_none());
                assert_eq!(*host.report().unwrap(), original);
                assert_eq!(app.simulation.viewport, viewport);
                assert_eq!(app.simulation.draft, draft);
                app.event(GREY);
            }
            assert_eq!(app.simulation.detail_page, 0);
            app.event(ACTIONS);
            assert_eq!(app.simulation.menu, Menu::Actions);
        }
    });
}
#[test]
fn custom_points_stay_precise_and_suggested_recorded_replacement_remains_explicit() {
    run(|| {
        for round in [false, true] {
            let (mut host, mut app) = open(round);
            let config = Config {
                rounds: 1_000_000,
                sessions: 2,
                publish_every: 1,
                ..Config::DEFAULT
            };
            assert!(app.simulation_set_config(config));
            app.event(BLUE);
            navigation::choose(&mut app, "Edit your simulation");
            navigation::choose(&mut app, "Run simulation");
            host.service(&mut app, 30, 64);
            app.event(ACTIONS);
            navigation::choose(&mut app, "View graph");
            app.event(BLUE);
            assert_eq!(
                app.view_name(),
                "LongRunEv",
                "A computed graph retains its precise Blue point control"
            );
            assert!(app.simulation.command.is_none());
            app.event(ACTIONS);
            navigation::choose(&mut app, "Understand results");
            app.event(BLUE);
            navigation::choose(&mut app, "Bankroll & risk");
            host.service(&mut app, 31, 0);
            let progress = host.progress().unwrap();
            let published = *host.report().unwrap();
            app.event(BLUE);
            assert_hub(&mut app);
            for row in [ROWS[4], ROWS[5], ROWS[6]] {
                host.service(&mut app, 32, 10_000);
                assert_eq!(host.progress().unwrap(), progress);
                assert_eq!(*host.report().unwrap(), published);
                navigation::choose(&mut app, row);
                host.service(&mut app, 33, 10_000);
                assert_eq!(host.progress().unwrap(), progress);
                assert_eq!(*host.report().unwrap(), published);
                navigation::choose(&mut app, "Back");
                assert_eq!(app.simulation.menu, Menu::Suggested);
            }
            navigation::choose(&mut app, ROWS[1]);
            assert_eq!(app.simulation.menu, Menu::ReplaceRun);
            assert_eq!(app.menu_item(), "Keep current run");
            assert!(app.simulation.command.is_none());
            host.service(&mut app, 34, 10_000);
            assert_eq!(host.progress().unwrap(), progress);
            assert_eq!(*host.report().unwrap(), published);
            app.event(BLUE);
            assert_eq!(app.simulation.menu, Menu::Suggested);
            navigation::choose(&mut app, "Back");
            host.service(&mut app, 32, 0);
            assert!(app.simulation_presentation_active());
            assert_eq!(app.simulation.detail, Detail::Bankroll);
            assert!(app.simulation.custom_context);
            assert_eq!(host.progress().unwrap(), progress);
            assert_eq!(*host.report().unwrap(), published);
            assert_eq!(app.simulation.draft, config);
        }
    });
}

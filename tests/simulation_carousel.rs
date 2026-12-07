use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies::{self, Selection},
    simulation::{Config, Plan, Report, Status},
    simulation_chart::{Bounds, Money, Paint, YScale},
    simulation_runtime::{Origin, Runtime},
    simulation_ui::{Detail, Menu},
};
#[path = "support/navigation.rs"]
mod navigation;

const NEXT: Event = Event::Tap(Key::Grey);
const PREVIOUS: Event = Event::Tap(Key::Blue);
const BACK: Event = Event::Hold(Key::Grey);
const ACTIONS: Event = Event::Hold(Key::Blue);

fn choose(app: &mut App, label: &str) {
    for _ in 0..32 {
        if app.menu_item() == label {
            app.event(PREVIOUS);
            return;
        }
        app.event(NEXT);
    }
    panic!(
        "missing {label} in {} / {}",
        app.view_name(),
        app.menu_item()
    );
}
fn main_actions(app: &mut App) {
    app.event(ACTIONS);
    if app.view_name() != "LongRunEvSetup" || app.simulation.menu != Menu::Actions {
        let metadata_key = |m: stardust_blackjack::simulation_ui::Metadata|
            (m.config, m.origin, m.completed_sessions, m.actual_rounds, m.stopped_sessions,
                m.point_count, m.selected, m.endpoint, m.window);
        let before = (app.simulation.metadata.map(metadata_key), app.simulation.draft, app.simulation.viewport,
            app.simulation.command, app.simulation.recorded,
            app.game.rng, app.game.position, app.game.bankroll, app.game.rounds);
        app.event(BACK);
        assert_eq!(app.view_name(), "Burn");
        navigation::path(app, &["Charts & guide", "Expected results"]);
        app.event(ACTIONS);
        assert_eq!((app.view_name(), app.simulation.menu), ("LongRunEvSetup", Menu::Actions));
        assert_eq!((app.simulation.metadata.map(metadata_key), app.simulation.draft, app.simulation.viewport,
            app.simulation.command, app.simulation.recorded,
            app.game.rng, app.game.position, app.game.bankroll, app.game.rounds), before);
    }
}
fn service(app: &mut App, runtime: &mut Runtime<'_>, budget: u32) {
    let update = runtime
        .service(app.simulation_request(), app.simulation_active(), budget)
        .unwrap();
    app.simulation_publish_metadata(runtime.report(), runtime.origin());
    if let Some(progress) = update.progress {
        app.simulation_progress(progress);
    }
}
fn with_host(f: impl FnOnce(&mut App, &mut Runtime<'_>)) {
    let mut reference = vec![0; reference_studies::UNPACKED_BYTES];
    let mut decoder = Box::new(reference_studies::DecompressorOxide::new());
    let mut report = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut samples = vec![0; 1024 * 129];
    let mut scratch = [0; 1024];
    let mut runtime =
        Runtime::new(&mut reference, &mut decoder, &mut report, &mut staging).unwrap();
    runtime
        .attach_custom_storage(&mut samples, &mut scratch)
        .unwrap();
    let mut app = Box::new(App::new_sticks3(331));
    app.event(PREVIOUS);
    app.event(BACK);
    choose(&mut app, "Charts & guide");
    choose(&mut app, "Expected results");
    service(&mut app, &mut runtime, 1);
    main_actions(&mut app);
    choose(&mut app, "Compare & simulate");
    choose(&mut app, "Table & length");
    choose(&mut app, "Round limit");
    choose(&mut app, "Round limit");
    choose(&mut app, "Show this plan");
    service(&mut app, &mut runtime, 1);
    f(&mut app, &mut runtime);
}
fn assert_study(runtime: &Runtime<'_>, selection: Selection) {
    assert_eq!(runtime.origin(), Origin::Recorded(selection));
    let expected = reference_studies::configuration(selection).unwrap();
    assert_eq!(runtime.report().config, expected);
    assert_eq!(runtime.report().completed_sessions, expected.sessions);
    assert_eq!(
        runtime.report().points().last().unwrap().round,
        expected.rounds
    );
    assert_eq!(runtime.report().point_count, 51);
}
fn text(app: &App, runtime: &Runtime<'_>) -> String {
    let mut lines = Vec::new();
    app.simulation_paint(runtime.report(), false, |paint| {
        if let Paint::Text { text, .. } = paint {
            lines.push(text.to_owned());
        }
    });
    lines.join("\n")
}

#[test]
fn catalog_next_taps_cycle_real_plans_and_blue_opens_setup_without_changing_the_cohort() {
    with_host(|app, runtime| {
        let base = Selection::DEFAULT;
        let draft = app.simulation.draft;
        let game = (
            app.game.rounds,
            app.game.position,
            app.game.bankroll,
            app.game.shoe_number,
        );
        let original = *runtime.report();
        let order = [
            base,
            Selection {
                plan: Plan::Basic,
                ..base
            },
            Selection {
                plan: Plan::HiLoFlat,
                ..base
            },
        ];
        assert!(app.simulation_browsing_graph());
        for index in [1, 2, 0, 1, 2, 0] {
            app.event(NEXT);
            service(app, runtime, 1);
            assert_study(runtime, order[index]);
            assert_eq!(
                app.simulation.recorded, base,
                "browse must not ratchet the base horizon"
            );
            let painted = text(app, runtime);
            assert!(painted.contains("6D / $5 unit / $1,000 start"));
            assert!(painted.contains("EXAMPLES"));
            assert!(painted.contains("AUTO"));
            assert_eq!(runtime.report().completed_sessions, 10_000);
        }
        let cursor = app.simulation.viewport;
        app.event(PREVIOUS);
        assert_eq!(app.simulation.menu, Menu::Suggested);
        assert!(app.simulation.command.is_none());
        assert_eq!(app.simulation.viewport, cursor);
        choose(app, "Back");
        assert_eq!(app.view_name(), "LongRunEv");
        service(app, runtime, 0);
        assert_study(runtime, base);
        assert_eq!(
            *runtime.report(),
            original,
            "cycling preserves the exact recorded cohort"
        );
        assert_eq!(app.simulation.draft, draft);
        assert_eq!(
            (
                app.game.rounds,
                app.game.position,
                app.game.bankroll,
                app.game.shoe_number
            ),
            game
        );
    });
}

#[test]
fn table_setup_and_locked_scale_survive_browsing_and_maximum_horizon_has_three_plans() {
    with_host(|app, runtime| {
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Table & length");
        choose(app, "Decks");
        choose(app, "Base unit");
        choose(app, "Base unit");
        choose(app, "Rules preset");
        choose(app, "Round limit");
        let base = app.simulation.recorded;
        choose(app, "Back");
        choose(app, "Back to graph");
        assert_eq!(runtime.origin(), Origin::Recorded(Selection::DEFAULT));
        app.event(NEXT); // The old displayed scenario is outside the new setup.
        service(app, runtime, 1);
        assert_study(runtime, base);
        let context = runtime.report().config;
        assert_eq!(context.rules.decks, 8);
        assert_eq!(context.base_unit, 2_500);
        assert_eq!(context.rounds, 100_000);
        let scale = YScale::Locked(Bounds {
            low: 0,
            high: 2_000_000,
        });
        app.simulation.viewport.y_scale = scale;
        for (plan, horizon) in [
            (Plan::Basic, 3),
            (Plan::HiLoFlat, 3),
            (Plan::HiLoRamp, 4),
            (Plan::HiLoRamp, 3),
        ] {
            app.event(NEXT);
            service(app, runtime, 1);
            assert_study(
                runtime,
                Selection {
                    plan,
                    horizon,
                    ..base
                },
            );
            assert_eq!(runtime.report().config.rules, context.rules);
            assert_eq!(
                runtime.report().config.starting_bankroll,
                context.starting_bankroll
            );
            assert_eq!(runtime.report().config.base_unit, context.base_unit);
            assert_eq!(app.simulation.viewport.y_scale, scale);
        }
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Table & length");
        choose(app, "Round limit");
        let maximum = app.simulation.recorded;
        assert_eq!(maximum.horizon, 4);
        choose(app, "Show this plan");
        service(app, runtime, 1);
        for plan in [Plan::Basic, Plan::HiLoFlat, Plan::HiLoRamp, Plan::Basic] {
            app.event(NEXT);
            service(app, runtime, 1);
            assert_study(runtime, Selection { plan, ..maximum });
        }
        let selected = *runtime.report();
        app.event(PREVIOUS);
        assert_eq!(app.simulation.menu, Menu::Suggested);
        assert!(app.simulation.command.is_none());
        choose(app, "Back");
        service(app, runtime, 0);
        assert_eq!(*runtime.report(), selected);
        for _ in 0..2 { app.event(NEXT); service(app, runtime, 1); }
        assert_study(runtime, maximum);
    });
}

#[test]
fn explicit_inspection_preserves_real_checkpoint_window_and_cohort_when_browsing() {
    with_host(|app, runtime| {
        let original = *runtime.report();
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Inspect graph");
        assert!(!app.simulation_browsing_graph());
        app.event(PREVIOUS);
        service(app, runtime, 0);
        assert_eq!(app.simulation.metadata.unwrap().selected.round, 9_800);
        app.event(ACTIONS);
        choose(app, "Zoom in");
        service(app, runtime, 0);
        let selected = app.simulation.metadata.unwrap().selected;
        let window = app.simulation.viewport.window;
        app.event(ACTIONS);
        choose(app, "Browse graphs");
        service(app, runtime, 0);
        assert!(app.simulation_browsing_graph());
        assert_eq!(app.simulation.viewport.window, window);
        assert_eq!(app.simulation.metadata.unwrap().selected, selected);
        let painted = text(app, runtime);
        assert!(
            painted.contains("10,000"),
            "browse presents the actual endpoint: {painted}"
        );
        let endpoint = original.points().last().unwrap();
        assert!(painted.contains(&format!("Avg {}", Money(endpoint.mean))));
        assert!(painted.contains(&format!("Med {}", Money(endpoint.median))));
        assert!(
            painted.lines().any(|line| line == "0"),
            "browse shows the full X range: {painted}"
        );
        assert_eq!(
            app.simulation.viewport.window, window,
            "paint must not mutate inspection state"
        );
        app.event(ACTIONS);
        choose(app, "Inspect graph");
        service(app, runtime, 0);
        assert_eq!(app.simulation.viewport.window, window);
        assert_eq!(app.simulation.metadata.unwrap().selected, selected);
        app.event(ACTIONS);
        choose(app, "Round details");
        assert_eq!(app.simulation.detail, Detail::Inspect);
        assert_eq!(*runtime.report(), original);
    });
}

#[test]
fn bare_custom_taps_preserve_both_active_runner_and_completed_results() {
    with_host(|app, runtime| {
        let config = Config {
            rounds: 1_000,
            sessions: 4,
            publish_every: 1,
            ..Config::DEFAULT
        };
        assert!(app.simulation_set_config(config));
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        choose(app, "Run simulation");
        for _ in 0..2_000 {
            service(app, runtime, 64);
            if runtime.report().completed_sessions > 0 {
                break;
            }
        }
        assert!(runtime.report().completed_sessions > 0);
        assert_ne!(runtime.progress().unwrap().status, Status::Complete);
        app.event(PREVIOUS); // Progress -> graph.
        assert_eq!(app.view_name(), "LongRunEv");
        assert!(!app.simulation_browsing_graph());
        for complete in [false, true] {
            if complete {
                for _ in 0..100 {
                    service(app, runtime, 100_000);
                    if runtime.progress().unwrap().status == Status::Complete {
                        break;
                    }
                }
                assert_eq!(runtime.progress().unwrap().status, Status::Complete);
            }
            let report = *runtime.report();
            let progress = runtime.progress();
            app.event(PREVIOUS);
            service(app, runtime, 0);
            app.event(NEXT);
            service(app, runtime, 0);
            assert_eq!(runtime.origin(), Origin::Computed);
            assert_eq!(*runtime.report(), report);
            assert_eq!(runtime.progress(), progress);
            assert_eq!(runtime.report().config, config);
            let painted = text(app, runtime);
            assert!(
                painted.contains("YOUR RUN"),
                "computed provenance is visible: {painted}"
            );
        }
    });
}

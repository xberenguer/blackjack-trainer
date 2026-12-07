use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies,
    simulation::{Config, Report, Status},
    simulation_runtime::{Origin, Runtime},
    simulation_ui::{Detail, Menu, Model},
};
#[path = "support/navigation.rs"]
mod navigation;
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
    panic!(
        "Could not reach {label} in {} at {}",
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
fn open(app: &mut App) {
    app.event(SELECT);
    app.event(BACK);
    choose(app, "Charts & guide");
    choose(app, "Expected results");
    main_actions(app);
    choose(app, "Compare & simulate");
    choose(app, "Table & length");
    choose(app, "Round limit");
    choose(app, "Round limit");
    choose(app, "Show this plan");
    // Service this selected study before reopening the top-level task menu.
    // Reentering with no metadata would correctly request the opening study.
}
fn service(app: &mut App, runtime: &mut Runtime<'_>, budget: u32) {
    let update = runtime
        .service(app.simulation_request(), app.simulation_active(), budget)
        .unwrap();
    app.simulation_publish_metadata(runtime.report(), runtime.origin());
    if let Some(progress) = update.progress {
        app.simulation_progress(progress);
    }
    app.render_with_simulation(runtime.report());
}
fn with_host(f: impl FnOnce(&mut App, &mut Runtime<'_>)) {
    let mut reference = vec![0; reference_studies::UNPACKED_BYTES];
    let mut decoder = Box::new(reference_studies::DecompressorOxide::new());
    let mut report = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut samples = vec![0; 1024 * 129];
    let mut scratch = vec![0; 1024];
    let mut runtime =
        Runtime::new(&mut reference, &mut decoder, &mut report, &mut staging).unwrap();
    runtime
        .attach_custom_storage(&mut samples, &mut scratch)
        .unwrap();
    let mut app = Box::new(App::new_sticks3(331));
    app.render();
    f(&mut app, &mut runtime);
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
    assert_eq!(app.menu_item(), "Save");
    app.event(SELECT);
}
#[test]
fn small_model_and_external_report_keep_app_template_bounded() {
    assert!(core::mem::size_of::<Model>() < 2048);
    assert!(core::mem::size_of::<Model>() < core::mem::size_of::<Report>() / 4);
}
#[test]
fn recorded_graph_cursor_zoom_and_exact_round_work_through_real_controls() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        assert_eq!(app.view_name(), "LongRunEv");
        let meta = app.simulation.metadata.unwrap();
        assert_eq!(
            meta.origin,
            Origin::Recorded(reference_studies::Selection::DEFAULT)
        );
        assert_eq!(meta.endpoint.mean, 153_693);
        assert_eq!(meta.completed_sessions, 10_000);
        assert_eq!(meta.stopped_sessions, 4523);
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Inspect graph");
        service(app, runtime, 1);
        app.event(SELECT);
        service(app, runtime, 1);
        assert_eq!(app.simulation.metadata.unwrap().selected.round, 9800);
        app.event(NEXT);
        service(app, runtime, 1);
        assert_eq!(app.simulation.metadata.unwrap().selected.round, 10_000);
        let window = app.simulation.viewport.window;
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Zoom in");
        assert_ne!(app.simulation.viewport.window, window);
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Zoom out");
        assert_eq!(app.simulation.viewport.window, window);
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Go to round");
        number(app, 2400);
        service(app, runtime, 1);
        assert_eq!(app.simulation.metadata.unwrap().selected.round, 2400);
    });
}
#[test]
fn arbitrary_inputs_preserve_recorded_results_until_run_and_do_not_touch_game() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        let before = app.game.clone();
        let results = app.simulation.metadata.unwrap();
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        choose(app, "Session");
        choose(app, "Rounds");
        number(app, 3500);
        choose(app, "Starting balance");
        number(app, 750);
        assert_eq!(app.simulation.draft.rounds, 3500);
        assert_eq!(app.simulation.draft.starting_bankroll, 75_000);
        assert_eq!(app.simulation.metadata.unwrap().config, results.config);
        choose(app, "Back");
        choose(app, "Sampling");
        choose(app, "Sessions");
        number(app, 3);
        choose(app, "Back");
        choose(app, "Run simulation");
        service(app, runtime, 1);
        assert!(app.simulation.metadata.is_none());
        for _ in 0..1000 {
            service(app, runtime, 100_000);
            if runtime
                .progress()
                .is_some_and(|p| p.status == Status::Complete)
            {
                break;
            }
        }
        let meta = app.simulation.metadata.unwrap();
        assert_eq!(meta.origin, Origin::Computed);
        assert_eq!(meta.config.rounds, 3500);
        assert_eq!(meta.completed_sessions, 3);
        assert_eq!(meta.config.starting_bankroll, 75_000);
        assert_eq!(app.game.rounds, before.rounds);
        assert_eq!(app.game.position, before.position);
        assert_eq!(app.game.bankroll, before.bankroll);
        assert_eq!(app.game.shoe_number, before.shoe_number);
    });
}
#[test]
fn numeric_cancel_and_invalid_chip_steps_are_explicit() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        choose(app, "Betting");
        choose(app, "Base unit");
        number(app, 7);
        assert_eq!(app.simulation.detail, Detail::Number);
        assert_eq!(app.simulation.error, Some("Wagers must use $5 increments"));
        choose(app, "Cancel");
        assert_eq!(app.simulation.draft.base_unit, 500);
        choose(app, "Bet increment");
        number(app, 10);
        choose(app, "Back");
        choose(app, "Run simulation");
        assert!(app.simulation.error.is_some());
        assert_eq!(app.simulation.menu, Menu::Inputs);
        assert!(app.simulation_request().is_none());
    });
}
#[test]
fn all_recorded_selector_dimensions_are_independent() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Table & length");
        let draft = app.simulation.draft;
        choose(app, "Round limit");
        choose(app, "Decks");
        choose(app, "Base unit");
        choose(app, "Rules preset");
        let selected = app.simulation.recorded;
        choose(app, "Show this plan");
        service(app, runtime, 1);
        assert_eq!(runtime.origin(), Origin::Recorded(selected));
        assert_eq!(app.simulation.draft, draft);
        assert_eq!(
            app.simulation.metadata.unwrap().config,
            reference_studies::configuration(selected).unwrap()
        );
    });
}
#[test]
fn browser_config_api_validates_and_keeps_snapshot_immutable() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        let shown = app.simulation.metadata.unwrap().config;
        let custom = Config {
            rounds: 12_345,
            sessions: 7,
            publish_every: 7,
            ..Config::DEFAULT
        };
        assert!(app.simulation_set_config(custom));
        assert_eq!(app.simulation_draft(), custom);
        assert_eq!(app.simulation.metadata.unwrap().config, shown);
    });
}
#[test]
fn private_saves_and_frozen_copies_exclude_ephemeral_simulation_state() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        app.render_with_simulation(runtime.report());
        let mut packet = vec![0; stardust_blackjack::resume_private::MAX_BYTES];
        let n =
            stardust_blackjack::resume_private::capture_private(app, &mut packet, 7, true).unwrap();
        let mut candidate = Box::new(App::EMPTY);
        stardust_blackjack::resume_private::restore_candidate(
            &mut candidate,
            &packet[..n],
            100,
            true,
        )
        .unwrap();
        assert_eq!(candidate.view_name(), "Reference");
        assert_eq!(candidate.menu_item(), "Expected results");
        assert!(candidate.simulation.metadata.is_none());
        assert_eq!(candidate.simulation.draft, Config::DEFAULT);
        let mut frozen = Box::new(App::EMPTY);
        app.capture_clone_into(&mut frozen).unwrap();
        assert_eq!(frozen.view_name(), "Reference");
        assert!(frozen.simulation.metadata.is_none());
    });
}
#[test]
fn manual_balance_bounds_lock_across_recorded_plan_changes() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Scale & bands");
        choose(app, "Lower balance");
        number(app, 500);
        choose(app, "Upper balance");
        number(app, 2000);
        choose(app, "Apply balance range");
        service(app, runtime, 1);
        let bounds = stardust_blackjack::simulation_chart::Bounds {
            low: 50_000,
            high: 200_000,
        };
        assert_eq!(
            app.simulation.viewport.y_scale,
            stardust_blackjack::simulation_chart::YScale::Focus(bounds)
        );
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Scale & bands");
        choose(app, "Keep scale across plans");
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Basic, fixed bet");
        service(app, runtime, 1);
        assert_eq!(
            app.simulation.viewport.y_scale,
            stardust_blackjack::simulation_chart::YScale::Locked(bounds)
        );
    });
}
#[test]
fn one_deck_cut_limits_have_specific_feedback() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        choose(app, "Table");
        while app.simulation.draft.rules.decks != 1 {
            choose(app, "Decks");
        }
        choose(app, "Cut marker");
        number(app, 1);
        assert_eq!(app.simulation.error, Some("1-deck cut must be at least 4%"));
        assert_eq!(app.simulation.draft.rules.penetration, 75);
    });
}
#[test]
fn beginner_tasks_are_four_plain_choices_and_comparisons_are_instant() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        let mut labels = Vec::new();
        for _ in 0..4 {
            labels.push(app.menu_item().to_owned());
            app.event(NEXT);
        }
        assert_eq!(
            labels,
            [
                "Understand results",
                "Compare & simulate",
                "Explore graph",
                "Back to graph"
            ]
        );
        assert_eq!(app.menu_item(), "Understand results");
        app.event(SELECT);
        assert_eq!(app.simulation.detail, Detail::Results);
        assert_eq!(app.simulation.detail_page, 0);
        app.event(SELECT);
        assert_eq!(app.menu_item(), "Bankroll & risk");
        choose(app, "Why the lines move");
        assert_eq!(app.simulation.detail_page, 5);
        main_actions(app);
        choose(app, "Compare & simulate");
        let draft = app.simulation.draft;
        choose(app, "Basic, fixed bet");
        service(app, runtime, 1);
        assert_eq!(
            runtime.report().config.plan,
            stardust_blackjack::simulation::Plan::Basic
        );
        assert_eq!(app.simulation.draft, draft);
        app.event(ACTIONS);
        assert_eq!(app.simulation.menu, Menu::Compare);
        assert_eq!(app.menu_item(), "Basic, fixed bet");
        app.event(NEXT);
        app.event(SELECT);
        service(app, runtime, 1);
        assert_eq!(
            runtime.report().config.plan,
            stardust_blackjack::simulation::Plan::HiLoFlat
        );
        assert_eq!(runtime.report().completed_sessions, 10_000);
    });
}
#[test]
fn repeated_zoom_reopens_its_command_and_leaving_clears_the_shortcut() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Explore graph");
        choose(app, "Zoom in");
        let first = app.simulation.viewport.window;
        app.event(ACTIONS);
        assert_eq!(
            (app.simulation.menu, app.menu_item()),
            (Menu::Explore, "Zoom in")
        );
        app.event(SELECT);
        assert!(
            app.simulation.viewport.window.last - app.simulation.viewport.window.first
                < first.last - first.first
        );
        app.event(BACK);
        assert_eq!(app.view_name(), "Burn");
        navigation::path(app, &["Charts & guide", "Expected results"]);
        assert_eq!(app.simulation.graph_menu, Menu::Actions);
        app.event(ACTIONS);
        assert_eq!(app.simulation.menu, Menu::Actions);
        assert_eq!(app.menu_item(), "Understand results");
    });
}
#[test]
fn recorded_choices_do_not_silently_replace_an_active_run() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        choose(app, "Run simulation");
        service(app, runtime, 1);
        assert_eq!(runtime.origin(), Origin::Computed);
        app.event(SELECT);
        main_actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Basic, fixed bet");
        assert_eq!(app.simulation.menu, Menu::ReplaceRun);
        assert_eq!(app.menu_item(), "Keep current run");
        assert!(app.simulation_request().is_none());
        choose(app, "Keep current run");
        assert_eq!(runtime.origin(), Origin::Computed);
        assert!(runtime.progress().is_some());
        choose(app, "Basic, fixed bet");
        choose(app, "Open study and stop run");
        service(app, runtime, 1);
        assert_eq!(
            runtime.report().config.plan,
            stardust_blackjack::simulation::Plan::Basic
        );
        assert_eq!(runtime.origin(), Origin::Recorded(app.simulation.recorded));
    });
}
#[test]
fn run_controls_disappear_contextually_and_progress_hold_opens_them() {
    with_host(|app, runtime| {
        open(app);
        service(app, runtime, 1);
        main_actions(app);
        choose(app, "Compare & simulate");
        let mut items = Vec::new();
        for _ in 0..6 {
            items.push(app.menu_item().to_owned());
            app.event(NEXT);
        }
        assert!(!items.iter().any(|s| s == "Current run"));
        choose(app, "Your simulation");
        choose(app, "Run simulation");
        service(app, runtime, 1);
        app.event(ACTIONS);
        assert_eq!(app.simulation.menu, Menu::Run);
        assert_eq!(app.menu_item(), "Pause / resume");
        let mut progress = runtime.progress().unwrap();
        progress.status = Status::Complete;
        app.simulation_progress(progress);
        assert_eq!(app.menu_item(), "View graph");
    });
}

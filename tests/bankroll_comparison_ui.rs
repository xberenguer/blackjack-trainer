use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies,
    round::{RoundCanvas, RoundRenderer},
    simulation::{Config, Report},
    simulation_chart::{self as chart, Data, Paint},
    simulation_runtime::{Command, Origin, Runtime},
    simulation_ui::{ChartReport, Field, Menu},
};
#[path = "support/navigation.rs"]
mod navigation;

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

fn actions(app: &mut App) {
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

fn scale_menu(app: &mut App) {
    actions(app);
    choose(app, "Explore graph");
    choose(app, "Scale & bands");
}

fn number(app: &mut App, wanted: u64, save: bool) {
    let len = usize::from(app.simulation.editor.len);
    for digit in format!("{wanted:0len$}").bytes() {
        for _ in 0..10 {
            let editor = &app.simulation.editor;
            if editor.digits[usize::from(editor.focus)] == digit - b'0' {
                break;
            }
            app.event(SELECT);
        }
        app.event(NEXT);
    }
    assert_eq!(app.menu_item(), "Save");
    if !save {
        app.event(NEXT);
        assert_eq!(app.menu_item(), "Cancel");
    }
    app.event(SELECT);
}

fn service(app: &mut App, runtime: &mut Runtime<'_>) {
    let update = runtime.service(app.simulation_request(), true, 1).unwrap();
    app.simulation_publish_metadata(runtime.report(), runtime.origin());
    if let Some(progress) = update.progress {
        app.simulation_progress(progress);
    }
    app.render_with_simulation(runtime.report());
}

fn with_host(round: bool, test: impl FnOnce(&mut App, &mut Runtime<'_>)) {
    let mut bank = vec![0; reference_studies::UNPACKED_BYTES];
    let mut decoder = Box::new(reference_studies::DecompressorOxide::new());
    let mut report = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut samples = vec![0; 1024 * 129];
    let mut scratch = vec![0; 1024];
    let mut runtime = Runtime::new(&mut bank, &mut decoder, &mut report, &mut staging).unwrap();
    runtime
        .attach_custom_storage(&mut samples, &mut scratch)
        .unwrap();
    let mut app = Box::new(if round {
        App::new_waveshare175c(331)
    } else {
        App::new_sticks3(331)
    });
    app.event(SELECT);
    app.event(BACK);
    choose(&mut app, "Charts & guide");
    choose(&mut app, "Expected results");
    service(&mut app, &mut runtime);
    if app.simulation_presentation_active() {
        app.event(ACTIONS);
        choose(&mut app, "Back to graph");
        service(&mut app, &mut runtime);
    }
    test(&mut app, &mut runtime);
}

fn capture(app: &mut App, report: &Report, index: usize) {
    let Some(root) = std::env::var_os("BLACKJACK_PAIRED_PREVIEW_DIR") else {
        return;
    };
    use std::io::Write;
    app.render_with_simulation(report);
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    let (pixels, width, height, device) = if app.round_display {
        renderer.render_with_simulation(app, report, &mut frame);
        (&frame.pixels[..], 466, 466, "waveshare")
    } else {
        (&app.frame.pixels[..], 240, 135, "sticks3")
    };
    let root = std::path::PathBuf::from(root);
    std::fs::create_dir_all(&root).unwrap();
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(root.join(format!("{device}-paired-{index}.ppm"))).unwrap(),
    );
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

#[test]
fn underlying_graph_starts_at_one_hundred_rounds_but_reopening_preserves_selection() {
    for round in [false, true] {
        with_host(round, |app, runtime| {
            let opening = reference_studies::Selection { horizon: 0, ..reference_studies::Selection::DEFAULT };
            assert_eq!(runtime.origin(), Origin::Recorded(opening));
            capture(app, runtime.report(), 20);
            assert_eq!(runtime.report().config.starting_bankroll, 100_000);
            assert_eq!(runtime.report().config.rounds, 100);
            assert_eq!(runtime.report().completed_sessions, 10_000);
            assert_eq!(runtime.report().config, reference_studies::configuration(opening).unwrap());
            assert_eq!(
                app.simulation.recorded,
                opening
            );
            app.event(NEXT);
            service(app, runtime);
            let selected = runtime.origin();
            let report = *runtime.report();
            app.event(BACK);
            assert_eq!(app.view_name(), "Burn");
            navigation::path(app, &["Charts & guide", "Expected results"]);
            service(app, runtime);
            assert_eq!(runtime.origin(), selected);
            assert_eq!(*runtime.report(), report);
        });
    }
}

#[test]
fn paired_graphs_cycle_both_bankrolls_and_lengths_on_both_devices_without_touching_play() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            for round in [false, true] {
                with_host(round, |app, runtime| {
                    let live = (
                        app.game.bankroll,
                        app.game.rounds,
                        app.game.position,
                        app.game.rng,
                        app.game.phase,
                    );
                    let draft = app.simulation.draft;
                    let regular = app.simulation.recorded;
                    app.event(ACTIONS);
                    choose(app, "Compare & simulate");
                    choose(app, "Bankroll $1k vs $10k");
                    service(app, runtime);
                    let mut scales = Vec::new();
                    for (index, (start, horizon, stopped, risk)) in [
                        (1_000_000, 100_000, 7, "Below $5: 0.7%"),
                        (100_000, 100_000, 620, "Below $5: 62%"),
                        (1_000_000, 10_000, 0, "Below $5: 0%"),
                        (100_000, 10_000, 447, "Below $5: 44.7%"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if index == 2 {
                            app.event(SELECT);
                            assert_eq!(app.simulation.menu, Menu::Suggested);
                            choose(app, "Compare $1k / $10k");
                            service(app, runtime);
                        }
                        let report = runtime.report();
                        assert_eq!(
                            (
                                report.config.starting_bankroll,
                                report.config.rounds,
                                report.stopped_sessions
                            ),
                            (start, horizon, stopped)
                        );
                        assert_eq!(report.completed_sessions, 1_000);
                        assert_eq!(report.config.base_unit, 500);
                        assert_eq!(report.config.ramp, [1, 2, 4, 8, 12]);
                        assert_eq!(report.config.rules.decks, 6);
                        assert_eq!(report.config.seed, reference_studies::MASTER_SEED);
                        let data = ChartReport(report, runtime.origin(), "COMPARE", true);
                        assert_eq!(data.badge(), Some(("PAIRED", 1_000)));
                        assert_eq!(data.point(0).mean, 0);
                        assert_eq!(data.point(0).median, 0);
                        assert_eq!(
                            data.point(data.len() - 1).mean,
                            report.points[report.point_count - 1].mean - start
                        );
                        scales.push(app.simulation.viewport.bounds(&data));
                        let mut words = Vec::new();
                        chart::paint(&data, &app.simulation.viewport, round, |command| {
                            if let Paint::Text {
                                text,
                                size,
                                bold,
                                clip,
                                ..
                            } = command
                            {
                                assert!(
                                    stardust_blackjack::render::text_width(text, size, bold)
                                        <= clip.w,
                                    "{text}"
                                );
                                assert!(
                                    stardust_blackjack::render::text_height(text, size, bold)
                                        <= clip.h,
                                    "{text}"
                                );
                                words.push(text.to_owned());
                            }
                        });
                        assert!(words.iter().any(|text| text.contains(risk)), "{words:?}");
                        assert!(words.iter().any(|text| text == "SAME SCALE"));
                        assert!(words.iter().any(|text| text == "Gain/loss"));
                        assert_eq!(
                            app.simulation.recorded, regular,
                            "Paired reports do not change the 675-study setup"
                        );
                        assert_eq!(app.simulation.draft, draft);
                        assert_eq!(
                            (
                                app.game.bankroll,
                                app.game.rounds,
                                app.game.position,
                                app.game.rng,
                                app.game.phase
                            ),
                            live
                        );
                        capture(app, report, index);
                        app.event(NEXT);
                        service(app, runtime);
                    }
                    assert_eq!(scales[0], scales[1]);
                    assert_eq!(scales[2], scales[3]);
                    assert_eq!(runtime.report().config.starting_bankroll, 1_000_000);
                    assert_eq!(runtime.report().config.rounds, 10_000);
                    app.event(SELECT);
                    assert_eq!(app.simulation.menu, Menu::Suggested);
                    choose(app, "All setups");
                    choose(app, "Bankroll $1k vs $10k");
                    service(app, runtime);
                    assert_eq!(runtime.report().config.rounds, 100_000);
                    app.event(ACTIONS);
                    assert_eq!(
                        (app.simulation.menu, app.menu_item()),
                        (Menu::Compare, "Bankroll $1k vs $10k")
                    );
                    actions(app);
                    choose(app, "Explore graph");
                    choose(app, "Inspect graph");
                    for _ in 0..runtime.report().point_count {
                        app.event(SELECT);
                    }
                    service(app, runtime);
                    assert_eq!(app.simulation.metadata.unwrap().selected.round, 0);
                    let mut words = Vec::new();
                    let data = ChartReport(runtime.report(), runtime.origin(), "EXPLORE", false);
                    chart::paint(&data, &app.simulation.viewport, round, |command| {
                        if let Paint::Text { text, .. } = command {
                            words.push(text.to_owned());
                        }
                    });
                    assert!(words.iter().any(|text| text.contains("Below $5: 0%")));
                    assert_eq!(data.badge(), Some(("POINTS", 1_000)));
                    app.event(ACTIONS);
                    choose(app, "Browse graphs");
                    service(app, runtime);
                    assert_eq!(
                        app.simulation.viewport.cursor, 0,
                        "Browsing retains the inspection cursor"
                    );
                    words.clear();
                    let data = ChartReport(runtime.report(), runtime.origin(), "EXPLORE", true);
                    chart::paint(&data, &app.simulation.viewport, round, |command| {
                        if let Paint::Text { text, .. } = command {
                            words.push(text.to_owned());
                        }
                    });
                    assert!(
                        words.iter().any(|text| text.contains("Below $5: 0.7%")),
                        "Browsing shows the endpoint risk"
                    );
                    app.event(ACTIONS);
                    assert_eq!(app.simulation.menu, Menu::Explore);
                    actions(app);
                    choose(app, "Compare & simulate");
                    choose(app, "Table & length");
                    choose(app, "Show this plan");
                    service(app, runtime);
                    assert_eq!(runtime.origin(), Origin::Recorded(regular));
                });
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn opening_bankroll_examples_requires_explicit_replacement_of_a_custom_run() {
    with_host(false, |app, runtime| {
        let update = runtime
            .service(
                Some(Command::Begin {
                    config: Config::DEFAULT,
                    window: Some(stardust_blackjack::simulation::SamplingWindow::full(
                        Config::DEFAULT.rounds,
                    )),
                }),
                true,
                1,
            )
            .unwrap();
        app.simulation_publish_metadata(runtime.report(), runtime.origin());
        app.simulation_progress(update.progress.unwrap());
        app.event(ACTIONS);
        choose(app, "Compare & simulate");
        choose(app, "Bankroll $1k vs $10k");
        assert_eq!(app.simulation.menu, Menu::ReplaceRun);
        assert_eq!(app.menu_item(), "Keep current run");
        app.event(SELECT);
        assert_eq!(runtime.origin(), Origin::Computed);
        choose(app, "Bankroll $1k vs $10k");
        choose(app, "Open study and stop run");
        service(app, runtime);
        assert!(
            matches!(runtime.origin(), Origin::Recorded(s) if reference_studies::is_comparison(s))
        );
    });
}

#[test]
fn paired_loss_gain_editors_save_signed_bounds_round_outwards_and_cancel_on_both_devices() {
    for round in [false, true] {
        with_host(round, |app, runtime| {
            actions(app);
            choose(app, "Compare & simulate");
            choose(app, "Bankroll $1k vs $10k");
            service(app, runtime);
            let config = runtime.report().config;
            let endpoint = runtime.report().points[50];
            let original = app.simulation.last_y;
            assert!(original.low < 0 && original.high > 0);
            scale_menu(app);
            capture(app, runtime.report(), 10);
            choose(app, "Maximum loss ($)");
            assert_eq!(app.simulation.editor.field, Field::YLoss);
            let loss = app.simulation.editor.value().unwrap();
            assert_eq!(loss, original.low.unsigned_abs().div_ceil(100));
            capture(app, runtime.report(), 11);
            number(app, loss, true);
            assert!(app.simulation.manual_y.low <= original.low);
            assert!(original.low - app.simulation.manual_y.low < 100);
            choose(app, "Maximum gain ($)");
            assert_eq!(app.simulation.editor.field, Field::YGain);
            let gain = app.simulation.editor.value().unwrap();
            assert_eq!(gain, (original.high as u64).div_ceil(100));
            number(app, gain, true);
            assert!(app.simulation.manual_y.high >= original.high);
            assert!(app.simulation.manual_y.high - original.high < 100);
            choose(app, "Apply gain/loss range");
            service(app, runtime);
            assert_eq!(
                app.simulation.viewport.y_scale,
                chart::YScale::Focus(chart::Bounds::new(-(loss as i64 * 100), gain as i64 * 100))
            );

            scale_menu(app);
            let unchanged = app.simulation.manual_y;
            choose(app, "Maximum loss ($)");
            number(app, 2500, false);
            assert_eq!(app.simulation.manual_y, unchanged);
            choose(app, "Maximum loss ($)");
            number(app, 2000, true);
            choose(app, "Maximum gain ($)");
            number(app, 4000, true);
            choose(app, "Apply gain/loss range");
            service(app, runtime);
            assert_eq!(
                app.simulation.viewport.y_scale,
                chart::YScale::Focus(chart::Bounds::new(-200_000, 400_000))
            );
            assert_eq!(runtime.report().config, config);
            assert_eq!(runtime.report().points[50], endpoint);
            actions(app);
            choose(app, "Explore graph");
            choose(app, "Round details");
            capture(app, runtime.report(), 12);
        });
    }
}

#[test]
fn locks_survive_same_axis_domain_and_reset_on_pair_normal_or_empty_custom_transition() {
    with_host(false, |app, runtime| {
        actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Hi-Lo, counted bets");
        service(app, runtime);
        scale_menu(app);
        choose(app, "Lower balance");
        assert_eq!(app.simulation.editor.field, Field::YLower);
        number(app, 500, true);
        choose(app, "Upper balance");
        assert_eq!(app.simulation.editor.field, Field::YUpper);
        number(app, 2000, true);
        choose(app, "Keep scale across plans");
        service(app, runtime);
        let balance = chart::YScale::Locked(chart::Bounds::new(50_000, 200_000));
        assert_eq!(app.simulation.viewport.y_scale, balance);
        actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Basic, fixed bet");
        service(app, runtime);
        assert_eq!(app.simulation.viewport.y_scale, balance);
        actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Bankroll $1k vs $10k");
        service(app, runtime);
        assert_eq!(app.simulation.viewport.y_scale, chart::YScale::Auto);
        scale_menu(app);
        choose(app, "Maximum loss ($)");
        number(app, 2000, true);
        choose(app, "Maximum gain ($)");
        number(app, 4000, true);
        choose(app, "Keep scale across plans");
        service(app, runtime);
        let change = chart::YScale::Locked(chart::Bounds::new(-200_000, 400_000));
        assert_eq!(app.simulation.viewport.y_scale, change);
        app.event(ACTIONS);
        assert_eq!(app.simulation.menu, Menu::Explore);
        choose(app, "Browse graphs");
        service(app, runtime);
        app.event(NEXT);
        service(app, runtime);
        assert_eq!(runtime.report().config.starting_bankroll, 100_000);
        assert_eq!(app.simulation.viewport.y_scale, change);
        app.event(SELECT);
        assert_eq!(app.simulation.menu, Menu::Suggested);
        choose(app, "Compare $1k / $10k");
        service(app, runtime);
        assert_eq!(runtime.report().config.rounds, 10_000);
        assert_eq!(app.simulation.viewport.y_scale, change);
        actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Hi-Lo, counted bets");
        service(app, runtime);
        assert_eq!(app.simulation.viewport.y_scale, chart::YScale::Auto);
        actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Bankroll $1k vs $10k");
        service(app, runtime);
        scale_menu(app);
        choose(app, "Keep scale across plans");
        service(app, runtime);
        assert!(matches!(
            app.simulation.viewport.y_scale,
            chart::YScale::Locked(_)
        ));
        actions(app);
        choose(app, "Compare & simulate");
        choose(app, "Your simulation");
        choose(app, "Run simulation");
        service(app, runtime);
        assert_eq!(runtime.origin(), Origin::Computed);
        assert_eq!(runtime.report().point_count, 0);
        assert_eq!(app.simulation.viewport.y_scale, chart::YScale::Auto);
    });
}

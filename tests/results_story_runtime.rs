use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies::{self, DecompressorOxide},
    round::{RoundCanvas, RoundRenderer},
    simulation::{Config, Report, Status},
    simulation_runtime::{
        Command, Error, HostStorage, Origin, REFERENCE_BYTES, Runtime, SAMPLE_VALUES,
        SCRATCH_VALUES,
    },
    simulation_ui::{Detail, Menu},
};

#[path = "../firmware/src/simulation_host.rs"]
mod device_host;
#[path = "support/navigation.rs"]
mod navigation;

const NEXT: Event = Event::Tap(Key::Grey);
const PREVIOUS: Event = Event::Tap(Key::Blue);
const ACTIONS: Event = Event::Hold(Key::Blue);

fn custom_result(with_presentation: bool) -> Report {
    let mut bank = vec![0; REFERENCE_BYTES];
    let mut decoder = Box::new(DecompressorOxide::new());
    let mut published = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut lesson = Box::new(Report::EMPTY);
    let mut samples = vec![0; SAMPLE_VALUES];
    let mut scratch = vec![0; SCRATCH_VALUES];
    let mut runtime = Runtime::new(&mut bank, &mut decoder, &mut published, &mut staging).unwrap();
    runtime
        .attach_custom_storage(&mut samples, &mut scratch)
        .unwrap();
    let config = Config {
        rounds: 17,
        sessions: 5,
        publish_every: 2,
        starting_bankroll: 1_000_000,
        ..Config::DEFAULT
    };
    runtime
        .service(
            Some(Command::Begin {
                config,
                window: None,
            }),
            true,
            1,
        )
        .unwrap();
    for guard in 0..100_000 {
        if runtime.progress().unwrap().status == Status::Summarizing {
            break;
        }
        assert!(guard < 99_999);
        runtime.service(None, true, 1).unwrap();
    }
    // The summary has 18 points. Eight more work units write a partial prefix,
    // so using staging for a lesson would damage the subsequently published run.
    runtime.service(None, true, 8).unwrap();
    assert_eq!(runtime.progress().unwrap().status, Status::Summarizing);
    if with_presentation {
        let selected = reference_studies::comparison_selection(false, 3).unwrap();
        assert_eq!(
            runtime.prepare_presentation(selected),
            Err(Error::MissingPresentationStorage)
        );
        runtime.attach_presentation_storage(&mut lesson);
        let published_before = *runtime.report();
        let before = runtime
            .service(None, false, 10_000)
            .unwrap()
            .progress
            .unwrap();
        assert_eq!(before.status, Status::Paused);
        for (large, horizon) in [(false, 3), (true, 3), (false, 2), (true, 2)] {
            let selection = reference_studies::comparison_selection(large, horizon).unwrap();
            assert!(runtime.prepare_presentation(selection).unwrap());
            assert!(!runtime.prepare_presentation(selection).unwrap());
            let report = runtime.presentation_report(selection).unwrap();
            assert_eq!(report.completed_sessions, 1_000);
            assert_eq!(
                report.config.starting_bankroll,
                if large { 1_000_000 } else { 100_000 }
            );
            assert_eq!(report.config.rounds, reference_studies::HORIZONS[horizon]);
            assert_eq!(
                report.stopped_sessions,
                match (horizon, large) {
                    (3, false) => 620,
                    (3, true) => 7,
                    (2, false) => 447,
                    (2, true) => 0,
                    _ => unreachable!(),
                }
            );
            assert_eq!(runtime.origin(), Origin::Computed);
            assert_eq!(*runtime.report(), published_before);
            runtime.service(None, false, 10_000).unwrap();
            assert_eq!(runtime.progress().unwrap(), before);
        }
    }
    for guard in 0..100_000 {
        if runtime.progress().unwrap().done() {
            break;
        }
        assert!(guard < 99_999);
        runtime.service(None, true, 13).unwrap();
    }
    assert_eq!(runtime.report().completed_sessions, 5);
    *runtime.report()
}

#[test]
fn browsing_all_four_reports_preserves_a_partially_summarized_custom_cohort() {
    assert_eq!(custom_result(true), custom_result(false));
}

fn host_app(round: bool) -> (device_host::Host, Box<App>) {
    let storage = Box::into_raw(Box::<HostStorage>::new_uninit()).cast::<HostStorage>();
    let host = unsafe { device_host::Host::from_storage(storage) };
    let mut app = Box::new(if round {
        App::new_waveshare175c(331)
    } else {
        App::new_sticks3(331)
    });
    app.event(PREVIOUS);
    navigation::path(&mut app, &["Charts & guide", "Expected results"]);
    app.event(ACTIONS);
    navigation::choose(&mut app, "Understand results");
    app.event(PREVIOUS);
    navigation::choose(&mut app, "Bankroll & risk");
    (host, app)
}

fn capture_story(host: &device_host::Host, app: &mut App, name: &str) {
    let Some(directory) = std::env::var_os("BLACKJACK_STORY_PREVIEW_DIR") else {
        return;
    };
    use std::io::Write;
    host.render(app);
    let mut frame = Box::new(RoundCanvas::EMPTY);
    let mut renderer = RoundRenderer::new();
    let (pixels, width, height, device) = if app.round_display {
        host.render_round(&mut renderer, app, &mut frame);
        (&frame.pixels[..], 466, 466, "waveshare")
    } else {
        (&app.frame.pixels[..], 240, 135, "sticks3")
    };
    let directory = std::path::PathBuf::from(directory);
    std::fs::create_dir_all(&directory).unwrap();
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(directory.join(format!("{device}-{name}.ppm"))).unwrap(),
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
fn presentation_controls_load_real_scratch_graphs_and_preserve_raw_graph_and_live_game() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            for round in [false, true] {
                let (mut host, mut app) = host_app(round);
                assert!(app.simulation_presentation_active());
                assert_eq!(app.simulation.detail_page, 0);
                let pending = app.simulation.command;
                host.service(&mut app, 0, 0);
                assert!(!host.initialized());
                assert_eq!(app.simulation.command, pending);
                host.service(&mut app, 1, 64);
                let published = *host.report().unwrap();
                let viewport = app.simulation.viewport;
                let live = (
                    app.game.rng,
                    app.game.bankroll,
                    app.game.rounds,
                    app.game.position,
                    app.game.shoe_number,
                );
                let mut frame = Box::new(RoundCanvas::EMPTY);
                let mut renderer = RoundRenderer::new();
                for page in 0..6 {
                    assert_eq!(app.simulation.detail_page, page);
                    let selection = app.simulation_presentation_selection();
                    if let Some(selection) = selection {
                        assert!(host.presentation_report(selection).is_none());
                        host.service(&mut app, 10 + u32::from(page), 0);
                        assert!(
                            host.presentation_report(selection).is_none(),
                            "Audio-busy graph preparation must be deferred"
                        );
                    }
                    host.service(&mut app, 30 + u32::from(page), 64);
                    if let Some(selection) = selection {
                        let report = host.presentation_report(selection).unwrap();
                        assert_eq!(
                            report.config,
                            reference_studies::configuration(selection).unwrap()
                        );
                        assert_eq!((report.completed_sessions, report.point_count), (1_000, 51));
                        assert_eq!(
                            report.stopped_sessions,
                            if selection.scenario == 45 { 620 } else { 7 }
                        );
                    }
                    host.render(&mut app);
                    host.render_round(&mut renderer, &app, &mut frame);
                    capture_story(&host, &mut app, &format!("story-{page}"));
                    assert_eq!(*host.report().unwrap(), published);
                    assert_eq!(app.simulation.viewport, viewport);
                    assert_eq!(
                        (
                            app.game.rng,
                            app.game.bankroll,
                            app.game.rounds,
                            app.game.position,
                            app.game.shoe_number
                        ),
                        live
                    );
                    app.event(NEXT);
                }
                assert_eq!(app.simulation.detail_page, 0);
                capture_story(&host, &mut app, "story-wrap");
                app.event(PREVIOUS);
                assert_eq!(app.simulation.menu, Menu::Suggested);
                assert!(app.simulation.command.is_none());
                capture_story(&host, &mut app, "story-setup");
                navigation::choose(&mut app, "Back");
                assert!(app.simulation_presentation_active());
                assert_eq!(app.simulation.detail_page, 0);
                for _ in 0..5 { app.event(NEXT); }
                app.event(PREVIOUS);
                assert_eq!(app.simulation.menu, Menu::Suggested);
                navigation::choose(&mut app, "Useful info");
                assert_eq!(app.simulation.menu, Menu::Learn);
                navigation::choose(&mut app, "Bankroll & risk");
                assert_eq!(app.simulation.detail_page, 0);
                app.event(ACTIONS);
                assert_eq!(app.simulation.menu, Menu::Actions);
                navigation::choose(&mut app, "Back to graph");
                host.service(&mut app, 100, 0);
                assert!(!app.simulation_presentation_active());
                assert_eq!(*host.report().unwrap(), published);
                assert_eq!(app.simulation.viewport, viewport);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn custom_runner_pauses_in_story_and_retains_an_explicit_user_pause_after_exit() {
    for user_paused in [false, true] {
        let (mut host, mut app) = host_app(false);
        host.service(&mut app, 0, 64);
        app.event(ACTIONS);
        navigation::choose(&mut app, "Compare & simulate");
        navigation::choose(&mut app, "Your simulation");
        assert!(app.simulation_set_config(Config {
            rounds: 97,
            sessions: 3,
            publish_every: 1,
            ..Config::DEFAULT
        }));
        navigation::choose(&mut app, "Run simulation");
        host.service(&mut app, 10, 64);
        for guard in 0..100_000 {
            let progress = host.progress().unwrap();
            if progress.status == Status::Summarizing && progress.published_sessions > 0 {
                break;
            }
            assert!(guard < 99_999);
            host.service(&mut app, 11, 1);
        }
        host.service(&mut app, 12, 8);
        assert_eq!(host.progress().unwrap().status, Status::Summarizing);
        if user_paused {
            app.event(ACTIONS);
            navigation::choose(&mut app, "Pause / resume");
            host.service(&mut app, 15, 0);
        }
        app.event(ACTIONS);
        navigation::choose(&mut app, "View graph");
        app.event(PREVIOUS);
        let viewport = app.simulation.viewport;
        app.event(ACTIONS);
        navigation::choose(&mut app, "Understand results");
        app.event(PREVIOUS);
        navigation::choose(&mut app, "Bankroll & risk");
        assert_eq!(app.simulation.detail, Detail::Bankroll);
        let before = host.progress().unwrap();
        let published = *host.report().unwrap();
        for page in 0..6 {
            host.service(&mut app, 30 + page, 10_000);
            assert_eq!(host.progress().unwrap().status, Status::Paused);
            assert_eq!(host.progress().unwrap().work_units, before.work_units);
            assert_eq!(host.progress().unwrap().actual_rounds, before.actual_rounds);
            assert_eq!(*host.report().unwrap(), published);
            assert_eq!(app.simulation.viewport, viewport);
            app.event(NEXT);
        }
        app.event(ACTIONS);
        navigation::choose(&mut app, "Back to graph");
        host.service(&mut app, 100, 64);
        if user_paused {
            assert_eq!(host.progress().unwrap().status, Status::Paused);
            assert_eq!(host.progress().unwrap().actual_rounds, before.actual_rounds);
        } else {
            assert!(host.progress().unwrap().work_units > before.work_units);
        }
    }
}

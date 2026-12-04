use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    reference_studies::{DecompressorOxide, Selection},
    simulation::{Config, Report, SamplingWindow, Status},
    simulation_runtime::{
        self, Command, Error, HostStorage, Origin, REFERENCE_BYTES, Runtime, SAMPLE_VALUES,
        SCRATCH_VALUES,
    },
};

#[path = "../firmware/src/simulation_host.rs"]
mod device_host;
#[path = "support/navigation.rs"]
mod navigation;

#[test]
fn references_are_lazy_do_not_require_custom_storage_and_survive_reset() {
    let mut bank = vec![0xa5; REFERENCE_BYTES];
    let mut decoder = Box::new(DecompressorOxide::new());
    let mut published = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut runtime = Runtime::new(&mut bank, &mut decoder, &mut published, &mut staging).unwrap();
    assert!(!runtime.reference_ready());
    assert!(!runtime.has_custom_storage());
    assert!(!runtime.service(None, false, 10000).unwrap().report_changed);
    assert_eq!(runtime.report().point_count, 0);
    assert!(runtime.service(None, true, 0).unwrap().report_changed);
    assert!(runtime.reference_ready());
    assert_eq!(runtime.origin(), Origin::Recorded(Selection::DEFAULT));
    assert_eq!(runtime.report().points()[50].mean, 153_693);
    assert!(!runtime.has_custom_storage());
    let old = *runtime.report();
    let invalid = Selection {
        scenario: 255,
        ..Selection::DEFAULT
    };
    assert!(matches!(
        runtime.service(Some(Command::Recorded(invalid)), true, 1),
        Err(Error::Reference(_))
    ));
    assert_eq!(*runtime.report(), old);
    assert_eq!(runtime.origin(), Origin::Recorded(Selection::DEFAULT));
    runtime.reset();
    assert!(runtime.reference_ready());
    assert_eq!(runtime.report().point_count, 0);
    runtime.service(None, true, 0).unwrap();
    assert_eq!(*runtime.report(), old);
}

#[test]
fn custom_work_pauses_outside_the_ui_and_never_silently_uses_a_reference() {
    let mut bank = vec![0; REFERENCE_BYTES];
    let mut decoder = Box::new(DecompressorOxide::new());
    let mut published = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut samples = vec![0; SAMPLE_VALUES];
    let mut scratch = vec![0; SCRATCH_VALUES];
    let mut runtime = Runtime::new(&mut bank, &mut decoder, &mut published, &mut staging).unwrap();
    let c = Config {
        rounds: 235,
        sessions: 7,
        publish_every: 7,
        starting_bankroll: 123401,
        ..Config::DEFAULT
    };
    let begin = Command::Begin {
        config: c,
        window: None,
    };
    assert_eq!(
        runtime.service(Some(begin), true, 1),
        Err(Error::MissingCustomStorage)
    );
    assert_eq!(runtime.report().point_count, 0);
    runtime
        .attach_custom_storage(&mut samples, &mut scratch)
        .unwrap();
    runtime.service(Some(begin), true, 37).unwrap();
    assert!(!runtime.reference_ready());
    assert_eq!(runtime.origin(), Origin::Computed);
    assert_eq!(runtime.report().config, c);
    let p = runtime.progress().unwrap();
    let paused = runtime
        .service(None, false, 1_000_000)
        .unwrap()
        .progress
        .unwrap();
    assert_eq!(paused.status, Status::Paused);
    assert_eq!(paused.actual_rounds, p.actual_rounds);
    assert_eq!(paused.work_units, p.work_units);
    runtime
        .service(Some(Command::Pause(true)), true, 1_000_000)
        .unwrap();
    assert_eq!(runtime.progress().unwrap().work_units, p.work_units);
    runtime.service(None, false, 1_000_000).unwrap();
    runtime.service(None, true, 1_000_000).unwrap();
    assert_eq!(runtime.progress().unwrap().status, Status::Paused);
    runtime
        .service(Some(Command::Pause(false)), true, 1)
        .unwrap();
    loop {
        let update = runtime.service(None, true, 4096).unwrap();
        if update.progress.unwrap().done() {
            break;
        }
    }
    assert_eq!(runtime.report().completed_sessions, 7);
    assert_eq!(runtime.report().points().last().unwrap().round, 235);
    assert_eq!(runtime.report().config.starting_bankroll, 123401);
    assert!(!runtime.reference_ready());
    runtime.reset();
    assert!(runtime.has_custom_storage());
    assert!(runtime.progress().is_none());
}

#[test]
fn high_psram_layout_rejects_aliases_and_out_of_bounds_regions() {
    assert!(simulation_runtime::psram_layout_valid(0x800000, 0x400000));
    assert!(!simulation_runtime::psram_layout_valid(0x7fffff, 0));
    assert!(!simulation_runtime::psram_layout_valid(0x800000, 0x600001));
    assert!(core::mem::size_of::<HostStorage>() < 0x200000);
    assert_eq!(SAMPLE_VALUES, 129 * 1024);
    assert_eq!(core::mem::align_of::<HostStorage>(), 64);
}

#[test]
fn publish_completed_now_works_while_dealing_is_paused() {
    let mut bank = vec![0; REFERENCE_BYTES];
    let mut decoder = Box::new(DecompressorOxide::new());
    let mut report = Box::new(Report::EMPTY);
    let mut staging = Box::new(Report::EMPTY);
    let mut samples = vec![0; SAMPLE_VALUES];
    let mut scratch = vec![0; SCRATCH_VALUES];
    let mut runtime = Runtime::new(&mut bank, &mut decoder, &mut report, &mut staging).unwrap();
    runtime
        .attach_custom_storage(&mut samples, &mut scratch)
        .unwrap();
    let c = Config {
        rounds: 53,
        sessions: 3,
        publish_every: 3,
        starting_bankroll: 1_000_000,
        ..Config::DEFAULT
    };
    runtime
        .service(
            Some(Command::Begin {
                config: c,
                window: None,
            }),
            true,
            1,
        )
        .unwrap();
    while runtime.progress().unwrap().completed_sessions == 0 {
        runtime.service(None, true, 1).unwrap();
    }
    runtime
        .service(Some(Command::Pause(true)), true, 1)
        .unwrap();
    let before = runtime.progress().unwrap();
    assert_eq!(before.status, Status::Paused);
    assert_eq!(runtime.report().completed_sessions, 0);
    runtime
        .service(Some(Command::RequestPublish), true, 4096)
        .unwrap();
    let after = runtime.progress().unwrap();
    assert_eq!(after.status, Status::Paused);
    assert_eq!(after.completed_sessions, before.completed_sessions);
    assert_eq!(after.actual_rounds, before.actual_rounds);
    assert_eq!(runtime.report().completed_sessions, 1);
    assert_eq!(runtime.report().config.sessions, 3);
    assert_eq!(runtime.report().actual_rounds, 53);
    let snapshot = *runtime.report();
    runtime.service(None, true, 100_000).unwrap();
    assert_eq!(*runtime.report(), snapshot);
    assert_eq!(
        runtime.progress().unwrap().actual_rounds,
        before.actual_rounds
    );
}

#[test]
fn actual_platform_owner_initializes_lazily_and_preserves_live_game() {
    // Leak one permanently owned region, matching firmware/WASM lifetimes.
    // new_uninit allocates directly, without a megabyte stack temporary.
    let region = Box::into_raw(Box::<HostStorage>::new_uninit()).cast::<HostStorage>();
    let mut host = unsafe { device_host::Host::from_storage(region) };
    let mut app = Box::new(App::new_sticks3(334));
    app.event(Event::Tap(Key::Blue));
    host.service(&mut app, 0, 4096);
    assert!(!host.initialized());
    navigation::path(&mut app, &["Charts & guide", "Expected results"]);
    assert!(app.simulation_active());
    let pending_recorded = app.simulation.command;
    host.service(&mut app, 20, 0);
    assert!(
        !host.initialized(),
        "audio-busy open must not initialize or inflate"
    );
    assert_eq!(app.simulation.command, pending_recorded);
    let before = (
        app.game.rng,
        app.game.bankroll,
        app.game.rounds,
        app.game.position,
        app.game.shoe_number,
    );
    host.service(&mut app, 30, 4096);
    assert!(host.initialized());
    assert!(!host.custom_initialized());
    assert_eq!(host.report().unwrap().completed_sessions, 1_000);
    assert_eq!(host.report().unwrap().config.starting_bankroll, 1_000_000);
    assert_eq!(host.report().unwrap().config.rounds, 100_000);
    app.event(Event::Hold(Key::Blue));
    navigation::choose(&mut app, "Back to graph");
    let c = Config {
        rounds: 97,
        sessions: 3,
        publish_every: 3,
        ..Config::DEFAULT
    };
    // These are set synchronously by the real UI's Begin action, before the
    // platform consumes its request or publishes the first completed cohort.
    app.simulation.custom_context = true;
    app.simulation.draft = c;
    app.simulation.command = Some(Command::Begin {
        config: c,
        window: Some(SamplingWindow {
            first: 90,
            last: 97,
        }),
    });
    let pending_begin = app.simulation.command;
    host.service(&mut app, 50, 0);
    assert!(
        !host.custom_initialized(),
        "audio-busy Begin must not clear 1MB"
    );
    assert_eq!(app.simulation.command, pending_begin);
    assert_eq!(host.report().unwrap().completed_sessions, 1_000);
    host.service(&mut app, 60, 1);
    assert!(host.custom_initialized());
    assert_eq!(host.report().unwrap().point_count, 0);
    let p = host.progress().unwrap();
    app.event(Event::Hold(Key::Grey));
    assert!(!app.simulation_active());
    host.service(&mut app, 90, 1_000_000);
    let paused = host.progress().unwrap();
    assert_eq!(paused.status, Status::Paused);
    assert_eq!(paused.work_units, p.work_units);
    navigation::path(&mut app, &["Charts & guide", "Expected results"]);
    for i in 0..1000 {
        host.service(&mut app, 120 + i * 30, 4096);
        if host.progress().unwrap().done() {
            break;
        }
    }
    assert_eq!(host.report().unwrap().completed_sessions, 3);
    assert_eq!(host.report().unwrap().points().len(), 8);
    host.render(&mut app);
    assert_eq!(
        (
            app.game.rng,
            app.game.bankroll,
            app.game.rounds,
            app.game.position,
            app.game.shoe_number
        ),
        before
    );
    host.reset();
    assert!(host.initialized());
    assert!(host.custom_initialized());
    assert_eq!(host.report().unwrap().point_count, 0);
}

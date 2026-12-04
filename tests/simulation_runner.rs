use stardust_blackjack::{
    counting::Tracker,
    deviations::{self, Count},
    engine::{Engine, Phase},
    rules::{MAX_BANK, Profile, Rules},
    simulation::{
        Config, Error, MAX_POINTS, MAX_ROUNDS, Plan, Report, Runner, SamplingWindow, Status,
        Workspace, session_seed,
    },
    strategy,
    wager_practice::Band,
};

fn run(config: Config, window: Option<SamplingWindow>, chunk: u32) -> (Report, Vec<i64>, u64) {
    let mut runner = Runner::new(config, window).unwrap();
    let mut samples = vec![i64::MIN; runner.required_samples()];
    let mut scratch = vec![0; usize::from(config.sessions)];
    let mut staging = Box::new(Report::EMPTY);
    let mut report = Box::new(Report::EMPTY);
    let mut work = Workspace {
        samples: &mut samples,
        scratch: &mut scratch,
        staging: &mut staging,
    };
    loop {
        let p = runner.step(&mut work, &mut report, chunk).unwrap();
        if p.done() {
            assert_eq!(p.status, Status::Complete);
            assert_eq!(p.completed_sessions, config.sessions);
            assert_eq!(p.published_sessions, config.sessions);
            return (*report, samples, p.actual_rounds);
        }
    }
}

#[test]
fn genuine_custom_inputs_and_chunk_invariance() {
    let mut rules = Rules::for_profile(Profile::SixS17).with_decks(8).unwrap();
    rules.minimum = 1000;
    rules.maximum = 45000;
    rules.penetration = 83;
    let config = Config {
        rules,
        rounds: 1379,
        sessions: 17,
        starting_bankroll: 123_401,
        base_unit: 1500,
        ramp: [1, 3, 6, 9, 15],
        publish_every: 7,
        seed: 0,
        ..Config::DEFAULT
    };
    let one = run(config, None, 1);
    for chunk in [19, 4096] {
        assert_eq!(run(config, None, chunk), one);
    }
    assert_eq!(one.0.config, config);
    assert_eq!(one.0.points().last().unwrap().round, 1379);
    assert_eq!(one.0.points()[0].mean, 123_401);
    assert!(one.0.points().windows(2).all(|p| p[0].round < p[1].round));
    assert!(
        one.0
            .points()
            .iter()
            .all(|p| p.p10 <= p.p25 && p.p25 <= p.median && p.median <= p.p75 && p.p75 <= p.p90)
    );
}

#[test]
fn exact_window_replays_the_same_sessions_and_rounds() {
    let config = Config {
        rounds: 256,
        sessions: 12,
        publish_every: 12,
        ..Config::DEFAULT
    };
    let (full, raw, actual) = run(config, None, 43);
    // The full 129-point graph records every even round. A 17-point fine window
    // records every round, and all shared checkpoints must match exactly.
    let window = SamplingWindow {
        first: 120,
        last: 136,
    };
    let (zoom, zoom_raw, zoom_actual) = run(config, Some(window), 11);
    assert_eq!(zoom.actual_rounds, full.actual_rounds);
    assert_eq!(zoom_actual, actual);
    assert_eq!(zoom.stopped_sessions, full.stopped_sessions);
    for (i, point) in zoom.points().iter().enumerate() {
        if point.round % 2 == 0 {
            let j = point.round as usize / 2;
            assert_eq!(*point, full.points()[j]);
            for session in 0..usize::from(config.sessions) {
                assert_eq!(
                    zoom_raw[session * zoom.point_count + i],
                    raw[session * full.point_count + j]
                );
            }
        }
    }
}

#[test]
fn zero_and_subminimum_bankrolls_do_not_play_or_lose_remaining_cents() {
    for bank in [0, 1, 499] {
        let config = Config {
            rounds: MAX_ROUNDS,
            sessions: 3,
            publish_every: 3,
            starting_bankroll: bank,
            ..Config::DEFAULT
        };
        let (report, samples, actual) = run(config, None, 31);
        assert_eq!(actual, 0);
        assert_eq!(report.actual_rounds, 0);
        assert_eq!(report.stopped_sessions, 3);
        assert_eq!(report.point_count, MAX_POINTS);
        assert!(samples.iter().all(|&n| n == bank));
        assert!(report.points().iter().all(|p| p.mean == bank
            && p.median == bank
            && p.standard_error == Some(0.0)
            && p.below_minimum == 3
            && p.ahead == Some(0)));
        assert_eq!(report.points().last().unwrap().round, MAX_ROUNDS);
    }
}

#[test]
fn maximum_requested_cohort_and_horizon_are_not_reduced() {
    let config = Config {
        rounds: MAX_ROUNDS,
        sessions: 1024,
        publish_every: 1024,
        starting_bankroll: 0,
        ..Config::DEFAULT
    };
    let (report, samples, actual) = run(config, None, 127);
    assert_eq!(report.completed_sessions, 1024);
    assert_eq!(report.stopped_sessions, 1024);
    assert_eq!(report.points().last().unwrap().round, MAX_ROUNDS);
    assert_eq!(samples.len(), 129 * 1024);
    assert_eq!(actual, 0);
}

#[test]
fn named_one_deck_policies_are_identical_with_no_playing_indices() {
    let config = Config {
        rules: Rules::default().with_decks(1).unwrap(),
        rounds: 349,
        sessions: 23,
        publish_every: 23,
        plan: Plan::Basic,
        ..Config::DEFAULT
    };
    let (basic, paths, rounds) = run(config, None, 71);
    let (counted, counted_paths, counted_rounds) = run(
        Config {
            plan: Plan::HiLoFlat,
            ..config
        },
        None,
        23,
    );
    assert_eq!(basic.points(), counted.points());
    assert_eq!(paths, counted_paths);
    assert_eq!(rounds, counted_rounds);
}

#[test]
fn summary_is_cooperative_and_reports_commit_as_one_cohort() {
    let config = Config {
        rounds: 31,
        sessions: 9,
        starting_bankroll: 500,
        publish_every: 3,
        ..Config::DEFAULT
    };
    let mut runner = Runner::new(config, None).unwrap();
    let mut samples = vec![0; runner.required_samples()];
    let mut scratch = vec![0; usize::from(config.sessions)];
    let mut staging = Box::new(Report::EMPTY);
    let mut published = Box::new(Report::EMPTY);
    let mut work = Workspace {
        samples: &mut samples,
        scratch: &mut scratch,
        staging: &mut staging,
    };
    let mut summarizing_steps = 0;
    loop {
        let before = *published;
        let p = runner.step(&mut work, &mut published, 1).unwrap();
        if p.status == Status::Summarizing {
            summarizing_steps += 1;
        }
        if p.published_sessions == before.completed_sessions {
            assert_eq!(*published, before);
        } else {
            assert_eq!(p.published_sessions, before.completed_sessions + 3);
            assert_eq!(published.completed_sessions, p.published_sessions);
            assert_eq!(published.points()[0].mean, config.starting_bankroll);
            assert!(
                published
                    .points()
                    .iter()
                    .all(|v| v.below_minimum <= published.completed_sessions
                        && v.ahead.unwrap() <= published.completed_sessions)
            );
        }
        if p.done() {
            break;
        }
    }
    assert!(summarizing_steps > 100);
}

#[test]
fn pause_cancel_and_explicit_publication_exclude_inflight_session() {
    let config = Config {
        rounds: 1000,
        sessions: 5,
        publish_every: 5,
        starting_bankroll: 1_000_000,
        ..Config::DEFAULT
    };
    let mut runner = Runner::new(config, None).unwrap();
    let mut samples = vec![0; runner.required_samples()];
    let mut scratch = vec![0; usize::from(config.sessions)];
    let mut staging = Box::new(Report::EMPTY);
    let mut published = Box::new(Report::EMPTY);
    let mut work = Workspace {
        samples: &mut samples,
        scratch: &mut scratch,
        staging: &mut staging,
    };
    while runner.progress().completed_sessions == 0 {
        runner.step(&mut work, &mut published, 1).unwrap();
    }
    assert_eq!(published.completed_sessions, 0);
    runner.request_publish();
    while runner.progress().published_sessions == 0 {
        runner.step(&mut work, &mut published, 1).unwrap();
    }
    while runner.progress().current_session_rounds == 1000
        || runner.progress().current_session_rounds < 10
    {
        runner.step(&mut work, &mut published, 1).unwrap();
    }
    assert_eq!(runner.progress().completed_sessions, 1);
    runner.pause(true);
    let paused = runner.progress();
    let snapshot = *published;
    assert_eq!(
        runner.step(&mut work, &mut published, 10000).unwrap(),
        paused
    );
    assert_eq!(*published, snapshot);
    runner.cancel();
    let p = runner.step(&mut work, &mut published, 10000).unwrap();
    assert_eq!(p.status, Status::Cancelled);
    assert_eq!(published.completed_sessions, 1);
    assert_eq!(*published, snapshot);
    assert!(p.actual_rounds > published.actual_rounds);
}

#[test]
fn checked_configuration_storage_and_small_runner() {
    assert!(core::mem::size_of::<Runner>() < 9000);
    assert!(Config::DEFAULT.valid());
    assert!(
        !Config {
            rounds: 0,
            ..Config::DEFAULT
        }
        .valid()
    );
    assert!(
        !Config {
            rounds: MAX_ROUNDS + 1,
            ..Config::DEFAULT
        }
        .valid()
    );
    assert!(
        !Config {
            sessions: 1025,
            ..Config::DEFAULT
        }
        .valid()
    );
    assert!(
        !Config {
            starting_bankroll: MAX_BANK + 1,
            ..Config::DEFAULT
        }
        .valid()
    );
    assert!(
        !Config {
            ramp: [1, 2, 0, 8, 12],
            ..Config::DEFAULT
        }
        .valid()
    );
    assert!(
        !Config {
            base_unit: 501,
            ..Config::DEFAULT
        }
        .valid()
    );
    let mut shallow = Rules::default().with_decks(1).unwrap();
    shallow.penetration = 1;
    assert!(shallow.valid());
    assert!(
        !Config {
            rules: shallow,
            ..Config::DEFAULT
        }
        .valid()
    );
    assert!(matches!(
        Runner::new(Config::DEFAULT, Some(SamplingWindow { first: 2, last: 1 })),
        Err(Error::InvalidWindow)
    ));
    let mut runner = Runner::new(Config::DEFAULT, None).unwrap();
    let mut staging = Report::EMPTY;
    let mut published = Report::EMPTY;
    let mut work = Workspace {
        samples: &mut [],
        scratch: &mut [],
        staging: &mut staging,
    };
    assert_eq!(
        runner.step(&mut work, &mut published, 1),
        Err(Error::StorageTooSmall)
    );
    assert_eq!(runner.progress().actual_rounds, 0);
}

#[test]
fn publication_frequency_and_single_checkpoint_do_not_change_the_cohort() {
    let config = Config {
        rounds: 81,
        sessions: 13,
        publish_every: 1,
        starting_bankroll: 5001,
        ..Config::DEFAULT
    };
    let (a, samples, actual) = run(config, None, 29);
    let (b, other_samples, other_actual) = run(
        Config {
            publish_every: 13,
            ..config
        },
        None,
        47,
    );
    assert_eq!(a.points(), b.points());
    assert_eq!(samples, other_samples);
    assert_eq!(actual, other_actual);
    let (one, _, one_actual) = run(
        config,
        Some(SamplingWindow {
            first: 81,
            last: 81,
        }),
        2,
    );
    assert_eq!(one.point_count, 1);
    assert_eq!(one.points()[0], *a.points().last().unwrap());
    assert_eq!(one_actual, actual);
    let (single, _, _) = run(
        Config {
            sessions: 1,
            publish_every: 1,
            ..config
        },
        None,
        1,
    );
    assert!(
        single
            .points()
            .iter()
            .all(|p| p.standard_error.is_none() && p.mean_interval95().is_none())
    );
}

/// Separate simple round-at-a-time driver, with independent endpoint moments.
/// This checks low bankroll legal-action fallbacks, table caps and exact stats
/// against engine actions, rather than only comparing the runner with itself.
fn direct(config: Config, session: u16) -> (i64, u32) {
    let mut game = Engine::new(session_seed(config.seed, session), config.rules).unwrap();
    game.bankroll = config.starting_bankroll;
    game.deposits = config.starting_bankroll;
    let mut tracker = Tracker::default();
    let count = |g: &Engine, t: &Tracker| Count {
        running: t.running_count(),
        undealt: (g.total_cards() - g.position) as u16,
        decks: t.decks(),
        observed: t.observed_count(),
        shoe: t.shoe_number(),
    };
    while game.rounds < config.rounds && game.bankroll >= config.rules.minimum {
        if game.needs_shuffle() {
            if game.phase != Phase::Cut {
                assert!(game.shuffle());
            }
            let cut = game.bounded(17).unwrap() as u8;
            assert!(game.cut(config.rules.player_cut_position(cut)));
            assert!(tracker.reset(config.rules.decks, game.shoe_number));
        }
        let unit = if config.plan == Plan::HiLoRamp {
            config.ramp[Band::from_index(
                count(&game, &tracker)
                    .integer_true_count(config.rules)
                    .unwrap(),
            ) as usize]
        } else {
            1
        };
        let bet = (config.base_unit * i64::from(unit))
            .max(config.rules.minimum)
            .min(config.rules.maximum)
            .min(game.bankroll)
            / config.wager_increment
            * config.wager_increment;
        assert!(game.set_bet(bet) && game.deal());
        loop {
            // The public engine exposure ledger independently supplies all
            // visible faces. No hidden hole or future shoe cards enter advice.
            if config.plan != Plan::Basic {
                game.observe_exposed(&mut tracker);
            }
            match game.phase {
                Phase::Insurance => {
                    let yes = config.plan != Plan::Basic
                        && deviations::insurance(
                            game.bankroll >= game.hands[0].bet / 2,
                            config.rules,
                            count(&game, &tracker),
                        )
                        .unwrap_or(false);
                    assert!(game.insure(yes));
                }
                Phase::Player => {
                    let hand = &game.hands[game.active];
                    let up = game.dealer.cards()[0];
                    let legal = game.legal_mask();
                    let advice = if config.plan == Plan::Basic {
                        strategy::recommend(hand, up, legal, config.rules)
                    } else {
                        deviations::recommend(hand, up, legal, config.rules, count(&game, &tracker))
                            .play
                    };
                    assert!(game.act(advice.unwrap().best));
                }
                Phase::Dealer => assert!(game.dealer_step()),
                Phase::Result => break,
                _ => panic!("Unexpected phase"),
            }
        }
    }
    assert!(game.invariant());
    assert_eq!(game.emergency_shuffles, 0);
    (game.bankroll, game.rounds)
}

#[test]
fn independent_engine_endpoints_statistics_and_affordability() {
    for profile in [Profile::SixH17, Profile::SixS17, Profile::SixSixFive] {
        for plan in [Plan::Basic, Plan::HiLoFlat, Plan::HiLoRamp] {
            let mut rules = Rules::for_profile(profile);
            rules.minimum = 500;
            rules.maximum = 1500;
            let config = Config {
                rules,
                plan,
                starting_bankroll: 1751,
                base_unit: 1000,
                ramp: [1, 3, 6, 9, 15],
                rounds: 333,
                sessions: 27,
                publish_every: 27,
                ..Config::DEFAULT
            };
            let (report, raw, actual) = run(config, None, 37);
            let mut endings = Vec::new();
            let mut total_rounds = 0;
            for id in 0..config.sessions {
                let (balance, rounds) = direct(config, id);
                assert_eq!(
                    balance,
                    raw[usize::from(id) * report.point_count + report.point_count - 1]
                );
                endings.push(balance);
                total_rounds += u64::from(rounds);
            }
            assert_eq!(actual, total_rounds);
            assert_eq!(report.actual_rounds, total_rounds);
            let end = report.points().last().unwrap();
            let mean = endings.iter().map(|&v| v as f64).sum::<f64>() / endings.len() as f64;
            let var = endings
                .iter()
                .map(|&v| (v as f64 - mean).powi(2))
                .sum::<f64>()
                / (endings.len() - 1) as f64;
            let se = (var / endings.len() as f64).sqrt();
            assert!((end.standard_error.unwrap() - se).abs() < 1e-8);
            assert!((end.mean as f64 - mean).abs() <= 0.5);
            assert_eq!(
                usize::from(end.below_minimum),
                endings.iter().filter(|&&v| v < rules.minimum).count()
            );
            assert_eq!(
                usize::from(report.stopped_sessions),
                endings.iter().filter(|&&v| v < rules.minimum).count()
            );
            endings.sort_unstable();
            for (p, value) in [
                (10, end.p10),
                (25, end.p25),
                (50, end.median),
                (75, end.p75),
                (90, end.p90),
            ] {
                let rank = (endings.len() - 1) as f64 * p as f64 / 100.0;
                let i = rank.floor() as usize;
                let frac = rank - i as f64;
                let exact = endings[i] as f64
                    + (endings[(i + 1).min(endings.len() - 1)] - endings[i]) as f64 * frac;
                assert!((value as f64 - exact).abs() <= 0.500001);
            }
        }
    }
}

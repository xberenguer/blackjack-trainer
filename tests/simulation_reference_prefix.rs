//! Historical raw endings are an independent oracle for the new cooperative
//! runner. This catches seed, visibility, wager and stopping regressions that
//! internal chunk-invariance tests alone cannot detect.
use stardust_blackjack::{
    rules::{Profile, Rules},
    simulation::{Config, Plan, Report, Runner, Status, Workspace, session_seed},
};

#[test]
fn new_runner_reproduces_preserved_native_endings_with_explicit_wager_granularity() {
    let source = include_str!("fixtures/simulation-reference-prefix.csv");
    for (profile, decks, base) in [
        (0, 1, 500),
        (0, 6, 500),
        (0, 8, 500),
        (5, 6, 500),
        (0, 6, 1000),
        (0, 6, 2500),
    ] {
        for (plan, name) in [
            (Plan::Basic, "basic_flat"),
            (Plan::HiLoFlat, "hilo_flat"),
            (Plan::HiLoRamp, "hilo_ramp"),
        ] {
            for horizon in [100, 1000, 10000] {
                let mut rules = Rules::for_profile(Profile::from_id(profile).unwrap())
                    .with_decks(decks)
                    .unwrap();
                rules.minimum = base;
                let config = Config {
                    rules,
                    base_unit: base,
                    wager_increment: base,
                    plan,
                    rounds: horizon,
                    sessions: 8,
                    publish_every: 8,
                    ..Config::DEFAULT
                };
                let mut runner = Runner::new(config, None).unwrap();
                let mut samples = vec![0; runner.required_samples()];
                let mut scratch = vec![0; 8];
                let mut staging = Box::new(Report::EMPTY);
                let mut report = Box::new(Report::EMPTY);
                let mut workspace = Workspace {
                    samples: &mut samples,
                    scratch: &mut scratch,
                    staging: &mut staging,
                };
                loop {
                    let progress = runner.step(&mut workspace, &mut report, 4096).unwrap();
                    if progress.done() {
                        assert_eq!(progress.status, Status::Complete);
                        break;
                    }
                }
                let mut seen = 0;
                let mut total_rounds = 0;
                for line in source.lines().skip(1) {
                    let f: Vec<_> = line.split(',').collect();
                    if f[0].parse::<u8>().unwrap() != profile
                        || f[1].parse::<u8>().unwrap() != decks
                        || f[2].parse::<i64>().unwrap() != base
                        || f[3] != name
                        || f[6].parse::<u32>().unwrap() != horizon
                    {
                        continue;
                    }
                    let session = f[4].parse::<usize>().unwrap() - 1;
                    assert_eq!(
                        session_seed(config.seed, session as u16),
                        f[5].parse::<u64>().unwrap()
                    );
                    let expected = 100000 + f[7].parse::<i64>().unwrap();
                    assert_eq!(
                        samples[(session + 1) * report.point_count - 1],
                        expected,
                        "profile{profile} decks{decks} {name} h{horizon} session{}",
                        session + 1
                    );
                    total_rounds += f[8].parse::<u64>().unwrap();
                    seen += 1;
                }
                assert_eq!(seen, 8);
                assert_eq!(report.actual_rounds, total_rounds);
            }
        }
    }
}

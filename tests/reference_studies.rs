use miniz_oxide::inflate::{
    core::{decompress, inflate_flags, DecompressorOxide},
    TINFLStatus,
};
use stardust_blackjack::{
    reference_studies::{self as reference, Bank, Error, Selection},
    simulation::{Plan, Report},
};

fn inflate(input: &[u8], len: usize) -> Vec<u8> {
    let mut data = vec![0; len];
    let (status, consumed, written) = decompress(
        &mut DecompressorOxide::new(),
        input,
        &mut data,
        0,
        inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
            | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
    );
    assert_eq!(
        (status, consumed, written),
        (TINFLStatus::Done, input.len(), len)
    );
    data
}

#[test]
fn every_reference_checkpoint_matches_independent_raw_statistic_oracle() {
    // Oracle stores direct cent-rounded native aggregates and unnormalized R7
    // percentiles. It does not share the bank's normalization/RLE/mapping code.
    const ORACLE: &[u8] = include_bytes!("../tools/simulation-reference/reference-points.bin.zlib");
    let oracle = inflate(ORACLE, 675 * 51 * 36);
    let mut storage = vec![0; reference::UNPACKED_BYTES];
    let bank = reference::load_into(&mut storage).unwrap();
    let mut report = Report::EMPTY;
    let mut at = 0;
    for scenario in 0..reference::SCENARIO_COUNT {
        for plan in [Plan::Basic, Plan::HiLoFlat, Plan::HiLoRamp] {
            for horizon in 0..reference::HORIZONS.len() {
                bank.fill_report(
                    Selection {
                        scenario,
                        plan,
                        horizon,
                    },
                    &mut report,
                )
                .unwrap();
                assert_eq!(report.points().len(), 51);
                assert_eq!(report.config.rounds, reference::HORIZONS[horizon]);
                assert_eq!(
                    report.completed_sessions,
                    if scenario < 9 && horizon < 3 {
                        10_000
                    } else {
                        1_000
                    }
                );
                for (i, p) in report.points().iter().enumerate() {
                    let bytes = &oracle[at..at + 36];
                    at += 36;
                    let round = u32::from_le_bytes(bytes[..4].try_into().unwrap());
                    let values: [i64; 7] = core::array::from_fn(|j| {
                        i64::from(i32::from_le_bytes(
                            bytes[4 + j * 4..8 + j * 4].try_into().unwrap(),
                        ))
                    });
                    let stopped = u16::from_le_bytes(bytes[32..34].try_into().unwrap());
                    let ahead = u16::from_le_bytes(bytes[34..36].try_into().unwrap());
                    assert_eq!(
                        p.round, round,
                        "scenario{scenario} plan{plan:?} horizon{horizon} index{i}"
                    );
                    assert_eq!([p.p10, p.p25, p.median, p.p75, p.p90, p.mean], values[..6]);
                    assert_eq!(p.below_minimum, stopped);
                    if i == 50 {
                        assert_eq!(p.standard_error, Some(values[6] as f64));
                        assert_eq!(p.ahead, Some(ahead));
                    } else {
                        assert_eq!(p.standard_error, None);
                        assert_eq!(p.ahead, None);
                    }
                }
                assert_eq!(report.stopped_sessions, report.points[50].below_minimum);
            }
        }
    }
    assert_eq!(at, oracle.len());
}

#[test]
fn positive_average_does_not_require_a_positive_median() {
    let mut storage = vec![0; reference::UNPACKED_BYTES];
    let bank = reference::load_into(&mut storage).unwrap();
    let mut report = Report::EMPTY;
    bank.fill_report(Selection::DEFAULT, &mut report).unwrap();
    assert_eq!(
        (report.points[50].mean, report.points[50].median),
        (153_693, 104_000)
    );
    assert_eq!(report.stopped_sessions, 4523);
    bank.fill_report(
        Selection {
            horizon: 3,
            ..Selection::DEFAULT
        },
        &mut report,
    )
    .unwrap();
    assert_eq!(
        (report.points[50].mean, report.points[50].median),
        (419_533, 250)
    );
    assert_eq!(report.stopped_sessions, 620);
    assert_eq!(report.points[5].round, 10_000);
    // Long-horizon graph retains its 1000-session cohort at this earlier time.
    assert_eq!(report.points[5].median, 105_250);
}

#[test]
fn matched_bankroll_reports_keep_their_exact_fresh_cohort_and_stored_points() {
    const ORACLE: &[u8] = include_bytes!("../tools/simulation-reference/paired-points.bin.zlib");
    let oracle = inflate(ORACLE, 4 * 51 * 36);
    let mut storage = vec![0; reference::UNPACKED_BYTES];
    let bank = reference::load_into(&mut storage).unwrap();
    let mut report = Report::EMPTY;
    let mut at = 0;
    let mut graph = 0;
    for horizon in [2, 3] {
        let bounds = reference::comparison_bounds(horizon).unwrap();
        let change_bounds = reference::comparison_change_bounds(horizon).unwrap();
        let mut measured_change = (i64::MAX, i64::MIN);
        let mut small_config = None;
        for large in [false, true] {
            let selection = reference::comparison_selection(large, horizon).unwrap();
            assert!(reference::is_comparison(selection));
            assert_eq!(reference::scenario_choices(selection.scenario), None);
            bank.fill_report(selection, &mut report).unwrap();
            assert_eq!(report.completed_sessions, 1_000);
            assert_eq!(report.config.sessions, 1_000);
            assert_eq!(report.config.seed, reference::MASTER_SEED);
            assert_eq!(report.config.ramp, [1, 2, 4, 8, 12]);
            assert_eq!(report.config.rules.decks, 6);
            assert_eq!(report.config.rules.minimum, 500);
            assert_eq!(report.config.rules.maximum, 50_000);
            assert_eq!(report.config.base_unit, 500);
            assert_eq!(report.config.wager_increment, 500);
            if large {
                let mut config = report.config;
                config.starting_bankroll = 100_000;
                assert_eq!(Some(config), small_config);
            } else {
                small_config = Some(report.config);
            }
            assert_eq!(report.point_count, 51);
            assert_eq!(
                report.actual_rounds,
                [6_976_214, 10_000_000, 44_502_155, 99_741_633][graph]
            );
            for (i, point) in report.points().iter().enumerate() {
                let bytes = &oracle[at..at + 36];
                at += 36;
                let values: [i64; 7] = core::array::from_fn(|j| {
                    i64::from(i32::from_le_bytes(
                        bytes[4 + j * 4..8 + j * 4].try_into().unwrap(),
                    ))
                });
                assert_eq!(
                    point.round,
                    u32::from_le_bytes(bytes[..4].try_into().unwrap())
                );
                assert_eq!(
                    [
                        point.p10,
                        point.p25,
                        point.median,
                        point.p75,
                        point.p90,
                        point.mean
                    ],
                    values[..6]
                );
                assert_eq!(
                    point.below_minimum,
                    u16::from_le_bytes(bytes[32..34].try_into().unwrap())
                );
                assert!([point.p10, point.p90, point.mean]
                    .iter()
                    .all(|&v| bounds.0 <= v && v <= bounds.1));
                for value in [
                    point.p10,
                    point.p25,
                    point.median,
                    point.p75,
                    point.p90,
                    point.mean,
                ] {
                    let change = value - report.config.starting_bankroll;
                    measured_change.0 = measured_change.0.min(change);
                    measured_change.1 = measured_change.1.max(change);
                    assert!(change_bounds.0 <= change && change <= change_bounds.1);
                }
                if i == 50 {
                    assert_eq!(point.standard_error, Some(values[6] as f64));
                    assert_eq!(
                        point.ahead,
                        Some(u16::from_le_bytes(bytes[34..36].try_into().unwrap()))
                    );
                    assert_eq!(point.below_minimum, report.stopped_sessions);
                } else {
                    assert_eq!(point.standard_error, None);
                    assert_eq!(point.ahead, None);
                }
            }
            graph += 1;
        }
        assert_eq!(
            change_bounds, measured_change,
            "Shared net bounds include both bankrolls relative to their own starts"
        );
    }
    assert_eq!(at, oracle.len());
    // These use the same first 1,000 seeds at both horizons. The original short
    // catalog graph has 10,000 sessions and must not stand in for this cohort.
    bank.fill_report(
        reference::comparison_selection(false, 2).unwrap(),
        &mut report,
    )
    .unwrap();
    assert_eq!(
        (report.points[50].mean, report.stopped_sessions),
        (152_234, 447)
    );
    bank.fill_report(Selection::DEFAULT, &mut report).unwrap();
    assert_eq!(
        (report.completed_sessions, report.points[50].mean),
        (10_000, 153_693)
    );
}

#[test]
fn invalid_storage_selections_and_bank_headers_fail_explicitly() {
    assert!(matches!(
        reference::load_into(&mut [0; 12]),
        Err(Error::StorageTooSmall)
    ));
    assert!(matches!(
        Bank::from_uncompressed(&[0; 12]),
        Err(Error::InvalidBank)
    ));
    let mut data = vec![0; reference::UNPACKED_BYTES];
    reference::load_into(&mut data).unwrap();
    let mut report = Report::EMPTY;
    {
        let bank = Bank::from_uncompressed(&data).unwrap();
        assert_eq!(
            bank.fill_report(
                Selection {
                    scenario: 47,
                    ..Selection::DEFAULT
                },
                &mut report
            ),
            Err(Error::InvalidSelection)
        );
        assert_eq!(
            bank.fill_report(
                Selection {
                    horizon: 5,
                    ..Selection::DEFAULT
                },
                &mut report
            ),
            Err(Error::InvalidSelection)
        );
    }
    for selection in [
        Selection {
            scenario: 45,
            plan: Plan::Basic,
            horizon: 2,
        },
        Selection {
            scenario: 46,
            plan: Plan::HiLoRamp,
            horizon: 4,
        },
    ] {
        assert!(!reference::is_comparison(selection));
        assert_eq!(
            reference::configuration(selection),
            Err(Error::InvalidSelection)
        );
    }
    assert_eq!(
        reference::comparison_selection(false, 4),
        Err(Error::InvalidSelection)
    );
    assert_eq!(
        reference::comparison_bounds(usize::MAX),
        Err(Error::InvalidSelection)
    );
    assert_eq!(
        reference::comparison_change_bounds(1),
        Err(Error::InvalidSelection)
    );
    // The appended study has independent boundaries; a valid legacy prefix
    // must not make a truncated/corrupt paired section acceptable.
    let legacy_end = 11_435 + u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
    data[legacy_end] ^= 1;
    assert!(matches!(
        Bank::from_uncompressed(&data),
        Err(Error::InvalidBank)
    ));
    data[legacy_end] ^= 1;
    let first_offset = legacy_end + 8 + 4 * 14;
    data[first_offset] = 1;
    assert!(matches!(
        Bank::from_uncompressed(&data),
        Err(Error::InvalidBank)
    ));
    data[first_offset] = 0;
    data[0] ^= 1;
    assert!(matches!(
        Bank::from_uncompressed(&data),
        Err(Error::InvalidBank)
    ));
}

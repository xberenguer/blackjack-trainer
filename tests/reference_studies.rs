use miniz_oxide::inflate::{
    TINFLStatus,
    core::{DecompressorOxide, decompress, inflate_flags},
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
                    scenario: 45,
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
    data[0] ^= 1;
    assert!(matches!(
        Bank::from_uncompressed(&data),
        Err(Error::InvalidBank)
    ));
}

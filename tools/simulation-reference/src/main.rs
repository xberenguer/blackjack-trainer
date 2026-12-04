// Preserved v0.12.14 reference replay. See ../README.md for the current configurable simulator.
use stardust_blackjack::counting::Tracker;
use stardust_blackjack::deviations::{self, Count};
use stardust_blackjack::engine::{Engine, Phase};
use stardust_blackjack::rules::Rules;
use stardust_blackjack::strategy;
use stardust_blackjack::wager_practice::{Band, Policy};
use std::fs::{File, create_dir_all, rename};
use std::io::{BufWriter, Result, Write};
use std::path::Path;

const START: i64 = 100_000;
const LIMIT: usize = 1_000_000;
const SCHEDULE: [usize; 231] = [
    0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 38, 40, 42, 44, 46, 48,
    50, 52, 54, 56, 58, 60, 62, 64, 66, 68, 70, 72, 74, 76, 78, 80, 82, 84, 86, 88, 90, 92, 94, 96,
    98, 100, 120, 140, 160, 180, 200, 220, 240, 260, 280, 300, 320, 340, 360, 380, 400, 420, 440,
    460, 480, 500, 520, 540, 560, 580, 600, 620, 640, 660, 680, 700, 720, 740, 760, 780, 800, 820,
    840, 860, 880, 900, 920, 940, 960, 980, 1000, 1200, 1400, 1600, 1800, 2000, 2200, 2400, 2600,
    2800, 3000, 3200, 3400, 3600, 3800, 4000, 4200, 4400, 4600, 4800, 5000, 5200, 5400, 5600, 5800,
    6000, 6200, 6400, 6600, 6800, 7000, 7200, 7400, 7600, 7800, 8000, 8200, 8400, 8600, 8800, 9000,
    9200, 9400, 9600, 9800, 10000, 12000, 14000, 16000, 18000, 20000, 22000, 24000, 26000, 28000,
    30000, 32000, 34000, 36000, 38000, 40000, 42000, 44000, 46000, 48000, 50000, 52000, 54000,
    56000, 58000, 60000, 62000, 64000, 66000, 68000, 70000, 72000, 74000, 76000, 78000, 80000,
    82000, 84000, 86000, 88000, 90000, 92000, 94000, 96000, 98000, 100000, 120000, 140000, 160000,
    180000, 200000, 220000, 240000, 260000, 280000, 300000, 320000, 340000, 360000, 380000, 400000,
    420000, 440000, 460000, 480000, 500000, 520000, 540000, 560000, 580000, 600000, 620000, 640000,
    660000, 680000, 700000, 720000, 740000, 760000, 780000, 800000, 820000, 840000, 860000, 880000,
    900000, 920000, 940000, 960000, 980000, 1000000,
];
const POINTS: usize = SCHEDULE.len();
const HORIZONS: [usize; 5] = [100, 1000, 10_000, 100_000, 1_000_000];
const MASTER_SEED: u64 = 20261202;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Basic,
    HiLo,
    Spread,
}

impl Mode {
    const ALL: [Self; 3] = [Self::Basic, Self::HiLo, Self::Spread];
    fn name(self) -> &'static str {
        match self {
            Self::Basic => "basic_flat",
            Self::HiLo => "hilo_flat",
            Self::Spread => "hilo_ramp",
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Point {
    sum: i64,
    sum_squares: i128,
    actual_rounds: u64,
}

#[derive(Clone, Copy, Default)]
struct End {
    net: i64,
    played: usize,
}

struct Session {
    id: usize,
    seed: u64,
    horizons: [[End; HORIZONS.len()]; Mode::ALL.len()],
    paths: [[i64; POINTS]; Mode::ALL.len()],
}

type Aggregate = [[Point; POINTS]; Mode::ALL.len()];

fn exposed(game: &Engine, tracker: &mut Tracker) {
    tracker.ensure_shoe(game.rules.decks, game.shoe_number);
    for hand in &game.hands[..game.hand_count] {
        for (&position, &card) in hand.positions().iter().zip(hand.cards()) {
            tracker.observe(position, card);
        }
    }
    for (i, (&position, &card)) in game
        .dealer
        .positions()
        .iter()
        .zip(game.dealer.cards())
        .enumerate()
    {
        if i == 0 || game.hole_visible {
            tracker.observe(position, card);
        }
    }
}

fn count(game: &Engine, tracker: &Tracker) -> Count {
    Count {
        running: tracker.running_count(),
        undealt: (game.total_cards() - game.position) as u16,
        decks: tracker.decks(),
        observed: tracker.observed_count(),
        shoe: tracker.shoe_number(),
    }
}

fn seed(id: usize) -> u64 {
    let mut z = MASTER_SEED.wrapping_add((id as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn play_round(game: &mut Engine, tracker: &mut Tracker, mode: Mode) {
    let rules = game.rules;
    if game.needs_shuffle() {
        if game.phase != Phase::Cut {
            assert!(game.shuffle());
        }
        let cut = game.bounded(17).unwrap() as usize;
        assert!(game.cut(rules.player_cut_position(cut as u8)));
        if mode != Mode::Basic {
            assert!(tracker.reset(rules.decks, game.shoe_number));
        }
    }

    let units = if mode == Mode::Spread {
        let tc = count(game, tracker).integer_true_count(rules).unwrap();
        Policy::EXAMPLE.units[Band::from_index(tc) as usize]
    } else {
        1
    };
    let wanted = rules.minimum * i64::from(units);
    let wager = wanted.min(rules.maximum).min(game.bankroll) / rules.minimum * rules.minimum;
    assert!(game.set_bet(wager) && game.deal());
    loop {
        if mode != Mode::Basic {
            exposed(game, tracker);
        }
        match game.phase {
            Phase::Insurance => {
                let yes = if mode == Mode::Basic {
                    strategy::recommend_insurance()
                } else {
                    deviations::insurance(
                        game.bankroll >= game.hands[0].bet / 2,
                        rules,
                        count(game, tracker),
                    )
                    .unwrap_or(false)
                };
                assert!(game.insure(yes));
            }
            Phase::Player => {
                let hand = &game.hands[game.active];
                let up = game.dealer.cards()[0];
                let legal = game.legal_mask();
                let advice = if mode == Mode::Basic {
                    strategy::recommend(hand, up, legal, rules)
                } else {
                    let advice =
                        deviations::recommend(hand, up, legal, rules, count(game, tracker));
                    assert!(advice.integer_true_count.is_some());
                    advice.play
                };
                assert!(game.act(advice.unwrap().best));
            }
            Phase::Dealer => assert!(game.dealer_step()),
            Phase::Result => break,
            phase => panic!("Unexpected phase {phase:?}"),
        }
    }
}

fn simulate(
    seed: u64,
    mode: Mode,
    rules: Rules,
    points: &mut [Point; POINTS],
    path: &mut [i64; POINTS],
) -> [End; HORIZONS.len()] {
    let mut game = Engine::new(seed, rules).unwrap();
    let mut tracker = Tracker::default();
    assert!(game.buy_in(START));
    let mut horizons = [End::default(); HORIZONS.len()];
    let mut next_horizon = 0;

    for (point, stat) in points.iter_mut().enumerate().skip(1) {
        let cap = SCHEDULE[point];
        while game.bankroll >= rules.minimum && (game.rounds as usize) < cap {
            let before = game.rounds;
            play_round(&mut game, &mut tracker, mode);
            assert_eq!(game.rounds, before + 1);
        }
        let net = game.bankroll - START;
        assert!(net >= -START);
        let played = game.rounds as usize;
        path[point] = net;
        stat.sum += net;
        stat.sum_squares += i128::from(net) * i128::from(net);
        stat.actual_rounds += played as u64;
        if next_horizon < HORIZONS.len() && cap == HORIZONS[next_horizon] {
            horizons[next_horizon] = End { net, played };
            next_horizon += 1;
        }
    }
    assert_eq!(next_horizon, HORIZONS.len());
    assert!(game.invariant());
    assert_eq!(game.emergency_shuffles, 0);
    assert!(game.rounds as usize == LIMIT || game.bankroll < rules.minimum);
    horizons
}

fn write_checkpoints(
    output: &Path,
    aggregate: &Aggregate,
    sessions: &[Session],
    name: &str,
) -> Result<()> {
    for (filename, rows) in [
        (format!("{}-checkpoints.csv", name), true),
        (format!("{}-endings.csv", name), false),
    ] {
        let dest = output.join(filename);
        let tmp = dest.with_extension("tmp");
        let mut writer = BufWriter::new(File::create(&tmp)?);
        if rows {
            writeln!(
                writer,
                "mode,round_opportunity,sessions,net_sum_cents,net_square_sum_cents2,actual_rounds_sum"
            )?;
            for (mode, stats) in Mode::ALL.iter().zip(aggregate) {
                for (i, point) in stats.iter().enumerate() {
                    writeln!(
                        writer,
                        "{},{},{},{},{},{}",
                        mode.name(),
                        SCHEDULE[i],
                        sessions.len(),
                        point.sum,
                        point.sum_squares,
                        point.actual_rounds
                    )?;
                }
            }
        } else {
            writeln!(
                writer,
                "session,seed,mode,round_opportunity,net_cents,actual_rounds"
            )?;
            for Session {
                id, seed, horizons, ..
            } in sessions
            {
                for (mode, ends) in Mode::ALL.iter().zip(horizons) {
                    for (round, end) in HORIZONS.iter().zip(ends) {
                        writeln!(
                            writer,
                            "{id},{seed},{},{round},{},{}",
                            mode.name(),
                            end.net,
                            end.played
                        )?;
                    }
                }
            }
        }
        writer.flush()?;
        rename(tmp, dest)?;
    }
    Ok(())
}

// R7 / PERCENTILE.INC / NumPy linear. Return hundredths of a cent
// using integer arithmetic, so percentile interpolation has no rounding drift.
fn quantile100(sorted: &[i64], percentile: usize) -> i64 {
    let rank = (sorted.len() - 1) * percentile;
    let index = rank / 100;
    let remainder = (rank % 100) as i64;
    let next = sorted[(index + 1).min(sorted.len() - 1)];
    sorted[index] * 100 + (next - sorted[index]) * remainder
}
fn write_distributions(output: &Path, sessions: &[Session], rules: Rules) -> Result<()> {
    let mut writer = BufWriter::new(File::create(output.join("final-distribution.csv"))?);
    writeln!(
        writer,
        "mode,round_opportunity,sessions,p10_net_cent_hundredths,p25_net_cent_hundredths,p50_net_cent_hundredths,p75_net_cent_hundredths,p90_net_cent_hundredths,below_minimum,above_start,at_start"
    )?;
    let mut values = Vec::with_capacity(sessions.len());
    for (mode_index, mode) in Mode::ALL.iter().enumerate() {
        for point in 0..POINTS {
            values.clear();
            values.extend(sessions.iter().map(|s| s.paths[mode_index][point]));
            values.sort_unstable();
            let below = values.partition_point(|net| *net + START < rules.minimum);
            let above = values.len() - values.partition_point(|net| *net <= 0);
            let even =
                values.partition_point(|net| *net <= 0) - values.partition_point(|net| *net < 0);
            writeln!(
                writer,
                "{},{},{},{},{},{},{},{},{},{},{}",
                mode.name(),
                SCHEDULE[point],
                values.len(),
                quantile100(&values, 10),
                quantile100(&values, 25),
                quantile100(&values, 50),
                quantile100(&values, 75),
                quantile100(&values, 90),
                below,
                above,
                even
            )?;
        }
    }
    writer.flush()
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let pairs: usize = args.next().unwrap().parse().unwrap();
    assert!(pairs > 0);
    let output_arg = args.next().unwrap();
    let output = Path::new(&output_arg);
    create_dir_all(output)?;
    let decks: u8 = args.next().expect("decks1/6/8").parse().unwrap();
    let base: i64 = args
        .next()
        .expect("base cents500/1000/2500")
        .parse()
        .unwrap();
    assert!(matches!(base, 500 | 1000 | 2500));
    let profile: u8 = args.next().unwrap_or_else(|| "0".into()).parse().unwrap();
    let profile = stardust_blackjack::rules::Profile::from_id(profile).unwrap();
    let mut rules = Rules::for_profile(profile).with_decks(decks).unwrap();
    rules.minimum = base;
    assert!(rules.valid());
    println!(
        "Decks{decks} base{base}c samples{pairs} actual_marker{} requested_marker{}",
        rules.cut_marker(),
        rules.requested_cut_marker()
    );
    let workers = std::thread::available_parallelism()?.get().min(10);
    let mut accumulated = [[Point::default(); POINTS]; Mode::ALL.len()];
    let mut all = Vec::with_capacity(pairs);
    let started = std::time::Instant::now();

    for start in (0..pairs).step_by(1000) {
        let end = (start + 1000).min(pairs);
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for worker in 0..workers {
                let first = start + (end - start) * worker / workers;
                let last = start + (end - start) * (worker + 1) / workers;
                handles.push(scope.spawn(move || {
                    let mut aggregate = [[Point::default(); POINTS]; Mode::ALL.len()];
                    let batch = (first..last)
                        .map(|id| {
                            let seed = seed(id);
                            let mut paths = [[0_i64; POINTS]; Mode::ALL.len()];
                            let horizons = std::array::from_fn(|i| {
                                simulate(
                                    seed,
                                    Mode::ALL[i],
                                    rules,
                                    &mut aggregate[i],
                                    &mut paths[i],
                                )
                            });
                            Session {
                                id: id + 1,
                                seed,
                                horizons,
                                paths,
                            }
                        })
                        .collect::<Vec<_>>();
                    (aggregate, batch)
                }));
            }
            for handle in handles {
                let (aggregate, block) = handle.join().unwrap();
                for (sums, work) in accumulated.iter_mut().zip(&aggregate) {
                    for (sum, point) in sums.iter_mut().zip(work) {
                        sum.sum += point.sum;
                        sum.sum_squares += point.sum_squares;
                        sum.actual_rounds += point.actual_rounds;
                    }
                }
                all.extend(block);
            }
        });
        assert_eq!(all.len(), end);
        if end < pairs && end % 2000 == 0 {
            write_checkpoints(output, &accumulated, &all, "interim")?;
        }
        println!(
            "Completed {end}/{pairs} paired sessions in {:.1}s",
            started.elapsed().as_secs_f64()
        );
    }
    write_checkpoints(output, &accumulated, &all, "final")?;
    write_distributions(output, &all, rules)?;
    Ok(())
}

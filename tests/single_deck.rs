use stardust_blackjack::{
    cards::{Card, Hand, UNKNOWN_POSITION},
    count_practice::Snapshot,
    counting::Tracker,
    deviations::{self, Count},
    engine::{Action, Engine},
    rules::{Profile, Rules},
    strategy,
    strategy_reference::{self, Category},
};
const H17_DAS_LS: &str = include_str!("data/strategy-1d-h17-das-ls.csv");
const S17_DAS_LS: &str = include_str!("data/strategy-1d-s17-das-ls.csv");
const H17_NODAS_LS: &str = include_str!("data/strategy-1d-h17-nodas-ls.csv");
const H17_DAS_NOLS: &str = include_str!("data/strategy-1d-h17-das-nols.csv");
fn rules(profile: Profile) -> Rules {
    Rules::for_profile(profile).with_decks(1).unwrap()
}
fn rank(value: u8) -> Card {
    Card::from_id(if value == 11 { 12 } else { value - 2 }).unwrap()
}
fn hand(a: u8, b: u8) -> Hand {
    let mut h = Hand::EMPTY;
    h.add(Card::from_id(a).unwrap(), UNKNOWN_POSITION);
    h.add(Card::from_id(b).unwrap(), UNKNOWN_POSITION);
    h
}
struct Fixture {
    hard: [[&'static str; 10]; 22],
    soft: [[&'static str; 10]; 22],
    pair: [[&'static str; 10]; 12],
}
impl Fixture {
    fn parse(text: &'static str) -> Self {
        let mut result = Self {
            hard: [["H"; 10]; 22],
            soft: [["H"; 10]; 22],
            pair: [["H"; 10]; 12],
        };
        let mut rows = 0;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("type,"))
        {
            let fields: Vec<_> = line.split(',').collect();
            assert_eq!(fields.len(), 12);
            let n: usize = fields[1].parse().unwrap();
            let row = match fields[0] {
                "hard" => &mut result.hard[n],
                "soft" => &mut result.soft[n],
                "pair" => &mut result.pair[n],
                _ => panic!("unknown category"),
            };
            row.copy_from_slice(&fields[2..]);
            rows += 1;
        }
        assert_eq!(rows, 37);
        result
    }
    /// Independent interpreter of published codes, including denied split,
    /// double and surrender fallbacks. No call to strategy or chart entry.
    fn answer(&self, h: &Hand, up: Card, legal: u8, r: Rules) -> Option<Action> {
        let mut low = 0u16;
        let mut ace = false;
        for c in h.cards() {
            let v = c.value();
            low += if v == 11 { 1 } else { v as u16 };
            ace |= v == 11;
        }
        let soft = ace && low + 10 <= 21;
        let total = low + if soft { 10 } else { 0 };
        if total > 21 || h.natural() || h.done {
            return None;
        }
        let pair = h.count() == 2 && h.cards()[0].value() == h.cards()[1].value();
        let mut mask = legal & 31;
        if h.count() != 2 {
            mask &= !(4 | 8 | 16);
        }
        if !pair {
            mask &= !8;
        }
        if h.split || !r.late_surrender {
            mask &= !16;
        }
        if h.split && !r.double_after_split {
            mask &= !4;
        }
        if h.split_aces || total >= 21 {
            mask &= 2;
        }
        let col = up.value() as usize - 2;
        let ordinary = if soft {
            self.soft[total as usize][col]
        } else {
            self.hard[total as usize][col]
        };
        let mut code = if pair {
            self.pair[h.cards()[0].value() as usize][col]
        } else {
            ordinary
        };
        if code == "P" && mask & 8 == 0 {
            code = ordinary;
        }
        let wanted = match code {
            "H" => 1,
            "S" => 2,
            "P" => 8,
            "DH" => {
                if mask & 4 != 0 {
                    4
                } else {
                    1
                }
            }
            "DS" => {
                if mask & 4 != 0 {
                    4
                } else {
                    2
                }
            }
            "RH" => {
                if mask & 16 != 0 {
                    16
                } else {
                    1
                }
            }
            "RS" => {
                if mask & 16 != 0 {
                    16
                } else {
                    2
                }
            }
            _ => panic!("unknown fixture code {code}"),
        };
        [wanted, 2, 1, 4, 8, 16]
            .into_iter()
            .find(|bit| mask & bit != 0)
            .map(|bit| match bit {
                1 => Action::Hit,
                2 => Action::Stand,
                4 => Action::Double,
                8 => Action::Split,
                16 => Action::Surrender,
                _ => unreachable!(),
            })
    }
}
#[test]
fn all_presets_match_published_single_deck_cells_and_all_legal_masks() {
    let mut checks = 0usize;
    for profile in Profile::ALL {
        let r = rules(profile);
        let fixture = Fixture::parse(match profile {
            Profile::SixS17 => S17_DAS_LS,
            Profile::SixNoDas => H17_NODAS_LS,
            Profile::SixNoSurrender => H17_DAS_NOLS,
            _ => H17_DAS_LS,
        });
        for a in 0..52 {
            for b in 0..52 {
                let original = hand(a, b);
                for split in [false, true] {
                    let mut h = original;
                    h.split = split;
                    for up in 2..=11 {
                        for mask in 0..32 {
                            let expected = fixture.answer(&h, rank(up), mask, r);
                            let actual = strategy::recommend(&h, rank(up), mask, r).map(|a| a.best);
                            assert_eq!(actual, expected, "{profile:?} {h:?} up{up} mask{mask}");
                            assert_eq!(
                                strategy_reference::lookup(&h, rank(up), mask, r),
                                expected,
                                "chart {profile:?} {h:?} up{up} mask{mask}"
                            );
                            checks += 1;
                        }
                    }
                }
            }
        }
        // Multi-card hard and soft states, where double/split/surrender vanish.
        for a in 0..13 {
            for b in 0..13 {
                for c in 0..13 {
                    let mut h = hand(a, b);
                    h.add(Card::from_id(c).unwrap(), UNKNOWN_POSITION);
                    for up in 2..=11 {
                        for mask in [0, 1, 2, 3, 31] {
                            let expected = fixture.answer(&h, rank(up), mask, r);
                            assert_eq!(
                                strategy::recommend(&h, rank(up), mask, r).map(|a| a.best),
                                expected,
                                "multicard {profile:?} {h:?} up{up} mask{mask}"
                            );
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checks, 10_383_360);
}
#[test]
fn deck_adapter_preserves_every_other_field_and_old_cut_mapping() {
    for profile in Profile::ALL {
        let base = Rules::for_profile(profile);
        assert_eq!(Profile::from_id(profile as u8), Some(profile));
        for decks in [1, 6, 8] {
            let r = base.with_decks(decks).unwrap();
            let mut restored = r;
            restored.decks = base.decks;
            assert_eq!(restored, base);
            assert!(r.valid());
            assert_eq!(
                r.maximum_round_cards(),
                match decks {
                    1 => 32,
                    6 => 72,
                    _ => 80,
                }
            );
            let (low, high) = r.player_cut_limits();
            assert_eq!(
                (low, high),
                if decks == 1 {
                    (10, 42)
                } else {
                    (52, r.total_cards() - 52)
                }
            );
            for i in 0..=16 {
                assert_eq!(
                    r.player_cut_position(i),
                    low + (high - low) * i as usize / 16
                );
            }
            assert_eq!(r.player_cut_position(255), high);
            if decks != 1 {
                assert_eq!(r.cut_marker(), r.total_cards() * 75 / 100);
            } else {
                assert_eq!(r.cut_marker(), 20);
                assert_eq!(r.effective_penetration(), 38);
            }
        }
        for unsupported in [0, 2, 4, 5, 7, 9, 255] {
            assert!(base.with_decks(unsupported).is_none());
        }
    }
}
#[test]
fn single_deck_counts_work_but_shoe_indices_and_insurance_are_not_claimed() {
    let r = rules(Profile::SixH17);
    let mut tracker = Tracker::default();
    assert!(tracker.reset(1, 1));
    for p in 0..52 {
        assert!(tracker.observe(p, Card::from_id(p as u8).unwrap()));
    }
    assert_eq!(tracker.running_count(), 0);
    assert!(!tracker.observe(52, rank(2)));
    tracker.reset(1, 2);
    tracker.observe(2, rank(2));
    assert_eq!(tracker.true_count(26), Some(2.0));
    assert!(Snapshot::from_tracker(&tracker, 26, 1).unwrap().valid());
    let count = Count {
        running: 8,
        undealt: 26,
        decks: 1,
        observed: 20,
        shoe: 1,
    };
    let h = hand(8, 21); // tens
    let advice = deviations::recommend(&h, rank(6), 31, r, count);
    assert!(!deviations::indices_supported(r));
    assert_eq!(advice.play.unwrap().best, Action::Stand);
    assert!(advice.play.unwrap().explanation.contains("1 deck"));
    assert!(advice.change.is_none());
    assert_eq!(advice.integer_true_count, Some(16));
    assert_eq!(deviations::insurance(true, r, count), None);
}
#[test]
fn one_deck_rejects_tablemates_and_configuration_rejection_is_atomic() {
    let mut one = Engine::new(1, rules(Profile::SixH17)).unwrap();
    one.buy_in(100_000);
    let state = |e: &Engine| {
        (
            e.rules,
            e.bankroll,
            e.rng,
            e.shoe_number,
            e.phase,
            e.extra_seats,
            e.player_seat,
            e.position,
        )
    };
    let before = state(&one);
    assert!(!one.configure_seats(1, 0));
    assert_eq!(state(&one), before);
    let mut six = Engine::new(1, Rules::default()).unwrap();
    six.buy_in(100_000);
    six.configure_seats(2, 1);
    let before = state(&six);
    assert!(!six.configure(rules(Profile::SixH17)));
    assert_eq!(state(&six), before);
}
#[test]
fn chart_retains_single_deck_seven_pair_and_soft_ace_exceptions() {
    let r = rules(Profile::SixH17);
    assert_eq!(
        strategy_reference::entry(Category::Pair, 7, 10, r).expanded(),
        "R/S"
    );
    assert_eq!(
        strategy_reference::entry(Category::Pair, 8, 11, r).expanded(),
        "P"
    );
    assert_eq!(
        strategy_reference::entry(Category::Hard, 8, 5, r).expanded(),
        "D/H"
    );
    assert_eq!(
        strategy_reference::entry(Category::Soft, 18, 2, r).expanded(),
        "S"
    );
}

#[test]
fn grading_and_immutable_history_bind_the_actual_deck_count() {
    use stardust_blackjack::training::{Attempt, Choice, Mode, Model, Policy, Status};
    let mut model = Model::default();
    model.mode = Mode::Test;
    let a = Attempt {
        token: 1,
        round: 1,
        hand_index: 0,
        profile: Profile::SixH17,
        decks: 1,
        hand: hand(0, 4), // 2+6=8, double only on single deck
        dealer_up: rank(5),
        legal_mask: 31,
        choice: Choice::Play(Action::Double),
        policy: Policy::Basic,
        count: None,
        assisted: false,
        values: None,
    };
    let first = model.record(a);
    assert_eq!(first.status, Status::Recorded);
    let d = first.decision.unwrap();
    assert!(d.correct);
    assert_eq!(d.attempt.decks, 1);
    let mut metrics = stardust_blackjack::session_metrics::Metrics::default();
    assert!(metrics.record_card(d));
    assert_eq!(metrics.newest(0).unwrap().decks, 1);
    let six = model.record(Attempt {
        token: 2,
        decks: 6,
        ..a
    });
    assert!(!six.decision.unwrap().correct);
    assert_eq!(six.decision.unwrap().best, Choice::Play(Action::Hit));
    assert_eq!(
        model
            .record(Attempt {
                token: 3,
                decks: 2,
                ..a
            })
            .status,
        Status::Unavailable
    );
    let count = Count {
        running: 8,
        undealt: 26,
        decks: 1,
        observed: 20,
        shoe: 1,
    };
    let hilo = model.record(Attempt {
        token: 4,
        policy: Policy::HiLo,
        count: Some(count),
        ..a
    });
    assert!(hilo.decision.unwrap().correct);
    let insurance = model.record(Attempt {
        token: 5,
        policy: Policy::HiLo,
        count: Some(count),
        dealer_up: rank(11),
        legal_mask: 3,
        choice: Choice::Insurance(false),
        ..a
    });
    assert!(insurance.decision.unwrap().correct);
    assert!(
        insurance
            .decision
            .unwrap()
            .explanation
            .contains("Basic strategy")
    );
    let wrong_count = model.record(Attempt {
        token: 6,
        decks: 6,
        policy: Policy::HiLo,
        count: Some(count),
        ..a
    });
    assert_eq!(wrong_count.status, Status::Unavailable);
}

#[test]
fn private_checkpoint_rejects_prior_history_schema_without_mutating_candidate() {
    use stardust_blackjack::{app::App, persistence, resume_private as codec};
    let a = Box::new(App::new(1));
    let mut packet = vec![0; codec::MAX_BYTES];
    let length = codec::capture_private(&a, &mut packet, 1, true).unwrap();
    packet.truncate(length);
    packet[8..12].copy_from_slice(&0x000a_0001u32.to_le_bytes());
    let checksum = persistence::crc32(&packet[..44]);
    packet[44..48].copy_from_slice(&checksum.to_le_bytes());
    let before = packet.clone();
    let mut candidate = Box::new(App::EMPTY);
    assert_eq!(
        codec::restore_candidate(&mut candidate, &packet, 0, true),
        Err(codec::Error::Schema)
    );
    assert_eq!(packet, before);
    assert_eq!(candidate.game.shoe_number, 0);
}

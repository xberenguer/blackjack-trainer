//! Actual buttons and clocks: split draws must be legible before another hand
//! accepts input. No forged cards, money, engine phases or hidden-card inputs.
use crate::{
    app::App,
    engine::{Action, Engine, Phase},
    round::{RoundCanvas, RoundRenderer},
    training::Mode,
};
use std::{boxed::Box, format, string::String, vec, vec::Vec};

struct Flow {
    app: Box<App>,
    now: u32,
    renderer: RoundRenderer,
    frame: Box<RoundCanvas>,
}
impl Flow {
    fn new(seed: u64, round: bool, fast: bool) -> Self {
        let mut app = Box::new(if round {
            App::new_waveshare175c(seed)
        } else {
            App::new_sticks3(seed)
        });
        app.fast_mode = fast;
        Self {
            app,
            now: 0,
            renderer: RoundRenderer::new(),
            frame: Box::new(RoundCanvas::EMPTY),
        }
    }
    fn render(&mut self) {
        self.app.render();
        self.renderer.render(&self.app, &mut self.frame);
        assert!(self.app.game.invariant());
    }
    fn buttons(&mut self, mask: u8, dt: u32) {
        self.now += dt;
        self.app.buttons([mask & 1 != 0, mask & 2 != 0], self.now);
        self.render();
    }
    fn tap(&mut self, mask: u8) {
        self.buttons(mask, 1);
        self.buttons(0, 1);
    }
    fn hold(&mut self, mask: u8) {
        self.buttons(mask, 1);
        self.buttons(mask, 850);
        self.buttons(0, 1);
    }
    fn tick(&mut self, dt: u32) {
        self.now += dt;
        self.app.tick(self.now);
        self.render();
    }
    fn quiet(&mut self) {
        for _ in 0..500 {
            if !self.app.is_busy() {
                return;
            }
            self.tick(25);
        }
        panic!("automatic play did not finish");
    }
    fn start(&mut self) {
        self.tap(1);
        self.tap(1);
        self.quiet();
        if self.app.game.phase == Phase::Insurance {
            self.tap(1);
            self.quiet();
        }
    }
    fn action(&mut self, label: &str) -> Vec<usize> {
        let before = self.positions();
        self.hold(2);
        assert_eq!(self.app.view_name(), "Menu");
        for _ in 0..30 {
            if self.app.menu_item() == label {
                self.tap(1);
                return self.new_faces(&before);
            }
            self.tap(2);
        }
        panic!("missing {label}");
    }
    fn positions(&self) -> Vec<u16> {
        self.app.game.hands[..self.app.game.hand_count]
            .iter()
            .flat_map(|h| h.positions().iter().copied())
            .collect()
    }
    fn new_faces(&self, before: &[u16]) -> Vec<usize> {
        self.app.game.hands[..self.app.game.hand_count]
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                h.positions()
                    .iter()
                    .any(|p| !before.contains(p))
                    .then_some(i)
            })
            .collect()
    }
    fn reveal(&mut self, indices: &[usize]) {
        let delay = if self.app.training.mode == Mode::Guide { 2000 } else if self.app.fast_mode { 900 } else { 1200 };
        let state = engine_key(&self.app.game);
        let observed = self.app.tracker.observed_count();
        for (at, &index) in indices.iter().enumerate() {
            assert!(self.app.is_busy());
            assert_eq!(self.app.round_face_reveal().unwrap().hand_index as usize, index);
            assert_eq!(self.renderer.info.seat_cards, 0,
                "your split draw remains on the normal table, not a duplicate tablemate strip");
            assert!(!self.renderer.info.count_visible);
            assert!(!self.renderer.info.guide,
                "advice for an already-advanced future hand must wait for its turn");
            assert_eq!(
                self.renderer.info.player_cards as usize,
                self.app.game.hands[index].count(),
                "the queued hand needs full-size central cards"
            );
            assert!(
                self.renderer.info.hidden_hole,
                "dealer hole waits for all player reveals"
            );
            self.tick(delay - 1);
            assert!(self.app.is_busy());
            assert_eq!(self.app.round_face_reveal().unwrap().hand_index as usize, index,
                "the same hand must remain visible for the complete reveal delay");
            assert_eq!(
                self.renderer.info.player_cards as usize,
                self.app.game.hands[index].count()
            );
            assert_eq!(
                engine_key(&self.app.game),
                state,
                "a reveal cannot draw, settle, spend or change RNG"
            );
            assert_eq!(
                self.app.tracker.observed_count(),
                observed,
                "count stays deferred until all queued faces were shown"
            );
            self.tick(1);
            if at + 1 < indices.len() {
                assert_eq!(self.app.tracker.observed_count(), observed);
            }
        }
        assert_eq!(engine_key(&self.app.game), state);
        assert_eq!(
            self.renderer.info.seat_cards, 0,
            "all player reveal frames finished"
        );
        let observed = self.app.tracker.observed_count();
        for _ in 0..4 {
            self.render();
        }
        assert_eq!(
            self.app.tracker.observed_count(),
            observed,
            "redrawing must not count cards twice"
        );
        let mut exposed = crate::counting::Tracker::default();
        exposed.ensure_shoe(self.app.game.rules.decks, self.app.game.shoe_number);
        self.app.game.observe_exposed(&mut exposed);
        assert_eq!(self.app.tracker.observed_count(), exposed.observed_count());
        assert_eq!(self.app.tracker.running_count(), exposed.running_count());
    }
}
fn engine_key(e: &Engine) -> String {
    format!(
        "{:?}",
        (
            e.phase,
            e.rng,
            e.position,
            e.bankroll,
            e.round_stake,
            e.round_return,
            e.round_net,
            e.rounds,
            e.active,
            e.hand_count,
            e.shoe_number,
            e.hands[..e.hand_count]
                .iter()
                .map(|h| (
                    h.total(),
                    h.count(),
                    h.done,
                    h.doubled,
                    h.bet,
                    h.returned,
                    h.positions().to_vec()
                ))
                .collect::<Vec<_>>()
        )
    )
}
fn run(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn split_and_both_doubles_show_each_new_face_before_the_next_turn_or_dealer() {
    run(|| {
        for round in [false, true] {
            for fast in [false, true] {
                let mut f = Flow::new(10, round, fast);
                f.start();
                assert_eq!(f.action("SPLIT"), vec![0]);
                f.reveal(&[0]);
                assert_eq!(f.app.game.active, 0);
                assert_eq!(f.action("DOUBLE"), vec![0, 1]);
                assert_eq!(f.app.game.active, 1);
                assert!(f.app.game.hands[0].doubled);
                f.reveal(&[0, 1]);
                assert!(!f.app.is_busy());
                assert_eq!(f.action("DOUBLE"), vec![1]);
                assert!(f.app.game.hands[1].doubled);
                f.reveal(&[1]);
                let mut expected = f.app.game.clone();
                while expected.phase == Phase::Dealer {
                    assert!(expected.dealer_step());
                }
                f.quiet();
                assert_eq!(engine_key(&f.app.game), engine_key(&expected));
                assert_eq!(f.app.result_hand, 1,
                    "the last played hand remains visible through dealer and settlement");
                assert_eq!(f.app.session_analysis.summary().rounds, 1);
                assert_eq!(
                    f.app.session_analysis.summary().net,
                    i128::from(f.app.game.round_net)
                );
            }
        }
    });
}

#[test]
fn hit_and_stand_handoffs_keep_the_last_hand_and_never_flash_the_old_first_hand() {
    run(|| {
        for round in [false, true] {
            for fast in [false, true] {
                for hit in [false, true] {
                    let mut f = Flow::new(10, round, fast);
                    f.start();
                    f.action("SPLIT");
                    f.reveal(&[0]);
                    let before = f.positions();
                    f.tap(if hit { 2 } else { 1 });
                    let faces = f.new_faces(&before);
                    assert_eq!(faces, if hit { vec![0, 1] } else { vec![1] });
                    f.reveal(&faces);
                    assert_eq!(f.app.game.active, 1);
                    let before = f.positions();
                    f.tap(if hit { 2 } else { 1 });
                    let faces = f.new_faces(&before);
                    if hit { f.reveal(&faces); }
                    assert_eq!(f.app.result_hand, 1);
                    while f.app.is_busy() {
                        f.tick(25);
                        assert_eq!(f.app.result_hand, 1);
                    }
                    assert_eq!(f.app.game.phase, Phase::Result);
                    assert_eq!(f.app.result_hand, 1);
                    let state = engine_key(&f.app.game);
                    f.tap(2);
                    assert_eq!(f.app.result_hand, 0, "GREY still reviews the other hand");
                    assert_eq!(engine_key(&f.app.game), state);
                    assert_eq!(f.app.session_analysis.summary().rounds, 1);
                }
            }
        }
    });
}

#[test]
fn split_aces_and_automatic_twenty_one_keep_both_hands_visible_for_the_full_dwell() {
    run(|| {
        for round in [false, true] {
            for fast in [false, true] {
                for seed in [591, 37] {
                    let mut f = Flow::new(seed, round, fast);
                    f.start();
                    assert_eq!(f.action("SPLIT"), vec![0, 1]);
                    assert!(f.app.game.hands[0].done);
                    if seed == 591 {
                        assert!(
                            f.app.game.hands[..2]
                                .iter()
                                .all(|h| h.split_aces && h.done && h.count() == 2)
                        );
                    } else {
                        assert_eq!(f.app.game.hands[0].total(), 21);
                        assert_eq!(f.app.game.active, 1);
                    }
                    f.reveal(&[0, 1]);
                    assert!(f.app.game.invariant());
                }
            }
        }
    });
}

#[test]
fn resplits_and_final_hand_review_preserve_all_four_hands_and_one_settlement() {
    run(|| {
        for round in [false, true] {
            let mut f = Flow::new(461, round, true);
            f.start();
            for expected in 2..=4 {
                let faces = f.action("SPLIT");
                assert_eq!(f.app.game.hand_count, expected);
                f.reveal(&faces);
            }
            for _ in 0..8 {
                if f.app.game.phase != Phase::Player {
                    break;
                }
                let before = f.positions();
                f.tap(1);
                let faces = f.new_faces(&before);
                if !faces.is_empty() {
                    f.reveal(&faces)
                }
            }
            f.quiet();
            assert_eq!(f.app.game.phase, Phase::Result);
            assert_eq!(f.app.game.hand_count, 4);
            let state = engine_key(&f.app.game);
            let first = f.app.frame.pixels.to_vec();
            for _ in 0..4 {
                f.tap(2);
                assert_eq!(engine_key(&f.app.game), state);
            }
            assert_eq!(f.app.frame.pixels.as_slice(), first.as_slice());
            assert_eq!(f.app.session_analysis.summary().rounds, 1);
        }
    });
}

#[test]
fn rapid_taps_and_held_release_tails_never_act_on_the_next_split_hand() {
    run(|| {
        for round in [false, true] {
            for mask in [1, 2, 3] {
                let mut f = Flow::new(10, round, true);
                f.start();
                f.action("SPLIT");
                let state = engine_key(&f.app.game);
                f.buttons(mask, 800);
                f.buttons(0, 150);
                assert_eq!(
                    engine_key(&f.app.game),
                    state,
                    "release crossing the reveal boundary must be consumed"
                );
                assert!(!f.app.is_busy());
                assert_eq!(f.app.training.mode, Mode::Off);
                // A fresh button press after neutral still performs its ordinary action.
                f.tap(2);
                assert!(f.app.game.position > 6);

                let mut f = Flow::new(10, round, true);
                f.start();
                f.action("SPLIT");
                f.reveal(&[0]);
                f.action("DOUBLE");
                let state = engine_key(&f.app.game);
                f.buttons(mask, 400);
                f.buttons(mask, 500);
                f.buttons(mask, 900);
                f.buttons(0, 1);
                assert_eq!(
                    engine_key(&f.app.game),
                    state,
                    "held gestures from the old hand cannot leak into the next turn"
                );
                assert_eq!(f.app.training.mode, Mode::Off);
                assert_eq!(f.app.view_name(), "Table");
            }
        }
    });
}

#[test]
fn hold_menu_can_pause_a_split_reveal_and_unsplit_dealer_pace_is_unchanged() {
    run(|| {
        for round in [false, true] {
            for fast in [false, true] {
                let mut f = Flow::new(10, round, fast);
                f.start();
                f.action("SPLIT");
                let state = engine_key(&f.app.game);
                f.hold(2);
                assert_eq!(f.app.view_name(), "Menu");
                f.tick(5000);
                assert_eq!(engine_key(&f.app.game), state);
                assert_eq!(f.app.menu_item(), "Back to game");
                f.tap(1);
                f.reveal(&[0]);

                let mut f = Flow::new(2, round, fast);
                f.start();
                f.action("DOUBLE");
                assert_eq!(f.app.game.hand_count, 1);
                assert_eq!(f.renderer.info.seat_cards, 0);
                assert_eq!(f.app.game.phase, Phase::Dealer);
                let state = engine_key(&f.app.game);
                let delay = if fast { 325 } else { 650 };
                f.tick(delay - 1);
                assert_eq!(engine_key(&f.app.game), state);
                f.tick(1);
                assert_ne!(
                    engine_key(&f.app.game),
                    state,
                    "ordinary dealer steps retain their original speed"
                );

                let mut f = Flow::new(44, round, fast);
                f.start();
                assert_eq!(f.app.game.phase, Phase::Result);
                assert!(f.app.game.dealer.natural());
                assert!(!f.app.game.legal(Action::Split));
                assert_eq!(f.app.game.rounds, 1);
                assert_eq!(f.renderer.info.seat_cards, 0);
            }
        }
    });
}

#[test]
fn guide_split_reveals_are_readable_without_altering_turns_counts_or_input_tails() {
    run(|| {
        for round in [false, true] {
            for fast in [false, true] {
                for seed in [10, 591, 37, 461] {
                    let mut f = Flow::new(seed, round, fast);
                    f.app.training.mode = Mode::Guide;
                    f.start();
                    let faces = f.action("SPLIT");
                    f.reveal(&faces);
                    if seed == 10 {
                        let faces = f.action("DOUBLE");
                        assert_eq!(faces, vec![0, 1]);
                        f.reveal(&faces);
                        assert!(f.renderer.info.guide);
                    } else if seed == 461 {
                        for count in 3..=4 {
                            let faces = f.action("SPLIT");
                            assert_eq!(f.app.game.hand_count, count);
                            f.reveal(&faces);
                        }
                    }
                    assert_eq!(f.app.training.mode, Mode::Guide);
                }
                let mut f = Flow::new(10, round, fast);
                f.app.training.mode = Mode::Guide;
                f.start();
                f.action("SPLIT");
                f.reveal(&[0]);
                let before = f.positions();
                f.tap(2);
                let faces = f.new_faces(&before);
                assert_eq!(faces, vec![0, 1]);
                f.reveal(&faces);
                assert!(f.renderer.info.guide);

                let mut f = Flow::new(10, round, fast);
                f.app.training.mode = Mode::Guide;
                f.start();
                f.action("SPLIT");
                let state = engine_key(&f.app.game);
                f.buttons(1, 1900);
                assert!(f.app.is_busy());
                f.buttons(0, 150);
                assert!(!f.app.is_busy());
                assert_eq!(engine_key(&f.app.game), state,
                    "the release crossing the two-second reveal must not Stand");
                assert_eq!(f.app.training.mode, Mode::Guide);
            }
        }
    });
}

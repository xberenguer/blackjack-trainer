//! Real public-engine action sequences. No forged hands or hidden-card input.
use stardust_blackjack::{
    cards::Outcome,
    engine::{Action, Engine, Phase},
    rules::{Profile, Rules},
};

pub fn initial(seed: u64, profile: Profile, bank: i64) -> Engine {
    let mut e = Engine::new(seed, Rules::for_profile(profile)).unwrap();
    assert!(e.buy_in(bank));
    assert!(e.set_bet(500));
    assert!(e.cut(156));
    assert!(e.deal());
    e
}
pub fn finish(e: &mut Engine) {
    for _ in 0..100 {
        match e.phase {
            Phase::Insurance => assert!(e.insure(false)),
            Phase::Player => assert!(e.act(Action::Stand)),
            Phase::Dealer => assert!(e.dealer_step()),
            Phase::Result => {
                assert!(e.invariant());
                return;
            }
            p => panic!("Unexpected phase {p:?}"),
        }
    }
    panic!("Round did not terminate")
}
pub fn four_hand_round(seed: u64) -> Option<Engine> {
    let mut e = four_hand_pending(seed)?;
    finish(&mut e);
    let hands = &e.hands[..e.hand_count];
    if e.phase == Phase::Result
        && e.hand_count == 4
        && hands.iter().any(|h| h.doubled)
        && hands.iter().any(|h| h.outcome == Outcome::Win)
        && hands.iter().any(|h| h.outcome == Outcome::Push)
        && hands
            .iter()
            .any(|h| matches!(h.outcome, Outcome::Loss | Outcome::Bust))
    {
        Some(e)
    } else {
        None
    }
}
pub fn four_hand_pending(seed: u64) -> Option<Engine> {
    let mut e = initial(seed, Profile::SixH17, 100_000);
    if e.phase != Phase::Insurance || e.hands[0].cards()[0].value() != e.hands[0].cards()[1].value()
    {
        return None;
    }
    if !e.insure(true) || e.phase == Phase::Result {
        return None;
    }
    for _ in 0..60 {
        match e.phase {
            Phase::Player => {
                let action = if e.legal(Action::Split) && e.hand_count < 4 {
                    Action::Split
                } else if e.hand_count == 4
                    && !e.hands.iter().any(|h| h.doubled)
                    && e.legal(Action::Double)
                {
                    Action::Double
                } else {
                    Action::Stand
                };
                assert!(e.act(action));
            }
            Phase::Dealer => return Some(e),
            Phase::Result => break,
            _ => return None,
        }
        assert!(e.invariant());
    }
    None
}

pub fn result_app(round: bool) -> stardust_blackjack::app::App {
    use stardust_blackjack::{
        app::App,
        controls::{Event, Key},
    };
    let blue = Event::Tap(Key::Blue);
    let mut app = if round {
        App::new_waveshare175c(7)
    } else {
        App::new_sticks3(7)
    };
    app.event(blue);
    app.event(blue);
    for n in 1..=5 {
        app.tick(n * 200);
    }
    assert!(!app.is_busy());
    assert_eq!(app.game.rounds, 0);
    // Load a genuine public-engine fixture just before dealer settlement.
    // App then performs dealer_step, result recording and review transition.
    app.game = four_hand_pending(30).unwrap();
    for n in 2..=5 {
        app.tick(n * 1000);
    }
    assert_eq!(app.game.phase, Phase::Result);
    assert!(!app.is_busy());
    assert_eq!(app.session_analysis.summary().net, -1250);
    app.render();
    app
}

pub fn single_double_app(round: bool) -> stardust_blackjack::app::App {
    use stardust_blackjack::{
        app::App,
        controls::{Event, Key},
    };
    let blue = Event::Tap(Key::Blue);
    let mut app = if round {
        App::new_waveshare175c(7)
    } else {
        App::new_sticks3(7)
    };
    app.event(blue);
    app.event(blue);
    for n in 1..=5 {
        app.tick(n * 200);
    }
    assert!(app.game.legal(Action::Double));
    app.event(Event::Hold(Key::Grey));
    assert_eq!(app.menu_item(), "DOUBLE");
    app.event(blue);
    for n in 2..=6 {
        app.tick(n * 1000);
    }
    assert_eq!(app.game.phase, Phase::Result);
    assert!(!app.is_busy());
    assert_eq!(app.game.hand_count, 1);
    assert_eq!(app.game.hands[0].count(), 3);
    assert_eq!(app.game.hands[0].bet, 1000);
    assert_eq!(app.game.round_stake, 1000);
    assert_eq!(
        app.session_analysis.summary().net,
        app.game.round_net as i128
    );
    app.render();
    app
}

#[test]
fn single_double_app_still_has_one_result_and_grey_opens_bet() {
    use stardust_blackjack::controls::{Event, Key};
    let mut app = single_double_app(false);
    assert_eq!(app.session_analysis.summary().rounds, 1);
    assert_eq!(app.session_analysis.summary().total_staked, 1000);
    app.event(Event::Tap(Key::Grey));
    assert_eq!(app.view_name(), "Wager");
}

#[cfg(test)]
fn find(mut predicate: impl FnMut(&Engine) -> bool, profile: Profile) -> Engine {
    for seed in 1..10000 {
        let e = initial(seed, profile, 100_000);
        if predicate(&e) {
            return e;
        }
    }
    panic!("No native fixture in bounded seed set")
}

#[test]
fn doubling_is_one_extra_card_and_two_stakes_on_one_hand() {
    let mut e = find(
        |e| e.phase == Phase::Player && e.legal(Action::Double),
        Profile::SixH17,
    );
    let before = e.bankroll;
    let position = e.position;
    assert_eq!(e.hands[0].count(), 2);
    assert_eq!(e.hand_count, 1);
    assert!(e.act(Action::Double));
    assert_eq!(e.hand_count, 1);
    assert_eq!(e.hands[0].count(), 3);
    assert_eq!(e.position, position + 1);
    assert_eq!(e.hands[0].bet, 1000);
    assert_eq!(e.round_stake, 1000);
    assert!(e.hands[0].done && e.hands[0].doubled);
    assert!(!e.legal(Action::Hit));
    assert!(!e.legal(Action::Double));
    // A bust can settle immediately; otherwise only the added $5 is removed now.
    if e.phase != Phase::Result {
        assert_eq!(e.bankroll, before - 500);
    }
    finish(&mut e);
    assert_eq!(e.round_return, e.hands[0].returned);
    assert_eq!(e.round_net, e.hands[0].returned - 1000);
    assert_eq!(e.bankroll, 100_000 + e.round_net);
}

#[test]
fn four_real_split_hands_double_insurance_and_mixed_outcomes_sum_exactly() {
    let e = four_hand_round(30).expect("preserved real shuffled fixture");
    assert_eq!(e.dealer.total(), 20);
    assert_eq!(e.hands.map(|h| h.total()), [13, 21, 27, 20]);
    assert_eq!(
        e.hands.map(|h| h.outcome),
        [Outcome::Loss, Outcome::Win, Outcome::Bust, Outcome::Push]
    );
    assert_eq!(e.hands.map(|h| h.bet), [500, 500, 1000, 500]);
    assert_eq!(e.hands.map(|h| h.returned), [0, 1000, 0, 500]);
    assert_eq!(e.hands.map(|h| h.count()), [2, 2, 3, 2]);
    assert_eq!(e.hands.map(|h| h.doubled), [false, false, true, false]);
    assert!(e.hands.iter().all(|h| h.split && !h.natural()));
    assert_eq!(e.insurance, 250);
    assert!(e.insurance_resolved && e.insured);
    assert_eq!(
        (e.round_stake, e.round_return, e.round_net, e.bankroll),
        (2750, 1500, -1250, 98750)
    );
    assert_eq!(
        e.round_stake,
        e.hands.iter().map(|h| h.bet).sum::<i64>() + e.insurance
    );
    assert_eq!(
        e.round_return,
        e.hands.iter().map(|h| h.returned).sum::<i64>()
    );
    assert_eq!((e.rounds, e.wins, e.losses, e.pushes), (1, 0, 1, 0));
    assert_eq!(e.net(), -1250);
    let mut model = stardust_blackjack::session_analysis::Model::new(0);
    let evidence = stardust_blackjack::session_analysis::Round {
        id: 1,
        base_wager: 500,
        stake: e.round_stake,
        returned: e.round_return,
        bankroll: e.bankroll,
        deposits: e.deposits,
        cashouts: e.cashouts,
    };
    assert!(model.record(evidence));
    assert!(!model.record(evidence));
    let summary = model.summary();
    assert_eq!(
        (summary.rounds, summary.wins, summary.losses, summary.pushes),
        (1, 0, 1, 0)
    );
    assert_eq!((summary.net, summary.total_staked), (-1250, 2750));
    assert_eq!(model.newest(0).unwrap().ledger_net(), e.net() as i128);
}

#[test]
fn split_hands_complete_in_order_and_no_das_is_enforced() {
    for profile in [Profile::SixH17, Profile::SixNoDas] {
        let mut e = initial(30, profile, 100_000);
        assert!(e.insure(false));
        assert!(e.act(Action::Split));
        assert_eq!((e.hand_count, e.active), (2, 0));
        assert_eq!(
            e.hands[1].count(),
            1,
            "second hand waits for completion of first"
        );
        assert_eq!(e.legal(Action::Double), profile == Profile::SixH17);
        let first_position = e.hands[0].positions().to_vec();
        assert!(e.act(Action::Stand));
        assert_eq!(e.active, 1);
        assert_eq!(e.hands[1].count(), 2);
        assert_eq!(e.hands[0].positions(), first_position);
        finish(&mut e);
        assert_eq!(e.bankroll, 100_000 + e.round_net);
    }
}

#[test]
fn split_aces_receive_one_card_each_and_twenty_one_is_not_a_natural() {
    for seed in 1..10000 {
        let mut e = initial(seed, Profile::SixH17, 100_000);
        if e.phase == Phase::Insurance {
            assert!(e.insure(false));
        }
        if e.phase != Phase::Player || e.hands[0].cards().iter().any(|c| c.rank() != 14) {
            continue;
        }
        assert!(e.act(Action::Split));
        assert_eq!(e.hand_count, 2);
        assert!(
            e.hands[..2]
                .iter()
                .all(|h| h.count() == 2 && h.split_aces && h.done && !h.natural())
        );
        assert!(!e.legal(Action::Hit) && !e.legal(Action::Double) && !e.legal(Action::Split));
        finish(&mut e);
        if let Some(h) = e.hands[..2]
            .iter()
            .find(|h| h.total() == 21 && h.outcome == Outcome::Win)
        {
            assert_eq!(h.returned, 1000, "split ace21 pays1:1, not3:2");
            return;
        }
    }
    panic!("No split-ace21 native fixture")
}

#[test]
fn naturals_three_to_two_six_to_five_and_natural_push_are_exact() {
    for (profile, returned) in [(Profile::SixH17, 1250), (Profile::SixSixFive, 1100)] {
        let mut e = find(
            |e| e.phase == Phase::Result && e.hands[0].outcome == Outcome::Blackjack,
            profile,
        );
        assert_eq!(e.hands[0].returned, returned);
        assert_eq!(e.round_net, returned - 500);
        assert_eq!(e.bankroll, 100_000 + returned - 500);
        finish(&mut e);
    }
    let mut e = find(
        |e| e.phase == Phase::Insurance && e.hands[0].natural() && e.dealer.natural(),
        Profile::SixH17,
    );
    assert!(e.insure(false));
    assert_eq!(e.hands[0].outcome, Outcome::Push);
    assert_eq!(
        (e.round_stake, e.round_return, e.round_net, e.bankroll),
        (500, 500, 0, 100_000)
    );
}

#[test]
fn insurance_is_a_separate_half_bet_paying_two_to_one_and_settles_once() {
    let mut e = find(
        |e| e.phase == Phase::Insurance && !e.hands[0].natural() && e.dealer.natural(),
        Profile::SixH17,
    );
    assert!(e.insure(true));
    assert_eq!(e.phase, Phase::Result);
    assert_eq!(
        (
            e.insurance,
            e.round_stake,
            e.round_return,
            e.round_net,
            e.bankroll
        ),
        (250, 750, 750, 0, 100_000)
    );
    assert_eq!(e.hands[0].returned, 0);
    assert_eq!(e.hands[0].outcome, Outcome::Loss);
    assert!(!e.insure(true));
    assert!(!e.dealer_step());
    assert_eq!(e.bankroll, 100_000);
    let mut natural = find(
        |e| e.phase == Phase::Insurance && e.hands[0].natural() && !e.dealer.natural(),
        Profile::SixH17,
    );
    assert!(natural.insure(true));
    assert_eq!(natural.phase, Phase::Result);
    assert_eq!(
        (natural.round_stake, natural.round_return, natural.round_net),
        (750, 1250, 500)
    );
}

#[test]
fn surrender_and_losing_insurance_are_settled_separately_after_peek() {
    let mut e = find(
        |e| e.phase == Phase::Insurance && !e.hands[0].natural() && !e.dealer.natural(),
        Profile::SixH17,
    );
    assert!(e.insure(true));
    assert!(e.legal(Action::Surrender));
    assert!(e.act(Action::Surrender));
    assert_eq!(e.phase, Phase::Result);
    assert_eq!(e.hands[0].outcome, Outcome::Surrender);
    assert_eq!(
        (e.round_stake, e.round_return, e.round_net, e.bankroll),
        (750, 250, -500, 99500)
    );
    let mut no_ls = find(|e| e.phase == Phase::Player, Profile::SixNoSurrender);
    assert!(!no_ls.legal(Action::Surrender));
    assert!(!no_ls.act(Action::Surrender));
    finish(&mut no_ls);
}

#[test]
fn unaffordable_double_split_and_insurance_never_remove_extra_chips() {
    let mut e = (1..10000)
        .find_map(|seed| {
            let e = initial(seed, Profile::SixH17, 500);
            (e.phase == Phase::Player).then_some(e)
        })
        .unwrap();
    assert!(!e.legal(Action::Double));
    assert!(!e.act(Action::Double));
    assert_eq!(e.round_stake, 500);
    let mut pair = initial(30, Profile::SixH17, 500);
    assert_eq!(pair.phase, Phase::Insurance);
    assert!(!pair.insure(true));
    assert_eq!(pair.bankroll, 0);
    assert!(pair.insure(false));
    assert!(!pair.legal(Action::Split));
    assert!(!pair.act(Action::Split));
    finish(&mut pair);
    assert_eq!(pair.bankroll, pair.round_return);
}

#[test]
fn grey_reviews_each_real_hand_without_changing_money_and_blue_deals_directly() {
    use stardust_blackjack::{
        canvas::Canvas,
        controls::{Event, Key},
        counting::Tracker,
        render::Renderer,
        table::{self, Options},
    };
    let mut app = result_app(false);
    let before = app.session_analysis.summary();
    let first = app.frame.pixels.to_vec();
    let mut frames = Vec::new();
    for hand in 0..4 {
        assert_eq!(app.view_name(), "Table");
        app.render();
        let mut expected = Canvas::default();
        let mut renderer = Renderer::default();
        renderer.set_appearance(app.compact_background, app.card_back);
        table::draw(
            &mut expected,
            &mut renderer,
            &app.game,
            &mut Tracker::default(),
            Options {
                result_hand: hand,
                policy: app.policy,
                ..Options::default()
            },
        );
        assert!(app.frame.pixels == expected.pixels, "selected hand {hand}");
        assert_eq!(
            app.game.hands[hand].returned - app.game.hands[hand].bet,
            [-500, 500, -1000, 0][hand]
        );
        assert_eq!(app.game.bankroll, 98750);
        assert_eq!(app.game.round_net, -1250);
        assert_eq!(app.session_analysis.summary(), before);
        frames.push(app.frame.pixels.to_vec());
        app.event(Event::Tap(Key::Grey));
    }
    app.render();
    assert!(app.frame.pixels.as_slice() == first);
    for i in 0..4 {
        for j in i + 1..4 {
            assert!(frames[i] != frames[j]);
        }
    }
    let rounds = app.game.rounds;
    app.event(Event::Tap(Key::Blue));
    assert_eq!(app.game.rounds, rounds, "next hand is not yet settled");
    assert!(!matches!(app.game.phase, Phase::Result));
    assert!(
        app.is_busy(),
        "Blue starts the next real deal without an extra acknowledgement"
    );
    assert_eq!(app.session_analysis.summary(), before);
}

#[test]
fn actual_cut_markers_and_shoe_boundary_hold_until_round_finishes() {
    for decks in [1, 6, 8] {
        let rules = Rules::default().with_decks(decks).unwrap();
        assert_eq!(rules.penetration, 75);
        assert_eq!(
            rules.cut_marker(),
            match decks {
                1 => 20,
                6 => 234,
                _ => 312,
            }
        );
        let mut e = Engine::new(73, rules).unwrap();
        assert!(e.buy_in(1_000_000));
        assert!(e.set_bet(500));
        assert!(e.cut(rules.player_cut_position(8)));
        let shoe = e.shoe_number;
        while !e.needs_shuffle() {
            assert!(e.deal());
            finish(&mut e);
            assert_eq!(e.shoe_number, shoe);
        }
        assert!(e.position >= rules.cut_marker());
        assert_eq!(e.emergency_shuffles, 0);
        assert!(!e.deal());
        assert!(e.shuffle());
        assert_eq!(e.shoe_number, shoe + 1);
    }
}

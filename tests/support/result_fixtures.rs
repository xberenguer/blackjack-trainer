//! Genuine public-engine results for renderer checks and native before/after captures.
use stardust_blackjack::{
    cards::Outcome,
    engine::{Action, Engine, Phase},
    rules::{Profile, Rules},
};
pub struct Case {
    pub name: &'static str,
    pub game: Engine,
    pub stick_main: &'static str,
    pub round_main: &'static str,
    pub stick_detail: Option<&'static str>,
    pub round_detail: Option<&'static str>,
}
fn initial(seed: u64, profile: Profile) -> Engine {
    let mut e = Engine::new(seed, Rules::for_profile(profile)).unwrap();
    assert!(e.buy_in(100_000));
    assert!(e.set_bet(500));
    assert!(e.cut(156));
    assert!(e.deal());
    e
}
fn finish(e: &mut Engine) {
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
    panic!("Unsettled fixture")
}
fn find(profile: Profile, mut play: impl FnMut(&mut Engine) -> bool) -> Engine {
    for seed in 1..10000 {
        let mut e = initial(seed, profile);
        if play(&mut e) {
            assert_eq!(e.phase, Phase::Result);
            assert!(e.invariant());
            return e;
        }
    }
    panic!("Missing public-engine fixture")
}
pub fn cases() -> Vec<Case> {
    let win = find(Profile::SixH17, |e| {
        finish(e);
        e.hands[0].outcome == Outcome::Win
    });
    let loss = find(Profile::SixH17, |e| {
        finish(e);
        e.hands[0].outcome == Outcome::Loss
    });
    let double = find(Profile::SixH17, |e| {
        if e.phase != Phase::Player || !e.act(Action::Double) {
            return false;
        }
        finish(e);
        e.hands[0].outcome == Outcome::Win
    });
    let natural = find(Profile::SixH17, |e| {
        finish(e);
        e.hands[0].outcome == Outcome::Blackjack
    });
    let sixfive = find(Profile::SixSixFive, |e| {
        finish(e);
        e.hands[0].outcome == Outcome::Blackjack
    });
    let push = find(Profile::SixH17, |e| {
        finish(e);
        e.hands[0].outcome == Outcome::Push
    });
    let surrender = find(Profile::SixH17, |e| {
        e.phase == Phase::Player && e.act(Action::Surrender)
    });
    let insured_bj = find(Profile::SixH17, |e| {
        e.phase == Phase::Insurance && e.dealer.natural() && !e.hands[0].natural() && e.insure(true)
    });
    let insured_natural = find(Profile::SixH17, |e| {
        e.phase == Phase::Insurance && !e.dealer.natural() && e.hands[0].natural() && e.insure(true)
    });
    let insured_push = find(Profile::SixH17, |e| {
        e.phase == Phase::Insurance && e.dealer.natural() && e.hands[0].natural() && e.insure(true)
    });
    let insured_surrender = find(Profile::SixH17, |e| {
        e.phase == Phase::Insurance
            && !e.dealer.natural()
            && !e.hands[0].natural()
            && e.insure(true)
            && e.act(Action::Surrender)
    });
    let mut split = initial(30, Profile::SixH17);
    assert!(split.insure(true));
    for _ in 0..60 {
        if split.phase == Phase::Result {
            break;
        }
        if split.phase == Phase::Dealer {
            assert!(split.dealer_step());
            continue;
        }
        assert_eq!(split.phase, Phase::Player);
        let action = if split.legal(Action::Split) && split.hand_count < 4 {
            Action::Split
        } else if split.hand_count == 4
            && !split.hands.iter().any(|h| h.doubled)
            && split.legal(Action::Double)
        {
            Action::Double
        } else {
            Action::Stand
        };
        assert!(split.act(action));
    }
    assert_eq!(split.phase, Phase::Result);
    assert_eq!(split.hand_count, 4);
    assert_eq!(split.round_net, -1250);
    assert_eq!(split.hands[1].returned - split.hands[1].bet, 500);
    assert!(split.invariant());
    vec![
        Case {
            name: "win",
            game: win,
            stick_main: "WIN +$5",
            round_main: "WIN  +$5",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "loss",
            game: loss,
            stick_main: "LOSE -$5",
            round_main: "LOSE  -$5",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "double",
            game: double,
            stick_main: "WIN +$10",
            round_main: "WIN  +$10",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "blackjack-3-2",
            game: natural,
            stick_main: "BJ 3:2 +$7.50",
            round_main: "BLACKJACK  +$7.50",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "blackjack-6-5",
            game: sixfive,
            stick_main: "BJ 6:5 +$6",
            round_main: "BLACKJACK  +$6",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "push",
            game: push,
            stick_main: "PUSH $0",
            round_main: "PUSH  $0",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "surrender",
            game: surrender,
            stick_main: "SURR -$2.50",
            round_main: "SURRENDER  -$2.50",
            stick_detail: None,
            round_detail: None,
        },
        Case {
            name: "insured-dealer-blackjack",
            game: insured_bj,
            stick_main: "NET $0",
            round_main: "NET  $0",
            stick_detail: Some("LOSE / INS +$5"),
            round_detail: Some("LOSE / INS +$5"),
        },
        Case {
            name: "insured-natural",
            game: insured_natural,
            stick_main: "NET +$5",
            round_main: "NET  +$5",
            stick_detail: Some("BJ 3:2 / INS -$2.50"),
            round_detail: Some("BLACKJACK / INS -$2.50"),
        },
        Case {
            name: "insured-natural-push",
            game: insured_push,
            stick_main: "NET +$5",
            round_main: "NET  +$5",
            stick_detail: Some("PUSH / INS +$5"),
            round_detail: Some("PUSH / INS +$5"),
        },
        Case {
            name: "insured-surrender",
            game: insured_surrender,
            stick_main: "NET -$5",
            round_main: "NET  -$5",
            stick_detail: Some("SURR / INS -$2.50"),
            round_detail: Some("SURRENDER / INS -$2.50"),
        },
        Case {
            name: "split-mixed",
            game: split,
            stick_main: "LOSE -$5",
            round_main: "HAND 1/4  LOSE  -$5",
            stick_detail: Some("ROUND -$12.50"),
            round_detail: Some("ROUND -$12.50 / INS -$2.50"),
        },
    ]
}

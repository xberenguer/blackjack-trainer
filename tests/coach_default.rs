use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    engine::Phase,
    training::{Choice, Mode},
};

#[test]
fn blue_accepts_best_action_and_grey_keeps_original_on_both_devices() {
    for make in [App::new_sticks3, App::new_waveshare175c] {
        for keep_original in [false, true] {
            let mut checked = false;
            for seed in 0..100 {
                let mut app = Box::new(make(seed));
                app.training.mode = Mode::Coach;
                app.training.pause_on_mistake = true;
                app.event(Event::Tap(Key::Blue));
                app.event(Event::Tap(Key::Blue));
                for t in 1..=5 {
                    app.tick(t * 200);
                }
                if app.game.phase != Phase::Player {
                    continue;
                }
                app.event(Event::Tap(Key::Blue));
                if app.view_name() != "CoachCheck" {
                    continue;
                }
                assert_eq!(app.focus(), 1, "Use best action starts selected");
                let first = *app.training.newest(0).unwrap();
                assert!(!first.correct);
                let chosen = if keep_original { first.attempt.choice } else { first.best };
                let mut expected = app.game.clone();
                match chosen {
                    Choice::Play(action) => assert!(expected.act(action)),
                    Choice::Insurance(yes) => assert!(expected.insure(yes)),
                }
                if keep_original {
                    app.event(Event::Tap(Key::Grey));
                    assert_eq!(app.focus(), 0);
                }
                app.event(Event::Tap(Key::Blue));
                assert_eq!(app.view_name(), "Table");
                assert_eq!(app.game.phase, expected.phase);
                assert_eq!(app.game.position, expected.position);
                assert_eq!(app.game.bankroll, expected.bankroll);
                assert_eq!(app.game.hands[0].cards(), expected.hands[0].cards());
                assert_eq!(app.game.hands[0].bet, expected.hands[0].bet);
                assert_eq!(app.training.history_count(), 1);
                assert_eq!(app.training.newest(0).unwrap().attempt.choice, first.attempt.choice);
                assert_eq!(app.training.stats().all.errors, 1);
                checked = true;
                break;
            }
            assert!(checked, "Find a real mistaken Stand to exercise Coach Check");
        }
    }
}

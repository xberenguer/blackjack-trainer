use stardust_blackjack::{app::App, controls::{Event,Key}, engine::Phase, training::{Mode,Policy}};
const B:Event=Event::Tap(Key::Blue);
const G:Event=Event::Tap(Key::Grey);
fn result(make:fn(u64)->App) -> Box<App> {
    for seed in 0..100 {
        let mut a=Box::new(make(seed));
        a.training.mode=Mode::Coach;
        a.training.pause_on_mistake=true;
        a.event(B);a.event(B);
        for t in 1..=120 {
            a.tick(t*200);
            if a.view_name()=="CoachCheck"
                || (!a.is_busy() && matches!(a.game.phase,Phase::Player|Phase::Insurance)) { a.event(B); }
            if a.game.phase==Phase::Result && !a.is_busy() {
                if a.training.history_count()>0 { return a; }
                break;
            }
        }
    }
    panic!("no settled Coach round with decisions");
}
#[test]
fn coach_result_waits_for_blue_and_review_preserves_the_recorded_decision_and_game() {
    for make in [App::new_sticks3,App::new_waveshare175c] {
        let mut a=result(make);
        assert_eq!(a.view_name(),"Table");
        let rng=a.game.rng;let pos=a.game.position;let bank=a.game.bankroll;
        let count=a.training.history_count();let first=*a.training.newest(0).unwrap();
        a.tick(100_000);a.render();
        assert_eq!(a.view_name(),"Table","Coach result must not flash away on a timer");
        a.event(B);assert_eq!(a.view_name(),"RoundReview");
        a.render();let pixels=a.frame.pixels;
        // Replay uses the attempt's rules/policy, not later table settings.
        a.game.rules=stardust_blackjack::rules::Rules::for_profile(stardust_blackjack::rules::Profile::SixS17);
        a.policy=Policy::HiLo;
        a.render();assert_eq!(pixels,a.frame.pixels);
        a.event(G);a.render();a.event(B);assert_eq!(a.view_name(),"Table");
        assert_eq!(a.game.rng,rng);assert_eq!(a.game.position,pos);assert_eq!(a.game.bankroll,bank);
        assert_eq!(a.training.history_count(),count);
        assert_eq!(a.training.newest(0).unwrap().attempt.token,first.attempt.token);
        assert_eq!(a.training.newest(0).unwrap().attempt.choice,first.attempt.choice);
        assert_eq!(a.training.newest(0).unwrap().best,first.best);
    }
}
#[test]
fn natural_without_player_decisions_has_no_empty_coach_review() {
    for seed in 1..300 {
        let mut a=Box::new(App::new_sticks3(seed));a.training.mode=Mode::Coach;
        a.event(B);a.event(B);
        for t in 1..=10 { a.tick(t*200); }
        if a.game.phase!=Phase::Result || a.is_busy() || a.training.history_count()!=0 { continue; }
        a.event(B);assert_ne!(a.view_name(),"RoundReview");return;
    }
    panic!("no natural fixture");
}

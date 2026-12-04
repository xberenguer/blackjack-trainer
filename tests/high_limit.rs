use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    engine::Phase,
    resume_private,
    rules::{Profile, Rules},
};
const NEXT: Event = Event::Tap(Key::Grey);
const SELECT: Event = Event::Tap(Key::Blue);
const BACK: Event = Event::Hold(Key::Grey);
fn choose(app: &mut App, label: &str) {
    for _ in 0..32 {
        if app.menu_item() == label {
            app.event(SELECT);
            return;
        }
        app.event(NEXT);
    }
    panic!(
        "missing {label} in {} at {}",
        app.view_name(),
        app.menu_item()
    );
}
fn focus(app: &mut App, index: usize) {
    for _ in 0..32 {
        if app.focus() == index {
            return;
        }
        app.event(NEXT);
    }
    panic!("missing focus {index} in {}", app.view_name());
}
fn menu(app: &mut App) {
    if app.view_name() == "Cut" {
        app.event(SELECT);
    }
    app.event(BACK);
    assert_eq!(app.view_name(), "Menu");
}
fn preset(app: &mut App, index: usize) {
    menu(app);
    choose(app, "Table");
    choose(app, "Table setup");
    assert_eq!(app.view_name(), "TableProfile");
    focus(app, 0);
    app.event(SELECT);
    assert_eq!(app.view_name(), "ProfilePreset");
    focus(app, index);
    app.event(SELECT);
}
fn apply(app: &mut App) {
    focus(app, 6);
    app.event(SELECT);
    assert_eq!(app.game.phase, Phase::Cut);
}
fn bankroll(app: &mut App) {
    menu(app);
    choose(app, "Session");
    choose(app, "Bankroll");
}
fn wager(app: &mut App, index: usize) {
    menu(app);
    choose(app, "Bet");
    focus(app, index);
    app.event(SELECT);
}

#[test]
fn high_limit_examples_are_pending_only_and_keep_existing_profiles_and_defaults() {
    for (index, profile) in [(5, Profile::SixH17), (6, Profile::SixS17)] {
        let mut app = Box::new(App::new_sticks3(7));
        assert_eq!(app.game.rules, Rules::default());
        assert_eq!(app.game.selected_bet, 500);
        app.event(SELECT);
        let before = (
            app.game.rules,
            app.game.bankroll,
            app.game.deposits,
            app.game.rounds,
            app.game.shoe_number,
            app.game.position,
        );
        preset(&mut app, index);
        assert_eq!(app.view_name(), "TableProfile");
        assert_eq!(
            (
                app.game.rules,
                app.game.bankroll,
                app.game.deposits,
                app.game.rounds,
                app.game.shoe_number,
                app.game.position
            ),
            before
        );
        apply(&mut app);
        let expected = Rules {
            minimum: 10_000,
            maximum: 1_000_000,
            ..Rules::for_profile(profile)
        };
        assert_eq!(app.game.rules, expected);
        assert_eq!(app.game.selected_bet, 10_000);
        assert_eq!(
            (app.game.bankroll, app.game.deposits, app.game.rounds),
            (before.1, before.2, before.3)
        );
        assert_eq!(app.save().rules(), expected);
        preset(&mut app, 7); // Return never changes the live setup.
        assert_eq!(app.game.rules, expected);
        apply(&mut app);
        assert_eq!(app.game.rules, expected);
    }
    let mut app = Box::new(App::new_sticks3(8));
    preset(&mut app, 1);
    apply(&mut app);
    assert_eq!(app.game.rules, Rules::for_profile(Profile::SixS17));
}

#[test]
fn quick_wagers_scale_to_the_minimum_custom_steps_match_and_maximum_clamps() {
    let mut app = Box::new(App::new_sticks3(7));
    for (index, expected) in [500, 1000, 2500, 10000].into_iter().enumerate() {
        wager(&mut app, index);
        assert_eq!(app.game.selected_bet, expected);
    }
    preset(&mut app, 5);
    apply(&mut app);
    for (index, expected) in [10_000, 20_000, 50_000, 200_000].into_iter().enumerate() {
        wager(&mut app, index);
        assert_eq!(app.game.selected_bet, expected);
    }
    wager(&mut app, 0);
    wager(&mut app, 4);
    assert_eq!(app.view_name(), "Amount");
    focus(&mut app, 2);
    app.event(SELECT); // $100 + five $100 units.
    focus(&mut app, 4);
    app.event(SELECT);
    assert_eq!(app.game.selected_bet, 60_000);
    wager(&mut app, 4);
    focus(&mut app, 3);
    app.event(SELECT);
    app.event(SELECT);
    focus(&mut app, 4);
    app.event(SELECT);
    assert_eq!(app.game.selected_bet, 10_000);
    let capped = Rules {
        minimum: 500_000,
        maximum: 1_000_000,
        ..app.game.rules
    };
    assert!(app.game.configure(capped));
    wager(&mut app, 3);
    assert_eq!(app.game.selected_bet, 1_000_000);
}

#[test]
fn larger_funding_uses_exact_deposit_ledger_and_keeps_back_identity() {
    let mut app = Box::new(App::new_sticks3(7));
    bankroll(&mut app);
    let before = (
        app.game.bankroll,
        app.game.deposits,
        app.game.round_stake,
        app.game.round_return,
        app.game.round_net,
        app.game.rounds,
    );
    choose(&mut app, "Add $10,000");
    choose(&mut app, "Add $100,000");
    assert_eq!(app.game.bankroll, before.0 + 11_000_000);
    assert_eq!(app.game.deposits, before.1 + 11_000_000);
    assert_eq!(
        (
            app.game.round_stake,
            app.game.round_return,
            app.game.round_net,
            app.game.rounds
        ),
        (before.2, before.3, before.4, before.5)
    );
    focus(&mut app, 2);
    assert_eq!(app.menu_item(), "Back");
    app.event(SELECT);
    assert_eq!(app.view_name(), "SessionMenu");
    assert_eq!(app.menu_item(), "Bankroll");
}

#[test]
fn funding_is_rejected_during_a_paid_round_and_at_the_bank_limit() {
    let mut app = Box::new(App::new_sticks3(7));
    app.event(SELECT);
    app.event(SELECT);
    for t in 1..=8 {
        app.tick(t * 200);
    }
    assert_eq!(app.game.phase, Phase::Player);
    bankroll(&mut app);
    let before = (
        app.game.bankroll,
        app.game.deposits,
        app.game.round_stake,
        app.game.rounds,
    );
    for label in ["Add $10,000", "Add $100,000"] {
        choose(&mut app, label);
        assert_eq!(app.view_name(), "Notice");
        app.event(SELECT);
        assert_eq!(
            (
                app.game.bankroll,
                app.game.deposits,
                app.game.round_stake,
                app.game.rounds
            ),
            before
        );
    }
    let mut app = Box::new(App::new_sticks3(9));
    bankroll(&mut app);
    for _ in 0..99 {
        choose(&mut app, "Add $100,000");
    }
    let before = (app.game.bankroll, app.game.deposits);
    choose(&mut app, "Add $100,000");
    assert_eq!(app.view_name(), "Notice");
    assert_eq!((app.game.bankroll, app.game.deposits), before);
}

#[test]
fn optional_resume_round_trips_new_funding_focus_and_retains_legacy_back() {
    let mut app = Box::new(App::new_sticks3(9));
    bankroll(&mut app);
    for (id, amount) in [(3, 1_000_000), (4, 10_000_000), (2, 0)] {
        focus(&mut app, id);
        app.render();
        let mut packet = vec![0; resume_private::MAX_BYTES];
        let n = resume_private::capture_private(&app, &mut packet, 41, true).unwrap();
        let mut restored = Box::new(App::EMPTY);
        resume_private::restore_candidate(&mut restored, &packet[..n], 0, true).unwrap();
        assert_eq!(restored.view_name(), "BankrollMenu");
        assert_eq!(restored.focus(), id);
        let before = (restored.game.bankroll, restored.game.deposits);
        restored.event(SELECT);
        assert_eq!(
            (restored.game.bankroll, restored.game.deposits),
            (before.0 + amount, before.1 + amount)
        );
        if id == 2 {
            assert_eq!(restored.view_name(), "SessionMenu");
        }
    }
}

use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    engine::{Action, Phase},
    guide,
    round::{RoundCanvas, RoundRenderer},
    strategy,
    training::{Mode, Policy},
};

const BLUE: Event = Event::Tap(Key::Blue);
const GREY: Event = Event::Tap(Key::Grey);

fn run(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

fn pixels(app: &mut App) -> Vec<u16> {
    app.dirty = true;
    app.render();
    if app.round_display {
        let mut frame = Box::new(RoundCanvas::EMPTY);
        let mut renderer = RoundRenderer::new();
        renderer.render(app, &mut frame);
        assert_eq!(renderer.info.guide_wager_rect, (0, 0, 0, 0));
        frame.pixels.to_vec()
    } else {
        app.frame.pixels.to_vec()
    }
}

fn same_nondecision_presentation(app: &mut App) {
    app.count_display = 2;
    app.guide_count_display = 2;
    app.training.mode = Mode::Off;
    let ordinary = pixels(app);
    app.training.mode = Mode::Guide;
    assert_eq!(pixels(app), ordinary, "Guide adds no automatic betting HUD");
}

fn player(create: fn(u64) -> App) -> Box<App> {
    let mut app = Box::new(create(7));
    app.training.mode = Mode::Guide;
    app.policy = Policy::Basic;
    app.event(BLUE);
    app.event(BLUE);
    for tick in 1..=5 {
        app.tick(tick * 200);
    }
    assert_eq!(app.game.phase, Phase::Player);
    app
}

#[test]
fn guide_burn_wager_and_custom_amount_keep_the_original_plain_presentation() {
    run(|| {
        for create in [App::new_sticks3, App::new_waveshare175c] {
            let mut app = Box::new(create(2));
            app.training.mode = Mode::Guide;
            app.event(BLUE);
            assert_eq!(app.view_name(), "Burn");
            let checkpoint = (app.game.position, app.game.selected_bet, app.game.bankroll);
            app.event(GREY);
            assert_eq!(app.view_name(), "Burn", "Original Burn tap has no bet shortcut");
            assert_eq!(checkpoint, (app.game.position, app.game.selected_bet, app.game.bankroll));
            same_nondecision_presentation(&mut app);
            app.event(Event::Hold(Key::Grey));
            for _ in 0..20 {
                if app.menu_item() == "Bet" { break; }
                app.event(GREY);
            }
            assert_eq!(app.menu_item(), "Bet");
            app.event(BLUE);
            assert_eq!(app.view_name(), "Wager");
            same_nondecision_presentation(&mut app);
            for _ in 0..4 { app.event(GREY); }
            app.event(BLUE);
            assert_eq!(app.view_name(), "Amount");
            same_nondecision_presentation(&mut app);
            assert_eq!(checkpoint, (app.game.position, app.game.selected_bet, app.game.bankroll));
        }
    });
}

#[test]
fn optional_wager_practice_is_still_available_in_guide_when_enabled() {
    run(|| {
        for create in [App::new_sticks3, App::new_waveshare175c] {
            let mut app = Box::new(create(2));
            app.training.mode = Mode::Guide;
            app.wager_enabled = true;
            app.event(BLUE);
            let checkpoint = (app.game.position, app.game.bankroll);
            app.event(BLUE);
            assert_eq!(app.view_name(), "WagerAnswer");
            assert!(app.wager_practice.awaiting_answer());
            assert_eq!(app.wager_practice.history_count(), 0);
            assert_eq!(checkpoint, (app.game.position, app.game.bankroll));
        }
    });
}

#[test]
fn guide_keeps_the_original_action_reason_and_counts_then_reports_actual_double_stake() {
    run(|| {
        for create in [App::new_sticks3, App::new_waveshare175c] {
            let mut app = player(create);
            let hand = &app.game.hands[0];
            let advice = strategy::recommend(hand, app.game.dealer.cards()[0], app.game.legal_mask(), app.game.rules).unwrap();
            assert_eq!(advice.best, Action::Double);
            assert_eq!(guide::short_reason(hand, app.game.dealer.cards()[0], advice), "Good total;\nbet more vs\nthis upcard");
            let guide_pixels = pixels(&mut app);
            app.guide_count_display = 0;
            assert_ne!(pixels(&mut app), guide_pixels, "Guide counts remain visible by default and can still be hidden");
            app.guide_count_display = 2;
            if app.round_display {
                let mut frame = Box::new(RoundCanvas::EMPTY);
                let mut renderer = RoundRenderer::new();
                renderer.render(&app, &mut frame);
                assert!(renderer.info.guide && renderer.info.count_visible);
                assert!(renderer.info.guide_action_px > 0);
            }
            app.training.mode = Mode::Off;
            assert_ne!(pixels(&mut app), guide_pixels, "Guide still shows action, explanation and count assistance");
            app.training.mode = Mode::Guide;
            app.event(Event::Hold(Key::Grey));
            assert_eq!(app.menu_item(), "DOUBLE");
            app.event(BLUE);
            for tick in 2..=6 { app.tick(tick * 1000); }
            assert_eq!(app.game.phase, Phase::Result);
            assert_eq!(app.game.hand_count, 1);
            assert_eq!(app.game.hands[0].bet, 1000);
            assert_eq!(app.game.selected_bet, 500);
            assert_eq!(app.game.hands[0].returned - app.game.hands[0].bet, 1000);
            assert_eq!(app.game.round_net, 1000);
            assert_eq!(app.game.bankroll, 101000);
            assert_eq!(app.session_analysis.summary().rounds, 1);
            same_nondecision_presentation(&mut app);
            let result = pixels(&mut app);
            assert!(app.game.set_bet(2500));
            assert_eq!(pixels(&mut app), result, "Result BET is the displayed hand's actual stake; next wager creates no HUD");
            app.event(GREY);
            assert_eq!(app.view_name(), "Wager");
        }
    });
}

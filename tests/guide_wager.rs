use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    round::{RoundCanvas, RoundRenderer},
    training::Mode,
};

const BLUE: Event = Event::Tap(Key::Blue);
const GREY: Event = Event::Tap(Key::Grey);

#[test]
fn guide_lets_both_devices_adjust_the_first_wager_and_deal_without_a_quiz() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            for create in [App::new_sticks3, App::new_waveshare175c] {
                let mut app = create(2);
                app.wager_enabled = true;
                app.training.mode = Mode::Guide;
                let mut renderer = RoundRenderer::new();
                let mut round = Box::new(RoundCanvas::EMPTY);
                app.event(BLUE);
                assert_eq!(app.view_name(), "Burn");
                let cut = app.game.position;
                let initial_bet = app.game.selected_bet;
                if app.round_display {
                    renderer.render(&app, &mut round);
                    assert!(renderer.info.guide_wager_rect.2 > 0);
                }
                app.event(GREY);
                assert_eq!(app.view_name(), "Wager");
                assert_eq!(app.game.position, cut);
                assert_eq!(app.game.selected_bet, initial_bet);
                app.event(GREY);
                app.event(BLUE);
                assert_eq!(app.view_name(), "Table");
                assert_eq!(app.game.selected_bet, 1000);
                assert_eq!(app.game.position, cut);
                if app.round_display {
                    renderer.render(&app, &mut round);
                    assert!(renderer.info.guide_wager_rect.2 > 0);
                }
                app.event(BLUE);
                assert_eq!(app.view_name(), "Table");
                assert!(app.game.position > cut);
                assert_eq!(app.game.selected_bet, 1000);
                assert_eq!(app.wager_practice.history_count(), 0);
                assert!(!app.wager_practice.awaiting_answer());
                assert!(app.wager_enabled);
                if app.round_display {
                    renderer.render(&app, &mut round);
                    assert_eq!(renderer.info.guide_wager_rect.2, 0);
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

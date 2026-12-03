use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
};

#[path = "support/navigation.rs"]
mod navigation;

const BACK: Event = Event::Hold(Key::Grey);
const PREVIOUS_PAGE: Event = Event::Tap(Key::Grey);
const NEXT_PAGE: Event = Event::Tap(Key::Blue);

#[test]
fn reference_shortcuts_page_in_both_directions_without_advancing_the_shoe() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            for round in [false, true] {
                let mut app = if round {
                    App::new_waveshare175c(334)
                } else {
                    App::new_sticks3(334)
                };
                app.event(NEXT_PAGE);
                let origin = (app.game.position, app.game.rounds, app.game.bankroll);
                navigation::path(&mut app, &["Reference"]);
                for topic in [
                    "Hard totals",
                    "Soft totals",
                    "Pairs",
                    "Chart key",
                    "Hi-Lo counts",
                    "Bet ramp",
                    "Hi-Lo deviations",
                ] {
                    navigation::choose(&mut app, topic);
                    assert!(matches!(
                        app.view_name(),
                        "BasicReference" | "CountReference"
                    ));
                    app.render();
                    let first = app.frame.pixels;
                    app.event(PREVIOUS_PAGE);
                    app.render();
                    assert_ne!(app.frame.pixels, first);
                    app.event(NEXT_PAGE);
                    app.render();
                    assert_eq!(app.frame.pixels, first);
                    app.event(BACK);
                    assert_eq!((app.view_name(), app.menu_item()), ("Reference", topic));
                }
                app.event(BACK);
                assert_eq!((app.view_name(), app.menu_item()), ("Menu", "Reference"));
                assert_eq!(
                    origin,
                    (app.game.position, app.game.rounds, app.game.bankroll)
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

use stardust_blackjack::widgets::menu_window;
#[test]
fn every_menu_focus_and_its_successor_remain_visible_without_reserving_a_full_row() {
    for capacity in [1, 4, 5, 7] {
        for count in 1..=128 {
            for focus in 0..count {
                let window = menu_window(count, focus, capacity);
                assert_eq!(window.rows, count.min(capacity));
                assert!(focus >= window.first && focus < window.first + window.rows);
                if focus + 1 < count {
                    assert!(
                        focus + 1 < window.first + window.rows
                            || window.preview == Some(focus + 1),
                        "count{count} focus{focus} capacity{capacity}"
                    );
                    assert!(!window.wrap_hint);
                } else if count > capacity {
                    assert!(window.wrap_hint);
                    assert_eq!(window.preview, Some(0));
                } else {
                    assert!(!window.wrap_hint);
                    assert_eq!(window.preview, None);
                }
                if let Some(preview) = window.preview {
                    assert!(preview < count);
                    assert!(preview < window.first || preview >= window.first + window.rows);
                }
            }
        }
    }
}
#[test]
fn empty_menus_and_overlarge_focus_are_bounded() {
    assert_eq!(menu_window(0, 0, 5).rows, 0);
    let w = menu_window(9, 999, 5);
    assert_eq!((w.first, w.rows, w.wrap_hint, w.preview), (4, 5, true, Some(0)));
}

#[test]
fn compact_preview_is_dim_and_separate_from_whole_rows_and_footer() {
    use stardust_blackjack::{
        canvas::Canvas,
        render::{Renderer, text_height, text_width},
        widgets::{BG, GOLD, WHITE, Widgets},
    };
    let draw = |items: &[&str], note| {
        let mut frame = Canvas::default();
        let mut renderer = Renderer::default();
        let mut widgets = Widgets { frame: &mut frame, renderer: &mut renderer };
        widgets.title("MENU", None, false);
        widgets.list(items, 4.min(items.len() - 1), note);
        frame
    };
    let labels = ["One", "Two", "Three", "Four", "Five", "Upcoming choice"];
    let fit = draw(&labels[..5], None);
    let more = draw(&labels, None);
    for y in 30..110 {
        assert_eq!(&fit.pixels[y * 240..y * 240 + 234], &more.pixels[y * 240..y * 240 + 234]);
    }
    let peek = &more.pixels[112 * 240..121 * 240];
    assert!(peek.iter().any(|&p| p != BG));
    assert!(peek.iter().all(|&p| p != GOLD && p != WHITE));
    assert_eq!(&fit.pixels[121 * 240..], &more.pixels[121 * 240..]);

    // The explanatory note retains its own band, even with a partial next row.
    let warning = "Arithmetic example; not an optimal ramp";
    assert!(text_height(warning, 9, false) <= 9);
    assert!(text_width(warning, 9, false) <= 232);
    let short = draw(&labels[..4], Some("Keep this warning readable"));
    let noted = draw(&labels, Some("Keep this warning readable"));
    assert_eq!(&short.pixels[112 * 240..], &noted.pixels[112 * 240..]);
}

#[test]
fn previewing_the_next_item_preserves_real_button_order_and_game_state() {
    use stardust_blackjack::{app::App, controls::{Event, Key}};
    let mut app = Box::new(App::new_sticks3(334));
    app.event(Event::Tap(Key::Blue));
    app.event(Event::Hold(Key::Grey));
    while app.menu_item() != "Table" {
        app.event(Event::Tap(Key::Grey));
    }
    let before = (app.game.rng, app.game.position, app.game.bankroll, app.game.phase);
    for expected in ["Session", "Settings", "Back to game"] {
        app.render();
        app.event(Event::Tap(Key::Grey));
        assert_eq!(app.menu_item(), expected);
        assert_eq!((app.game.rng, app.game.position, app.game.bankroll, app.game.phase), before);
    }
}

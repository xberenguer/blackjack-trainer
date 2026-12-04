use stardust_blackjack::widgets::menu_window;
#[test]
fn every_menu_focus_keeps_the_actual_next_choice_visible_or_announces_wrap() {
    for capacity in [4, 5, 7] {
        for count in 1..=128 {
            for focus in 0..count {
                let window = menu_window(count, focus, capacity);
                assert!(window.rows + usize::from(window.wrap_hint) <= capacity);
                assert!(focus >= window.first && focus < window.first + window.rows);
                if focus + 1 < count {
                    assert!(
                        focus + 1 < window.first + window.rows,
                        "count{count} focus{focus} capacity{capacity}"
                    );
                    assert!(!window.wrap_hint);
                } else if count > 1 {
                    assert!(window.wrap_hint);
                    assert!(focus - window.first < capacity - 1);
                }
            }
        }
    }
}
#[test]
fn empty_menus_and_overlarge_focus_are_bounded() {
    assert_eq!(menu_window(0, 0, 5).rows, 0);
    let w = menu_window(9, 999, 5);
    assert_eq!((w.first, w.rows, w.wrap_hint), (5, 4, true));
}

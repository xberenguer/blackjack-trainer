//! Shared back artwork and compact theme regressions; no device I/O.
use stardust_blackjack::{
    app::App,
    assets::Sprite,
    canvas::{Canvas, FELT, background_color},
    controls::{Event, Key},
    persistence::Save,
    render::{Renderer, card_back_color},
    round::{RoundCanvas, RoundRenderer},
};
fn run(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}
fn tap(a: &mut App, key: Key) {
    a.event(Event::Tap(key));
    a.render();
}
fn choose(a: &mut App, label: &str) {
    for _ in 0..32 {
        if a.menu_item() == label {
            tap(a, Key::Blue);
            return;
        }
        tap(a, Key::Grey);
    }
    panic!("Missing {label}");
}
fn play() -> Box<App> {
    let mut a = Box::new(App::new(334));
    tap(&mut a, Key::Blue);
    tap(&mut a, Key::Blue);
    for t in 1..=30 {
        a.tick(t * 400);
    }
    a.render();
    a
}
#[test]
fn each_device_uses_its_default_colors_until_saved_colors_are_loaded() {
    run(|| {
        let mut stick = Box::new(App::new_sticks3(334));
        assert_eq!(stick.compact_background, 1);
        assert_eq!(stick.card_back, 2);
        assert_eq!(stick.save().card_back, 2);

        let prior_settings = Save {
            compact_background: 2,
            card_back: 0,
            ..Save::default()
        };
        assert!(stick.load(prior_settings));
        assert_eq!(stick.compact_background, 2);
        assert_eq!(stick.card_back, 0);

        let mut round = Box::new(App::new_waveshare175c(334));
        assert!(round.round_display);
        assert_eq!(round.background, 0);
        assert_eq!(round.card_back, 1);
        assert_eq!(round.save().card_back, 1);
        let prior_settings = Save {
            background: 1,
            card_back: 0,
            ..Save::default()
        };
        assert!(round.load(prior_settings));
        assert_eq!(round.background, 1);
        assert_eq!(round.card_back, 0);
    });
}
#[test]
fn blue_default_is_unchanged_and_black_preserves_opaque_art() {
    run(|| {
        let mut a = play();
        assert_eq!(a.compact_background, 1);
        assert_eq!(a.card_back, 0);
        let blue = a.frame.pixels.to_vec();
        a.compact_background = 0;
        a.render();
        assert!(blue.iter().filter(|p| **p == FELT).count() > 3000);
        for (&before, &after) in blue.iter().zip(a.frame.pixels.iter()) {
            if before == FELT {
                assert_eq!(after, 0, "Bare felt must be true black");
            }
            if [0xffff, 0xffe0, 0].contains(&before) {
                assert_eq!(after, before, "Opaque text and ink must keep their colours");
            }
        }
        // Antialias edges naturally blend into the new felt. Opaque card art
        // must remain exact, rather than being recoloured with the background.
        let face = Sprite::at(a.game.hands[0].cards()[0].id() as usize).unwrap();
        for y in 0..face.height {
            for x in 0..face.width {
                if let Some((_, alpha)) = face.rgba565(y * face.width + x)
                    && alpha == 255
                {
                    let i = (53 + y) * 240 + 3 + x;
                    assert_eq!(blue[i], a.frame.pixels[i], "Opaque face artwork changed");
                }
            }
        }
        a.compact_background = 1;
        a.render();
        assert_eq!(
            blue.as_slice(),
            a.frame.pixels.as_slice(),
            "Blue selection must exactly restore approved pixels"
        );
        let mut r = RoundRenderer::new();
        let mut f = Box::new(RoundCanvas::EMPTY);
        r.render(&a, &mut f);
        let native = f.pixels.to_vec();
        a.compact_background = 0;
        a.render();
        r.render(&a, &mut f);
        assert_eq!(
            native.as_slice(),
            f.pixels.as_slice(),
            "Compact appearance cannot override native round theme"
        );
    });
}
#[test]
fn shared_back_colours_preserve_faces_and_gold_is_exact_original_art() {
    let mut r = Renderer::default();
    let mut gold = Canvas::default();
    gold.clear(FELT);
    r.card(&mut gold, (0, 0), None, false);
    let mut original = Canvas::default();
    original.clear(FELT);
    r.sprite(&mut original, (0, 0), Sprite::at(104).unwrap(), None);
    assert_eq!(gold.pixels, original.pixels);
    let mut faces = Vec::new();
    let mut backs = Vec::new();
    for color in 0..4 {
        r.set_appearance(1, color);
        let mut c = Canvas::default();
        c.clear(FELT);
        r.card(
            &mut c,
            (0, 0),
            Some(stardust_blackjack::cards::Card::from_id(12).unwrap()),
            false,
        );
        faces.push(c.pixels.to_vec());
        r.card(&mut c, (80, 0), None, false);
        backs.push(c.pixels.to_vec());
    }
    assert_eq!(faces[0], faces[1]);
    assert_eq!(faces[1], faces[2]);
    assert_eq!(faces[2], faces[3]);
    assert_ne!(backs[0], backs[1]);
    assert_ne!(backs[1], backs[2]);
    assert_ne!(backs[2], backs[3]);
    assert_eq!(card_back_color(0xffff, 3), 0xffff);
    let charcoal = card_back_color(0xc580, 3);
    let channels = [
        ((charcoal >> 11) & 31) * 255 / 31,
        ((charcoal >> 5) & 63) * 255 / 63,
        (charcoal & 31) * 255 / 31,
    ];
    assert!(channels[0].abs_diff(channels[1]) <= 5);
    assert_eq!(channels[0], channels[2]);
    assert!(channels[0] < 150);
}
#[test]
fn compact_colors_screen_repaints_the_table_background_on_each_blue_tap() {
    run(|| {
        let mut a = play();
        a.event(Event::Hold(Key::Grey));
        choose(&mut a, "Settings");
        let settings_backdrop = a.frame.pixels[0];
        choose(&mut a, "Display");
        choose(&mut a, "Colors");
        assert_eq!(a.menu_item(), "Background");
        assert_eq!(a.frame.pixels[0], FELT);
        for color in [2, 3, 0, 1] {
            tap(&mut a, Key::Blue);
            assert_eq!(a.menu_item(), "Background");
            assert_eq!(a.compact_background, color);
            assert_eq!(a.frame.pixels[0], background_color(color));
            assert_eq!(a.card_back, 0);
        }
        a.event(Event::Hold(Key::Grey));
        a.render();
        assert_eq!((a.view_name(), a.menu_item()), ("Display", "Colors"));
        a.event(Event::Hold(Key::Grey));
        a.render();
        assert_eq!(a.view_name(), "Settings");
        assert_eq!(a.frame.pixels[0], settings_backdrop);
    });
}
#[test]
fn live_preview_both_targets_cycles_shared_ink_and_returns_to_same_display_row() {
    run(|| {
        let source = Sprite::at(104).unwrap();
        for round in [false, true] {
            let mut a = play();
            a.round_display = round;
            a.event(Event::Hold(Key::Grey));
            choose(&mut a, "Settings");
            choose(&mut a, "Display");
            choose(&mut a, "Colors");
            assert_eq!(a.menu_item(), "Background");
            tap(&mut a, Key::Grey);
            assert_eq!(a.menu_item(), "Card back");
            assert_eq!(a.view_name(), "CardBackPreview");
            let mut r = RoundRenderer::new();
            let mut f = Box::new(RoundCanvas::EMPTY);
            for color in 0..4 {
                assert_eq!(a.card_back, color);
                a.render();
                r.render(&a, &mut f);
                let (x, y, w, h) = if round {
                    (179, 105, 108, 157)
                } else {
                    (16, 27, 58, 84)
                };
                for dy in 0..h {
                    for dx in 0..w {
                        let sy = dy * source.height / h;
                        let sx = dx * source.width / w;
                        if let Some((c, alpha)) = source.rgba565(sy * source.width + sx)
                            && alpha == 255
                        {
                            let actual = if round {
                                f.pixels[(y + dy) * 466 + x + dx]
                            } else {
                                a.frame.pixels[(y + dy) * 240 + x + dx]
                            };
                            assert_eq!(
                                actual,
                                card_back_color(c, color),
                                "Same Stardust pixels must be used in preview and table"
                            );
                        }
                    }
                }
                tap(&mut a, Key::Blue);
            }
            tap(&mut a, Key::Grey);
            assert_eq!(a.menu_item(), "Back");
            tap(&mut a, Key::Blue);
            assert_eq!((a.view_name(), a.focus()), ("Display", 4));
        }
    });
}

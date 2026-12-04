//! Result text and native pixels from real settled engine action sequences.
#[path = "support/result_fixtures.rs"]
mod fixtures;
use stardust_blackjack::{
    app::App,
    canvas::{Canvas, background_color, rgb},
    controls::{Event, Key},
    render::{Align, Renderer, TextStyle, text_width},
    round::{RoundCanvas, RoundRenderer},
};
const GREEN: u16 = rgb(71, 238, 151);
const RED: u16 = rgb(255, 91, 108);
const MUTED: u16 = rgb(168, 155, 193);
fn app(round: bool) -> Box<App> {
    let mut app = Box::new(if round {
        App::new_waveshare175c(7)
    } else {
        App::new_sticks3(7)
    });
    app.event(Event::Tap(Key::Blue));
    app.event(Event::Tap(Key::Blue));
    for n in 1..=10 {
        app.tick(n * 400);
    }
    assert!(!app.is_busy());
    app
}
fn pixels(app: &mut App) -> (Vec<u16>, usize, u16) {
    app.render();
    if app.round_display {
        let mut frame = Box::new(RoundCanvas::EMPTY);
        RoundRenderer::new().render(app, &mut frame);
        (frame.pixels.to_vec(), 466, frame.background())
    } else {
        (
            app.frame.pixels.to_vec(),
            240,
            background_color(app.compact_background),
        )
    }
}
fn assert_line(
    actual: &[u16],
    width: usize,
    background: u16,
    line: Option<&str>,
    primary: bool,
    color: u16,
    split: bool,
) {
    let round = width == 466;
    let y = if round {
        if primary { 315 } else { 341 }
    } else if primary {
        82
    } else if split {
        98
    } else {
        111
    };
    let height = if round { 24 } else { 14 };
    let (x, size, bold, align, limit) = if round {
        (120, if primary { 20 } else { 16 }, true, Align::Center, 350)
    } else {
        (
            237,
            if primary {
                if split { 12 } else { 18 }
            } else if split {
                10
            } else {
                9
            },
            primary || split,
            Align::Right,
            77,
        )
    };
    let mut expected = Canvas::default();
    expected.clear(background);
    if let Some(line) = line {
        let mut size = size;
        let min = if primary { 8 } else { 7 };
        while size > min && text_width(line, size, bold) > limit {
            size -= 1;
        }
        assert!(
            !round || text_width(line, size, bold) <= 240,
            "Native test crop too narrow for {line}"
        );
        Renderer::default().text(
            &mut expected,
            (x, 0),
            line,
            TextStyle {
                size,
                bold,
                color,
                align,
            },
        );
    }
    for row in 0..height {
        let (actual_x, expected_x, len) = if round { (113, 0, 240) } else { (160, 160, 80) };
        let got = &actual[(y + row) * width + actual_x..(y + row) * width + actual_x + len];
        let want = &expected.pixels[row * 240 + expected_x..row * 240 + expected_x + len];
        if round {
            // Native round glyphs blend overlapping antialias pixels directly;
            // the compact renderer uses a mask. Their exact ink shapes agree.
            assert_eq!(
                got.iter().map(|&c| c != background).collect::<Vec<_>>(),
                want.iter().map(|&c| c != background).collect::<Vec<_>>(),
                "Round line {line:?}, row {row}",
            );
        } else {
            assert_eq!(got, want, "Stick line {line:?}, row {row}");
        }
    }
    if round && line.is_some() {
        assert!(
            (y..y + height)
                .any(|row| { actual[row * width + 113..row * width + 353].contains(&color) }),
            "Round line {line:?} lost its result colour"
        );
    }
}
fn assert_large_compact_result(
    actual: &[u16],
    background: u16,
    outcome: &str,
    amount: &str,
    color: u16,
) {
    let mut expected = Canvas::default();
    expected.clear(background);
    for (line, maximum, y, color) in [(amount, 22, 82, color), (outcome, 18, 111, 0xffe0)] {
        let mut size = maximum;
        while size > 10 && text_width(line, size, true) > 77 {
            size -= 1;
        }
        assert!(text_width(line, size, true) <= 77);
        Renderer::default().text(
            &mut expected,
            (237, y),
            line,
            TextStyle {
                size,
                bold: true,
                color,
                align: Align::Right,
            },
        );
    }
    for y in 82..133 {
        assert_eq!(
            &actual[y * 240 + 160..y * 240 + 240],
            &expected.pixels[y * 240 + 160..y * 240 + 240],
            "large ordinary result {outcome} {amount}, y{y}"
        );
    }
}
#[test]
fn ordinary_and_insured_results_show_one_total_while_splits_keep_both() {
    let cases = fixtures::cases();
    for round in [false, true] {
        let mut app = app(round);
        for case in &cases {
            app.game = case.game.clone();
            let split = case.game.hand_count > 1;
            let primary_net = if !split && case.game.insured {
                case.game.round_net
            } else {
                case.game.hands[0].returned - case.game.hands[0].bet
            };
            let (actual, width, bg) = pixels(&mut app);
            if round {
                // Ordinary reference crops are exact pre-22f441e / 1e3dc68
                // pixels (27px result). Insurance retains its distinct NET/INS
                // accounting at the restored size; splits retain their crop.
                let expected = match case.name {
                    "win" => 0x24ca0d3fff8c870d,
                    "loss" => 0x69818dfc968a7baa,
                    "double" => 0x36d365f51606ee5f,
                    "blackjack-3-2" => 0xa29cf820fc7196bf,
                    "blackjack-6-5" => 0xfba7f8d9f36a8c8a,
                    "push" => 0xe19d3f454bc135be,
                    "surrender" => 0xdff57ef790668516,
                    "insured-dealer-blackjack" => 0xf40b7428c9d2321e,
                    "insured-natural" => 0x1a88bd980781c6dc,
                    "insured-natural-push" => 0x1416aa99daf29be5,
                    "insured-surrender" => 0x15966df55a98266c,
                    "split-mixed" => 0x82670d8e6a60a19e,
                    _ => panic!("Missing result reference"),
                };
                let mut hash = 0xcbf29ce484222325u64;
                for y in 315..375 {
                    for pixel in &actual[y * width + 53..y * width + 413] {
                        for byte in pixel.to_le_bytes() {
                            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                        }
                    }
                }
                assert_eq!(hash, expected, "native large result: {}", case.name);
                continue;
            }
            if !split && !case.game.insured {
                let (outcome, amount) = case.stick_main.rsplit_once(' ').unwrap();
                assert_large_compact_result(
                    &actual,
                    bg,
                    outcome,
                    amount,
                    if primary_net >= 0 { GREEN } else { RED },
                );
                continue;
            }
            assert_line(
                &actual,
                width,
                bg,
                Some(if round {
                    case.round_main
                } else {
                    case.stick_main
                }),
                true,
                if primary_net >= 0 { GREEN } else { RED },
                split,
            );
            assert_line(
                &actual,
                width,
                bg,
                if round {
                    case.round_detail
                } else {
                    case.stick_detail
                },
                false,
                if !split {
                    MUTED
                } else if case.game.round_net >= 0 {
                    GREEN
                } else {
                    RED
                },
                split,
            );
            if !round && case.game.insured && !split {
                // Its insurance contribution is already in the detail; no third total remains.
                for y in 123..133 {
                    assert!(
                        actual[y * 240 + 160..y * 240 + 240]
                            .iter()
                            .all(|&c| c == bg)
                    );
                }
            }
        }
    }
}
#[test]
fn split_winning_hand_stays_distinct_from_negative_round_and_review_does_not_change_money() {
    let split = fixtures::cases()
        .into_iter()
        .find(|c| c.name == "split-mixed")
        .unwrap();
    for round in [false, true] {
        let mut app = app(round);
        app.game = split.game.clone();
        let before = (app.game.bankroll, app.game.round_net, app.game.rounds);
        let first = pixels(&mut app).0;
        app.event(Event::Tap(Key::Grey));
        let (actual, width, bg) = pixels(&mut app);
        assert_line(
            &actual,
            width,
            bg,
            Some(if round {
                "HAND 2/4  WIN  +$5"
            } else {
                "WIN +$5"
            }),
            true,
            GREEN,
            true,
        );
        assert_line(
            &actual,
            width,
            bg,
            Some(if round {
                "ROUND -$12.50 / INS -$2.50"
            } else {
                "ROUND -$12.50"
            }),
            false,
            RED,
            true,
        );
        assert_eq!(
            (app.game.bankroll, app.game.round_net, app.game.rounds),
            before
        );
        for _ in 0..3 {
            app.event(Event::Tap(Key::Grey));
        }
        assert_eq!(pixels(&mut app).0, first);
    }
}
#[test]
fn unsplit_double_keeps_actual_stake_and_grey_opens_wager_on_both_devices() {
    let double = fixtures::cases()
        .into_iter()
        .find(|c| c.name == "double")
        .unwrap();
    for round in [false, true] {
        let mut app = app(round);
        app.game = double.game.clone();
        app.render();
        assert_eq!(app.game.hand_count, 1);
        assert_eq!(app.game.hands[0].bet, 1000);
        app.event(Event::Tap(Key::Grey));
        assert_eq!(app.view_name(), "Wager");
    }
}

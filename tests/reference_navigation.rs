use stardust_blackjack::{
    app::App,
    controls::{Event, Key},
    rules::{Profile, Rules},
};

#[path = "support/navigation.rs"]
mod navigation;

const BACK: Event = Event::Hold(Key::Grey);
const PREVIOUS_PAGE: Event = Event::Tap(Key::Grey);
const NEXT_PAGE: Event = Event::Tap(Key::Blue);

#[test]
fn whole_chart_starts_at_current_rules_and_browses_fifteen_read_only_charts() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            for round in [false, true] {
                let mut app = if round {
                    App::new_waveshare175c(334)
                } else {
                    App::new_sticks3(334)
                };
                let rules = Rules {
                    minimum: 1000,
                    penetration: 68,
                    ..Rules::for_profile(Profile::SixNoDas)
                };
                assert!(app.game.configure(rules));
                app.event(NEXT_PAGE);
                let original = (
                    app.game.rules,
                    app.game.rng,
                    app.game.position,
                    app.game.bankroll,
                    app.game.rounds,
                );
                let mode = app.training.mode;
                navigation::path(&mut app, &["Reference"]);
                assert_eq!(app.menu_item(), "Full strategy chart");
                app.event(NEXT_PAGE);
                assert_eq!(app.view_name(), "FullStrategyChart");
                app.render();
                let first = app.frame.pixels;
                let mut frames = Vec::new();
                for _ in 0..15 {
                    app.render();
                    assert!(!frames.contains(&app.frame.pixels));
                    frames.push(app.frame.pixels);
                    app.event(NEXT_PAGE);
                }
                app.render();
                assert_eq!(app.frame.pixels, first);
                app.event(PREVIOUS_PAGE);
                app.render();
                assert_eq!(app.frame.pixels, *frames.last().unwrap());
                app.event(Event::Hold(Key::Blue));
                assert_eq!(app.view_name(), "FullStrategyChart");
                assert_eq!(app.training.mode, mode);
                app.event(BACK);
                assert_eq!(
                    (app.view_name(), app.menu_item()),
                    ("Reference", "Full strategy chart")
                );
                assert_eq!(
                    original,
                    (
                        app.game.rules,
                        app.game.rng,
                        app.game.position,
                        app.game.bankroll,
                        app.game.rounds
                    )
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn opening_blue_hold_selects_decks_without_consuming_the_cut() {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            for round in [false, true] {
                let mut app = if round {
                    App::new_waveshare175c(334)
                } else {
                    App::new_sticks3(334)
                };
                let rules = Rules {
                    minimum: 1000,
                    maximum: 90000,
                    penetration: 68,
                    ..app.game.rules
                };
                assert!(app.game.configure(rules));
                let opening_shoe = app.game.shoe_number;
                let bankroll = app.game.bankroll;
                app.buttons([true, false], 1);
                app.buttons(
                    [false, false],
                    1 + stardust_blackjack::controls::Controls::HOLD_MS,
                );
                assert_eq!(app.view_name(), "OpeningDecks");
                assert_eq!(app.game.position, 0);
                app.event(PREVIOUS_PAGE);
                app.event(BACK);
                assert_eq!(app.view_name(), "Cut");
                assert_eq!(app.game.rules, rules);
                assert_eq!(app.game.shoe_number, opening_shoe);
                app.event(Event::Hold(Key::Blue));
                app.event(PREVIOUS_PAGE);
                app.event(NEXT_PAGE);
                assert_eq!(app.view_name(), "Cut");
                assert_eq!(app.game.rules, rules.with_decks(8).unwrap());
                assert_eq!(app.game.total_cards(), 416);
                assert_eq!(app.game.position, 0);
                assert_eq!(app.game.bankroll, bankroll);
                app.event(Event::Hold(Key::Blue));
                app.event(PREVIOUS_PAGE);
                app.event(NEXT_PAGE);
                assert_eq!(app.game.rules, rules.with_decks(1).unwrap());
                assert_eq!(app.game.total_cards(), 52);
                assert_eq!(app.game.position, 0);
                assert_eq!(app.game.extra_seats, 0);
                assert_eq!(app.game.bankroll, bankroll);
                app.event(NEXT_PAGE);
                assert_eq!(app.view_name(), "Burn");
                app.event(Event::Hold(Key::Blue));
                assert_ne!(app.view_name(), "OpeningDecks");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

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

#[test]
fn browser_preferences_keep_deck_count_separate_from_table_rules() {
    use stardust_blackjack::persistence::{SIZE, Save, crc32};
    let mut source = App::new(334);
    source.event(Event::Hold(Key::Blue));
    source.event(PREVIOUS_PAGE);
    source.event(PREVIOUS_PAGE);
    source.event(NEXT_PAGE);
    assert_eq!(source.game.rules.decks, 1);

    let packet = source.save().encode().unwrap();
    assert_eq!(packet[334], 1);
    let decoded = Save::decode(&packet).unwrap();
    let mut restored = App::new(335);
    assert!(restored.load(decoded));
    assert_eq!(restored.game.rules, source.game.rules);
    assert_eq!(restored.game.total_cards(), 52);

    // V14 used the profile's pack size. Keep that meaning for old saves.
    let mut old = Save {
        profile: Profile::EightH17,
        decks: 8,
        ..Save::default()
    }
    .encode()
    .unwrap();
    old[4..6].copy_from_slice(&14u16.to_le_bytes());
    let checksum = crc32(&old[..SIZE - 4]);
    old[SIZE - 4..].copy_from_slice(&checksum.to_le_bytes());
    assert_eq!(Save::decode(&old).unwrap().rules().decks, 8);
    old[334] = 1;
    let checksum = crc32(&old[..SIZE - 4]);
    old[SIZE - 4..].copy_from_slice(&checksum.to_le_bytes());
    assert!(Save::decode(&old).is_none());
}

#[test]
#[cfg(feature = "dual-boot-preferences")]
fn dual_boot_menu_requires_device_capability_and_waits_for_verified_save() {
    let mut app = App::new_sticks3(334);
    app.event(NEXT_PAGE);
    navigation::path(&mut app, &["Settings"]);
    let settings_before = app.save();
    for _ in 0..8 {
        assert_ne!(app.menu_item(), "Dual boot");
        app.event(PREVIOUS_PAGE);
    }
    assert_eq!(app.take_dual_boot_request(), None);
    app.set_dual_boot_preference(Some(2));
    navigation::choose(&mut app, "Dual boot");
    assert_eq!(app.view_name(), "DualBoot");
    assert_eq!(app.menu_item(), "Start Phoenix Link");
    app.event(NEXT_PAGE);
    assert_eq!(app.take_dual_boot_request(), None);
    app.event(PREVIOUS_PAGE);
    app.event(PREVIOUS_PAGE);
    assert_eq!(app.menu_item(), "Select on boot");
    app.event(NEXT_PAGE);
    assert_eq!(app.take_dual_boot_request(), Some(0));
    assert_eq!(app.take_dual_boot_request(), None);
    app.finish_dual_boot_request(false);
    app.event(BACK);
    navigation::choose(&mut app, "Dual boot");
    assert_eq!(app.menu_item(), "Start Phoenix Link");
    app.event(PREVIOUS_PAGE);
    app.event(PREVIOUS_PAGE);
    app.event(PREVIOUS_PAGE);
    assert_eq!(app.menu_item(), "Start Blackjack");
    app.event(NEXT_PAGE);
    assert_eq!(app.take_dual_boot_request(), Some(1));
    app.finish_dual_boot_request(true);
    app.event(BACK);
    navigation::choose(&mut app, "Dual boot");
    assert_eq!(app.menu_item(), "Start Blackjack");
    assert_eq!(app.save(), settings_before);
    app.set_dual_boot_preference(None);
    assert_eq!(app.view_name(), "Settings");
    assert_ne!(app.menu_item(), "Dual boot");
}

#[test]
fn single_deck_play_is_graded_using_the_selected_deck_count() {
    use stardust_blackjack::{
        engine::{Action, Phase},
        strategy,
        training::{Choice, Mode},
    };
    let mut count = 0;
    for mode in [Mode::Test, Mode::Coach] {
        for seed in 1..32 {
            let mut app = App::new_sticks3(seed);
            app.event(Event::Hold(Key::Blue));
            app.event(PREVIOUS_PAGE);
            app.event(PREVIOUS_PAGE);
            app.event(NEXT_PAGE);
            assert_eq!(app.game.rules.decks, 1);
            app.training.mode = mode;
            app.event(NEXT_PAGE); // Confirm cut.
            app.event(NEXT_PAGE); // Acknowledge unseen burn and deal.
            for time in 1..=8 {
                app.tick(time * 450);
            }
            if app.game.phase != Phase::Player {
                continue;
            }
            let hand = app.game.hands[app.game.active];
            let dealer = app.game.dealer.cards()[0];
            let legal = app.game.legal_mask();
            let expected = strategy::recommend(&hand, dealer, legal, app.game.rules)
                .unwrap()
                .best;
            app.event(PREVIOUS_PAGE);
            if let Some(decision) = app.training.newest(0) {
                assert_eq!(decision.attempt.decks, 1);
                assert_eq!(decision.attempt.choice, Choice::Play(Action::Hit));
                assert_eq!(decision.best, Choice::Play(expected));
                count += 1;
            }
        }
    }
    assert!(count >= 20, "graded only {count} one-deck hands");
}

#[test]
fn long_run_scenario_settings_preserve_live_play_and_report_focus() {
    let mut app = App::new_sticks3(334);
    app.event(NEXT_PAGE);
    let live = (
        app.game.rules,
        app.game.rng,
        app.game.position,
        app.game.bankroll,
    );
    navigation::path(&mut app, &["Session", "Reports", "Long-run EV"]);
    app.event(PREVIOUS_PAGE);
    app.event(PREVIOUS_PAGE);
    app.event(NEXT_PAGE);
    app.render();
    let original = app.frame.pixels;
    app.event(Event::Hold(Key::Blue));
    assert_eq!(app.view_name(), "LongRunEvSetup");
    assert_eq!(app.menu_item(), "Decks");
    app.event(NEXT_PAGE);
    app.event(NEXT_PAGE);
    app.event(PREVIOUS_PAGE);
    assert_eq!(app.menu_item(), "Starting bet");
    app.event(NEXT_PAGE);
    app.event(NEXT_PAGE);
    app.event(BACK);
    assert_eq!(app.view_name(), "LongRunEv");
    assert_eq!(app.focus(), 2);
    app.render();
    assert_ne!(app.frame.pixels, original);
    app.event(Event::Hold(Key::Blue));
    app.event(NEXT_PAGE);
    app.event(PREVIOUS_PAGE);
    app.event(NEXT_PAGE);
    navigation::choose(&mut app, "Back");
    app.render();
    assert_eq!(app.frame.pixels, original);
    assert_eq!(
        live,
        (
            app.game.rules,
            app.game.rng,
            app.game.position,
            app.game.bankroll
        )
    );
}

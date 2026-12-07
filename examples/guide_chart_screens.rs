//! Synthetic layout fixtures, not naturally dealt hands or frequency evidence.
//! Uses the real App, Stick table and native Round renderers; no device access.
//! Run: cargo run --locked --offline --features validation --example guide_chart_screens -- OUTPUT
#[cfg(feature = "validation")]
mod gallery {
    use stardust_blackjack::{
        app::App,
        cards::{Card, Hand},
        counting::Tracker,
        deviations::{self, Count},
        engine::{Action, Engine, Phase},
        guide,
        round::{RoundCanvas, RoundRenderer},
        rules::{Profile, Rules},
        training::{Mode, Policy},
    };
    use std::{
        fs::{self, File},
        io::{BufWriter, Write},
        path::Path,
    };

    struct Case {
        name: &'static str,
        ranks: &'static [u8],
        up: u8,
        profile: Profile,
        decks: u8,
        counted: bool,
        expected: Action,
    }
    const CASES: [Case; 30] = [
        Case {
            name: "hard12-vs6",
            ranks: &[10, 2],
            up: 6,
            profile: Profile::SixH17,
            decks: 6,
            counted: false,
            expected: Action::Stand,
        },
        Case {
            name: "hard13-vs2",
            ranks: &[10, 3],
            up: 2,
            profile: Profile::SixH17,
            decks: 6,
            counted: false,
            expected: Action::Stand,
        },
        Case {
            name: "soft18-h17-vs6",
            ranks: &[14, 7],
            up: 6,
            profile: Profile::SixH17,
            decks: 6,
            counted: false,
            expected: Action::Double,
        },
        Case {
            name: "soft18-s17-vs2",
            ranks: &[14, 7],
            up: 2,
            profile: Profile::SixS17,
            decks: 6,
            counted: false,
            expected: Action::Stand,
        },
        Case {
            name: "pair9-vs7",
            ranks: &[9, 9],
            up: 7,
            profile: Profile::SixH17,
            decks: 6,
            counted: false,
            expected: Action::Stand,
        },
        Case {
            name: "hard16-surrender-vs10",
            ranks: &[10, 6],
            up: 10,
            profile: Profile::SixH17,
            decks: 6,
            counted: false,
            expected: Action::Surrender,
        },
        Case {
            name: "three-card11-no-double",
            ranks: &[2, 3, 6],
            up: 6,
            profile: Profile::SixH17,
            decks: 6,
            counted: false,
            expected: Action::Hit,
        },
        // No surrender is intentional: this exposes the 1D 7,7 composition
        // exception (stand vs ten) rather than suggesting generic hard14 hit.
        Case {
            name: "one-deck7-7-vs10-no-surrender",
            ranks: &[7, 7],
            up: 10,
            profile: Profile::SixNoSurrender,
            decks: 1,
            counted: false,
            expected: Action::Stand,
        },
        Case {
            name: "hilo-hard12-vs3-tc-plus2",
            ranks: &[10, 2],
            up: 3,
            profile: Profile::SixH17,
            decks: 6,
            counted: true,
            expected: Action::Stand,
        },
        Case { name: "eleven-vs-queen", ranks: &[6, 5], up: 12, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Double },
        Case { name: "twenty-vs-king", ranks: &[13, 13], up: 13, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Stand },
        Case { name: "soft18-vs9", ranks: &[14, 7], up: 9, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Hit },
        Case { name: "aces-vs10", ranks: &[14, 14], up: 10, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Split },
        Case { name: "pair8-vs6", ranks: &[8, 8], up: 6, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Split },
        Case { name: "three-card12-vs6", ranks: &[2, 4, 6], up: 6, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Stand },
        Case { name: "three-card-soft18-vs10", ranks: &[14, 2, 5], up: 10, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Hit },
        Case { name: "soft19-vs6", ranks: &[14, 8], up: 6, profile: Profile::SixH17, decks:6,counted:false,expected:Action::Double },
        Case { name:"hard16-vs7",ranks:&[10,6],up:7,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Hit },
        Case { name:"hard16-vs6",ranks:&[10,6],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Stand },
        Case { name:"seven-card14-vs6",ranks:&[2,2,2,2,2,2,2],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Stand },
        Case {name:"hard17-vs6",ranks:&[10,7],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Stand},
        Case {name:"hard17-vs-ace",ranks:&[10,7],up:14,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Surrender},
        Case {name:"hard18-vs-ace",ranks:&[10,8],up:14,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Stand},
        Case {name:"hilo-hard12-vs3-tc-plus1",ranks:&[10,2],up:3,profile:Profile::SixH17,decks:6,counted:true,expected:Action::Hit},
        Case {name:"hard9-vs6",ranks:&[4,5],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Double},
        Case {name:"hard10-vs6",ranks:&[4,6],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Double},
        Case {name:"pair9-vs2",ranks:&[9,9],up:2,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Split},
        Case {name:"hard17-s17-vs-ace",ranks:&[10,7],up:14,profile:Profile::SixS17,decks:6,counted:false,expected:Action::Stand},
        Case {name:"user-2-2-5-vs2",ranks:&[2,2,5],up:2,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Hit},
        Case {name:"user-q-2-a-vs2",ranks:&[12,2,14],up:2,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Stand},
    ];


fn financial_state(e:&stardust_blackjack::engine::Engine)->String{
 format!("{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}",
 e.phase,e.rules,e.hands,e.dealer,e.others,
 [e.extra_seats as i128,e.player_seat as i128,e.active_seat as i128,e.emergency_shuffles as i128,e.position as i128,e.marker as i128,e.hand_count as i128,e.active as i128,e.shoe_number as i128,e.cut_at as i128,e.bankroll as i128,e.deposits as i128,e.cashouts as i128,e.selected_bet as i128,e.insurance as i128,e.round_stake as i128,e.round_return as i128,e.round_net as i128,e.rng as i128,e.rounds as i128,e.wins as i128,e.losses as i128,e.pushes as i128,e.diagnostic_shoe_hash() as i128],
 [e.hole_visible,e.insurance_resolved,e.insured,e.cut_pending],e.message)
}

    fn card(rank: u8, suit: u8) -> Card {
        Card::from_id(rank - 2 + suit * 13).unwrap()
    }
    fn hand(ranks: &[u8], first_position: u16) -> Hand {
        let mut h = Hand::EMPTY;
        h.bet = 500;
        for (i, &rank) in ranks.iter().enumerate() {
            assert!(h.add(card(rank, (i % 4) as u8), first_position + i as u16));
        }
        h
    }
    fn observe_hand(tracker: &mut Tracker, h: &Hand) {
        for (&position, &face) in h.positions().iter().zip(h.cards()) {
            assert!(tracker.observe(position, face));
        }
    }
    fn fixture(case: &Case, round: bool) -> (Box<App>, Count) {
        let mut app = Box::new(if round {
            App::WAVESHARE175C_EMPTY
        } else {
            App::STICKS3_EMPTY
        });
        assert!(app.prepare_fixed_benchmark(0, Mode::Guide));
        let rules = Rules::for_profile(case.profile)
            .with_decks(case.decks)
            .unwrap();
        app.game = Engine::new(334, rules).unwrap();
        app.game.shoe_number = 100;
        app.game.phase = Phase::Player;
        app.game.position = rules.total_cards() / 2;
        app.game.hand_count = 1;
        app.game.active = 0;
        app.game.bankroll = 100_000;
        app.game.selected_bet = 500;
        app.game.hole_visible = false;
        app.game.message = "Synthetic Guide layout fixture";
        app.policy = if case.counted {
            Policy::HiLo
        } else {
            Policy::Basic
        };
        app.guide_count_display = 2;
        app.count_display = 2;
        let mut tracker = Tracker::EMPTY;
        assert!(tracker.reset(case.decks, app.game.shoe_number));
        if case.counted {
            // Publicly render synthetic earlier exposed low cards. App's private
            // tracker observes them through its ordinary render/observe path;
            // no tracker, private snapshot or count override is injected.
            app.game.hands[0] = hand(if case.name=="hilo16-rc-plus1" {&[10,7,8]} else if case.name=="hilo16-rc-minus1" {&[10,11,12]} else if case.name.ends_with("tc-plus1") {&[2,3,7,8,9]} else {&[2,3,4,5,6]},0);
            app.game.dealer = hand(&[7, 8], 5);
            observe_hand(&mut tracker, &app.game.hands[0]);
            assert!(tracker.observe(5, app.game.dealer.cards()[0]));
            let state_before=financial_state(&app.game);app.render();assert_eq!(financial_state(&app.game),state_before);
        }
        app.game.hands[0] = hand(case.ranks, 10);
        app.game.dealer = Hand::EMPTY;
        assert!(app.game.dealer.add(card(case.up, 3), 20));
        assert!(app.game.dealer.add(card(8, 3), 21));
        observe_hand(&mut tracker, &app.game.hands[0]);
        assert!(tracker.observe(20, app.game.dealer.cards()[0]));
        let count = Count {
            running: tracker.running_count(),
            undealt: (rules.total_cards() - app.game.position) as u16,
            decks: case.decks,
            observed: tracker.observed_count(),
            shoe: app.game.shoe_number,
        };
        assert!(count.valid(rules));
        let h = &app.game.hands[0];
        let up = app.game.dealer.cards()[0];
        let row = guide::chart_row(h, up, app.game.legal_mask(), rules).unwrap();
        if case.counted {
            assert_eq!(count.integer_true_count(rules), Some(if case.name.starts_with("hilo16-rc-") {0} else if case.name.ends_with("tc-plus1") {1}else{2}));
            assert_eq!(row.current_action(), Action::Hit);
            let counted = deviations::recommend(h, up, app.game.legal_mask(), rules, count);
            assert_eq!(counted.play.unwrap().best, case.expected);
            assert_eq!(counted.change.is_some(),!case.name.ends_with("tc-plus1") && case.name!="hilo16-rc-minus1");
        } else {
            assert_eq!(row.current_action(), case.expected);
        }
        (app, count)
    }
    fn ppm(path: &Path, pixels: &[u16], width: usize, height: usize) -> u32 {
        assert_eq!(pixels.len(), width * height);
        let mut out = BufWriter::new(File::create(path).unwrap());
        writeln!(out, "P6\n{width} {height}\n255").unwrap();
        let mut hash = 2166136261u32;
        for &p in pixels {
            out.write_all(&[
                (((p >> 11) & 31) * 255 / 31) as u8,
                (((p >> 5) & 63) * 255 / 63) as u8,
                ((p & 31) * 255 / 31) as u8,
            ])
            .unwrap();
            for byte in p.to_le_bytes() {
                hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
            }
        }
        hash
    }
    fn frames(output: &Path) {
        let mut manifest = BufWriter::new(File::create(output.join("fixtures.tsv")).unwrap());
        writeln!(manifest, "scope\tSYNTHETIC LAYOUT FIXTURES; actual renderers; not naturally dealt, financial, frequency or device evidence").unwrap();
        writeln!(manifest, "file\tdevice\tdecks\tprofile\tpolicy\tcontext\tbasic_rows\tmove\trunning\ttrue_count\tobserved\tRGB565_FNV1a").unwrap();
        for case in &CASES {
            for round in [false, true] {
                let (mut app, count) = fixture(case, round);
                let rng = app.game.rng;
                let state_before=financial_state(&app.game);app.render();assert_eq!(financial_state(&app.game),state_before);
                let device = if round { "waveshare" } else { "sticks3" };
                let name = format!("{device}-{}.ppm", case.name);
                let hash = if round {
                    let mut canvas = Box::new(RoundCanvas::EMPTY);
                    let mut renderer = RoundRenderer::new();
                    renderer.render(&app, &mut canvas);
                    assert!(renderer.info.guide && renderer.info.count_visible);
                    ppm(&output.join(&name), &canvas.pixels, 466, 466)
                } else {
                    ppm(&output.join(&name), &app.frame.pixels, 240, 135)
                };
                assert_eq!(app.game.rng, rng, "render must not consume game RNG");
                let row = guide::chart_row(
                    &app.game.hands[0],
                    app.game.dealer.cards()[0],
                    app.game.legal_mask(),
                    app.game.rules,
                )
                .unwrap();
                writeln!(
                    manifest,
                    "{name}\t{device}\t{}\t{:?}\t{:?}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{hash:08x}",
                    case.decks,
                    case.profile,
                    app.policy,
                    row.context().as_str(),
                    row.summary().as_str(),
                    case.expected,
                    count.running,
                    count.integer_true_count(app.game.rules).unwrap(),
                    count.observed
                )
                .unwrap();
            }
        }
    }
    fn coach_frames(output: &Path) {
        use stardust_blackjack::controls::{Event, Key};
        for round in [false, true] {
            let mut found = false;
            for seed in 0..100 {
                let mut app = Box::new(if round { App::new_waveshare175c(seed) } else { App::new_sticks3(seed) });
                app.training.mode = Mode::Coach;
                app.training.pause_on_mistake = true;
                app.event(Event::Tap(Key::Blue));app.event(Event::Tap(Key::Blue));
                for t in 1..=5 { app.tick(t * 200); }
                if app.game.phase != Phase::Player { continue; }
                app.event(Event::Tap(Key::Blue));
                if app.view_name() != "CoachCheck" { continue; }
                assert_eq!(app.focus(), 1);
                let state_before=financial_state(&app.game);app.render();assert_eq!(financial_state(&app.game),state_before);
                let name = if round { "waveshare-coach-check.ppm" } else { "sticks3-coach-check.ppm" };
                if round {
                    let mut canvas = Box::new(RoundCanvas::EMPTY);
                    RoundRenderer::new().render(&app, &mut canvas);
                    ppm(&output.join(name), &canvas.pixels, 466, 466);
                } else { ppm(&output.join(name), &app.frame.pixels, 240, 135); }
                found = true;break;
            }
            assert!(found, "Find real mistaken Stand, without injecting a private pending decision");
        }
    }

    fn coach_review_frames(output: &Path) {
        use stardust_blackjack::controls::{Event,Key};
        for case in [&CASES[0], &CASES[1], &CASES[8]] {
            for round in [false,true] {
                let (mut app,_) = fixture(case,round);
                app.training.mode=Mode::Coach;
                app.training.pause_on_mistake=false;
                // Real controller records this synthetic dealt hand before Stand.
                app.event(Event::Tap(Key::Blue));
                for t in 1..=100 { app.tick(t*200); if app.game.phase==Phase::Result && !app.is_busy() { break; } }
                assert_eq!(app.game.phase,Phase::Result);
                assert!(!app.is_busy());
                app.tick(100_000);
                assert_eq!(app.view_name(),"Table");
                app.event(Event::Tap(Key::Blue));
                assert_eq!(app.view_name(),"RoundReview");
                let state_before=financial_state(&app.game);app.render();assert_eq!(financial_state(&app.game),state_before);
                let name=format!("{}-coach-review-{}.ppm",if round { "waveshare" } else { "sticks3" },case.name);
                if round {
                    let mut canvas=Box::new(RoundCanvas::EMPTY);
                    RoundRenderer::new().render(&app,&mut canvas);
                    ppm(&output.join(name),&canvas.pixels,466,466);
                } else { ppm(&output.join(name),&app.frame.pixels,240,135); }
            }
        }
    }

    fn targeted_coach_frames(output:&Path) {
        use stardust_blackjack::controls::{Event,Key};
        use stardust_blackjack::training::Choice;
        for (case,wrong) in [
            (Case{name:"double9-vs6",ranks:&[4,5],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Double},Key::Blue),
            (Case{name:"split8-vs6",ranks:&[8,8],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Split},Key::Blue),
            (Case{name:"surrender16-vs10",ranks:&[10,6],up:10,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Surrender},Key::Blue),
            (Case{name:"three-card9-vs2",ranks:&[2,2,5],up:2,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Hit},Key::Blue),
            (Case{name:"three-card11-vs6",ranks:&[2,3,6],up:6,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Hit},Key::Blue),
            (Case{name:"hilo12-vs3-tc2",ranks:&[10,2],up:3,profile:Profile::SixH17,decks:6,counted:true,expected:Action::Stand},Key::Grey),
            (Case{name:"hilo16-rc-plus1",ranks:&[5,5,6],up:10,profile:Profile::SixH17,decks:6,counted:true,expected:Action::Stand},Key::Grey),
            (Case{name:"hilo16-rc-minus1",ranks:&[5,5,6],up:10,profile:Profile::SixH17,decks:6,counted:true,expected:Action::Hit},Key::Blue),
        ] {
            for round in [false,true] {
                let (mut app,_) = fixture(&case,round);
                app.training.mode=Mode::Coach;app.training.pause_on_mistake=true;
                let before=financial_state(&app.game);
                app.event(Event::Tap(wrong));
                assert_eq!(app.view_name(),"CoachCheck");assert_eq!(app.focus(),1);
                let d=app.training.newest(0).unwrap();assert_eq!(d.best,Choice::Play(case.expected));assert!(!d.correct);
                assert_eq!(d.attempt.hand.cards(),app.game.hands[0].cards());
                if case.counted {
                    let count=d.attempt.count.unwrap();
                    assert_eq!(count.integer_true_count(app.game.rules),Some(if case.name.starts_with("hilo16-rc-") {0}else{2}));
                    if case.name.starts_with("hilo16-rc-") {assert_eq!(count.running,if case.name.ends_with("plus1") {1}else{-1});assert_eq!(count.undealt,156);}
                }
                assert_eq!(financial_state(&app.game),before,"Wrong action must remain unperformed while CoachCheck waits");
                app.render();assert_eq!(financial_state(&app.game),before);
                let name=format!("{}-coach-targeted-{}.ppm",if round{"waveshare"}else{"sticks3"},case.name);
                if round {let mut canvas=Box::new(RoundCanvas::EMPTY);RoundRenderer::new().render(&app,&mut canvas);ppm(&output.join(name),&canvas.pixels,466,466);}
                else {ppm(&output.join(name),&app.frame.pixels,240,135);}
            }
        }
    }
    fn coach_insurance_frames(output:&Path) {
        use stardust_blackjack::controls::{Event,Key};
        use stardust_blackjack::training::Choice;
        for high in [false,true] {
            for round in [false,true] {
                let case=Case{name:"coach-insurance",ranks:&[5,2],up:14,profile:Profile::SixH17,decks:6,counted:false,expected:Action::Hit};
                let(mut app,_)=fixture(&case,round);
                if high {
                    app.game.hands[0]=hand(&[2,3,4,5,6,2,3,4],0);
                    app.game.dealer=hand(&[7,8],8);app.render();
                    app.game.hands[0]=hand(&[5,2],10);app.game.dealer=hand(&[14,8],20);
                    app.policy=Policy::HiLo;
                }
                app.game.phase=Phase::Insurance;app.training.mode=Mode::Coach;app.training.pause_on_mistake=true;
                let before=financial_state(&app.game);
                if !high {app.event(Event::Tap(Key::Grey));}
                app.event(Event::Tap(Key::Blue));
                assert_eq!(app.view_name(),"CoachCheck");assert_eq!(app.focus(),1);
                let d=app.training.newest(0).unwrap();assert_eq!(d.best,Choice::Insurance(high));assert!(!d.correct);
                assert_eq!(d.attempt.choice,Choice::Insurance(!high));
                if high {assert_eq!(d.attempt.count.unwrap().integer_true_count(app.game.rules),Some(3));}
                assert_eq!(financial_state(&app.game),before);app.render();assert_eq!(financial_state(&app.game),before);
                let name=format!("{}-coach-targeted-insurance-{}.ppm",if round{"waveshare"}else{"sticks3"},if high{"take"}else{"decline"});
                if round {let mut canvas=Box::new(RoundCanvas::EMPTY);RoundRenderer::new().render(&app,&mut canvas);ppm(&output.join(name),&canvas.pixels,466,466);}
                else {ppm(&output.join(name),&app.frame.pixels,240,135);}
            }
        }
    }
    fn insurance_frames(output:&Path) {
        for (name,policy,high,funded,decks) in [
            ("insurance-basic",Policy::Basic,false,true,6),
            ("insurance-count-low",Policy::HiLo,false,true,6),
            ("insurance-count-high",Policy::HiLo,true,true,6),
            ("insurance-unfunded",Policy::HiLo,true,false,6),
            ("insurance-one-deck",Policy::HiLo,true,true,1),
        ] {
            let c=Case{name:"insurance",ranks:&[5,2],up:14,profile:Profile::SixH17,decks,counted:false,expected:Action::Hit};
            let(mut app,_)=fixture(&c,false);app.policy=policy;
            if high {
                app.game.hands[0]=hand(&[2,3,4,5,6,2,3,4,5],0);
                let state_before=financial_state(&app.game);app.render();assert_eq!(financial_state(&app.game),state_before);
                app.game.hands[0]=hand(&[5,2],10);
            }
            app.game.phase=Phase::Insurance;
            if !funded {app.game.bankroll=249;}
            let state_before=financial_state(&app.game);app.render();assert_eq!(financial_state(&app.game),state_before);
            ppm(&output.join(format!("sticks3-{name}.ppm")),&app.frame.pixels,240,135);
        }
    }

    pub fn run() {
        let argument = std::env::args()
            .nth(1)
            .unwrap_or_else(|| "/tmp/blackjack-guide-chart-fixtures".into());
        let output = Path::new(&argument);
        fs::create_dir_all(output).unwrap();
        if std::env::args().nth(2).is_some_and(|s|s=="coach-targeted") {targeted_coach_frames(output);return;}
        fs::write(output.join("README.txt"), "SYNTHETIC LAYOUT FIXTURES. These are hand-constructed examples rendered by the actual App/table/native Round code, not naturally dealt play or game-frequency evidence. The Hi-Lo case primes App's ordinary visible-card tracker through a public render of synthetic earlier low cards, then renders hard12vs3 at RC+6/TC+2. No private tracker override, hidden card or shoe composition enters its advice. The 1D7,7vs10 example intentionally selects no surrender. No device or storage APIs are used.\n").unwrap();
        frames(output);
        coach_frames(output);
        coach_review_frames(output);
        insurance_frames(output);
        targeted_coach_frames(output);
        coach_insurance_frames(output);
        println!(
            "Wrote requested35 Guide cases plus retained coach/round frames and labelled fixture manifests to {}",
            output.display()
        );
    }
}
#[cfg(feature = "validation")]
fn main() {
    gallery::run();
}
#[cfg(not(feature = "validation"))]
fn main() {
    eprintln!("Run with --features validation --example guide_chart_screens -- OUTPUT");
    std::process::exit(2);
}

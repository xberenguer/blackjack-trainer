//! Readable 240×135 screens built with the accepted renderer/menu geometry.
use crate::{
    app::{App, CONTROLS_HELP_PAGES, MENU, TABLE_PRESET_LABELS, View, rule_preset_index},
    count_practice::{self, Answer, Kind},
    engine::{Action, Phase},
    render::{Align, TextStyle, text_width},
    table,
    text::{Cash, Text},
    training::{Choice, Counters, Decision, ExpectedValues, Policy},
    widgets::{GOLD, MUTED, WHITE, Widgets},
};
use core::fmt::Write;

#[inline(never)]
fn label(w: &mut Widgets<'_>, x: i32, y: i32, s: &str, size: u8, color: u16, bold: bool) {
    let mut size = size;
    while size > 8 && text_width(s, size, bold) > 224 {
        size -= 1
    }
    w.label(
        (x, y),
        s,
        TextStyle {
            size,
            bold,
            color,
            align: Align::Left,
        },
    );
}
fn line(w: &mut Widgets<'_>, y: i32, s: &str) {
    label(w, 8, y, s, 13, WHITE, false)
}
#[cfg_attr(target_arch = "xtensa", optimize(size))]
fn paragraph(w: &mut Widgets<'_>, y: i32, s: &str, size: u8, max: usize) {
    let mut rest = s;
    for row in 0..max {
        if rest.is_empty() {
            break;
        }
        let mut end = rest.len();
        for (i, c) in rest.char_indices() {
            if c == '\n' {
                end = i;
                break;
            }
            if text_width(&rest[..i + c.len_utf8()], size, false) > 220 {
                end = rest[..i].rfind(' ').unwrap_or(i);
                break;
            }
        }
        if end == 0 {
            break;
        }
        label(
            w,
            8,
            y + row as i32 * (size as i32 + 3),
            &rest[..end],
            size,
            MUTED,
            false,
        );
        rest = rest[end..].trim_start();
    }
}
fn choice(c: Choice) -> &'static str {
    match c {
        Choice::Play(a) => table::action_name(a),
        Choice::Insurance(true) => "INSURE",
        Choice::Insurance(false) => "DECLINE INSURANCE",
    }
}
fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Running => "RUNNING COUNT",
        Kind::Decks => "DECKS LEFT",
        Kind::TrueCount => "TRUE COUNT",
    }
}
fn text<'a>(b: &'a mut Text<128>, args: core::fmt::Arguments<'_>) -> &'a str {
    b.clear();
    let _ = b.write_fmt(args);
    b.as_str()
}
fn counters(w: &mut Widgets<'_>, c: Counters) {
    let mut b = Text::new();
    label(
        w,
        8,
        33,
        text(
            &mut b,
            format_args!("Correct {} / {}", c.correct, c.correct + c.errors),
        ),
        16,
        GOLD,
        true,
    );
    line(w, 59, text(&mut b, format_args!("Errors {}", c.errors)));
    line(w, 80, text(&mut b, format_args!("Assisted {}", c.assisted)));
    label(
        w,
        8,
        104,
        "Assisted attempts stay separate",
        10,
        MUTED,
        false,
    );
}
fn context(d: Decision) -> Text<128> {
    let mut b = Text::new();
    if matches!(d.attempt.choice, Choice::Insurance(_)) {
        let _ = write!(b, "Insurance vs ace");
    } else {
        let h = d.attempt.hand;
        let up = d.attempt.dealer_up.value();
        let _ = write!(
            b,
            "{} {} vs {}",
            if h.soft() { "Soft" } else { "Hard" },
            h.total(),
            if up == 11 {
                "A"
            } else {
                match up {
                    2 => "2",
                    3 => "3",
                    4 => "4",
                    5 => "5",
                    6 => "6",
                    7 => "7",
                    8 => "8",
                    9 => "9",
                    _ => "10",
                }
            }
        );
    }
    b
}
pub(crate) const REVIEW_CONTEXT_Y: usize = 24;

fn review(w: &mut Widgets<'_>, d: Option<Decision>, page: usize, count: usize, coach: bool) {
    let Some(d) = d else {
        line(w, 48, "No decisions recorded");
        line(w, 77, "History stays in this session");
        w.footer("BLUE: BACK");
        return;
    };
    let mut b = Text::new();
    let c = context(d);
    label(w, 8, REVIEW_CONTEXT_Y as i32, c.as_str(), 14, GOLD, true);
    line(
        w,
        44,
        text(&mut b, format_args!("You: {}", choice(d.attempt.choice))),
    );
    line(
        w,
        62,
        text(&mut b, format_args!("Best: {}", choice(d.best))),
    );
    paragraph(w, 82, d.explanation, 10, 2);
    label(
        w,
        8,
        109,
        if d.assisted {
            "ASSISTED / first answer retained"
        } else if d.correct {
            "CORRECT / first answer retained"
        } else {
            "MISTAKE / first answer retained"
        },
        9,
        MUTED,
        false,
    );
    if coach {
        w.row(83, "Play my choice", false, true);
        w.row(102, "Use best action", false, true);
    } else {
        label(
            w,
            188,
            5,
            text(&mut b, format_args!("{}/{}", page + 1, count.max(1))),
            9,
            MUTED,
            false,
        );
        w.footer("GREY: HISTORY   BLUE: BACK")
    }
}
/// Replay the exact recorded decision. Later cards and counts never enter this teaching row.
#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cfg_attr(target_arch = "xtensa", inline(never))]
fn decision_chart_row(d: Decision) -> Option<(crate::guide::ChartRow, crate::rules::Rules)> {
    let Choice::Play(best) = d.best else { return None; };
    let a = d.attempt;
    let rules = crate::rules::Rules::for_profile(a.profile).with_decks(a.decks)?;
    let row = if a.policy == Policy::HiLo {
        crate::guide::counted_chart_row(&a.hand, a.dealer_up, a.legal_mask, rules, a.count?)?.0
    } else {
        crate::guide::chart_row(&a.hand, a.dealer_up, a.legal_mask, rules)?
    };
    // Corrupt/incompatible history falls back to its recorded explanation.
    // Never put a contradictory chart beneath the retained large action.
    (row.current_action() == best).then_some((row, rules))
}

// A complete one-line rule for CoachCheck's single available explanation row.
// All inputs come from the recorded attempt; no live/post-round count enters.
#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cfg_attr(target_arch = "xtensa", inline(never))]
fn coach_strategy_line(d: Decision) -> Option<Text<96>> {
    let Choice::Play(best)=d.best else{return None;};
    let (row,rules)=decision_chart_row(d)?;
    let mut hand=Text::<24>::new();
    match row.kind {
        crate::guide::RowKind::Hard(n)=>{let _=write!(hand,"{n}");}
        crate::guide::RowKind::Soft(n)=>{let _=write!(hand,"Soft {n}");}
        crate::guide::RowKind::Pair(11)=>{let _=hand.write_str("Aces");}
        crate::guide::RowKind::Pair(n)=>{let _=write!(hand,"Pair {n}s");}
    }
    let mask=row.action_mask(best);let mut line=Text::<96>::new();
    if mask==0x3ff {
        let _=write!(line,"{}: {} against any dealer",hand.as_str(),table::action_name(best));
    } else {
        let mut except=Text::<96>::new();
        let _=write!(line,"{}: {} vs dealer {}",hand.as_str(),table::action_name(best),crate::guide::ChartRow::dealer_words(mask).as_str());
        let _=write!(except,"{}: {} except dealer {}",hand.as_str(),table::action_name(best),crate::guide::ChartRow::dealer_words(0x3ff^mask).as_str());
        if mask.count_ones()>5 && crate::render::guide_text_width(except.as_str(),9)<crate::render::guide_text_width(line.as_str(),9){line=except;}
    }
    if d.attempt.policy==Policy::HiLo {
        if crate::deviations::indices_supported(rules) {
            if let Some(count)=d.attempt.count
                && let Some(tc)=count.integer_true_count(rules) {
                let _=write!(line," at RC{:+} TC{:+}",count.running,tc);
            }
        } else {let _=line.write_str("; 1D basic");}
    }
    Some(line)
}

#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cfg_attr(target_arch = "xtensa", inline(never))]
fn coach_threshold_line(up: crate::cards::Card, best: Action, change: crate::deviations::IndexDecision) -> Text<96> {
    use crate::deviations::Threshold;
    let mut line=Text::<96>::new();
    if up.value()==11 {let _=line.write_str("vs A: ");}
    else {let _=write!(line,"vs {}: ",up.value());}
    let _=write!(line,"{} ",table::action_name(best));
    match change.threshold {
        Threshold::AtLeast(n) => {if change.reached {let _=write!(line,"at TC{:+} or higher",n);} else {let _=write!(line,"below TC{:+}",n);}}
        Threshold::AtMost(n) => {if change.reached {let _=write!(line,"at TC{:+} or lower",n);} else {let _=write!(line,"above TC{:+}",n);}}
        Threshold::PositiveRunning => {let _=line.write_str(if change.reached {"at RC above 0"} else {"at RC 0 or lower"});}
        Threshold::NegativeRunning => {let _=line.write_str(if change.reached {"at RC below 0"} else {"at RC 0 or higher"});}
    }
    line
}

#[inline(never)]
#[cfg_attr(target_arch = "xtensa", optimize(size))]
fn chart_review(w: &mut Widgets<'_>, d: Option<Decision>, page: usize, count: usize) {
    let Some(d) = d else { review(w, d, page, count, false); return; };
    let Choice::Play(best) = d.best else { review(w, Some(d), page, count, false); return; };
    let Some((row, rules)) = decision_chart_row(d)
        else { review(w, Some(d), page, count, false); return; };
    let advice = if d.attempt.policy == Policy::HiLo {
        d.attempt.count.map(|c| crate::deviations::recommend(&d.attempt.hand, d.attempt.dealer_up, d.attempt.legal_mask, rules, c))
    } else { None };
    let change = advice.and_then(|a| a.change);
    let mut b = Text::<128>::new();
    let _ = b.write_str(row.context().as_str());
    if d.attempt.policy == Policy::HiLo
        && let Some(count) = d.attempt.count
        && let Some(tc) = count.integer_true_count(rules) {
        let _ = write!(b, " RC{:+} TC{:+}", count.running, tc);
    }
    w.renderer.guide_text(w.frame, (8, REVIEW_CONTEXT_Y as i32), b.as_str(), 12, WHITE);
    label(w, 8, 40, table::action_name(best), 24, GOLD, true);
    label(w, 8, 68, text(&mut b, format_args!("You: {} / {}", choice(d.attempt.choice),
        if d.correct { "correct" } else { "best shown above" })), 10, MUTED, false);
    label(w, 188, 5, text(&mut b, format_args!("{}/{}", page + 1, count.max(1))), 9, MUTED, false);
    let (mut lines, active) = row.learning_lines(best, 224);
    let mut n = lines.iter().filter(|s| !s.as_str().is_empty()).count();
    if let Some(change) = change {
        if n < lines.len() { let _ = lines[n].write_str(coach_threshold_line(d.attempt.dealer_up,best,change).as_str()); n += 1; }
    } else if n < lines.len() {
        if let Some(note) = row.availability_note(&d.attempt.hand, rules) {
            let _ = lines[n].write_str(note); n += 1;
        } else if rules.decks == 1 && d.attempt.policy == Policy::HiLo {
            let _ = lines[n].write_str("1D: BASIC ONLY"); n += 1;
        }
    }
    let px = if n >= 4 { 9 } else { 10 };
    let height = lines.iter().map(|s| crate::render::guide_text_height(s.as_str(), px)).max().unwrap_or(0);
    let pitch = if n > 1 { 12.min((120 - 82 - height) / (n as i32 - 1)) } else { 12 };
    for (i, s) in lines.iter().enumerate() {
        if !s.as_str().is_empty() {
            w.renderer.guide_text(w.frame, (8, 82 + i as i32 * pitch), s.as_str(), px,
                if active & (1 << i) != 0 { GOLD } else { MUTED });
        }
    }
}
fn ev(
    w: &mut Widgets<'_>,
    v: Option<ExpectedValues>,
    insurance: bool,
    page: usize,
    history: Option<Decision>,
) {
    let mut b = Text::new();
    let Some(v) = v else {
        line(w, 50, "EV snapshot unavailable");
        line(w, 77, "This attempt has no model snapshot");
        w.footer("BLUE: BACK");
        return;
    };
    label(w, 8, 22, "Infinite-deck replacement", 11, GOLD, true);
    let index = if let Some(d) = history {
        match d.attempt.choice {
            Choice::Play(a) => a as usize,
            Choice::Insurance(y) => usize::from(y),
        }
    } else {
        (0..5)
            .filter(|i| v.legal_mask & (1 << i) != 0)
            .nth(page)
            .unwrap_or(0)
    };
    let name = if insurance {
        if index == 0 {
            "DECLINE INSURANCE"
        } else {
            "INSURE (half wager)"
        }
    } else {
        table::action_name(Action::ALL[index])
    };
    label(w, 8, 37, name, 15, WHITE, true);
    let available = v.evaluated_mask & (1 << index) != 0;
    if available {
        label(
            w,
            8,
            56,
            text(&mut b, format_args!("Net {:+.4} units", v.values[index])),
            17,
            WHITE,
            true,
        );
        let cents = {
            let cents = v.values[index] * v.original_wager as f64;
            (cents + if cents < 0.0 { -0.5 } else { 0.5 }) as i64
        };
        label(
            w,
            8,
            77,
            text(&mut b, format_args!("Expected net {}", Cash(cents, true))),
            16,
            GOLD,
            true,
        );
    } else {
        label(w, 8, 57, "N/A - split EV unavailable", 16, WHITE, true)
    }
    label(
        w,
        8,
        97,
        text(
            &mut b,
            format_args!("1u = {} original wager", Cash(v.original_wager, false)),
        ),
        10,
        MUTED,
        false,
    );
    if history.is_some_and(|d| d.attempt.policy == Policy::HiLo) && v.complete() && available {
        label(
            w,
            8,
            110,
            "Count-free EV; Hi-Lo graded separately",
            9,
            MUTED,
            false,
        )
    } else if history.is_some() && v.complete() && available {
        let mut best = f64::NEG_INFINITY;
        for i in 0..5 {
            if v.evaluated_mask & (1 << i) != 0 {
                best = best.max(v.values[i])
            }
        }
        label(
            w,
            8,
            110,
            text(
                &mut b,
                format_args!("Model loss {:.4}u", (best - v.values[index]).max(0.0)),
            ),
            10,
            MUTED,
            false,
        )
    } else {
        label(
            w,
            8,
            110,
            if !v.complete() {
                "Incomplete: split EV unavailable"
            } else if v.initial_pair_funded {
                "Initial pair / full funding"
            } else {
                "Fixed odds; no count adjustment"
            },
            10,
            MUTED,
            false,
        )
    }
    w.footer(if history.is_some() {
        "GREY: HISTORY   BLUE: BACK"
    } else {
        "GREY: ACTION   BLUE: BACK"
    });
}
fn count_result(w: &mut Widgets<'_>, a: Option<count_practice::Attempt>, history: bool) {
    let Some(a) = a else {
        w.title("COUNT HISTORY", None, false);
        line(w, 51, "No count attempts");
        w.footer("BLUE: BACK");
        return;
    };
    w.title(
        if a.assisted {
            "COUNT ASSISTED"
        } else if a.correct {
            "COUNT CORRECT"
        } else {
            "COUNT MISTAKE"
        },
        Some(kind(a.question.kind)),
        false,
    );
    let mut b = Text::new();
    match a.answer {
        Answer::Decks(h) => line(
            w,
            35,
            text(&mut b, format_args!("Your answer {}.{}", h / 2, h % 2 * 5)),
        ),
        Answer::Running(n) | Answer::TrueCount(n) => {
            line(w, 35, text(&mut b, format_args!("Your answer {:+}", n)))
        }
    }
    let r = a.reference;
    match a.question.kind {
        Kind::Running => label(
            w,
            8,
            58,
            text(&mut b, format_args!("Reference {:+}", r.running)),
            18,
            GOLD,
            true,
        ),
        Kind::Decks => {
            label(
                w,
                8,
                58,
                text(
                    &mut b,
                    format_args!("Reference {:.1}", r.rounded_half_decks as f64 / 2.0),
                ),
                18,
                GOLD,
                true,
            );
            label(
                w,
                8,
                83,
                text(
                    &mut b,
                    format_args!("Actual {:.2} decks; tolerance 0.5", r.exact_decks),
                ),
                11,
                MUTED,
                false,
            )
        }
        Kind::TrueCount => {
            label(
                w,
                8,
                58,
                text(
                    &mut b,
                    format_args!(
                        "Reference {:+}",
                        r.given_index.or(r.physical_index).unwrap_or(0)
                    ),
                ),
                18,
                GOLD,
                true,
            );
            label(
                w,
                8,
                83,
                text(
                    &mut b,
                    format_args!(
                        "RC {:+} / {:.1}; truncate",
                        r.running,
                        a.question
                            .given_half_decks
                            .map_or(r.exact_decks, |h| h as f64 / 2.0)
                    ),
                ),
                11,
                MUTED,
                false,
            )
        }
    }
    label(
        w,
        8,
        104,
        if a.assisted {
            "Assisted; excluded from accuracy"
        } else {
            "First answer retained"
        },
        10,
        MUTED,
        false,
    );
    w.footer(if history {
        "GREY: HISTORY   BLUE: BACK"
    } else {
        "GREY: AGAIN   BLUE: BACK"
    });
}
/// Drawing table advice/counts returns explicit aid bits; once viewed, the
/// decision/checkpoint remains assisted even after that aid is switched off.
pub fn draw(a: &mut App) {
    if a.draw_simulation_compact() {
        return;
    }
    // The round compositor substitutes its own background for compact felt pixels.
    let background = if a.round_display {
        1
    } else {
        a.compact_background
    };
    a.renderer.set_appearance(background, a.card_back);
    match a.view {
        View::ChartGuide => {
            crate::wiki::draw_chart(a.page, a.game.rules, &mut a.frame, &mut a.renderer);
            return;
        }
        View::FullStrategyChart => {
            use crate::full_strategy_chart::{Paint, paint_rules};

            if let Some(page) = a.full_chart_zoom_page() {
                crate::full_strategy_chart::draw_zoom(
                    page,
                    a.full_chart_rules(),
                    &mut a.frame,
                    &mut a.renderer,
                );
                return;
            }
            paint_rules(a.full_chart_rules(), false, |command| match command {
                Paint::Rect { x, y, w, h, color } => a.frame.portrait_rect(x, y, w, h, color),
                Paint::Text {
                    cx,
                    y,
                    text,
                    size,
                    color,
                    bold,
                    clip,
                    ..
                } => {
                    a.renderer.text_portrait(
                        &mut a.frame,
                        (cx, y),
                        text,
                        TextStyle {
                            size,
                            color,
                            bold,
                            align: Align::Center,
                        },
                        clip.tuple(),
                    );
                }
            });
            return;
        }
        View::BasicReference => {
            crate::strategy_reference::draw_compact(
                a.page,
                a.game.rules,
                &mut a.frame,
                &mut a.renderer,
            );
            return;
        }
        View::CountReference => {
            crate::count_reference::paint_stick(a.page, &mut a.frame, &mut a.renderer);
            return;
        }
        View::OpeningDecks => {
            let mut w = Widgets {
                frame: &mut a.frame,
                renderer: &mut a.renderer,
            };
            w.title("DECKS", None, true);
            w.label(
                (120, 51),
                ["1", "6", "8"][a.selected],
                TextStyle {
                    size: 24,
                    color: WHITE,
                    bold: true,
                    align: Align::Center,
                },
            );
            w.footer("GREY: CHANGE  BLUE: SET");
            return;
        }
        _ => {}
    }
    if a.view == View::CardBackPreview {
        let rows = crate::app::settings_ui::color_items(a);
        let mut w = Widgets {
            frame: &mut a.frame,
            renderer: &mut a.renderer,
        };
        w.title("COLORS", None, true);
        w.renderer.card_back(w.frame, (16, 27), (58, 84));
        for (i, row) in rows.iter().enumerate() {
            w.row_at(
                (85, 35 + i as i32 * 25, 147),
                row.as_str(),
                a.selected == i,
                true,
            );
        }
        w.footer(if a.selected == 2 {
            "GREY: NEXT   BLUE: BACK"
        } else {
            "GREY: NEXT   BLUE: CHANGE"
        });
        return;
    }
    if crate::app::menu_ui::draw(a) {
        return;
    }
    if crate::app::settings_ui::draw(a) {
        return;
    }
    if crate::app::session_ui::draw(a) {
        return;
    }
    if crate::app::deviation_ui::draw(a) {
        return;
    }
    if crate::app::table_setup::draw(a) {
        return;
    }
    if crate::app::wager_ui::draw(a) {
        return;
    }
    if a.view == View::Table {
        let player_reveal_snapshot = a.round_face_reveal()
            .filter(|r| r.seat == a.game.player_seat);
        let player_reveal = player_reveal_snapshot.as_ref()
            .map(|r| table::PlayerReveal { hand_index: usize::from(r.hand_index), hand: &r.hand });
        let coach_review = a.coach_review_available();
        let exposure = table::draw(
            &mut a.frame,
            &mut a.renderer,
            &a.game,
            &mut a.tracker,
            table::Options {
                mode: a.training.mode,
                policy: a.policy,
                normal_counter: a.count_display,
                guide_counter: a.guide_count_display,
                reveal: a.reveal,
                player_reveal,
                result_hand: a.result_hand,
                coach_review,
                insurance_yes: a.selected == 1,
                toast: a.toast,
            },
        );
        if exposure.play_assisted || exposure.count_aids != 0 {
            a.mark_assisted()
        }
        if exposure.count_aids != 0 {
            a.mark_aid(exposure.count_aids)
        }
        return;
    }
    if a.view == View::Cut {
        let volume = a.opening_cut_volume_text();
        let choose_decks = a.opening_deck_choice_available();
        let mut w = Widgets {
            frame: &mut a.frame,
            renderer: &mut a.renderer,
        };
        w.cut(a.game.rules, a.cut_index, choose_decks);
        if let Some(volume) = volume {
            w.label(
                (232, 4),
                volume,
                TextStyle {
                    size: 12,
                    bold: true,
                    color: GOLD,
                    align: Align::Right,
                },
            );
        }
        if let Some(m) = a.toast {
            w.mode_footer(m)
        }
        return;
    }
    let round_count = a.round_decisions();
    let review_d = if matches!(a.view, View::TrainingReview | View::RoundReview) {
        a.review_decision()
    } else {
        None
    };
    let wagers = [
        a.quick_wager(0),
        a.quick_wager(1),
        a.quick_wager(2),
        a.quick_wager(3),
    ];
    let amount_steps = [a.amount_step(false), a.amount_step(true)];
    let mut w = Widgets {
        frame: &mut a.frame,
        renderer: &mut a.renderer,
    };
    let mut b = Text::<128>::new();
    match a.view {
        View::Burn => {
            w.title("SHOE IS READY", None, true);
            line(&mut w, 39, "Dealer burns one unseen card");
            line(&mut w, 65, "Your cut is in place");
            w.footer("BLUE: DEAL   HOLD GREY: MENU");
        }
        View::Menu => {
            w.title("MENU", None, false);
            w.label(
                (232, 6),
                concat!("v", env!("CARGO_PKG_VERSION")),
                TextStyle {
                    size: 10,
                    bold: false,
                    color: crate::canvas::rgb(160, 160, 160),
                    align: Align::Right,
                },
            );
            let (actions, n) = {
                let mut actions = [Action::Double; 3];
                let mut n = 0;
                if a.reveal.is_none() && a.game.phase != Phase::Dealer {
                    for action in [Action::Double, Action::Split, Action::Surrender] {
                        if a.game.legal(action) {
                            actions[n] = action;
                            n += 1
                        }
                    }
                }
                (actions, n)
            };
            let mut items = [""; 14];
            for i in 0..n {
                items[i] = table::action_name(actions[i])
            }
            items[n..n + 11].copy_from_slice(&MENU[..11]);
            w.list(&items[..n + 11], a.selected, None)
        }
        View::Wager => {
            w.title("SELECT WAGER", Some("Virtual chips / table limits"), false);
            let mut amounts = [const { Text::<48>::new() }; 4];
            for (i, amount) in amounts.iter_mut().enumerate() {
                let _ = write!(amount, "Wager {}", Cash(wagers[i], false));
            }
            let items = [
                amounts[0].as_str(),
                amounts[1].as_str(),
                amounts[2].as_str(),
                amounts[3].as_str(),
                "Custom wager",
                "Return",
            ];
            w.list(&items, a.selected, None)
        }
        View::Amount | View::ProfileAmount => {
            w.title(
                if a.view == View::Amount {
                    "CUSTOM WAGER"
                } else if a.minimum_edit {
                    "MINIMUM BET"
                } else {
                    "MAXIMUM BET"
                },
                Some(text(
                    &mut b,
                    format_args!("Amount {}", Cash(a.amount, false)),
                )),
                false,
            );
            let mut steps = [const { Text::<48>::new() }; 4];
            for (i, step) in steps.iter_mut().enumerate() {
                let _ = write!(
                    step,
                    "{} {}",
                    if i.is_multiple_of(2) {
                        "Add"
                    } else {
                        "Subtract"
                    },
                    Cash(amount_steps[usize::from(i >= 2)], false)
                );
            }
            w.list(
                &[
                    steps[0].as_str(),
                    steps[1].as_str(),
                    steps[2].as_str(),
                    steps[3].as_str(),
                    "Accept amount",
                ],
                a.selected,
                None,
            )
        }
        View::Training => {
            w.title(
                "TRAINING",
                Some(if a.policy == Policy::HiLo {
                    "BJA Hi-Lo index policy / truncated TC"
                } else {
                    "Rule-bound basic strategy"
                }),
                false,
            );
            let mut mode = Text::<48>::new();
            let _ = write!(mode, "Mode: {}", a.training.mode.name());
            let mut policy = Text::<48>::new();
            let _ = write!(
                policy,
                "Strategy: {}",
                if a.policy == Policy::Basic {
                    "BASIC"
                } else {
                    "HI-LO"
                }
            );
            w.list(
                &[
                    mode.as_str(),
                    policy.as_str(),
                    "Count practice",
                    "Accuracy",
                    "Review decisions",
                    "Action EV",
                    "EV review",
                    "Hint",
                    "Wager practice",
                    "Deviation drills",
                    "Return",
                ],
                a.selected,
                None,
            )
        }
        View::TrainingStats => {
            let s = a.training.stats();
            w.title(
                [
                    "TRAINING ACCURACY",
                    "HARD TOTALS",
                    "SOFT TOTALS",
                    "PAIRS",
                    "INSURANCE",
                ][a.page.min(4)],
                None,
                false,
            );
            counters(
                &mut w,
                if a.page == 0 {
                    s.all
                } else {
                    s.categories[a.page - 1]
                },
            );
            w.footer("GREY: CATEGORY   BLUE: BACK")
        }
        View::TrainingReview => {
            w.title("DECISION REVIEW", None, false);
            review(&mut w, review_d, a.page, a.training.history_count(), false)
        }
        View::RoundReview => {
            w.title("ROUND REVIEW", None, false);
            if a.page == 0 {
                let s = a.training.round_stats(a.round_id);
                line(
                    &mut w,
                    29,
                    text(
                        &mut b,
                        format_args!("Correct {} / {}", s.correct, s.correct + s.errors),
                    ),
                );
                line(
                    &mut w,
                    49,
                    text(
                        &mut b,
                        format_args!("Errors {} / assisted {}", s.errors, s.assisted),
                    ),
                );
                line(
                    &mut w,
                    73,
                    text(
                        &mut b,
                        format_args!("Round {}", Cash(a.game.round_net, true)),
                    ),
                );
                label(
                    &mut w,
                    8,
                    101,
                    "GREY reviews each first decision",
                    11,
                    MUTED,
                    false,
                );
            } else if a.training.mode == crate::training::Mode::Coach {
                chart_review(&mut w, review_d, a.page - 1, round_count)
            } else {
                review(&mut w, review_d, a.page - 1, round_count, false)
            }
            w.footer("GREY: REVIEW   BLUE: TABLE")
        }
        View::Hint => {
            w.title("TRAINING HINT", None, false);
            if let Some((best, why)) = a.hint {
                label(&mut w, 8, 28, choice(best), 20, GOLD, true);
                paragraph(&mut w, 57, why, 12, 4);
            }
            label(
                &mut w,
                8,
                109,
                "Current decision is now assisted",
                10,
                MUTED,
                false,
            );
            w.footer("BLUE: BACK")
        }
        View::CoachCheck => {
            w.title("COACH CHECK", Some(""), false);
            label(&mut w,8,18,"Your first choice is scored.",11,MUTED,false);
            if let Some(d) = a.pending {
                // Recommendation first, with the same visual emphasis as a
                // live Guide action. The recorded answer is secondary.
                let best = choice(d.best);
                let mut size = 24;
                while size > 14 && text_width(best, size, true) > 220 { size -= 1; }
                label(&mut w, 8, 31, best, size, GOLD, true);
                label(&mut w, 8, 55,
                    text(&mut b, format_args!("YOU CHOSE: {}", choice(d.attempt.choice))),
                    11, MUTED, false);
                if let Some(rule)=coach_strategy_line(d) {
                    let split=rule.as_str().find(" at RC").unwrap_or(rule.as_str().len());
                    let first=&rule.as_str()[..split];
                    let mut px=11;
                    while px>8&&crate::render::guide_text_width(first,px)>224{px-=1;}
                    w.renderer.guide_text(w.frame,(8,69),first,px,MUTED);
                    if split<rule.as_str().len() {
                        w.renderer.guide_text(w.frame,(8,84),&rule.as_str()[split+1..],11,MUTED);
                    }
                } else if matches!(d.best,Choice::Play(_)) {
                    w.renderer.guide_text(w.frame,(8,69),"Recorded recommendation above",11,MUTED);
                } else if let Some(count)=d.attempt.count
                    && let Some(rules)=crate::rules::Rules::for_profile(d.attempt.profile).with_decks(d.attempt.decks)
                    && d.attempt.policy==Policy::HiLo && crate::deviations::indices_supported(rules)
                    && let Some(tc)=count.integer_true_count(rules)
                {
                    w.renderer.guide_text(w.frame,(8,69),"If affordable: insure at TC+3 or above.",10,MUTED);
                    w.renderer.guide_text(w.frame,(8,84),text(&mut b,format_args!("at RC{:+} TC{:+}",count.running,tc)),11,MUTED);
                } else {paragraph(&mut w,69,d.explanation,11,2);}
            }
            w.coach_choice(8, "Use best action", a.selected == 1);
            w.coach_choice(124, "Play my choice", a.selected == 0);
            w.footer("GREY: NEXT   BLUE: PLAY")
        }
        View::ActionEv => {
            w.title("ACTION EV", None, false);
            ev(
                &mut w,
                a.live_ev,
                a.game.phase == Phase::Insurance,
                a.page,
                None,
            )
        }
        View::EvReview => {
            let d = a.training.newest(a.page).copied();
            w.title("EV REVIEW", None, false);
            ev(
                &mut w,
                d.and_then(|d| d.attempt.values),
                d.is_some_and(|d| matches!(d.attempt.choice, Choice::Insurance(_))),
                a.page,
                d,
            )
        }
        View::CountPractice => {
            w.title(
                "COUNT PRACTICE",
                Some("Checkpoints; each skill scores separately"),
                false,
            );
            w.list(
                &[
                    "Running count",
                    "Decks left",
                    "True count",
                    "Show count info",
                    "Count accuracy",
                    "Count history",
                    "Return",
                ],
                a.selected,
                None,
            )
        }
        View::CountAnswer => {
            w.title(kind(a.count_kind), None, false);
            if let Some(q) = a.count_practice.question() {
                if a.count_kind == Kind::Decks {
                    line(&mut w, 23, "Estimate the stack in decks");
                    let h = a.count_practice.stack_height(q.token).unwrap_or(1) as i32;
                    for (x, h) in [(10, 9), (70, h)] {
                        w.frame
                            .rect(x, 110 - h, 47, h, crate::canvas::rgb(191, 185, 161));
                        for y in (112 - h..110).step_by(3) {
                            w.frame.rect(x, y, 47, 1, crate::canvas::rgb(87, 82, 67))
                        }
                        w.frame.rect(x - 1, 107 - h, 49, 4, GOLD)
                    }
                    label(&mut w, 10, 83, "1 deck", 11, WHITE, false);
                    label(&mut w, 145, 53, "ANSWER", 11, MUTED, true);
                    label(
                        &mut w,
                        157,
                        76,
                        text(
                            &mut b,
                            format_args!("{}.{}", a.count_answer / 2, a.count_answer % 2 * 5),
                        ),
                        24,
                        GOLD,
                        true,
                    );
                } else {
                    if let Some(h) = q.given_half_decks {
                        line(
                            &mut w,
                            28,
                            text(
                                &mut b,
                                format_args!("Your RC / {:.1} decks", h as f64 / 2.0),
                            ),
                        )
                    } else {
                        line(&mut w, 28, "Enter the count you kept")
                    }
                    label(
                        &mut w,
                        90,
                        55,
                        text(&mut b, format_args!("{:+}", a.count_answer)),
                        26,
                        GOLD,
                        true,
                    );
                    label(
                        &mut w,
                        8,
                        92,
                        if a.count_kind == Kind::TrueCount {
                            "Drop decimals toward zero"
                        } else {
                            "Both buttons submit once"
                        },
                        11,
                        MUTED,
                        false,
                    )
                }
                if let Some(r) = a.count_practice.reference(q.token) {
                    label(
                        &mut w,
                        8,
                        108,
                        text(
                            &mut b,
                            format_args!(
                                "Help: RC {:+} / TC {:+}",
                                r.running,
                                r.given_index.or(r.physical_index).unwrap_or(0)
                            ),
                        ),
                        10,
                        MUTED,
                        false,
                    )
                }
            }
            w.footer("GREY: -   BLUE: +   BOTH: SUBMIT")
        }
        View::CountResult | View::CountHistory => count_result(
            &mut w,
            a.count_practice
                .newest(if a.view == View::CountHistory {
                    a.page
                } else {
                    0
                })
                .copied(),
            a.view == View::CountHistory,
        ),
        View::CountStats => {
            w.title(
                [
                    "COUNT ACCURACY",
                    "RUNNING COUNT",
                    "DECK ESTIMATE",
                    "TRUE COUNT",
                ][a.page.min(3)],
                None,
                false,
            );
            let s = a.count_practice.stats();
            counters(
                &mut w,
                if a.page == 0 {
                    s.all
                } else {
                    s.kinds[a.page - 1]
                },
            );
            w.footer("GREY: SKILL   BLUE: BACK")
        }
        View::CountInfo => {
            w.title(
                "COUNT INFO",
                Some("Exposed faces / physical undealt cards"),
                false,
            );
            let left = a.game.total_cards().saturating_sub(a.game.position) as u16;
            label(
                &mut w,
                8,
                33,
                text(&mut b, format_args!("RC {:+}", a.tracker.running_count())),
                23,
                GOLD,
                true,
            );
            if let Some(tc) = a.tracker.true_count(left) {
                label(
                    &mut w,
                    8,
                    62,
                    text(&mut b, format_args!("TC {:+.2}", tc)),
                    20,
                    WHITE,
                    true,
                )
            } else {
                line(&mut w, 62, "TC unavailable")
            }
            line(
                &mut w,
                92,
                text(&mut b, format_args!("Left {:.2} decks", left as f64 / 52.0)),
            );
            w.footer("BLUE: BACK")
        }
        View::Settings
        | View::Sound
        | View::AudioVolume
        | View::Display
        | View::Brightness
        | View::TableMenu
        | View::SessionMenu
        | View::SessionOverview
        | View::BankrollMenu
        | View::NewSessionConfirm
        | View::ResetStatsConfirm
        | View::HelpMenu
        | View::TrainingModes
        | View::LiveCounts
        | View::PracticeMenu
        | View::ProgressMenu
        | View::AdviceMenu
        | View::SoundCategories
        | View::SoundTests
        | View::HandProgress
        | View::CountProgress
        | View::WagerProgress
        | View::DeviationProgress => {}
        View::Profile => {
            w.title(
                "TABLE PROFILE",
                Some(text(
                    &mut b,
                    format_args!(
                        "{}D / {}",
                        a.pending_rules.decks,
                        TABLE_PRESET_LABELS[rule_preset_index(a.pending_rules.profile)]
                    ),
                )),
                false,
            );
            let mut min = Text::<40>::new();
            let _ = write!(min, "Minimum: {}", Cash(a.pending_rules.minimum, false));
            let mut max = Text::<40>::new();
            let _ = write!(max, "Maximum: {}", Cash(a.pending_rules.maximum, false));
            let mut depth = Text::<40>::new();
            let r = a.pending_rules;
            if r.cut_marker() < r.requested_cut_marker() {
                let _ = write!(depth, "Dealer cut: {}% (1D cap)", r.effective_penetration());
            } else {
                let _ = write!(depth, "Dealer cut: {}%", r.penetration);
            }
            w.list(
                &[
                    "Choose preset",
                    min.as_str(),
                    max.as_str(),
                    depth.as_str(),
                    if a.game.rules.decks == 1 {
                        "Solo table (one deck)"
                    } else {
                        "Other seats / your place"
                    },
                    "Review table cards",
                    "Apply profile",
                    "Return",
                ],
                a.selected,
                None,
            )
        }
        View::ProfilePreset => {
            w.title(
                "CHOOSE PRESET",
                Some(text(
                    &mut b,
                    format_args!(
                        "{}D / high limit = training examples",
                        a.pending_rules.decks
                    ),
                )),
                false,
            );
            w.list(&TABLE_PRESET_LABELS, a.selected, None)
        }
        View::ProfileDepth => {
            w.title(
                "DEALER CUT DEPTH",
                Some(if a.pending_rules.decks == 1 {
                    "1 deck: cut capped at 20 of 52 cards"
                } else {
                    "Marker controls when the next shoe starts"
                }),
                false,
            );
            w.list(
                &["50%", "60%", "70%", "75%", "80%", "85%", "90%", "Return"],
                a.selected,
                None,
            )
        }
        View::ShoeInfo => {
            w.title("SHOE INFORMATION", None, false);
            line(
                &mut w,
                28,
                text(
                    &mut b,
                    format_args!("Shoe {} / {} decks", a.game.shoe_number, a.game.rules.decks),
                ),
            );
            line(
                &mut w,
                48,
                text(
                    &mut b,
                    format_args!("Dealt {} / {}", a.game.position, a.game.total_cards()),
                ),
            );
            line(
                &mut w,
                68,
                text(
                    &mut b,
                    format_args!(
                        "Dealer marker {} / {} cards",
                        a.game.rules.cut_marker(),
                        a.game.total_cards()
                    ),
                ),
            );
            line(
                &mut w,
                88,
                if a.game.needs_shuffle() {
                    "Shuffle before next round"
                } else {
                    "Finish ordinary rounds before shuffle"
                },
            );
            w.footer("BLUE: BACK")
        }
        View::Rules => {
            w.title(
                "TABLE RULES",
                Some(text(
                    &mut b,
                    format_args!(
                        "{}D / {}",
                        a.game.rules.decks,
                        TABLE_PRESET_LABELS[rule_preset_index(a.game.rules.profile)]
                    ),
                )),
                false,
            );
            let r = a.game.rules;
            match a.page {
                0 => {
                    line(
                        &mut w,
                        35,
                        text(
                            &mut b,
                            format_args!(
                                "{} decks / dealer {}",
                                r.decks,
                                if r.hit_soft_17 {
                                    "hits soft 17"
                                } else {
                                    "stands soft 17"
                                }
                            ),
                        ),
                    );
                    line(
                        &mut w,
                        63,
                        text(
                            &mut b,
                            format_args!(
                                "Blackjack pays {}:{}",
                                r.blackjack_numerator, r.blackjack_denominator
                            ),
                        ),
                    );
                    line(
                        &mut w,
                        91,
                        text(
                            &mut b,
                            format_args!(
                                "Limits {} - {}",
                                Cash(r.minimum, false),
                                Cash(r.maximum, false)
                            ),
                        ),
                    )
                }
                1 => paragraph(
                    &mut w,
                    33,
                    "Double any initial two cards. Double after split follows the selected profile. Split to four hands; no resplitting aces. Split aces receive one card.",
                    13,
                    5,
                ),
                2 => paragraph(
                    &mut w,
                    33,
                    if r.late_surrender {
                        "Late surrender returns half the wager after dealer checks for blackjack. Unsplit initial hands only."
                    } else {
                        "Surrender is not available under this table profile."
                    },
                    13,
                    5,
                ),
                3 => paragraph(
                    &mut w,
                    33,
                    "US hole card and ace/ten peek. Insurance costs half the original wager and pays 2:1. Basic strategy declines this side bet.",
                    13,
                    5,
                ),
                _ => paragraph(
                    &mut w,
                    33,
                    "Virtual chips. Fresh session starts at $1000. Saves retain preferences and accuracy; shoe order, active hands and history stay in RAM.",
                    13,
                    5,
                ),
            }
            w.footer("GREY: PAGE   BLUE: BACK")
        }
        View::Session => {
            w.title(
                "SESSION TOTALS",
                Some(text(
                    &mut b,
                    format_args!(
                        "{} rounds / net {}",
                        a.game.rounds,
                        Cash(a.game.net(), true)
                    ),
                )),
                false,
            );
            w.list(
                &[
                    "Return",
                    "Bankroll details",
                    "Add $1000 chips",
                    "Session analysis",
                    "End session",
                ],
                a.selected,
                None,
            )
        }
        View::Bankroll => {
            w.title("BANKROLL", None, false);
            if a.page == 0 {
                line(
                    &mut w,
                    31,
                    text(
                        &mut b,
                        format_args!("Chips {}", Cash(a.game.bankroll, false)),
                    ),
                );
                line(
                    &mut w,
                    53,
                    text(
                        &mut b,
                        format_args!("Deposited {}", Cash(a.game.deposits, false)),
                    ),
                );
                line(
                    &mut w,
                    75,
                    text(
                        &mut b,
                        format_args!("Cashed out {}", Cash(a.game.cashouts, false)),
                    ),
                );
                line(
                    &mut w,
                    97,
                    text(&mut b, format_args!("Net {}", Cash(a.game.net(), true))),
                )
            } else {
                line(
                    &mut w,
                    32,
                    text(
                        &mut b,
                        format_args!("Wins {} / losses {}", a.game.wins, a.game.losses),
                    ),
                );
                line(
                    &mut w,
                    57,
                    text(
                        &mut b,
                        format_args!("Pushes {} / rounds {}", a.game.pushes, a.game.rounds),
                    ),
                );
                line(
                    &mut w,
                    82,
                    text(
                        &mut b,
                        format_args!("Committed {}", Cash(a.game.committed(), false)),
                    ),
                )
            }
            w.footer("GREY: PAGE   BLUE: BACK")
        }
        View::Cards => {
            let dealer = a.card_group == a.game.hand_count;
            w.title(
                if dealer {
                    "DEALER CARDS"
                } else {
                    "PLAYER CARDS"
                },
                Some("Only exposed faces are available"),
                false,
            );
            let h = if dealer {
                &a.game.dealer
            } else {
                &a.game.hands[a.card_group]
            };
            let visible = if dealer && !a.game.hole_visible {
                1
            } else {
                h.count()
            };
            for (i, c) in h
                .cards()
                .iter()
                .take(visible)
                .skip(a.card_page * 4)
                .take(4)
                .enumerate()
            {
                w.renderer
                    .card(w.frame, (13 + i as i32 * 55, 37), Some(*c), true)
            }
            label(
                &mut w,
                8,
                108,
                text(
                    &mut b,
                    format_args!("Group {} / {}", a.card_group + 1, a.game.hand_count + 1),
                ),
                10,
                MUTED,
                false,
            );
            w.footer("GREY: CARDS   BLUE: BACK")
        }
        View::Controls => {
            let page = a.page.min(CONTROLS_HELP_PAGES - 1);
            let title = if page == 4 {
                "OPENING SHORTCUTS"
            } else if page == 5 {
                "CHART CONTROLS"
            } else {
                "TWO BUTTONS"
            };
            let mut page_label = Text::<16>::new();
            let _ = write!(page_label, "{} / {}", page + 1, CONTROLS_HELP_PAGES);
            w.title(title, Some(page_label.as_str()), false);
            paragraph(
                &mut w,
                32,
                [
                    "GREY: hit. BLUE: stand/deal. At results, GREY changes bet for one hand or reviews split hands.",
                    "Hold GREY: menu at table; game in menus. Back: one level up. GREY moves; BLUE selects. Double/split/surrender come first.",
                    "At the table, hold BLUE to cycle Off, Test, Coach and Guide. Releasing a held button leaves the cards alone.",
                    "Count quizzes: GREY minus, BLUE plus; both submit once. Hold GREY cancels the question and returns to the game.",
                    "At Cut the Shoe, hold BLUE for deck count. On StickS3, hold GREY for 100% or 10% sound. Release before continuing.",
                    "Charts: GREY goes back a page; BLUE goes forward. Hold BLUE for larger sections and the key, or the full overview. Hold GREY for the game.",
                ][page],
                13,
                5,
            );
            w.footer("GREY: PAGE   BLUE: BACK")
        }
        View::Leave => {
            w.title(
                "END SESSION",
                Some("End this session and close the table"),
                false,
            );
            w.list(&["Keep playing", "End session"], a.selected, None)
        }
        View::Summary => {
            w.title(
                "SESSION COMPLETE",
                Some(text(
                    &mut b,
                    format_args!(
                        "Net {} / {} rounds",
                        Cash(a.game.net(), true),
                        a.game.rounds
                    ),
                )),
                false,
            );
            w.list(&["New $1000 session", "Table rules"], a.selected, None)
        }
        View::Refill => {
            w.title("ADD VIRTUAL CHIPS", None, false);
            label(&mut w, 8, 37, "REFILL $1000", 23, GOLD, true);
            line(&mut w, 75, "Session totals retain deposits");
            w.footer("BLUE: REFILL   HOLD GREY: GAME")
        }
        View::Notice => {
            w.title("TABLE NOTICE", None, false);
            paragraph(&mut w, 42, a.notice, 15, 4);
            w.footer("BLUE: RETURN")
        }
        #[cfg(feature = "dual-boot-preferences")]
        View::DualBoot => {}
        View::AnalysisMenu
        | View::AnalysisSummary
        | View::AnalysisGraph
        | View::LongRunEv
        | View::LongRunEvSetup
        | View::LongRunEvDetails
        | View::Reference
        | View::BasicReference
        | View::CountReference
        | View::FullStrategyChart
        | View::ChartGuide
        | View::OpeningDecks
        | View::AnalysisRounds
        | View::AnalysisAccuracy
        | View::AnalysisCosts
        | View::AnalysisDecisions
        | View::AnalysisAssumptions
        | View::DeviationPractice
        | View::DeviationTarget
        | View::DeviationQuestion
        | View::DeviationContext
        | View::DeviationReference
        | View::DeviationResult
        | View::DeviationStats
        | View::DeviationHistory
        | View::DeviationPolicy
        | View::TableSeats
        | View::SeatCards
        | View::WagerPractice
        | View::WagerAnswer
        | View::WagerHelp
        | View::WagerResult
        | View::WagerStats
        | View::WagerHistory
        | View::WagerPolicy
        | View::Cut
        | View::CardBackPreview
        | View::Table => {}
    }
    if let Some(m) = a.toast {
        w.mode_footer(m)
    }
}

#[cfg(test)]
mod coach_snapshot_tests {
    use super::{decision_chart_row, coach_strategy_line, coach_threshold_line};
    use crate::{cards::{Card, Hand}, deviations::Count, engine::{Action, Engine},
        rules::{Profile, Rules}, training::{Attempt, Choice, Mode, Model, Policy}};
    fn hand(ranks: &[u8]) -> Hand {
        let mut h = Hand::EMPTY; h.bet = 500;
        for (i, &rank) in ranks.iter().enumerate() {
            assert!(h.add(Card::from_id(rank - 2).unwrap(), i as u16));
        }
        h
    }
    #[test]
    fn recorded_count_rules_hand_and_legal_actions_own_review() {
        let snapshot = Count {running:6, undealt:156, decks:6, observed:6, shoe:100};
        let a = Attempt {token:1, round:1, hand_index:0, profile:Profile::SixH17,
            decks:6, hand:hand(&[10,2]), dealer_up:Card::from_id(1).unwrap(),
            legal_mask:31, choice:Choice::Play(Action::Stand), policy:Policy::HiLo,
            count:Some(snapshot), assisted:false, values:None};
        let mut model = Model::EMPTY; model.mode = Mode::Coach;
        let decision = model.record(a).decision.unwrap();
        let (row, rules) = decision_chart_row(decision).unwrap();
        assert_eq!(decision.best, Choice::Play(Action::Stand));
        assert_eq!(crate::guide::dealer_ranges(row.action_mask(Action::Stand)).as_str(), "3-6");
        let (tips, active) = row.learning_lines(Action::Stand,224);
        assert_eq!(tips[0].as_str(),"vs 3-6"); assert_eq!(tips[1].as_str(),"HIT all others");
        assert_eq!(active,1);
        // Current post-round state/count differ; the recorded row cannot read them.
        let mut live = Engine::new(999, Rules::for_profile(Profile::SixS17).with_decks(1).unwrap()).unwrap();
        live.hands[0] = hand(&[14,7]); live.bankroll = 0; live.rng = 777;
        let later_count = Count {running:0, observed:12, ..snapshot};
        let later_row = crate::guide::counted_chart_row(&a.hand,a.dealer_up,a.legal_mask,rules,later_count).unwrap().0;
        assert_eq!(later_row.current_action(),Action::Hit);
        assert_eq!(decision_chart_row(decision).unwrap().0,row);
        assert_eq!(decision.attempt.count,Some(snapshot)); assert_eq!(live.rng,777);
        let unfunded = Attempt {token:2, hand:hand(&[4,5]), dealer_up:Card::from_id(4).unwrap(),
            legal_mask:Action::Hit.bit()|Action::Stand.bit(), choice:Choice::Play(Action::Hit),
            policy:Policy::Basic, count:None, ..a};
        let saved = model.record(unfunded).decision.unwrap();
        let row = decision_chart_row(saved).unwrap().0;
        assert_eq!(row.action_mask(Action::Hit),0x3ff);
        live.bankroll = 100_000;
        assert!(live.bankroll >= unfunded.hand.bet);
        assert_eq!(crate::guide::chart_row(&unfunded.hand,unfunded.dealer_up,31,rules).unwrap().current_action(),Action::Double);
        assert_eq!(decision_chart_row(saved).unwrap().0,row);
        assert!(row.actions.iter().all(|&a|a==Action::Hit));
    }
    #[test]
    fn coach_check_line_teaches_saved_rule_without_unavailable_double_text() {
        let count = Count {running:6, undealt:156, decks:6, observed:6, shoe:100};
        let mut model=Model::EMPTY;model.mode=Mode::Coach;
        for (i,ranks,up,policy,saved_count,wrong,expected) in [
            (1,&[2,2,5][..],2,Policy::Basic,None,Action::Stand,"9: HIT against any dealer"),
            (2,&[2,3,6][..],6,Policy::Basic,None,Action::Stand,"11: HIT against any dealer"),
            (3,&[10,2][..],3,Policy::HiLo,Some(count),Action::Hit,"12: STAND vs dealer 3-6 at RC+6 TC+2"),
            (4,&[10,2][..],10,Policy::Basic,None,Action::Stand,"12: HIT except dealer 4-6"),
        ] {
            let attempt=Attempt {token:i,round:1,hand_index:0,profile:Profile::SixH17,decks:6,
                hand:hand(ranks),dealer_up:Card::from_id(up-2).unwrap(),
                legal_mask:Action::Hit.bit()|Action::Stand.bit(),choice:Choice::Play(wrong),
                policy,count:saved_count,assisted:false,values:None};
            let decision=model.record(attempt).decision.unwrap();assert!(!decision.correct);
            let line=coach_strategy_line(decision).unwrap();assert_eq!(line.as_str(),expected);
            assert!(!line.as_str().contains("unavailable")&&!line.as_str().contains("all others"));
            assert!(crate::render::guide_text_width(line.as_str(),8)<=224);
            if i==2 {assert!(decision.explanation.contains("Doubling is unavailable"));}
        }
    }
    #[test]
    fn coach_check_whole_counted_row_is_scoped_to_saved_rc_and_tc() {
        let mut model=Model::EMPTY;model.mode=Mode::Coach;
        for running in [-1,1] {
            let count=Count {running,undealt:156,decks:6,observed:6,shoe:100};
            for (token,ranks,up,wrong) in [(1,&[5,5,6][..],10,if running>0 {Action::Hit} else {Action::Stand}),(2,&[10,2][..],3,Action::Stand)] {
                let attempt=Attempt {token:token+if running>0 {2}else{0},round:1,hand_index:0,profile:Profile::SixH17,decks:6,
                    hand:hand(ranks),dealer_up:Card::from_id(up-2).unwrap(),
                    legal_mask:Action::Hit.bit()|Action::Stand.bit(),choice:Choice::Play(wrong),
                    policy:Policy::HiLo,count:Some(count),assisted:false,values:None};
                let decision=model.record(attempt).decision.unwrap();let line=coach_strategy_line(decision).unwrap();
                assert_eq!(count.integer_true_count(Rules::for_profile(Profile::SixH17)),Some(0));
                assert!(line.as_str().ends_with(if running>0 {" at RC+1 TC+0"} else {" at RC-1 TC+0"}));
                assert!(crate::render::guide_text_width(line.as_str(),8)<=224);
                if token==1 {assert_eq!(decision.best,Choice::Play(if running>0 {Action::Stand} else {Action::Hit}));}
                else {
                    assert_eq!(decision.best,Choice::Play(Action::Hit));
                    assert!(line.as_str().contains(if running<0 {"except dealer 5-6"} else {"except dealer 4-6"}));
                }
            }
        }
    }
    #[test]
    fn coach_minority_actions_name_the_dealer_cards_directly() {
        let mut model=Model::EMPTY;model.mode=Mode::Coach;
        let attempt=Attempt {token:11,round:1,hand_index:0,profile:Profile::SixH17,decks:6,
            hand:hand(&[10,6]),dealer_up:Card::from_id(8).unwrap(),legal_mask:31,
            choice:Choice::Play(Action::Stand),policy:Policy::Basic,count:None,assisted:false,values:None};
        let d=model.record(attempt).decision.unwrap();
        assert_eq!(coach_strategy_line(d).unwrap().as_str(),"16: SURRENDER vs dealer 9,10,Ace");
        let hit=Attempt {token:12,hand:hand(&[10,2]),legal_mask:Action::Hit.bit()|Action::Stand.bit(),..attempt};
        let d=model.record(hit).decision.unwrap();
        assert_eq!(coach_strategy_line(d).unwrap().as_str(),"12: HIT except dealer 4-6");
    }
    #[test]
    fn count_threshold_names_the_recorded_dealer_and_correct_boundary() {
        use crate::deviations::{IndexDecision,Threshold::*};
        for (threshold,reached,expected) in [
            (AtLeast(2),true,"vs 3: STAND at TC+2 or higher"),
            (AtLeast(2),false,"vs 3: HIT below TC+2"),
            (AtMost(-1),true,"vs 3: STAND at TC-1 or lower"),
            (AtMost(-1),false,"vs 3: HIT above TC-1"),
            (PositiveRunning,true,"vs 3: STAND at RC above 0"),
            (PositiveRunning,false,"vs 3: HIT at RC 0 or lower"),
            (NegativeRunning,true,"vs 3: STAND at RC below 0"),
            (NegativeRunning,false,"vs 3: HIT at RC 0 or higher"),
        ] {
            let line=coach_threshold_line(Card::from_id(1).unwrap(),if reached {Action::Stand} else {Action::Hit},IndexDecision {threshold,reached});
            assert_eq!(line.as_str(),expected);
            assert!(crate::render::guide_text_width(line.as_str(),10)<=224);
        }
    }
}

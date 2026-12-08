//! Approved compact table layout. Advice receives visible hand/upcard snapshots;
//! exposed-card accounting and assistance are returned explicitly to the UI.
use crate::{
    canvas::{Canvas, rgb},
    cards::Outcome,
    counting::Tracker,
    deviations::{self, Count},
    engine::{Action, Engine, Phase},
    guide,
    render::{Align, Renderer, TextStyle, text_height, text_width},
    strategy,
    text::{Cash, Text},
};
use core::fmt::Write;
const GOLD: u16 = rgb(255, 255, 0);
const WHITE: u16 = rgb(255, 255, 255);
const SECONDARY: u16 = rgb(164, 164, 164);
const MUTED: u16 = rgb(168, 155, 193);
const DARK: u16 = rgb(11, 8, 36);
const LINE: u16 = rgb(61, 49, 98);
const GREEN: u16 = rgb(71, 238, 151);
const RED: u16 = rgb(255, 91, 108);
pub use crate::training::{Mode, Policy};
#[derive(Clone, Copy)]
pub struct Reveal {
    pub progress: u8,
    pub bankroll: i64,
}
/// A publicly shown split draw, while the Engine may already be on the next hand.
/// Presentation only: never used to draw, decide or settle a hand.
#[derive(Clone, Copy)]
pub struct PlayerReveal<'a> {
    pub hand_index: usize,
    pub hand: &'a crate::cards::Hand,
}
#[derive(Clone, Copy)]
pub struct Options<'a> {
    pub mode: Mode,
    pub policy: Policy,
    pub normal_counter: u8,
    pub guide_counter: u8,
    pub reveal: Option<Reveal>,
    pub player_reveal: Option<PlayerReveal<'a>>,
    pub result_hand: usize,
    pub coach_review: bool,
    pub insurance_yes: bool,
    pub toast: Option<Mode>,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            policy: Policy::Basic,
            normal_counter: 0,
            guide_counter: 2,
            reveal: None,
            player_reveal: None,
            result_hand: 0,
            coach_review: false,
            insurance_yes: false,
            toast: None,
        }
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Exposure {
    pub play_assisted: bool,
    pub count_aids: u8,
}
struct Painter<'a> {
    frame: &'a mut Canvas,
    render: &'a mut Renderer,
}
impl Painter<'_> {
    fn toast(&mut self, mode: Option<Mode>) {
        if let Some(mode) = mode {
            self.frame.rect(164, 76, 76, 59, self.render.felt());
            self.label((202, 83), "MODE", 11, MUTED, true, Align::Center);
            self.label((202, 103), mode.name(), 17, GOLD, true, Align::Center);
        }
    }
    fn insurance_toast(&mut self, mode: Option<Mode>) {
        if let Some(mode) = mode {
            // Insurance always has two player cards, ending at x116. Keep the
            // transient mode label in the spare strip, never over the choices.
            self.frame.rect(120, 76, 42, 59, self.render.felt());
            self.label((141, 83), "MODE", 8, MUTED, true, Align::Center);
            self.label((141, 103), mode.name(), 11, GOLD, true, Align::Center);
        }
    }
    // Keep repeated label setup out of the small-display rendering paths.
    #[inline(never)]
    fn label(&mut self, p: (i32, i32), s: &str, size: u8, color: u16, bold: bool, align: Align) {
        self.render.text(
            self.frame,
            p,
            s,
            TextStyle {
                size,
                color,
                bold,
                align,
            },
        );
    }
    fn actions(&mut self, names: &[&str], selected: usize) {
        let count = names.len() as i32;
        if count == 0 {
            return;
        }
        let h = if count <= 2 {
            24
        } else if count == 3 {
            20
        } else {
            14
        };
        let start = 135 - count * h;
        for (i, name) in names.iter().enumerate() {
            let y = start + i as i32 * h;
            let active = i == selected;
            self.frame
                .rect(164, y, 76, h, if active { GOLD } else { DARK });
            if i + 1 < names.len() {
                self.frame.rect(164, y + h - 1, 76, 1, LINE)
            }
            let mut size = if count <= 2 { 18 } else { 14 };
            while size > 9
                && (text_width(name, size, true) > 72 || text_height(name, size, true) > h - 4)
            {
                size -= 1
            }
            self.label(
                (202, y + (h - text_height(name, size, true)) / 2),
                name,
                size,
                if active { rgb(0, 0, 0) } else { WHITE },
                true,
                Align::Center,
            );
        }
    }
    fn count(&mut self, g: &Engine, t: &Tracker, o: Options, exposure: &mut Exposure, y: i32) {
        let display = if o.mode == Mode::Guide {
            o.guide_counter
        } else {
            o.normal_counter
        };
        if display == 0 {
            return;
        }
        exposure.count_aids |= if display == 2 { 7 } else { 1 };
        let mut text = Text::<48>::new();
        let _ = write!(text, "RC{:+}", t.running_count());
        if display == 2 {
            if let Some(tc) = t.true_count((g.total_cards() - g.position) as u16) {
                if o.mode == Mode::Guide {
                    let _ = write!(text, " TC{:+}", t.running_count() as i32 * 52 / (g.total_cards() - g.position) as i32);
                } else {
                    let _ = write!(text, " TC{:+.1}", tc);
                }
            } else { let _ = text.write_str(" TC --"); }
        }
        let mut size = 11;
        while size > 8 && crate::render::guide_text_width(text.as_str(), size) > 77 { size -= 1; }
        let width = crate::render::guide_text_width(text.as_str(), size);
        self.render.guide_text(self.frame, (237 - width, y), text.as_str(), size, MUTED);
        if o.reveal.is_none() && matches!(g.phase, Phase::Player | Phase::Insurance) {
            exposure.play_assisted = true
        }
    }
    #[inline(never)]
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    fn guide(
        &mut self,
        g: &Engine,
        t: &Tracker,
        o: Options,
        exposure: &mut Exposure,
        insurance: bool,
    ) {
        let Some(up) = g.dealer.cards().first().copied() else {
            return;
        };
        let Some(h) = g.hands.get(g.active) else {
            return;
        };
        let count = Count {
            running: t.running_count(),
            undealt: (g.total_cards() - g.position) as u16,
            decks: t.decks(),
            observed: t.observed_count(),
            shoe: if t.shoe_number() == g.shoe_number {
                t.shoe_number()
            } else {
                0
            },
        };
        let advice = if o.policy == Policy::HiLo {
            deviations::recommend(h, up, g.legal_mask(), g.rules, count)
        } else {
            deviations::Advice {
                play: strategy::recommend(h, up, g.legal_mask(), g.rules),
                integer_true_count: None,
                change: None,
            }
        };
        if !insurance && advice.play.is_none() {
            return;
        }
        exposure.play_assisted = true;
        let affordable = g.bankroll >= g.hands[0].bet / 2;
        let side = if o.policy == Policy::HiLo {
            deviations::insurance(affordable, g.rules, count)
        } else {
            None
        };
        if !insurance {
            let row=if o.policy==Policy::HiLo {
                let Some((counted,aids))=guide::counted_chart_row(h,up,g.legal_mask(),g.rules,count) else{return;};
                exposure.count_aids|=aids;counted
            }else{
                let Some(basic_row)=guide::chart_row(h,up,g.legal_mask(),g.rules) else{return;};
                basic_row
            };
            let mut text = Text::<64>::new();
            // The recommendation owns the right column. Teach the chart in
            // the unused strip beside the dealer, away from the large action.
            if g.hand_count > 1 {
                let _ = write!(text, "HAND {}/{}", g.active + 1, g.hand_count);
                self.label((82, if o.guide_counter != 0 { 25 } else { 1 }), text.as_str(), 9, SECONDARY, false, Align::Left);
            }
            let mut hand_context=Text::<32>::new();
            if o.policy==Policy::HiLo && o.guide_counter==2 {
                match row.kind {
                    guide::RowKind::Hard(n)=>{let _=write!(hand_context,"HARD {n}");}
                    guide::RowKind::Soft(n)=>{let _=write!(hand_context,"SOFT {n}");}
                    guide::RowKind::Pair(11)=>{let _=hand_context.write_str("PAIR As");}
                    guide::RowKind::Pair(n)=>{let _=write!(hand_context,"PAIR {n}s");}
                }
                if let Some(tc)=count.integer_true_count(g.rules) {let _=write!(hand_context," TC{:+}",tc);}
                if crate::render::guide_text_width(hand_context.as_str(),9)>75 {hand_context.clear();let _=hand_context.write_str(row.context().as_str());}
            } else {let _=hand_context.write_str(row.context().as_str());}
            self.render.guide_text(self.frame,(164,56),hand_context.as_str(),9,SECONDARY);
            let best = action_name(advice.play.unwrap().best);
            // Surrender is available only on the original two-card hand.
            // Its longer word can use the otherwise empty space beside that pair.
            let wide = advice.play.unwrap().best == Action::Surrender && h.count() == 2;
            let left = if wide { 120 } else { 164 };
            let width = if wide { 119 } else { 75 };
            let mut px = 24;
            while px > 10 && text_width(best, px, true) > width { px -= 1; }
            self.label((left, 70), best, px, GOLD, true, Align::Left);
            let width=if h.count()==2 {119} else {75};
            let (mut tips,active_mask)=row.learning_lines(advice.play.unwrap().best,width);
            let note=row.availability_note(h,g.rules);
            let n=tips.iter().filter(|t|!t.as_str().is_empty()).count();
            if n<4 {
                if let Some(note)=note {let _=tips[n].write_str(note);}
                else if g.rules.decks==1 && o.policy==Policy::HiLo {let _=tips[n].write_str("1D: BASIC ONLY");}
            }
            let rows=tips.iter().filter(|t|!t.as_str().is_empty()).count();
            let mut px=if rows>=5 {9}else{10};
            while px>9 && tips.iter().any(|s|crate::render::guide_text_width(s.as_str(),px)>width) {px-=1;}
            let widest=tips.iter().map(|t|crate::render::guide_text_width(t.as_str(),px)).max().unwrap_or(0);
            let x=164.min(239-widest);
            let (top,pitch)=if rows>=5 {(90,9)}else if rows==4 {(96,10)}else{(99,12)};
            for(i,t)in tips.iter().enumerate(){
                if !t.as_str().is_empty(){self.render.guide_text(self.frame,(x,top+i as i32*pitch),t.as_str(),px,if active_mask & (1<<i)!=0 {GOLD}else{SECONDARY});}
            }
            if h.count()>6 {
                text.clear();let _=write!(text,"TOTAL {}",h.total());
                self.label((82,if o.guide_counter != 0 { if g.hand_count > 1 { 38 } else { 25 } } else if g.hand_count>1 {14}else{1}),text.as_str(),10,WHITE,false,Align::Left);
            }
            return;
        }
        // Insurance keeps its full-size choices and its separate advice strip.
        let counted = side.is_some();
        // Keep the original prompt, money and count HUD independent of advice.
        // Dealer cards finish at x75; this strip ends before the right column.
        self.label((82, 1), if g.rules.decks == 1 && o.policy == Policy::HiLo {
            "1D BASIC MOVE"
        } else if counted { "HI-LO ADVICE" } else { "BASIC ADVICE" },
            9, MUTED, true, Align::Left);
        self.label((82, 13), if side == Some(true) { "INSURE" } else { "DECLINE" },
            14, GOLD, true, Align::Left);
        let mut text = Text::<128>::new();
        let why = if counted {
            exposure.count_aids |= 4;
            let tc = count.integer_true_count(g.rules).unwrap();
            if tc >= 3 && !affordable {
                let _ = write!(text, "Not funded\nNeed {}", Cash(g.hands[0].bet / 2, false));
            } else {
                let _ = write!(text, "TC{:+} {} +3\n{}", tc,
                    if side == Some(true) { ">=" } else { "<" },
                    if side == Some(true) { "Index reached" } else { "Index not met" });
            }
            text.as_str()
        } else { "Basic policy:\nno side bet" };
        for (i, line) in why.split('\n').take(2).enumerate() {
            let mut size = 9;
            while size > 7 && text_width(line, size, false) > 71 { size -= 1; }
            self.label((82, 29 + i as i32 * 10), line, size, WHITE, false, Align::Left);
        }
    }
}
pub fn action_name(a: Action) -> &'static str {
    match a {
        Action::Hit => "HIT",
        Action::Stand => "STAND",
        Action::Double => "DOUBLE",
        Action::Split => "SPLIT",
        Action::Surrender => "SURRENDER",
    }
}
fn outcome_name(o: Outcome) -> &'static str {
    match o {
        Outcome::Pending => "PLAYING",
        Outcome::Win => "WIN",
        Outcome::Loss => "LOSE",
        Outcome::Push => "PUSH",
        Outcome::Blackjack => "BLACKJACK",
        Outcome::Bust => "BUST",
        Outcome::Surrender => "SURRENDER",
    }
}
pub fn draw(
    frame: &mut Canvas,
    render: &mut Renderer,
    g: &Engine,
    tracker: &mut Tracker,
    o: Options,
) -> Exposure {
    // Initial extra-seat cards are presented by the App carousel. Until all
    // have appeared, neither a full count nor a stale count may be shown.
    let mut o = o;
    if g.extra_seats > 0 && o.reveal.is_some() {
        o.normal_counter = 0;
        o.guide_counter = 0;
    }
    let player_draw = o.player_reveal.is_some();
    let chart_guide = o.mode == Mode::Guide && g.phase == Phase::Player && !player_draw && o.reveal.is_none() && o.toast.is_none();
    if !player_draw { tracker.ensure_shoe(g.rules.decks, g.shoe_number); }
    if g.uses_extended_shoe() && o.reveal.is_none() && !player_draw {
        g.observe_exposed(tracker);
    }
    let mut exposure = Exposure::default();
    let mut p = Painter { frame, render };
    p.frame.clear(p.render.felt());
    let mut text = Text::<64>::new();
    let _ = write!(
        text,
        "{}",
        Cash(o.reveal.map_or_else(
            || if player_draw && g.phase == Phase::Result { g.bankroll - g.round_return } else { g.bankroll },
            |r| r.bankroll,
        ), false)
    );
    let mut size = 24;
    let minimum_size = if g.phase == Phase::Insurance { 7 } else { 10 };
    while size > minimum_size && text_width(text.as_str(), size, true) > 77 {
        size -= 1
    }
    p.label((237, 1), text.as_str(), size, GOLD, true, Align::Right);
    let show = o.player_reveal.map_or_else(
        || if g.phase == Phase::Player { g.active } else { o.result_hand },
        |r| r.hand_index,
    )
    .min(g.hand_count.saturating_sub(1));
    let bet = if let Some(r) = o.player_reveal {
        r.hand.bet
    } else if g.phase == Phase::Result && g.hand_count > 0 {
        g.hands[show].bet
    } else if g.between_rounds() {
        g.selected_bet
    } else if g.hand_count > 0 {
        g.hands[show].bet
    } else {
        g.selected_bet
    };
    text.clear();
    let _ = write!(text, "BET {}", Cash(bet, false));
    size = 20;
    while size > 10 && text_width(text.as_str(), size, true) > 77 {
        size -= 1
    }
    p.label(
        (237, 24),
        text.as_str(),
        size,
        WHITE,
        true,
        Align::Right,
    );
    let count_y=(24+text_height(text.as_str(),size,true)+2).min(43);
    if g.hand_count == 0 {
        p.count(g, tracker, o, &mut exposure, count_y);
        p.label(
            (80, 55),
            if g.bankroll < g.rules.minimum {
                "OUT OF CHIPS"
            } else {
                "READY TO PLAY"
            },
            12,
            GOLD,
            true,
            Align::Center,
        );
        p.label(
            (80, 77),
            if g.bankroll < g.rules.minimum {
                "BLUE: REFILL $1000"
            } else {
                "GREY: CHANGE BET"
            },
            10,
            WHITE,
            true,
            Align::Center,
        );
        p.actions(
            &[if g.bankroll < g.rules.minimum {
                "REFILL $1000"
            } else if g.phase == Phase::Cut {
                "CUT SHOE"
            } else {
                "DEAL"
            }],
            0,
        );
        p.toast(o.toast);
        return exposure;
    }
    let show_hole = g.hole_visible && o.reveal.is_none() && !player_draw;
    let dealer_visible = if let Some(r) = o.reveal {
        if r.progress >= 4 {
            2
        } else if r.progress >= 2 {
            1
        } else {
            0
        }
    } else if show_hole {
        g.dealer.count()
    } else {
        g.dealer.count().min(2)
    };
    let ds = dealer_visible.saturating_sub(6);
    let dc = dealer_visible - ds;
    let step = match dc { 0..=3 => 37, 4 => 30, 5 => 26, _ => 23 };
    for i in ds..dealer_visible {
        let hidden = i == 1 && !show_hole;
        p.render.card(
            p.frame,
            (3 + (i - ds) as i32 * step, 0),
            if hidden {
                None
            } else {
                Some(g.dealer.cards()[i])
            },
            true,
        );
        if !hidden && !g.uses_extended_shoe() && !player_draw {
            tracker.observe(g.dealer.positions()[i], g.dealer.cards()[i]);
        }
    }
    let h = o.player_reveal.map_or(&g.hands[show], |r| r.hand);
    let visible = if let Some(r) = o.reveal {
        if r.progress >= 3 {
            2
        } else if r.progress >= 1 {
            1
        } else {
            0
        }
    } else {
        h.count()
    };
    let start = visible.saturating_sub(6);
    let count = visible - start;
    let step = match count {
        0..=2 => 58,
        3 => 44,
        4 => 33,
        5 => 25,
        _ => 20,
    };
    for i in start..visible {
        p.render.card(
            p.frame,
            (3 + (i - start) as i32 * step, 53),
            Some(h.cards()[i]),
            false,
        );
        if !g.uses_extended_shoe() && !player_draw {
            tracker.observe(h.positions()[i], h.cards()[i]);
        }
    }
    if !player_draw { p.count(g, tracker, o, &mut exposure, count_y); }

    if g.hand_count > 1 && !chart_guide {
        text.clear();
        let _ = write!(text, "HAND {}/{}", show + 1, g.hand_count);
        p.label(
            (164, if g.phase == Phase::Result && !player_draw { 55 } else { 58 }),
            text.as_str(), if g.phase == Phase::Result && !player_draw { 11 } else { 13 },
            GOLD, true, Align::Left,
        );
    } else if start > 0 && !chart_guide {
        text.clear();
        let _ = write!(text, "+{} CARDS", start);
        p.label((164, 58), text.as_str(), 13, MUTED, false, Align::Left);
    }
    if o.reveal.is_none() && !player_draw && g.phase == Phase::Result {
        let outcome = if h.outcome == Outcome::Blackjack {
            if g.rules.blackjack_numerator == 6 {
                "BJ 6:5"
            } else {
                "BJ 3:2"
            }
        } else if h.outcome == Outcome::Surrender {
            "SURR"
        } else {
            outcome_name(h.outcome)
        };
        p.label(
            (237, 70),
            if o.coach_review { "BLUE:REVIEW" } else if g.hand_count > 1 { "GREY:HAND BLUE:DEAL" } else { "GREY:BET BLUE:DEAL" },
            7, MUTED, false, Align::Right,
        );
        let hand_net = h.returned - h.bet;
        let split = g.hand_count > 1;
        let combined = g.insured && !split;
        let result_net = if combined { g.round_net } else { hand_net };
        text.clear();
        if split || combined {
            let _ = write!(text, "{} {}", if combined { "NET" } else { outcome }, Cash(result_net, true));
        } else {
            let _ = write!(text, "{}", Cash(result_net, true));
        }
        size = if split { 12 } else if combined { 18 } else { 22 };
        while size > if split { 8 } else { 10 } && text_width(text.as_str(), size, true) > 77 {
            size -= 1
        }
        p.label(
            (237, 82), text.as_str(), size,
            if result_net >= 0 { GREEN } else { RED }, true, Align::Right,
        );
        if !split && !combined {
            size = 18;
            while size > 10 && text_width(outcome, size, true) > 77 { size -= 1; }
            p.label((237, 111), outcome, size, GOLD, true, Align::Right);
        }
        if split {
            text.clear();
            let _ = write!(text, "ROUND {}", Cash(g.round_net, true));
            size = 10;
            while size > 7 && text_width(text.as_str(), size, true) > 77 { size -= 1; }
            p.label(
                (237, 98), text.as_str(), size,
                if g.round_net >= 0 { GREEN } else { RED }, true, Align::Right,
            );
        }
        if g.insured {
            text.clear();
            let insurance_net = if g.dealer.natural() { g.insurance * 2 } else { -g.insurance };
            if !split {
                let _ = write!(text, "{outcome} / ");
            }
            let _ = write!(text, "INS {}", Cash(insurance_net, true));
            let mut px = 9;
            while px > 7 && text_width(text.as_str(), px, false) > 77 { px -= 1; }
            p.label((237, if split { 115 } else { 111 }), text.as_str(), px, MUTED, false, Align::Right);
        }
    }
    if player_draw {
        let status = if h.total() > 21 { "BUST" } else if h.doubled { "DOUBLE" } else if h.total() == 21 { "21" } else if o.mode == Mode::Guide { "DEALING" } else { "DRAW" };
        p.label((202, 82), status, 16, if h.total() > 21 { RED } else { GOLD }, true, Align::Center);
        text.clear();
        let _ = write!(text, "TOTAL {}", h.total());
        p.label((202, 107), text.as_str(), 12, WHITE, true, Align::Center);
    } else if o.reveal.is_some() {
        p.label((202, 100), "DEALING", 14, GOLD, true, Align::Center);
    } else {
        match g.phase {
            Phase::Player => {
                if o.toast.is_none() && o.mode == Mode::Guide {
                    p.guide(g, tracker, o, &mut exposure, false)
                }
            }
            Phase::Insurance => {
                text.clear();
                let _ = write!(text, "YES {}", Cash(g.hands[0].bet / 2, false));
                let names = ["DECLINE", text.as_str()];
                if o.mode == Mode::Guide {
                    p.guide(g, tracker, o, &mut exposure, true);
                }
                p.label((202, 65), "INSURE?", 14, GOLD, true, Align::Center);
                p.actions(&names, usize::from(o.insurance_yes));
            }
            Phase::Dealer => {
                p.label((202, 82), "DEALER", 14, GOLD, true, Align::Center);
                p.label((202, 105), "PLAYS", 14, GOLD, true, Align::Center);
            }
            Phase::Result => {}
            _ => p.actions(&["DEAL"], 0),
        }
    }
    if g.phase == Phase::Insurance && o.reveal.is_none() {
        p.insurance_toast(o.toast);
    } else {
        p.toast(o.toast);
    }
    exposure
}

// RESUME10 Reveal
impl crate::resume_private::Wire for Reveal {
    fn initial() -> Self {
        Self {
            progress: crate::resume_private::Wire::initial(),
            bankroll: crate::resume_private::Wire::initial(),
        }
    }
    fn put(&self, w: &mut crate::resume_private::Writer) -> crate::resume_private::Result<()> {
        let Self { progress, bankroll } = self;
        progress.put(w)?;
        bankroll.put(w)?;
        Ok(())
    }
    fn get(r: &mut crate::resume_private::Reader) -> crate::resume_private::Result<Self> {
        Ok(Self {
            progress: crate::resume_private::Wire::get(r)?,
            bankroll: crate::resume_private::Wire::get(r)?,
        })
    }

    fn read_into(
        &mut self,
        r: &mut crate::resume_private::Reader,
    ) -> crate::resume_private::Result<()> {
        let Self { progress, bankroll } = self;
        progress.read_into(r)?;
        bankroll.read_into(r)?;
        Ok(())
    }
}

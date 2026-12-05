//! Small simulation controller. Reports and runner buffers stay with the host.
use crate::{
    app::{App, View, menu_ui::MenuSpec},
    controls::{Event, Key},
    reference_studies::{self, Selection},
    render::{Align, TextStyle, text_height, text_width},
    rules::{MAX_BANK, Profile, Rules},
    simulation::{Config, Plan, Point, Progress, Report, SamplingWindow, Status},
    simulation_chart::{self as chart, Bands, Clip, Data, Grouped, Money, Paint, Viewport, YScale},
    simulation_runtime::{Command, Error, Origin},
    text::Text,
};
use core::fmt::Write;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Menu {
    Suggested,
    Actions,
    Learn,
    Compare,
    Explore,
    Run,
    ReplaceRun,
    Inputs,
    Session,
    Betting,
    Table,
    Sampling,
    Recorded,
    Balance,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Detail {
    Results,
    Inspect,
    Help,
    Progress,
    Number,
    Bankroll,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Field {
    Rounds,
    Bankroll,
    Unit,
    Minimum,
    Maximum,
    Ramp(u8),
    Sessions,
    Seed,
    Penetration,
    Increment,
    GoToRound,
    YLower,
    YUpper,
    YLoss,
    YGain,
}
#[derive(Clone, Copy, Debug)]
pub struct Editor {
    pub field: Field,
    pub digits: [u8; 20],
    pub len: u8,
    pub focus: u8,
    pub minimum: u64,
    pub maximum: u64,
    pub multiple: u64,
    pub parent: Menu,
}
impl Editor {
    const EMPTY: Self = Self {
        field: Field::Rounds,
        digits: [0; 20],
        len: 1,
        focus: 0,
        minimum: 0,
        maximum: 0,
        multiple: 1,
        parent: Menu::Session,
    };
    fn new(
        field: Field,
        value: u64,
        minimum: u64,
        maximum: u64,
        multiple: u64,
        parent: Menu,
    ) -> Self {
        let mut e = Self {
            field,
            minimum,
            maximum,
            multiple,
            parent,
            ..Self::EMPTY
        };
        let mut limit = maximum;
        e.len = 1;
        while limit >= 10 {
            limit /= 10;
            e.len += 1;
        }
        let mut remaining = value;
        for digit in e.digits[..usize::from(e.len)].iter_mut().rev() {
            *digit = (remaining % 10) as u8;
            remaining /= 10;
        }
        e
    }
    pub fn value(&self) -> Option<u64> {
        self.digits[..usize::from(self.len)]
            .iter()
            .try_fold(0u64, |v, d| v.checked_mul(10)?.checked_add(u64::from(*d)))
    }
    fn title(&self) -> &'static str {
        match self.field {
            Field::Rounds => "ROUNDS PER SESSION",
            Field::Bankroll => "STARTING BALANCE ($)",
            Field::Increment => "BET INCREMENT ($)",
            Field::Unit => "BASE UNIT ($)",
            Field::Minimum => "TABLE MINIMUM ($)",
            Field::Maximum => "TABLE MAXIMUM ($)",
            Field::Ramp(_) => "BET RAMP MULTIPLIER",
            Field::Sessions => "SIMULATED SESSIONS",
            Field::Seed => "REPLAY SEED",
            Field::Penetration => "CUT MARKER (%)",
            Field::GoToRound => "GO TO ROUND",
            Field::YLower => "LOWER BALANCE ($)",
            Field::YUpper => "UPPER BALANCE ($)",
            Field::YLoss => "MAXIMUM LOSS ($)",
            Field::YGain => "MAXIMUM GAIN ($)",
        }
    }
    fn purpose(&self) -> &'static str {
        match self.field {
            Field::Rounds => "Maximum length of each session",
            Field::Bankroll => "Money available before stopping",
            Field::Unit => "One unit of the bet ramp",
            Field::Minimum => "Stop below this balance",
            Field::Maximum => "Caps the initial wager",
            Field::Ramp(_) => "Multiplier of the base wager",
            Field::Sessions => "More repeats reduce sampling noise",
            Field::Seed => "Replay the same simulated sessions",
            Field::Penetration => "Requested share of the shoe dealt",
            Field::Increment => "Round bets down to this chip step",
            Field::GoToRound => "Select the nearest stored round",
            Field::YLower => "Balance at the bottom of the graph",
            Field::YUpper => "Balance at the top of the graph",
            Field::YLoss => "Amount shown below zero gain/loss",
            Field::YGain => "Amount shown above zero gain/loss",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Metadata {
    pub config: Config,
    pub origin: Origin,
    pub completed_sessions: u16,
    pub actual_rounds: u64,
    pub stopped_sessions: u16,
    pub point_count: usize,
    pub selected: Point,
    pub endpoint: Point,
    pub window: SamplingWindow,
}
#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub custom_context: bool,
    pub draft: Config,
    pub recorded: Selection,
    pub viewport: Viewport,
    pub metadata: Option<Metadata>,
    pub progress: Option<Progress>,
    pub menu: Menu,
    pub detail: Detail,
    pub detail_page: u8,
    pub detail_parent: Menu,
    pub graph_menu: Menu,
    pub graph_focus: u8,
    pub inspect_graph: bool,
    /// A setup shortcut returns to its exact story page, or 255 for the graph.
    setup_origin: Option<u8>,
    pub editor: Editor,
    pub error: Option<&'static str>,
    pub command: Option<Command>,
    pending_study: Option<Selection>,
    pending_round: Option<u32>,
    pending_focus: bool,
    pub visible_rounds: Option<(u32, u32)>,
    pub manual_y: chart::Bounds,
    pub last_y: chart::Bounds,
}
impl Model {
    pub const EMPTY: Self = Self {
        custom_context: false,
        draft: Config::DEFAULT,
        recorded: Selection::DEFAULT,
        viewport: Viewport::new(0),
        metadata: None,
        progress: None,
        menu: Menu::Actions,
        detail: Detail::Results,
        detail_page: 0,
        detail_parent: Menu::Actions,
        graph_menu: Menu::Actions,
        graph_focus: 0,
        inspect_graph: false,
        setup_origin: None,
        editor: Editor::EMPTY,
        error: None,
        command: None,
        pending_study: None,
        pending_round: None,
        pending_focus: false,
        visible_rounds: None,
        manual_y: chart::Bounds {
            low: 0,
            high: 200_000,
        },
        last_y: chart::Bounds {
            low: 0,
            high: 200_000,
        },
    };
}
impl Model {
    fn graph_label(&self) -> &'static str {
        match self.graph_menu {
            Menu::Compare => "COMPARE",
            Menu::Explore => "EXPLORE",
            _ => "MENU",
        }
    }
}

pub struct ChartReport<'a>(pub &'a Report, pub Origin, pub &'static str, pub bool);
impl Data for ChartReport<'_> {
    fn len(&self) -> usize {
        self.0.point_count
    }
    fn point(&self, index: usize) -> chart::Point {
        let p = self.0.points[index];
        let offset = if self.changes() {
            self.0.config.starting_bankroll
        } else {
            0
        };
        chart::Point {
            round: p.round,
            mean: p.mean - offset,
            median: p.median - offset,
            p10: p.p10 - offset,
            p25: p.p25 - offset,
            p75: p.p75 - offset,
            p90: p.p90 - offset,
        }
    }
    fn start_cents(&self) -> i64 {
        if self.changes() {
            0
        } else {
            self.0.config.starting_bankroll
        }
    }
    fn title(&self) -> &str {
        if matches!(self.1, Origin::Recorded(selection) if reference_studies::is_comparison(selection))
        {
            if self.0.config.starting_bankroll == 100_000 {
                "Start $1,000"
            } else {
                "Start $10,000"
            }
        } else {
            self.0.config.plan.label()
        }
    }
    fn badge(&self) -> Option<(&str, u16)> {
        Some((
            match self.1 {
                Origin::Recorded(_) => {
                    if self.3
                        && matches!(self.1, Origin::Recorded(s) if reference_studies::is_comparison(s))
                    {
                        "PAIRED"
                    } else if self.3 {
                        "EXAMPLES"
                    } else {
                        "POINTS"
                    }
                }
                Origin::Computed => "YOUR RUN",
            },
            self.0.completed_sessions,
        ))
    }
    fn browse_mode(&self) -> bool {
        self.3
    }
    fn setup(&self) -> Option<(u8, i64, i64)> {
        Some((
            self.0.config.rules.decks,
            self.0.config.base_unit,
            self.0.config.starting_bankroll,
        ))
    }
    fn common_bounds(&self) -> Option<chart::Bounds> {
        match self.1 {
            Origin::Recorded(selection) if reference_studies::is_comparison(selection) => {
                reference_studies::comparison_change_bounds(selection.horizon)
                    .ok()
                    .map(|(low, high)| chart::Bounds::new(low, high))
            }
            _ => None,
        }
    }
    fn stopping(&self, index: usize) -> Option<(u16, u16)> {
        match self.1 {
            Origin::Recorded(selection) if reference_studies::is_comparison(selection) => self
                .0
                .points()
                .get(index)
                .map(|point| (point.below_minimum, self.0.completed_sessions)),
            _ => None,
        }
    }
    fn changes(&self) -> bool {
        change_origin(self.1)
    }
    fn menu_label(&self) -> &str {
        self.2
    }
    fn round_limit(&self) -> u32 {
        self.0.config.rounds
    }
}
// A recognizable short session comes before the long-run research examples.
const OPENING_STUDY: Selection = Selection {
    scenario: reference_studies::DEFAULT_SCENARIO,
    plan: Plan::HiLoRamp,
    horizon: 0,
};

fn change_origin(origin: Origin) -> bool {
    matches!(origin, Origin::Recorded(selection) if reference_studies::is_comparison(selection))
}
fn change_model(model: &Model) -> bool {
    model.metadata.is_some_and(|m| change_origin(m.origin))
}
fn plan_next(plan: Plan) -> Plan {
    match plan {
        Plan::Basic => Plan::HiLoFlat,
        Plan::HiLoFlat => Plan::HiLoRamp,
        Plan::HiLoRamp => Plan::Basic,
    }
}
fn profile_next(profile: Profile) -> Profile {
    match profile {
        Profile::SixH17 | Profile::EightH17 => Profile::SixS17,
        Profile::SixS17 => Profile::SixNoSurrender,
        Profile::SixNoSurrender => Profile::SixNoDas,
        Profile::SixNoDas => Profile::SixSixFive,
        Profile::SixSixFive => Profile::SixH17,
    }
}
fn apply_profile(old: Rules, profile: Profile) -> Rules {
    Rules {
        decks: old.decks,
        minimum: old.minimum,
        maximum: old.maximum,
        penetration: old.penetration,
        ..Rules::for_profile(profile)
    }
}
fn deck_next(deck: u8) -> u8 {
    match deck {
        1 => 6,
        6 => 8,
        _ => 1,
    }
}
fn rules_name(rules: Rules) -> Text<64> {
    let mut s = Text::new();
    let _ = write!(
        s,
        "{} / {} / {} / {}:{}",
        if rules.hit_soft_17 { "H17" } else { "S17" },
        if rules.double_after_split {
            "DAS"
        } else {
            "no DAS"
        },
        if rules.late_surrender {
            "surrender"
        } else {
            "no surrender"
        },
        rules.blackjack_numerator,
        rules.blackjack_denominator
    );
    s
}
fn menu_labels(menu: Menu) -> &'static [&'static str] {
    match menu {
        Menu::Suggested => &[
            "100 rounds / $1,000",
            "1,000 rounds / $1,000",
            "10,000 rounds / $1,000",
            "Compare $1k / $10k",
            "Edit your simulation",
            "Useful info",
            "All setups",
            "Back",
        ],
        Menu::ReplaceRun => &["Keep current run", "Open study and stop run"],
        Menu::Actions => &[
            "Understand results",
            "Compare & simulate",
            "Explore graph",
            "Back to graph",
        ],
        Menu::Learn => &[
            "Bankroll & risk",
            "Results",
            "Why the lines move",
            "Read the graph",
            "Setup & samples",
            "Model limits",
            "Back to graph",
        ],
        Menu::Compare => &[
            "Basic, fixed bet",
            "Hi-Lo, fixed bet",
            "Hi-Lo, counted bets",
            "Bankroll $1k vs $10k",
            "Table & length",
            "Your simulation",
            "Current run",
            "Back to graph",
        ],
        Menu::Explore => &[
            "Inspect graph",
            "Zoom in",
            "Zoom out",
            "Reset graph",
            "Go to round",
            "Scale & bands",
            "More points here (replay)",
            "Round details",
            "Browse graphs",
            "Back to graph",
        ],
        Menu::Run => &[
            "Pause / resume",
            "Stop and keep results",
            "Update results now",
            "View graph",
            "Edit next simulation",
            "Back",
        ],
        Menu::Balance => &[
            "Fit all outcomes",
            "Focus average / median",
            "Outcome bands",
            "Lower balance",
            "Upper balance",
            "Apply balance range",
            "Keep scale across plans",
            "Back",
        ],
        Menu::Inputs => &[
            "Run simulation",
            "Session",
            "Betting",
            "Table",
            "Sampling",
            "Back",
        ],
        Menu::Session => &["Rounds", "Starting balance", "Back"],
        Menu::Betting => &[
            "Play and bet plan",
            "Base unit",
            "Table minimum",
            "Table maximum",
            "TC 0 or lower",
            "TC +1",
            "TC +2",
            "TC +3",
            "TC +4 or higher",
            "Bet increment",
            "Back",
        ],
        Menu::Table => &["Decks", "Rules preset", "Cut marker", "Back"],
        Menu::Sampling => &["Sessions", "Seed", "Back"],
        Menu::Recorded => &[
            "Round limit",
            "Decks",
            "Base unit",
            "Rules preset",
            "Show this plan",
            "Use setup for your run",
            "Back",
        ],
    }
}
fn menu_label(model: &Model, menu: Menu, id: usize) -> Option<&'static str> {
    if model.setup_origin.is_some() && matches!((menu, id), (Menu::Learn, 6) | (Menu::Compare, 7)) {
        return Some("Back");
    }
    if menu == Menu::Balance && change_model(model) {
        match id {
            3 => return Some("Maximum loss ($)"),
            4 => return Some("Maximum gain ($)"),
            5 => return Some("Apply gain/loss range"),
            _ => {}
        }
    }
    menu_labels(menu).get(id).copied()
}
fn menu_title(menu: Menu) -> &'static str {
    match menu {
        Menu::Suggested => "SUGGESTED SETUPS",
        Menu::ReplaceRun => "STOP CURRENT RUN?",
        Menu::Actions => "EXPECTED RESULTS",
        Menu::Learn => "RESULTS & GUIDE",
        Menu::Compare => "COMPARE RESULTS",
        Menu::Explore => "EXPLORE GRAPH",
        Menu::Run => "YOUR RUN",
        Menu::Balance => "SCALE & BANDS",
        Menu::Inputs => "YOUR SIMULATION",
        Menu::Session => "SESSION LENGTH & MONEY",
        Menu::Betting => "BETTING",
        Menu::Table => "TABLE RULES",
        Menu::Sampling => "SIMULATION REPEATS",
        Menu::Recorded => "COMPARISON SETUP",
    }
}
fn menu_purpose(menu: Menu) -> &'static str {
    match menu {
        Menu::Suggested => "Choose an example or edit a setup",
        Menu::ReplaceRun => "Choose whether to replace the run",
        Menu::Actions => "Choose what you want to learn or try",
        Menu::Learn => "About the results currently displayed",
        Menu::Compare => "Compare play, bets or starting money",
        Menu::Explore => "Move through rounds; inspect balances",
        Menu::Run => "Controls for the current custom run",
        Menu::Balance => "Change the view, not the simulation",
        Menu::Inputs => "Draft only; Run creates new results",
        Menu::Session => "Length and money for each session",
        Menu::Betting => "TC = true count; x = base units",
        Menu::Table => "Rules for your next simulation",
        Menu::Sampling => "More repeats reduce sampling noise",
        Menu::Recorded => "Applies to all three comparison plans",
    }
}
fn run_active(model: &Model) -> bool {
    model.custom_context && model.progress.is_some_and(|p| !p.done())
}
fn menu_visible(model: &Model, menu: Menu, id: usize) -> bool {
    match (menu, id) {
        (Menu::Compare, 6) | (Menu::Run, 0 | 1) => run_active(model),
        (Menu::Run, 2) => {
            run_active(model)
                && model
                    .progress
                    .is_some_and(|p| p.completed_sessions > p.published_sessions)
        }
        (Menu::Explore, 0) => !model.inspect_graph,
        (Menu::Explore, 8) => {
            model.inspect_graph
                && model
                    .metadata
                    .is_some_and(|m| matches!(m.origin, Origin::Recorded(_)))
        }
        (Menu::Explore, 6) => {
            !run_active(model)
                && model
                    .metadata
                    .is_some_and(|m| m.origin == Origin::Computed && m.point_count > 1)
        }
        _ => true,
    }
}

impl App {
    pub fn simulation_active(&self) -> bool {
        matches!(
            self.view,
            View::LongRunEv | View::LongRunEvSetup | View::LongRunEvDetails
        )
    }
    pub fn simulation_request(&mut self) -> Option<Command> {
        self.simulation.command.take()
    }
    pub fn simulation_presentation_active(&self) -> bool {
        self.view == View::LongRunEvDetails && self.simulation.detail == Detail::Bankroll
    }
    /// Setup opened from a lesson retains that lesson's background-run pause.
    pub fn simulation_presentation_pauses_runner(&self) -> bool {
        self.simulation_presentation_active()
            || self
                .simulation
                .setup_origin
                .is_some_and(|page| page < crate::results_story::PAGES)
    }
    pub fn simulation_presentation_selection(&self) -> Option<Selection> {
        if self.simulation_presentation_active() {
            crate::results_story::graph_selection(self.simulation.detail_page)
        } else {
            None
        }
    }
    pub fn simulation_browsing_graph(&self) -> bool {
        !self.simulation.inspect_graph
            && self
                .simulation
                .metadata
                .is_some_and(|m| matches!(m.origin, Origin::Recorded(_)))
    }
    pub fn simulation_draft(&self) -> Config {
        self.simulation.draft
    }
    pub fn simulation_set_config(&mut self, config: Config) -> bool {
        if !config.valid() {
            self.simulation.error =
                Some(if config.rules.decks == 1 && config.rules.penetration < 4 {
                    "1-deck cut must be at least 4%"
                } else {
                    "Invalid simulation inputs"
                });
            return false;
        }
        self.simulation.draft = config;
        self.simulation.error = None;
        self.dirty = true;
        true
    }
    pub(crate) fn open_simulation(&mut self) {
        self.simulation.setup_origin = None;
        self.simulation.graph_menu = Menu::Actions;
        self.simulation.graph_focus = 0;
        if !self.simulation.custom_context {
            self.simulation.inspect_graph = false;
        }
        if self.simulation.metadata.is_none() && !self.simulation.custom_context {
            self.simulation.recorded = OPENING_STUDY;
            self.simulation.command = Some(Command::Recorded(OPENING_STUDY));
        }
        self.set(View::LongRunEv);
    }
    fn sim_suggested(&mut self) {
        self.simulation.setup_origin = Some(if self.simulation_presentation_active() {
            self.simulation.detail_page
        } else {
            u8::MAX
        });
        self.sim_menu(Menu::Suggested);
    }
    fn sim_close_suggested(&mut self) {
        match self.simulation.setup_origin.take() {
            Some(page) if page < crate::results_story::PAGES => {
                self.simulation.detail = Detail::Bankroll;
                self.simulation.detail_page = page;
                self.set(View::LongRunEvDetails);
            }
            _ => self.set(View::LongRunEv),
        }
    }
    fn sim_setup_or_graph(&mut self) {
        if self.simulation.setup_origin.is_some() {
            self.sim_menu(Menu::Suggested);
        } else {
            self.sim_return_graph();
        }
    }
    fn sim_menu(&mut self, menu: Menu) {
        self.simulation.menu = menu;
        self.set(View::LongRunEvSetup);
        self.sim_normalize_focus();
    }
    fn sim_detail(&mut self, detail: Detail) {
        if detail == Detail::Bankroll {
            self.simulation.detail_parent = Menu::Learn;
        } else if detail != Detail::Progress || self.simulation.menu != Menu::Run {
            self.simulation.detail_parent = self.simulation.menu;
        }
        self.simulation.detail = detail;
        self.simulation.detail_page = 0;
        self.set(View::LongRunEvDetails);
    }
    fn sim_number(&mut self, field: Field, value: u64, minimum: u64, maximum: u64, multiple: u64) {
        self.simulation.editor = Editor::new(
            field,
            value,
            minimum,
            maximum,
            multiple,
            self.simulation.menu,
        );
        self.simulation.error = None;
        self.sim_detail(Detail::Number);
    }
    pub fn simulation_publish_metadata(&mut self, report: &Report, origin: Origin) {
        // A locked numerical range is meaningful only within its axis domain.
        // Do this before an empty new custom cohort clears the old metadata.
        if self
            .simulation
            .metadata
            .is_some_and(|m| change_origin(m.origin) != change_origin(origin))
        {
            self.simulation.viewport.auto_y();
        }
        self.simulation.custom_context = matches!(origin, Origin::Computed);
        if self.simulation.custom_context {
            self.simulation.inspect_graph = true;
        }
        if report.point_count == 0 {
            if self.simulation.metadata.take().is_some() {
                self.dirty = true;
            }
            self.simulation.visible_rounds = None;
            return;
        }
        let changed = self.simulation.metadata.is_none_or(|m| {
            m.config != report.config || m.origin != origin || m.window != report.window
        });
        if changed {
            let locked = match self.simulation.viewport.y_scale {
                YScale::Locked(bounds) => Some(bounds),
                _ => None,
            };
            self.simulation.viewport = Viewport::new(report.point_count);
            if let Some(bounds) = locked {
                self.simulation.viewport.y_scale = YScale::Locked(bounds);
            }
            if matches!(origin, Origin::Recorded(_)) {
                self.simulation.progress = None;
            }
        }
        self.simulation.viewport.normalize(report.point_count);
        let data = ChartReport(
            report,
            origin,
            self.simulation.graph_label(),
            self.simulation_browsing_graph(),
        );
        if let Some(round) = self.simulation.pending_round.take() {
            self.simulation.viewport.go_to_round(round, &data);
        }
        if self.simulation.pending_focus {
            self.simulation.viewport.focus_lines(&data);
            self.simulation.pending_focus = false;
        }
        self.simulation.visible_rounds = Some((
            report.points[usize::from(self.simulation.viewport.window.first)].round,
            report.points[usize::from(self.simulation.viewport.window.last)].round,
        ));
        self.simulation.last_y = self.simulation.viewport.bounds(&data);
        let selected = report.points[usize::from(self.simulation.viewport.cursor)];
        let metadata = Metadata {
            config: report.config,
            origin,
            completed_sessions: report.completed_sessions,
            actual_rounds: report.actual_rounds,
            stopped_sessions: report.stopped_sessions,
            point_count: report.point_count,
            selected,
            endpoint: report.points[report.point_count - 1],
            window: report.window,
        };
        let redraw = changed
            || self.simulation.metadata.is_none_or(|m| {
                m.completed_sessions != metadata.completed_sessions || m.selected != selected
            });
        self.simulation.metadata = Some(metadata);
        if redraw {
            self.dirty = true;
        }
    }
    pub fn simulation_progress(&mut self, progress: Progress) {
        let redraw = self.simulation.progress.is_none_or(|old| {
            old.status != progress.status
                || old.completed_sessions != progress.completed_sessions
                || old.current_session_rounds / 1000 != progress.current_session_rounds / 1000
        });
        self.simulation.progress = Some(progress);
        if redraw {
            self.dirty = true;
        }
        self.sim_normalize_focus();
    }
    pub fn simulation_error(&mut self, error: Error) {
        self.simulation.error = Some(match error {
            Error::MissingCustomStorage => "Simulation storage unavailable",
            Error::MissingPresentationStorage => "Presentation storage unavailable",
            Error::Reference(_) => "Recorded study could not load",
            Error::Simulation(_) => "Simulation failed; check inputs",
        });
        self.dirty = true;
    }
    pub fn simulation_paint<F: for<'a> FnMut(Paint<'a>)>(
        &self,
        report: &Report,
        round: bool,
        emit: F,
    ) {
        chart::paint(
            &ChartReport(
                report,
                self.simulation
                    .metadata
                    .map_or(Origin::Computed, |m| m.origin),
                self.simulation.graph_label(),
                self.simulation_browsing_graph(),
            ),
            &self.simulation.viewport,
            round,
            emit,
        );
    }
    pub fn simulation_presentation_paint<F: for<'a> FnMut(Paint<'a>)>(
        &self,
        report: Option<&Report>,
        round: bool,
        emit: F,
    ) -> bool {
        if !self.simulation_presentation_active() {
            return false;
        }
        crate::results_story::paint(self.simulation.detail_page, round, report, emit);
        true
    }
    pub fn render_with_presentation(&mut self, report: Option<&Report>) {
        self.render();
        if self.simulation_presentation_selection().is_some() && report.is_some() {
            let page = self.simulation.detail_page;
            let frame = &mut self.frame;
            let renderer = &mut self.renderer;
            crate::results_story::paint(page, false, report, |command| match command {
                Paint::Rect { x, y, w, h, color } => frame.rect(x, y, w, h, color),
                Paint::Text {
                    cx,
                    y,
                    text,
                    size,
                    color,
                    bold,
                    ..
                } => {
                    renderer.text(
                        frame,
                        (cx, y),
                        text,
                        TextStyle {
                            size,
                            color,
                            bold,
                            align: Align::Center,
                        },
                    );
                }
            });
        }
    }
    pub fn render_with_simulation(&mut self, report: &Report) {
        self.render();
        if self.view == View::LongRunEv && report.point_count > 0 {
            let origin = self
                .simulation
                .metadata
                .map_or(Origin::Computed, |m| m.origin);
            let graph_label = self.simulation.graph_label();
            let browsing = self.simulation_browsing_graph();
            let view = self.simulation.viewport;
            let frame = &mut self.frame;
            let renderer = &mut self.renderer;
            chart::paint(
                &ChartReport(report, origin, graph_label, browsing),
                &view,
                false,
                |command| match command {
                    Paint::Rect { x, y, w, h, color } => frame.rect(x, y, w, h, color),
                    Paint::Text {
                        cx,
                        y,
                        text,
                        size,
                        color,
                        bold,
                        ..
                    } => {
                        renderer.text(
                            frame,
                            (cx, y),
                            text,
                            TextStyle {
                                size,
                                color,
                                bold,
                                align: Align::Center,
                            },
                        );
                    }
                },
            );
        }
    }
    pub(crate) fn simulation_focused_label(&self) -> Option<&'static str> {
        if self.view == View::LongRunEvSetup {
            return menu_label(&self.simulation, self.simulation.menu, self.selected);
        }
        if self.view == View::LongRunEvDetails && self.simulation.detail == Detail::Number {
            return Some(
                if self.simulation.editor.focus < self.simulation.editor.len {
                    "Digit"
                } else if self.simulation.editor.focus == self.simulation.editor.len {
                    "Save"
                } else {
                    "Cancel"
                },
            );
        }
        None
    }
    pub(crate) fn simulation_menu_spec(&self) -> Option<MenuSpec> {
        if self.view != View::LongRunEvSetup {
            return None;
        }
        let m = &self.simulation;
        let config = m.draft;
        let mut out = MenuSpec::new(menu_title(m.menu));
        if m.menu != Menu::Actions {
            out.footer = "GREY NEXT  BLUE SELECT  HOLD GREY BACK";
        }
        out.subtitle = m
            .error
            .or(Some(if m.menu == Menu::Compare && run_active(m) {
                "Study choice replaces the current run"
            } else {
                menu_purpose(m.menu)
            }));
        if m.menu == Menu::Compare
            && m.error.is_none()
            && let Ok(c) = reference_studies::configuration(m.recorded)
        {
            if self.selected == 3 {
                let _ = out
                    .subtitle_text
                    .write_str("6D H17 / $5-$60 / 1,000 paired runs");
            } else {
                let _ = write!(
                    out.subtitle_text,
                    "Examples: {}D / {} / {} rounds",
                    c.rules.decks,
                    Money(c.base_unit),
                    Grouped(u64::from(c.rounds))
                );
            }
        }
        if m.menu == Menu::ReplaceRun {
            out.confirmation = true;
            out.body = Some(
                "Opening this recorded example stops your current custom run. Keep the run, or open the example?",
            );
        }
        for (id, label) in menu_labels(m.menu).iter().enumerate() {
            if !menu_visible(m, m.menu, id) {
                continue;
            }
            let mut value = Text::<64>::new();
            let _ = value.write_str(menu_label(m, m.menu, id).unwrap_or(label));
            match (m.menu, id) {
                (Menu::Balance, 3 | 4) => {
                    let _ = write!(
                        value,
                        ": {}",
                        Money(if change_model(m) && id == 3 {
                            m.manual_y.low.min(0).saturating_neg()
                        } else if id == 3 {
                            m.manual_y.low
                        } else {
                            m.manual_y.high
                        })
                    );
                }
                (Menu::Balance, 2) => {
                    let _ = write!(
                        value,
                        ": {}",
                        match m.viewport.bands {
                            Bands::None => "Off",
                            Bands::Middle80 => "80%",
                            Bands::Both => "80% + 50%",
                        }
                    );
                }
                (Menu::Inputs, 0) => {
                    let _ = write!(value, " ({} sessions)", m.draft.sessions);
                }
                (Menu::Compare, 0..=2) => {
                    let base = reference_studies::scenario_choices(m.recorded.scenario)
                        .map_or(500, |(_, _, b)| b);
                    value.clear();
                    match id {
                        0 => {
                            let _ = write!(value, "Basic, fixed {}", Money(base));
                        }
                        1 => {
                            let _ = write!(value, "Hi-Lo, fixed {}", Money(base));
                        }
                        _ => {
                            let _ = write!(value, "Hi-Lo, {} to {}", Money(base), Money(base * 12));
                        }
                    }
                }
                (Menu::Run, 0) => {
                    value.clear();
                    let _ = value.write_str(
                        if m.progress.is_some_and(|p| p.status == Status::Paused) {
                            "Resume simulation"
                        } else {
                            "Pause simulation"
                        },
                    );
                }
                (Menu::Session, 0) => {
                    let _ = write!(value, ": {}", Grouped(u64::from(config.rounds)));
                }
                (Menu::Session, 1) => {
                    let _ = write!(value, ": {}", Money(config.starting_bankroll));
                }
                (Menu::Betting, 0) => {
                    value.clear();
                    let _ = write!(value, "Plan: {}", config.plan.label());
                }
                (Menu::Betting, 1..=3) => {
                    let amount = match id {
                        1 => config.base_unit,
                        2 => config.rules.minimum,
                        _ => config.rules.maximum,
                    };
                    let _ = write!(value, ": {}", Money(amount));
                }
                (Menu::Betting, 4..=8) => {
                    let _ = write!(value, ": {}x", config.ramp[id - 4]);
                }
                (Menu::Betting, 9) => {
                    let _ = write!(value, ": {}", Money(config.wager_increment));
                }
                (Menu::Table, 0) => {
                    let _ = write!(value, ": {}", config.rules.decks);
                }
                (Menu::Table, 1) => {
                    value.clear();
                    let _ = write!(value, "Rules: {}", rules_name(config.rules).as_str());
                }
                (Menu::Table, 2) => {
                    let _ = write!(value, ": {}%", config.rules.penetration);
                }
                (Menu::Sampling, 0) => {
                    let _ = write!(value, ": {}", config.sessions);
                }
                (Menu::Sampling, 1) => {
                    let _ = write!(value, ": {}", config.seed);
                }
                (Menu::Recorded, 0) => {
                    let _ = write!(
                        value,
                        ": {}",
                        Grouped(u64::from(reference_studies::HORIZONS[m.recorded.horizon]))
                    );
                }
                (Menu::Recorded, 1..=3) => {
                    if let Ok(c) = reference_studies::configuration(m.recorded) {
                        value.clear();
                        match id {
                            1 => {
                                let _ = write!(value, "Decks: {}", c.rules.decks);
                            }
                            2 => {
                                let _ = write!(value, "Base unit: {}", Money(c.base_unit));
                            }
                            _ => {
                                let _ = write!(value, "Rules: {}", rules_name(c.rules).as_str());
                            }
                        }
                    }
                }
                _ => {}
            }
            out.row(id, value.as_str(), self.selected);
        }
        Some(out)
    }
    pub(crate) fn handle_simulation_event(&mut self, event: Event) -> bool {
        if !self.simulation_active() {
            return false;
        }
        if event == Event::SubmitCount {
            return true;
        }
        if self.view == View::LongRunEv {
            let count = self.simulation.metadata.map_or(0, |m| m.point_count);
            match event {
                Event::Tap(Key::Grey) if self.simulation_browsing_graph() => {
                    self.sim_browse_graph()
                }
                Event::Tap(Key::Blue) if self.simulation_browsing_graph() => self.sim_suggested(),
                Event::Tap(Key::Grey) => self.simulation.viewport.move_cursor(1, count),
                Event::Tap(Key::Blue) => self.simulation.viewport.move_cursor(-1, count),
                Event::Hold(Key::Blue) => {
                    let menu = self.simulation.graph_menu;
                    let focus = self.simulation.graph_focus;
                    self.sim_menu(menu);
                    self.selected = usize::from(focus);
                    self.sim_normalize_focus();
                }
                Event::Hold(Key::Grey) => {
                    self.simulation.graph_menu = Menu::Actions;
                    self.simulation.graph_focus = 0;
                    self.set(View::Reference);
                    self.selected = 9;
                }
                _ => {}
            }
            return true;
        }
        if self.view == View::LongRunEvDetails {
            if self.simulation.detail == Detail::Number {
                return self.sim_editor_event(event);
            }
            if self.simulation_presentation_active() {
                match event {
                    Event::Tap(Key::Grey) => {
                        self.simulation.detail_page =
                            (self.simulation.detail_page + 1) % crate::results_story::PAGES
                    }
                    Event::Tap(Key::Blue) => self.sim_suggested(),
                    Event::Hold(Key::Grey) => self.sim_menu(Menu::Learn),
                    Event::Hold(Key::Blue) => self.sim_menu(Menu::Actions),
                    _ => {}
                }
                self.dirty = true;
                return true;
            }
            match event {
                Event::Hold(Key::Grey) => self.sim_menu(self.simulation.detail_parent),
                Event::Tap(Key::Blue) => {
                    if self.simulation.detail == Detail::Progress {
                        self.sim_return_graph();
                    } else {
                        self.sim_menu(if self.simulation.detail == Detail::Inspect {
                            Menu::Explore
                        } else {
                            Menu::Learn
                        });
                    }
                }
                Event::Hold(Key::Blue) => {
                    self.sim_menu(if self.simulation.detail == Detail::Progress {
                        Menu::Run
                    } else {
                        Menu::Actions
                    })
                }
                Event::Tap(Key::Grey) => {
                    if self.simulation.detail == Detail::Progress {
                        self.sim_progress_action();
                    } else {
                        let pages = match self.simulation.detail {
                            Detail::Inspect => 2,
                            Detail::Bankroll => crate::results_story::PAGES,
                            _ => 6,
                        };
                        self.simulation.detail_page = (self.simulation.detail_page + 1) % pages;
                    }
                }
                _ => {}
            }
            return true;
        }
        self.sim_normalize_focus();
        if event == Event::Hold(Key::Grey) {
            self.sim_back();
            return true;
        }
        if event == Event::Tap(Key::Grey) {
            loop {
                self.selected = (self.selected + 1) % menu_labels(self.simulation.menu).len();
                if menu_visible(&self.simulation, self.simulation.menu, self.selected) {
                    break;
                }
            }
            return true;
        }
        if event == Event::Tap(Key::Blue) {
            self.simulation.error = None;
            self.sim_select();
        }
        true
    }
    fn sim_browse_graph(&mut self) {
        let Some(meta) = self.simulation.metadata else {
            return;
        };
        let Origin::Recorded(current) = meta.origin else {
            return;
        };
        if reference_studies::is_comparison(current) {
            if let Ok(selection) =
                reference_studies::comparison_selection(current.scenario == 45, current.horizon)
            {
                self.simulation.command = Some(Command::Recorded(selection));
                self.dirty = true;
            }
            return;
        }
        let base = self.simulation.recorded;
        let count = if base.horizon < 2
            || (base.horizon >= 3 && base.horizon < reference_studies::HORIZONS.len() - 1)
        {
            4
        } else {
            3
        };
        let at = if current.scenario == base.scenario && current.horizon == base.horizon {
            Some(match current.plan {
                Plan::HiLoRamp => 0,
                Plan::Basic => 1,
                Plan::HiLoFlat => 2,
            })
        } else if current.scenario == base.scenario
            && count == 4
            && current.horizon == base.horizon + 1
            && current.plan == Plan::HiLoRamp
        {
            Some(3)
        } else {
            None
        };
        let next = at.map_or(0, |i| (i + 1) % count);
        self.simulation.command = Some(Command::Recorded(Selection {
            scenario: base.scenario,
            plan: match next {
                1 => Plan::Basic,
                2 => Plan::HiLoFlat,
                _ => Plan::HiLoRamp,
            },
            horizon: base.horizon + usize::from(next == 3),
        }));
        self.dirty = true;
    }
    fn sim_show_graph(&mut self, menu: Menu, focus: usize) {
        self.simulation.graph_menu = menu;
        self.simulation.graph_focus = focus as u8;
        self.set(View::LongRunEv);
    }
    fn sim_return_graph(&mut self) {
        self.simulation.setup_origin = None;
        let (menu, focus) = match self.simulation.menu {
            Menu::Compare => (Menu::Compare, self.selected),
            Menu::Recorded => (Menu::Compare, 4),
            Menu::Explore => (Menu::Explore, self.selected),
            Menu::Balance => (Menu::Explore, 5),
            Menu::ReplaceRun => (
                self.simulation.graph_menu,
                usize::from(self.simulation.graph_focus),
            ),
            _ => (Menu::Actions, 0),
        };
        self.sim_show_graph(menu, focus);
    }
    fn sim_normalize_focus(&mut self) {
        if self.view != View::LongRunEvSetup {
            return;
        }
        let menu = self.simulation.menu;
        let len = menu_labels(menu).len();
        if !menu_visible(&self.simulation, menu, self.selected) {
            self.selected = (self.selected..len)
                .chain(0..self.selected.min(len))
                .find(|id| menu_visible(&self.simulation, menu, *id))
                .unwrap_or(0);
        }
    }
    fn sim_load_study(&mut self, selection: Selection) {
        self.simulation.inspect_graph = false;
        if !reference_studies::is_comparison(selection) {
            self.simulation.recorded = selection;
        }
        self.simulation.custom_context = false;
        self.simulation.progress = None;
        self.simulation.command = Some(Command::Recorded(selection));
        self.sim_return_graph();
    }
    fn sim_choose_study(&mut self, selection: Selection) {
        self.simulation.graph_menu = Menu::Compare;
        self.simulation.graph_focus = if self.simulation.menu == Menu::Compare {
            self.selected as u8
        } else {
            4
        };
        if run_active(&self.simulation) {
            self.simulation.pending_study = Some(selection);
            self.sim_menu(Menu::ReplaceRun);
        } else {
            self.sim_load_study(selection);
        }
    }
    fn sim_back(&mut self) {
        match self.simulation.menu {
            Menu::Suggested => self.sim_close_suggested(),
            Menu::ReplaceRun => {
                self.simulation.pending_study = None;
                self.sim_menu(if self.simulation.setup_origin.is_some() {
                    Menu::Suggested
                } else {
                    Menu::Compare
                });
            }
            Menu::Learn | Menu::Compare | Menu::Inputs
                if self.simulation.setup_origin.is_some() =>
            {
                self.sim_menu(Menu::Suggested)
            }
            Menu::Actions => self.sim_return_graph(),
            Menu::Learn | Menu::Compare | Menu::Explore => self.sim_menu(Menu::Actions),
            Menu::Run => self.set(View::LongRunEvDetails),
            Menu::Inputs | Menu::Recorded => self.sim_menu(Menu::Compare),
            Menu::Balance => self.sim_menu(Menu::Explore),
            _ => self.sim_menu(Menu::Inputs),
        }
    }
    fn sim_select(&mut self) {
        let count = self.simulation.metadata.map_or(0, |m| m.point_count);
        let c = self.simulation.draft;
        if self.simulation.menu == Menu::Explore && self.selected < 8 {
            self.simulation.inspect_graph = true;
        }
        match (self.simulation.menu, self.selected) {
            (Menu::Suggested, 0..=2) => self.sim_choose_study(Selection {
                horizon: self.selected,
                ..OPENING_STUDY
            }),
            (Menu::Suggested, 3) => {
                if let Ok(selection) = reference_studies::comparison_selection(true, 2) {
                    self.sim_choose_study(selection);
                }
            }
            (Menu::Suggested, 4) => self.sim_menu(Menu::Inputs),
            (Menu::Suggested, 5) => self.sim_menu(Menu::Learn),
            (Menu::Suggested, 6) => self.sim_menu(Menu::Compare),
            (Menu::Suggested, _) => self.sim_close_suggested(),
            (Menu::Actions, 0) => self.sim_detail(Detail::Results),
            (Menu::Actions, 1) => self.sim_menu(Menu::Compare),
            (Menu::Actions, 2) => self.sim_menu(Menu::Explore),
            (Menu::Actions, _) => self.sim_return_graph(),
            (Menu::Learn, 0) => self.sim_detail(Detail::Bankroll),
            (Menu::Learn, 1) => self.sim_detail(Detail::Results),
            (Menu::Learn, 2) => {
                self.sim_detail(Detail::Help);
                self.simulation.detail_page = 5;
            }
            (Menu::Learn, 3) => self.sim_detail(Detail::Help),
            (Menu::Learn, 4) => {
                self.sim_detail(Detail::Results);
                self.simulation.detail_page = 1;
            }
            (Menu::Learn, 5) => {
                self.sim_detail(Detail::Results);
                self.simulation.detail_page = 5;
            }
            (Menu::Learn, _) => self.sim_setup_or_graph(),
            (Menu::ReplaceRun, 0) => {
                self.simulation.pending_study = None;
                self.sim_menu(if self.simulation.setup_origin.is_some() {
                    Menu::Suggested
                } else {
                    Menu::Compare
                });
            }
            (Menu::ReplaceRun, _) => {
                if let Some(selection) = self.simulation.pending_study.take() {
                    self.sim_load_study(selection);
                }
            }
            (Menu::Compare, 0..=2) => {
                let mut selection = self.simulation.recorded;
                selection.plan = match self.selected {
                    0 => Plan::Basic,
                    1 => Plan::HiLoFlat,
                    _ => Plan::HiLoRamp,
                };
                self.sim_choose_study(selection);
            }
            (Menu::Compare, 3) => {
                if let Ok(selection) = reference_studies::comparison_selection(true, 3) {
                    self.sim_choose_study(selection);
                }
            }
            (Menu::Compare, 4) => self.sim_menu(Menu::Recorded),
            (Menu::Compare, 5) => self.sim_menu(Menu::Inputs),
            (Menu::Compare, 6) => self.sim_detail(Detail::Progress),
            (Menu::Compare, _) => self.sim_setup_or_graph(),
            (Menu::Explore, 0) => self.sim_return_graph(),
            (Menu::Explore, 7) => self.sim_detail(Detail::Inspect),
            (Menu::Explore, 8) => {
                self.simulation.inspect_graph = false;
                self.sim_return_graph();
            }
            (Menu::Explore, 1) => {
                self.simulation.viewport.zoom_in(count);
                self.sim_return_graph();
            }
            (Menu::Explore, 2) => {
                self.simulation.viewport.zoom_out(count);
                self.sim_return_graph();
            }
            (Menu::Explore, 3) => {
                self.simulation.viewport.fit_all(count);
                self.sim_return_graph();
            }
            (Menu::Explore, 4) => {
                let selected = self.simulation.metadata.map_or(0, |m| m.selected.round);
                let limit = self
                    .simulation
                    .metadata
                    .map_or(c.rounds, |m| m.config.rounds);
                self.sim_number(
                    Field::GoToRound,
                    u64::from(selected),
                    0,
                    u64::from(limit),
                    1,
                );
            }
            (Menu::Explore, 5) => {
                self.simulation.manual_y = self.simulation.last_y;
                if change_model(&self.simulation) {
                    self.simulation.manual_y.low = self.simulation.manual_y.low.min(0);
                    self.simulation.manual_y.high = self.simulation.manual_y.high.max(0);
                }
                self.sim_menu(Menu::Balance);
            }
            (Menu::Explore, 6) => {
                if let Some(m) = self.simulation.metadata {
                    self.simulation.custom_context = true;
                    self.simulation.pending_round = Some(m.selected.round);
                    self.simulation.command = Some(Command::Begin {
                        config: m.config,
                        window: Some(SamplingWindow {
                            first: m.window.first.max(self.simulation_round_window().0),
                            last: m.window.last.min(self.simulation_round_window().1),
                        }),
                    });
                    self.sim_detail(Detail::Progress);
                }
            }
            (Menu::Explore, _) => self.sim_return_graph(),
            (Menu::Balance, 0) => {
                self.simulation.viewport.auto_y();
                self.sim_return_graph();
            }
            (Menu::Balance, 1) => {
                self.simulation.pending_focus = true;
                self.sim_return_graph();
            }
            (Menu::Balance, 2) => {
                self.simulation.viewport.bands = match self.simulation.viewport.bands {
                    Bands::None => Bands::Middle80,
                    Bands::Middle80 => Bands::Both,
                    Bands::Both => Bands::None,
                };
            }
            (Menu::Balance, 3 | 4) => {
                let lower = self.selected == 3;
                let paired = change_model(&self.simulation);
                let cents = if lower {
                    self.simulation.manual_y.low
                } else {
                    self.simulation.manual_y.high
                };
                let (field, value) = if paired {
                    (
                        if lower { Field::YLoss } else { Field::YGain },
                        if lower {
                            cents.min(0).unsigned_abs()
                        } else {
                            cents.max(0) as u64
                        }
                        .div_ceil(100),
                    )
                } else {
                    (
                        if lower { Field::YLower } else { Field::YUpper },
                        (cents.max(0) / 100) as u64,
                    )
                };
                self.sim_number(field, value, 0, (MAX_BANK / 50) as u64, 1);
            }
            (Menu::Balance, 5 | 6) => {
                let bounds = self.simulation.manual_y;
                if bounds.low >= bounds.high {
                    self.simulation.error = Some("Lower bound must be below upper");
                } else {
                    if self.selected == 6 {
                        self.simulation.viewport.lock_y(bounds.low, bounds.high);
                    } else {
                        self.simulation
                            .viewport
                            .set_y_bounds(bounds.low, bounds.high);
                    }
                    self.sim_return_graph();
                }
            }
            (Menu::Balance, _) => self.sim_menu(Menu::Explore),
            (Menu::Run, 0) => {
                let paused = self
                    .simulation
                    .progress
                    .is_some_and(|p| p.status == Status::Paused);
                self.simulation.command = Some(Command::Pause(!paused));
                self.sim_detail(Detail::Progress);
            }
            (Menu::Run, 1) => {
                self.simulation.command = Some(Command::Cancel);
                self.sim_detail(Detail::Progress);
            }
            (Menu::Run, 2) => {
                self.simulation.command = Some(Command::RequestPublish);
                self.sim_detail(Detail::Progress);
            }
            (Menu::Run, 3) => self.sim_return_graph(),
            (Menu::Run, 4) => self.sim_menu(Menu::Inputs),
            (Menu::Run, _) => self.set(View::LongRunEvDetails),
            (Menu::Inputs, 0) => {
                if c.valid() {
                    self.simulation.setup_origin = None;
                    self.simulation.custom_context = true;
                    self.simulation.command = Some(Command::Begin {
                        config: c,
                        window: None,
                    });
                    self.simulation.progress = None;
                    self.sim_detail(Detail::Progress);
                } else {
                    self.simulation.error =
                        Some(if c.rules.decks == 1 && c.rules.penetration < 4 {
                            "1-deck cut must be at least 4%"
                        } else if c.rules.minimum > c.rules.maximum {
                            "Minimum exceeds table maximum"
                        } else if c.base_unit < c.rules.minimum || c.base_unit > c.rules.maximum {
                            "Base unit is outside table limits"
                        } else {
                            "Wagers must match the bet increment"
                        });
                }
            }
            (Menu::Inputs, 1) => self.sim_menu(Menu::Session),
            (Menu::Inputs, 2) => self.sim_menu(Menu::Betting),
            (Menu::Inputs, 3) => self.sim_menu(Menu::Table),
            (Menu::Inputs, 4) => self.sim_menu(Menu::Sampling),
            (Menu::Inputs, _) => self.sim_menu(if self.simulation.setup_origin.is_some() {
                Menu::Suggested
            } else {
                Menu::Compare
            }),
            (Menu::Session, 0) => {
                self.sim_number(Field::Rounds, u64::from(c.rounds), 1, 100_000_000, 1)
            }
            (Menu::Session, 1) => self.sim_number(
                Field::Bankroll,
                (c.starting_bankroll / 100) as u64,
                0,
                (MAX_BANK / 100) as u64,
                1,
            ),
            (Menu::Betting, 0) => self.simulation.draft.plan = plan_next(c.plan),
            (Menu::Betting, 1) => {
                self.sim_number(Field::Unit, (c.base_unit / 100) as u64, 5, 10_000, 5)
            }
            (Menu::Betting, 2) => {
                self.sim_number(Field::Minimum, (c.rules.minimum / 100) as u64, 5, 10_000, 5)
            }
            (Menu::Betting, 3) => {
                self.sim_number(Field::Maximum, (c.rules.maximum / 100) as u64, 5, 10_000, 5)
            }
            (Menu::Betting, 4..=8) => {
                let n = self.selected - 4;
                self.sim_number(Field::Ramp(n as u8), u64::from(c.ramp[n]), 1, 1000, 1);
            }
            (Menu::Betting, 9) => self.sim_number(
                Field::Increment,
                (c.wager_increment / 100) as u64,
                5,
                10_000,
                5,
            ),
            (Menu::Table, 0) => self.simulation.draft.rules.decks = deck_next(c.rules.decks),
            (Menu::Table, 1) => {
                self.simulation.draft.rules = apply_profile(c.rules, profile_next(c.rules.profile))
            }
            (Menu::Table, 2) => self.sim_number(
                Field::Penetration,
                u64::from(c.rules.penetration),
                if c.rules.decks == 1 { 4 } else { 1 },
                90,
                1,
            ),
            (Menu::Sampling, 0) => {
                self.sim_number(Field::Sessions, u64::from(c.sessions), 1, 1024, 1)
            }
            (Menu::Sampling, 1) => self.sim_number(Field::Seed, c.seed, 0, u64::MAX, 1),
            (Menu::Recorded, 0) => {
                self.simulation.recorded.horizon = (self.simulation.recorded.horizon + 1) % 5
            }
            (Menu::Recorded, 1..=3) => {
                let selection = &mut self.simulation.recorded;
                let n = usize::from(selection.scenario);
                let (mut shape, mut deck, mut base) = (n / 9, n / 3 % 3, n % 3);
                match self.selected {
                    1 => deck = (deck + 1) % 3,
                    2 => base = (base + 1) % 3,
                    _ => shape = (shape + 1) % 5,
                };
                selection.scenario = (shape * 9 + deck * 3 + base) as u8;
            }
            (Menu::Recorded, 4) => self.sim_choose_study(self.simulation.recorded),
            (Menu::Recorded, 5) => {
                if let Ok(mut config) = reference_studies::configuration(self.simulation.recorded) {
                    config.sessions = 128;
                    config.publish_every = 16;
                    self.simulation.draft = config;
                    self.sim_menu(Menu::Inputs);
                }
            }
            _ => self.sim_back(),
        }
    }
    fn simulation_round_window(&self) -> (u32, u32) {
        self.simulation.visible_rounds.unwrap_or((
            0,
            self.simulation
                .metadata
                .map_or(self.simulation.draft.rounds, |m| m.config.rounds),
        ))
    }
    fn sim_progress_action(&mut self) {
        // A short action menu keeps pause/cancel explicit, without new shortcuts.
        self.sim_menu(Menu::Run);
    }
    fn sim_editor_event(&mut self, event: Event) -> bool {
        if event == Event::Hold(Key::Grey) {
            let parent = self.simulation.editor.parent;
            self.sim_menu(parent);
            return true;
        }
        if event == Event::Tap(Key::Grey) {
            let e = &mut self.simulation.editor;
            e.focus = (e.focus + 1) % (e.len + 2);
            return true;
        }
        if event != Event::Tap(Key::Blue) {
            return true;
        }
        let e = &mut self.simulation.editor;
        if e.focus < e.len {
            let d = &mut e.digits[usize::from(e.focus)];
            *d = (*d + 1) % 10;
            self.simulation.error = None;
            return true;
        }
        let e = *e;
        if e.focus == e.len + 1 {
            self.sim_menu(e.parent);
            return true;
        }
        let Some(value) = e.value() else {
            self.simulation.error = Some("Value exceeds the supported range");
            return true;
        };
        if e.field == Field::Penetration && self.simulation.draft.rules.decks == 1 && value < 4 {
            self.simulation.error = Some("1-deck cut must be at least 4%");
            return true;
        }
        if value < e.minimum || value > e.maximum {
            self.simulation.error = Some("Value is outside the shown limits");
            return true;
        }
        if !value.is_multiple_of(e.multiple) {
            self.simulation.error = Some("Wagers must use $5 increments");
            return true;
        }
        let c = &mut self.simulation.draft;
        match e.field {
            Field::YLower => self.simulation.manual_y.low = value as i64 * 100,
            Field::YUpper => self.simulation.manual_y.high = value as i64 * 100,
            Field::YLoss => self.simulation.manual_y.low = -(value as i64 * 100),
            Field::YGain => self.simulation.manual_y.high = value as i64 * 100,
            Field::Rounds => c.rounds = value as u32,
            Field::Bankroll => c.starting_bankroll = value as i64 * 100,
            Field::Increment => c.wager_increment = value as i64 * 100,
            Field::Unit => c.base_unit = value as i64 * 100,
            Field::Minimum => c.rules.minimum = value as i64 * 100,
            Field::Maximum => c.rules.maximum = value as i64 * 100,
            Field::Ramp(n) => c.ramp[usize::from(n)] = value as u32,
            Field::Sessions => {
                c.sessions = value as u16;
                c.publish_every = 16.min(c.sessions);
            }
            Field::Seed => c.seed = value,
            Field::Penetration => c.rules.penetration = value as u8,
            Field::GoToRound => {
                self.simulation.pending_round = Some(value as u32);
                self.sim_show_graph(Menu::Explore, 4);
                return true;
            }
        }
        self.simulation.error = None;
        self.sim_menu(e.parent);
        true
    }
}

const BG: u16 = crate::canvas::rgb(3, 7, 14);
const WHITE: u16 = crate::canvas::rgb(236, 241, 246);
const MUTED: u16 = crate::canvas::rgb(170, 181, 196);
const GOLD: u16 = chart::AVERAGE;
#[allow(clippy::too_many_arguments)]
fn text<F: for<'a> FnMut(Paint<'a>)>(
    emit: &mut F,
    round: bool,
    cx: i32,
    y: i32,
    s: &str,
    mut size: u8,
    color: u16,
    bold: bool,
    width: i32,
) {
    let height = if round { 28 } else { 16 };
    let mut clip = Clip {
        x: cx - width / 2,
        y,
        w: width,
        h: height,
    };
    if round {
        let mut left = 0;
        while left < 233
            && !(crate::round::inside_circle(left, y)
                && crate::round::inside_circle(left, y + height - 1))
        {
            left += 1;
        }
        let x = clip.x.max(left);
        let right = (clip.x + clip.w).min(466 - left);
        clip.x = x;
        clip.w = (right - x).max(1);
    }
    while size > 9 && (text_width(s, size, bold) > clip.w || text_height(s, size, bold) > clip.h) {
        size -= 1;
    }
    emit(Paint::Text {
        cx,
        y,
        text: s,
        size,
        color,
        bold,
        max_width: clip.w,
        clip,
    });
}
fn paint_ui<F: for<'a> FnMut(Paint<'a>)>(m: &Model, view: View, round: bool, mut emit: F) -> bool {
    if !matches!(view, View::LongRunEv | View::LongRunEvDetails) {
        return false;
    }
    let width = if round { 466 } else { 240 };
    let height = if round { 466 } else { 135 };
    emit(Paint::Rect {
        x: 0,
        y: 0,
        w: width,
        h: height,
        color: BG,
    });
    if view == View::LongRunEv {
        let message = m
            .error
            .unwrap_or_else(|| match m.progress.map(|p| p.status) {
                Some(Status::Cancelled) => "No completed sessions to display",
                Some(Status::Paused) => "Simulation paused; results pending",
                Some(_) => "Simulation running; results pending",
                None => "Loading simulation...",
            });
        text(
            &mut emit,
            round,
            width / 2,
            if round { 150 } else { 35 },
            message,
            if round { 22 } else { 14 },
            WHITE,
            true,
            if round { 330 } else { 224 },
        );
        text(
            &mut emit,
            round,
            width / 2,
            if round { 205 } else { 65 },
            "Hold Blue/Left for chart actions",
            if round { 18 } else { 11 },
            MUTED,
            false,
            if round { 350 } else { 224 },
        );
        return true;
    }
    if m.detail == Detail::Number {
        let e = &m.editor;
        let mut digits = Text::<24>::new();
        for d in &e.digits[..usize::from(e.len)] {
            let _ = digits.write_char((b'0' + *d) as char);
        }
        text(
            &mut emit,
            round,
            width / 2,
            if round { 58 } else { 2 },
            e.title(),
            if round { 24 } else { 14 },
            GOLD,
            true,
            if round { 310 } else { 224 },
        );
        text(
            &mut emit,
            round,
            width / 2,
            if round { 104 } else { 19 },
            e.purpose(),
            if round { 18 } else { 10 },
            MUTED,
            false,
            if round { 350 } else { 224 },
        );
        let y = if round { 156 } else { 35 };
        let mut size = 24;
        while size > 10 && text_width(digits.as_str(), size, true) > if round { 350 } else { 224 } {
            size -= 1;
        }
        text(
            &mut emit,
            round,
            width / 2,
            y,
            digits.as_str(),
            size,
            WHITE,
            true,
            if round { 350 } else { 224 },
        );
        if e.focus < e.len {
            let prefix = &digits.as_str()[..usize::from(e.focus)];
            let x = width / 2 - text_width(digits.as_str(), size, true) / 2
                + text_width(prefix, size, true);
            emit(Paint::Rect {
                x,
                y: y + text_height(digits.as_str(), size, true) + 3,
                w: text_width("0", size, true).max(3),
                h: 2,
                color: GOLD,
            });
        }
        let mut limits = Text::<96>::new();
        if let Some(error) = m.error {
            let _ = limits.write_str(error);
        } else {
            let _ = write!(limits, "{} to {}", Grouped(e.minimum), Grouped(e.maximum));
        }
        text(
            &mut emit,
            round,
            width / 2,
            if round { 211 } else { 65 },
            limits.as_str(),
            if round { 18 } else { 11 },
            MUTED,
            false,
            if round { 350 } else { 224 },
        );
        for (offset, label) in ["SAVE", "CANCEL"].iter().enumerate() {
            let selected = e.focus == e.len + offset as u8;
            let y = if round {
                275 + offset as i32 * 43
            } else {
                86 + offset as i32 * 18
            };
            text(
                &mut emit,
                round,
                width / 2,
                y,
                label,
                if round { 22 } else { 13 },
                if selected { GOLD } else { WHITE },
                selected,
                if round { 280 } else { 224 },
            );
        }
        text(
            &mut emit,
            round,
            width / 2,
            if round { 405 } else { 124 },
            if round {
                "RIGHT: NEXT DIGIT  LEFT: CHANGE"
            } else {
                "GREY NEXT DIGIT  BLUE CHANGE"
            },
            if round { 16 } else { 9 },
            MUTED,
            false,
            if round { 290 } else { 224 },
        );
        return true;
    }
    if m.detail == Detail::Bankroll {
        crate::results_story::paint(m.detail_page, round, None, emit);
        return true;
    }
    let mut rows: [Text<96>; 6] = core::array::from_fn(|_| Text::new());
    let mut title = Text::<48>::new();
    match m.detail {
        Detail::Progress => {
            let _ = title.write_str("SIMULATION STATUS");
            if let Some(p) = m.progress {
                let _ = write!(rows[0], "{:?}", p.status);
                let _ = write!(
                    rows[1],
                    "{} / {} sessions complete",
                    p.completed_sessions, p.requested_sessions
                );
                let _ = write!(
                    rows[2],
                    "Current session: {} rounds",
                    Grouped(u64::from(p.current_session_rounds))
                );
                let _ = write!(rows[3], "Total played: {} rounds", Grouped(p.actual_rounds));
                let _ = rows[4].write_str("Only completed sessions enter results.");
            } else {
                let _ = rows[0].write_str(m.error.unwrap_or(if m.custom_context {
                    "Preparing the simulation..."
                } else {
                    "Recorded study: no active custom run"
                }));
            }
            let _ = rows[5].write_str("Run actions: pause, stop or publish.");
        }
        Detail::Bankroll => {}
        Detail::Help => {
            let page = m.detail_page;
            let _ = write!(title, "READ GRAPH  {}/6", page + 1);
            let lines = match page {
                0 => [
                    "Grey/Right: next example graph.",
                    "Blue/Left: previous example graph.",
                    "Hold Blue/Left: open the shown menu.",
                    "Explore > Inspect graph moves by round.",
                    "At an edge, moving pans the graph.",
                    "White strip: visible part of the run.",
                ],
                1 => [
                    "Gold: average balance.",
                    "Add all balances, divide by sessions.",
                    "Blue dashes: median balance.",
                    "Half are higher; half are lower.",
                    "A few big wins can lift the average.",
                    "Neither line is one player's path.",
                ],
                2 => [
                    "Dark band: middle 80% of balances.",
                    "Light band: middle 50% of balances.",
                    "Read each band at a selected round.",
                    "Bands are not a promise for one run.",
                    "They are not confidence intervals.",
                    "Above/below view marks clipped data.",
                ],
                3 => [
                    "Inputs choose the simulation.",
                    "Run creates a new completed cohort.",
                    "Editing inputs keeps old results.",
                    "Zoom never changes a run's rules.",
                    "Cursor values are stored checkpoints.",
                    "Go to round selects the nearest one.",
                ],
                4 => [
                    "Each session starts with its bankroll.",
                    "No reloads. Stop below table minimum.",
                    "Stopped balances stay in later points.",
                    "Same seed and inputs replay the run.",
                    "Recorded studies keep original cohorts.",
                    "Results lists rules, samples and limits.",
                ],
                _ => [
                    "Flat Hi-Lo can still have a house edge.",
                    "Count-sized bets can raise the average.",
                    "Individual sessions can still lose.",
                    "Small bankrolls often fall below minimum.",
                    "A few big wins can lift the average",
                    "while the middle balance falls.",
                ],
            };
            for (row, line) in rows.iter_mut().zip(lines) {
                let _ = row.write_str(line);
            }
            if page == 5
                && let Some(meta) = m.metadata
            {
                let p = meta.endpoint;
                let start = meta.config.starting_bankroll;
                let lines = if p.mean > start && p.median < start {
                    [
                        "Average rose; the middle balance fell.",
                        "A smaller share of big wins lifts it.",
                        "Many sessions still stop below minimum.",
                        "Small bankrolls are vulnerable to swings.",
                        "This does not mean every player profits.",
                        "Compare plans to see the difference.",
                    ]
                } else if p.mean < start && p.median < start {
                    [
                        "Both lines finish below the start.",
                        "This sample lost money on average.",
                        "Flat Hi-Lo can still face a house edge.",
                        "Stopped balances stay low later on.",
                        "Changing the bet plan changes outcomes.",
                        "A sample result is not a guarantee.",
                    ]
                } else {
                    [
                        "Lines summarize many different sessions.",
                        "A few large wins can lift the average.",
                        "The middle balance can move differently.",
                        "Some sessions still fall below minimum.",
                        "A card count does not guarantee profit.",
                        "Compare plans to see the difference.",
                    ]
                };
                for (row, line) in rows.iter_mut().zip(lines) {
                    row.clear();
                    let _ = row.write_str(line);
                }
            }
            if page == 4
                && let Some(meta) = m.metadata
            {
                rows[0].clear();
                let _ = write!(
                    rows[0],
                    "Each session starts with {}.",
                    Money(meta.config.starting_bankroll)
                );
            }
        }
        Detail::Inspect | Detail::Results => {
            if let Some(meta) = m.metadata {
                let c = meta.config;
                let point = if m.detail == Detail::Inspect {
                    meta.selected
                } else {
                    meta.endpoint
                };
                if m.detail == Detail::Inspect {
                    let _ = write!(
                        title,
                        "POINT {}  {}/2",
                        Grouped(u64::from(point.round)),
                        m.detail_page + 1
                    );
                    if m.detail_page == 0 {
                        let ending = if change_origin(meta.origin) {
                            "ending balance "
                        } else {
                            ""
                        };
                        let _ = write!(rows[0], "Average {ending}{}", Money(point.mean));
                        let _ = write!(rows[1], "Median {ending}{}", Money(point.median));
                        let _ = write!(
                            rows[2],
                            "Middle 80%: {} to {}",
                            Money(point.p10),
                            Money(point.p90)
                        );
                        let _ = write!(
                            rows[3],
                            "Middle 50%: {} to {}",
                            Money(point.p25),
                            Money(point.p75)
                        );
                        let _ = write!(
                            rows[4],
                            "Below minimum: {} / {}",
                            point.below_minimum, meta.completed_sessions
                        );
                        let _ = rows[5].write_str("Stored round; no between-round estimates.");
                    } else {
                        uncertainty(&mut rows, point, meta.completed_sessions);
                    }
                } else {
                    let full_horizon = point.round == c.rounds;
                    if m.detail_page == 0 && !full_horizon {
                        let _ = write!(title, "AT ROUND {}", Grouped(u64::from(point.round)));
                    } else {
                        let _ = write!(title, "RESULTS  {}/6", m.detail_page + 1);
                    }
                    match m.detail_page {
                        0 => {
                            let _ = write!(
                                rows[0],
                                "Average {} {}",
                                if full_horizon { "finish" } else { "balance" },
                                Money(point.mean)
                            );
                            let _ = write!(
                                rows[1],
                                "Median {} {}",
                                if full_horizon { "finish" } else { "balance" },
                                Money(point.median)
                            );
                            let _ = write!(
                                rows[2],
                                "Average net {}",
                                Money(point.mean - c.starting_bankroll)
                            );
                            let _ = write!(
                                rows[3],
                                "Below table min: {}",
                                Share(point.below_minimum, meta.completed_sessions)
                            );
                            if let Some(ahead) = point.ahead {
                                let _ = write!(
                                    rows[4],
                                    "Above start: {}",
                                    Share(ahead, meta.completed_sessions)
                                );
                            }
                            let _ = write!(
                                rows[5],
                                "{} sessions / start {}",
                                Grouped(u64::from(meta.completed_sessions)),
                                Money(c.starting_bankroll)
                            );
                        }
                        1 => {
                            let _ = rows[0].write_str(match meta.origin {
                                Origin::Computed => "Custom simulation",
                                Origin::Recorded(_) => "Recorded reference study",
                            });
                            let _ =
                                write!(rows[1], "{} completed sessions", meta.completed_sessions);
                            let _ = write!(
                                rows[2],
                                "Up to {} rounds each",
                                Grouped(u64::from(c.rounds))
                            );
                            let _ = write!(
                                rows[3],
                                "Run end below min: {}",
                                Share(meta.stopped_sessions, meta.completed_sessions)
                            );
                            let _ = write!(
                                rows[4],
                                "{} points: rounds {} to {}",
                                meta.point_count,
                                Grouped(u64::from(meta.window.first)),
                                Grouped(u64::from(meta.window.last))
                            );
                            let _ = write!(
                                rows[5],
                                "Average rounds played {}",
                                Grouped(
                                    meta.actual_rounds / u64::from(meta.completed_sessions.max(1))
                                )
                            );
                        }
                        2 => {
                            let _ = write!(
                                rows[0],
                                "{} decks / {}",
                                c.rules.decks,
                                rules_name(c.rules).as_str()
                            );
                            let _ = write!(rows[1], "Start {}", Money(c.starting_bankroll));
                            let _ = write!(
                                rows[2],
                                "Table {} to {}",
                                Money(c.rules.minimum),
                                Money(c.rules.maximum)
                            );
                            let _ = write!(
                                rows[3],
                                "Base {} / bet increment {}",
                                Money(c.base_unit),
                                Money(c.wager_increment)
                            );
                            let _ = write!(
                                rows[4],
                                "Cut {}% requested / {}% actual",
                                c.rules.penetration,
                                c.rules.effective_penetration()
                            );
                            let _ = rows[5].write_str("Solo play / stop below minimum");
                        }
                        3 => {
                            let _ = rows[0].write_str(c.plan.label());
                            let _ = write!(rows[1], "TC <=0: {}x / +1: {}x", c.ramp[0], c.ramp[1]);
                            let _ = write!(rows[2], "TC +2: {}x / +3: {}x", c.ramp[2], c.ramp[3]);
                            let _ = write!(rows[3], "TC >=+4: {}x the base unit", c.ramp[4]);
                            let _ = rows[4].write_str("Only counted bets use the ramp.");
                            let _ = write!(rows[5], "Replay seed {}", c.seed);
                        }
                        4 => uncertainty(&mut rows, point, meta.completed_sessions),
                        _ => {
                            let lines = if c.rules.decks == 1 {
                                [
                                    "1D uses basic playing decisions.",
                                    "No playing or insurance indices.",
                                    "Counted bets still use Hi-Lo counts.",
                                    "1D reserve protects long split rounds.",
                                    "38% is a model ceiling, not casino norm.",
                                    "No reloads; stop below table minimum.",
                                ]
                            } else {
                                [
                                    "Rule-specific Basic / Hi-Lo policy.",
                                    "Hi-Lo uses BJA2018 playing indices.",
                                    "Remaining-shoe optimal play not solved.",
                                    "Solo player; no tablemates.",
                                    "No reloads; stop below table minimum.",
                                    "A card count does not guarantee profit.",
                                ]
                            };
                            for (row, line) in rows.iter_mut().zip(lines) {
                                let _ = row.write_str(line);
                            }
                        }
                    }
                }
            } else {
                let _ = title.write_str("NO RESULTS YET");
                let _ = rows[0].write_str("Open a study or run a simulation.");
            }
        }
        Detail::Number => {}
    }
    text(
        &mut emit,
        round,
        width / 2,
        if round { 55 } else { 2 },
        title.as_str(),
        if round { 24 } else { 14 },
        GOLD,
        true,
        if round { 310 } else { 224 },
    );
    for (i, row) in rows.iter().enumerate() {
        text(
            &mut emit,
            round,
            width / 2,
            if round {
                132 + i as i32 * 35
            } else {
                28 + i as i32 * 15
            },
            row.as_str(),
            if round { 19 } else { 12 },
            if i == 0 { WHITE } else { MUTED },
            i == 0,
            if round { 379 } else { 224 },
        );
    }
    text(
        &mut emit,
        round,
        width / 2,
        if round { 405 } else { 124 },
        if m.detail == Detail::Progress {
            if round {
                "RIGHT: RUN ACTIONS   LEFT: GRAPH"
            } else {
                "GREY RUN ACTIONS  BLUE GRAPH"
            }
        } else if m.detail == Detail::Inspect {
            if round {
                "RIGHT: PAGE   LEFT: EXPLORE"
            } else {
                "GREY PAGE  BLUE EXPLORE"
            }
        } else if round {
            "RIGHT: PAGE   LEFT: TOPICS"
        } else {
            "GREY PAGE  BLUE TOPICS"
        },
        if round { 16 } else { 9 },
        MUTED,
        false,
        if round { 290 } else { 224 },
    );
    true
}
impl App {
    pub(crate) fn paint_simulation_ui<F: for<'a> FnMut(Paint<'a>)>(
        &self,
        round: bool,
        emit: F,
    ) -> bool {
        paint_ui(&self.simulation, self.view, round, emit)
    }
    pub(crate) fn draw_simulation_compact(&mut self) -> bool {
        if !self.simulation_active() || self.view == View::LongRunEvSetup {
            return false;
        }
        let view = self.view;
        let model = &self.simulation;
        let frame = &mut self.frame;
        let renderer = &mut self.renderer;
        paint_ui(model, view, false, |command| match command {
            Paint::Rect { x, y, w, h, color } => frame.rect(x, y, w, h, color),
            Paint::Text {
                cx,
                y,
                text,
                size,
                color,
                bold,
                ..
            } => {
                renderer.text(
                    frame,
                    (cx, y),
                    text,
                    TextStyle {
                        size,
                        color,
                        bold,
                        align: Align::Center,
                    },
                );
            }
        });
        true
    }
}
fn uncertainty(rows: &mut [Text<96>; 6], point: Point, sessions: u16) {
    let _ = write!(
        rows[0],
        "Round {} / {} sessions",
        Grouped(u64::from(point.round)),
        sessions
    );
    if let Some(se) = point.standard_error {
        let _ = write!(rows[1], "Mean standard error: {} cents", se as u64);
        if let Some((low, high)) = point.mean_interval95() {
            let _ = write!(
                rows[2],
                "Mean 95% interval: {} to {}",
                Money(low as i64),
                Money(high as i64)
            );
        }
        let _ = rows[3].write_str("Approximate Monte Carlo uncertainty.");
    } else {
        let _ = rows[1].write_str(if sessions < 2 {
            "Mean uncertainty needs 2+ sessions."
        } else {
            "Mean uncertainty not stored here."
        });
        let _ = rows[2].write_str(if sessions < 2 {
            "Run more sessions to estimate it."
        } else {
            "Use the endpoint, or more sessions."
        });
    }
    let _ = rows[4].write_str("Balance bands describe player outcomes.");
    let _ = rows[5].write_str("A simulation does not guarantee profit.");
}
struct Share(u16, u16);
impl core::fmt::Display for Share {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.1 == 0 {
            return f.write_str("unavailable");
        }
        let bp = (u32::from(self.0) * 10_000 + u32::from(self.1) / 2) / u32::from(self.1);
        write!(f, "{}.{:02}%", bp / 100, bp % 100)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{string::String, vec::Vec};
    fn fixture() -> Model {
        let config = Config {
            rounds: 100,
            sessions: 2,
            publish_every: 2,
            ..Config::DEFAULT
        };
        let selected = Point {
            round: 20,
            mean: 110_000,
            median: 100_000,
            p10: 0,
            p25: 50_000,
            p75: 200_000,
            p90: 300_000,
            below_minimum: 0,
            ahead: Some(1),
            standard_error: Some(1000.0),
        };
        let endpoint = Point {
            round: 40,
            mean: 120_000,
            median: 105_000,
            ..selected
        };
        Model {
            metadata: Some(Metadata {
                config,
                origin: Origin::Computed,
                completed_sessions: 2,
                actual_rounds: 150,
                stopped_sessions: 1,
                point_count: 2,
                selected,
                endpoint,
                window: SamplingWindow {
                    first: 20,
                    last: 40,
                },
            }),
            ..Model::EMPTY
        }
    }
    fn words(model: &Model) -> Vec<String> {
        let mut out = Vec::new();
        paint_ui(model, View::LongRunEvDetails, false, |p| {
            if let Paint::Text { text, .. } = p {
                out.push(String::from(text));
            }
        });
        out
    }
    #[test]
    fn results_distinguish_a_window_checkpoint_from_whole_run_totals() {
        let mut model = fixture();
        model.detail = Detail::Results;
        let rendered = words(&model);
        assert!(rendered.iter().any(|s| s == "AT ROUND 40"));
        assert!(rendered.iter().any(|s| s == "Average balance $1,200"));
        assert!(rendered.iter().any(|s| s == "Below table min: 0.00%"));
        model.detail_page = 1;
        assert!(
            words(&model)
                .iter()
                .any(|s| s == "Run end below min: 50.00%")
        );
    }
    #[test]
    fn inspect_uses_selected_checkpoint_and_ci_is_labelled_as_mean_uncertainty() {
        let mut model = fixture();
        model.detail = Detail::Inspect;
        let rendered = words(&model);
        assert!(rendered.iter().any(|s| s == "Average $1,100"));
        model.detail_page = 1;
        let rendered = words(&model);
        assert!(rendered.iter().any(|s| s.starts_with("Mean 95% interval:")));
        assert!(
            rendered
                .iter()
                .any(|s| s == "Balance bands describe player outcomes.")
        );
    }
    #[test]
    fn paired_point_details_explicitly_name_ending_balances_and_fit_both_devices() {
        let mut model = fixture();
        model.detail = Detail::Inspect;
        model.metadata.as_mut().unwrap().origin =
            Origin::Recorded(reference_studies::comparison_selection(false, 2).unwrap());
        let rendered = words(&model);
        assert!(
            rendered
                .iter()
                .any(|s| s == "Average ending balance $1,100")
        );
        assert!(rendered.iter().any(|s| s == "Median ending balance $1,000"));
        for round in [false, true] {
            paint_ui(&model, View::LongRunEvDetails, round, |command| {
                if let Paint::Text {
                    text,
                    size,
                    bold,
                    clip,
                    ..
                } = command
                {
                    assert!(text_width(text, size, bold) <= clip.w, "{text}");
                    assert!(text_height(text, size, bold) <= clip.h, "{text}");
                }
            });
        }
    }
    #[test]
    fn native_details_fit_their_text_budgets() {
        let mut model = fixture();
        for detail in [
            Detail::Results,
            Detail::Inspect,
            Detail::Help,
            Detail::Progress,
            Detail::Number,
            Detail::Bankroll,
        ] {
            model.detail = detail;
            for page in 0..6 {
                model.detail_page = page;
                for round in [false, true] {
                    paint_ui(&model, View::LongRunEvDetails, round, |command| {
                        if let Paint::Text {
                            text,
                            size,
                            bold,
                            clip,
                            ..
                        } = command
                        {
                            assert!(
                                text_width(text, size, bold) <= clip.w,
                                "{text} {size} {}",
                                clip.w
                            );
                            assert!(text_height(text, size, bold) <= clip.h, "{text}");
                        }
                    });
                }
            }
        }
    }
    #[test]
    fn presentation_fixed_study_is_independent_of_custom_metadata_and_next_inputs() {
        let mut custom = fixture();
        custom.detail = Detail::Bankroll;
        custom.draft.starting_bankroll = 900_000;
        let mut empty = Model {
            detail: Detail::Bankroll,
            ..Model::EMPTY
        };
        for page in 0..crate::results_story::PAGES {
            custom.detail_page = page;
            empty.detail_page = page;
            assert_eq!(words(&custom), words(&empty));
        }
    }
    #[test]
    fn single_session_uncertainty_requires_more_samples_and_one_deck_notes_are_clear() {
        let mut model = fixture();
        model.detail = Detail::Results;
        model.detail_page = 4;
        let meta = model.metadata.as_mut().unwrap();
        meta.completed_sessions = 1;
        meta.endpoint.standard_error = None;
        meta.config.rules = meta.config.rules.with_decks(1).unwrap();
        assert!(
            words(&model)
                .iter()
                .any(|s| s == "Mean uncertainty needs 2+ sessions.")
        );
        model.detail_page = 5;
        let rendered = words(&model);
        assert!(
            rendered
                .iter()
                .any(|s| s == "No playing or insurance indices.")
        );
        assert!(
            rendered
                .iter()
                .any(|s| s == "38% is a model ceiling, not casino norm.")
        );
    }
}

//! Deterministic, allocation-free Monte Carlo using the actual game engine.
//!
//! Large sample/sort/report buffers belong to the caller, outside the App flash
//! template and live-game snapshots. One work unit is one engine phase, one
//! checkpoint write, one collected sample, or one heap-sort sift. A full shuffle
//! is an atomic engine operation bounded by MAX_CARDS (416), not a whole session.
//! Only completed sessions enter a report; all points in a published report use
//! the same cohort. Percentile bands are empirical balances, not mean intervals.
use crate::{
    counting::Tracker,
    deviations::{self, Count},
    engine::{Engine, Phase},
    rules::{MAX_BANK, Money, Profile, Rules},
    strategy,
    wager_practice::Band,
};

pub const MAX_POINTS: usize = 129;
pub const MAX_SESSIONS: u16 = 1024;
pub const MAX_ROUNDS: u32 = 100_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Plan {
    Basic,
    HiLoFlat,
    HiLoRamp,
}
impl Plan {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Basic => "Basic flat",
            Self::HiLoFlat => "Hi-Lo flat",
            Self::HiLoRamp => "Hi-Lo counted bets",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    pub rules: Rules,
    pub plan: Plan,
    pub rounds: u32,
    pub sessions: u16,
    pub starting_bankroll: Money,
    /// A distinct wager unit; the table minimum is rules.minimum.
    pub base_unit: Money,
    /// Affordable/capped wagers are rounded down to this explicit chip step.
    pub wager_increment: Money,
    /// TC <=0, +1, +2, +3, >=+4. Only HiLoRamp varies its wager.
    pub ramp: [u32; 5],
    pub seed: u64,
    /// Complete and publish one consistent summary after each batch.
    pub publish_every: u16,
}
impl Config {
    pub const DEFAULT: Self = Self {
        rules: Rules::for_profile(Profile::SixH17),
        plan: Plan::HiLoRamp,
        rounds: 1000,
        sessions: 128,
        starting_bankroll: 100_000,
        base_unit: 500,
        wager_increment: 500,
        ramp: [1, 2, 4, 8, 12],
        seed: 20261202,
        publish_every: 16,
    };
    pub fn valid(self) -> bool {
        self.rules.valid()
            // The unseen burn consumes position 1. A marker at/before it
            // would request a fresh shuffle forever without dealing a round.
            && self.rules.cut_marker() > 1
            && (1..=MAX_ROUNDS).contains(&self.rounds)
            && (1..=MAX_SESSIONS).contains(&self.sessions)
            && (0..=MAX_BANK).contains(&self.starting_bankroll)
            && (self.rules.minimum..=self.rules.maximum).contains(&self.base_unit)
            && self.base_unit % 500 == 0
            && self.wager_increment >= 500
            && self.wager_increment % 500 == 0
            && self.rules.minimum % self.wager_increment == 0
            && self.rules.maximum % self.wager_increment == 0
            && self.base_unit % self.wager_increment == 0
            && self
                .ramp
                .iter()
                .all(|&n| n > 0 && self.base_unit.checked_mul(i64::from(n)).is_some())
            && (1..=self.sessions).contains(&self.publish_every)
    }
}
impl Default for Config {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SamplingWindow {
    pub first: u32,
    pub last: u32,
}
impl SamplingWindow {
    pub const fn full(rounds: u32) -> Self {
        Self {
            first: 0,
            last: rounds,
        }
    }
    pub const fn valid(self, rounds: u32) -> bool {
        self.first <= self.last && self.last <= rounds
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub round: u32,
    /// Mean and R7 percentiles, rounded to nearest cent, ties to even.
    pub mean: Money,
    pub median: Money,
    pub p10: Money,
    pub p25: Money,
    pub p75: Money,
    pub p90: Money,
    /// Sample SD / sqrt(completed sessions), cents. None for one session.
    pub standard_error: Option<f64>,
    pub below_minimum: u16,
    pub ahead: Option<u16>,
}
impl Point {
    pub const EMPTY: Self = Self {
        round: 0,
        mean: 0,
        median: 0,
        p10: 0,
        p25: 0,
        p75: 0,
        p90: 0,
        standard_error: None,
        below_minimum: 0,
        ahead: None,
    };
    /// An approximate normal Monte Carlo interval for the mean balance.
    /// This is not the range of individual session outcomes.
    pub fn mean_interval95(self) -> Option<(f64, f64)> {
        self.standard_error
            .map(|se| (self.mean as f64 - 1.96 * se, self.mean as f64 + 1.96 * se))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    pub config: Config,
    pub window: SamplingWindow,
    pub completed_sessions: u16,
    /// Sum of rounds actually played by this completed cohort through config.rounds.
    pub actual_rounds: u64,
    /// Below minimum at the full configured horizon, even for a sampling window.
    pub stopped_sessions: u16,
    pub point_count: usize,
    pub points: [Point; MAX_POINTS],
}
impl Report {
    pub const EMPTY: Self = Self {
        config: Config::DEFAULT,
        window: SamplingWindow::full(Config::DEFAULT.rounds),
        completed_sessions: 0,
        actual_rounds: 0,
        stopped_sessions: 0,
        point_count: 0,
        points: [Point::EMPTY; MAX_POINTS],
    };
    pub fn points(&self) -> &[Point] {
        &self.points[..self.point_count.min(MAX_POINTS)]
    }
    /// Reset existing host-owned storage without a report-sized stack value.
    pub fn reset(&mut self, config: Config, window: SamplingWindow) {
        self.config = config;
        self.window = window;
        self.completed_sessions = 0;
        self.actual_rounds = 0;
        self.stopped_sessions = 0;
        self.point_count = 0;
        for point in &mut self.points {
            *point = Point::EMPTY;
        }
    }
    pub fn copy_from(&mut self, source: &Self) {
        self.config = source.config;
        self.window = source.window;
        self.completed_sessions = source.completed_sessions;
        self.actual_rounds = source.actual_rounds;
        self.stopped_sessions = source.stopped_sessions;
        self.point_count = source.point_count;
        self.points.copy_from_slice(&source.points);
    }
}

/// Reusable host-owned buffers. Sample layout is session-major with exactly
/// Runner::checkpoints().len() values per session. Staging is never displayed.
pub struct Workspace<'a> {
    pub samples: &'a mut [i64],
    pub scratch: &'a mut [i64],
    pub staging: &'a mut Report,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidConfig,
    InvalidWindow,
    StorageTooSmall,
    EngineRejected,
    ArithmeticOverflow,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Running,
    Summarizing,
    Paused,
    Complete,
    Cancelled,
    Failed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Progress {
    pub status: Status,
    pub completed_sessions: u16,
    pub published_sessions: u16,
    pub requested_sessions: u16,
    /// Includes the unfinished current session, which is excluded from reports.
    pub actual_rounds: u64,
    pub current_session_rounds: u32,
    pub requested_rounds: u32,
    pub work_units: u64,
}
impl Progress {
    pub const fn done(self) -> bool {
        matches!(
            self.status,
            Status::Complete | Status::Cancelled | Status::Failed
        )
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Stage {
    Init,
    Record,
    Play,
    Collect,
    Sort,
    Point,
    Publish,
    Done,
}

pub struct Runner {
    config: Config,
    window: SamplingWindow,
    indices: [u32; MAX_POINTS],
    len: usize,
    game: Engine,
    tracker: Tracker,
    stage: Stage,
    resume_stage: Stage,
    completed: u16,
    published: u16,
    stopped: u16,
    actual_rounds: u64,
    completed_rounds: u64,
    work_units: u64,
    next_point: usize,
    accounted_round: u32,
    paused: bool,
    cancelled: bool,
    failed: bool,
    publish_requested: bool,
    // Summary cursors: all arrays and the report under construction are external.
    point: usize,
    collected: usize,
    sum: i128,
    sum_squares: i128,
    below: u16,
    ahead: u16,
    build: usize,
    end: usize,
    root: usize,
    limit: usize,
    sifting: bool,
}
impl Runner {
    pub fn new(config: Config, window: Option<SamplingWindow>) -> Result<Self, Error> {
        if !config.valid() {
            return Err(Error::InvalidConfig);
        }
        let window = window.unwrap_or(SamplingWindow::full(config.rounds));
        if !window.valid(config.rounds) {
            return Err(Error::InvalidWindow);
        }
        let len = (u64::from(window.last - window.first) + 1).min(MAX_POINTS as u64) as usize;
        let mut indices = [0; MAX_POINTS];
        for (i, index) in indices[..len].iter_mut().enumerate() {
            *index = window.first
                + if len == 1 {
                    0
                } else {
                    (u64::from(window.last - window.first) * i as u64 / (len - 1) as u64) as u32
                };
        }
        Ok(Self {
            config,
            window,
            indices,
            len,
            game: Engine::EMPTY,
            tracker: Tracker::EMPTY,
            stage: Stage::Init,
            resume_stage: Stage::Init,
            completed: 0,
            published: 0,
            stopped: 0,
            actual_rounds: 0,
            completed_rounds: 0,
            work_units: 0,
            next_point: 0,
            accounted_round: 0,
            paused: false,
            cancelled: false,
            failed: false,
            publish_requested: false,
            point: 0,
            collected: 0,
            sum: 0,
            sum_squares: 0,
            below: 0,
            ahead: 0,
            build: 0,
            end: 0,
            root: 0,
            limit: 0,
            sifting: false,
        })
    }
    pub const fn config(&self) -> Config {
        self.config
    }
    pub const fn window(&self) -> SamplingWindow {
        self.window
    }
    pub fn checkpoints(&self) -> &[u32] {
        &self.indices[..self.len]
    }
    pub fn required_samples(&self) -> usize {
        self.len * usize::from(self.config.sessions)
    }
    /// Pause dealing; already requested completed-cohort reports may finish.
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }
    /// Discard the unfinished session, then cooperatively publish completed ones.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.paused = false;
    }
    pub fn request_publish(&mut self) {
        self.publish_requested = true;
    }
    pub fn progress(&self) -> Progress {
        let status = if self.failed {
            Status::Failed
        } else if self.stage == Stage::Done {
            if self.cancelled {
                Status::Cancelled
            } else {
                Status::Complete
            }
        } else if self.paused {
            Status::Paused
        } else if self.summarizing() {
            Status::Summarizing
        } else {
            Status::Running
        };
        Progress {
            status,
            completed_sessions: self.completed,
            published_sessions: self.published,
            requested_sessions: self.config.sessions,
            actual_rounds: self.actual_rounds
                + u64::from(self.game.rounds.saturating_sub(self.accounted_round)),
            current_session_rounds: self.game.rounds,
            requested_rounds: self.config.rounds,
            work_units: self.work_units,
        }
    }
    fn summarizing(&self) -> bool {
        matches!(
            self.stage,
            Stage::Collect | Stage::Sort | Stage::Point | Stage::Publish
        )
    }
    /// At most budget bounded work units. No wall clock or callbacks affect RNG.
    /// Buffers must remain intact and exclusive to this runner between calls.
    pub fn step(
        &mut self,
        work: &mut Workspace<'_>,
        published: &mut Report,
        budget: u32,
    ) -> Result<Progress, Error> {
        if work.samples.len() < self.required_samples()
            || work.scratch.len() < usize::from(self.config.sessions)
        {
            return Err(Error::StorageTooSmall);
        }
        for _ in 0..budget {
            if self.stage == Stage::Done || self.failed {
                break;
            }
            if self.paused
                && !self.summarizing()
                && !(self.publish_requested && self.completed > self.published)
            {
                break;
            }
            if !self.summarizing() && (self.cancelled || self.publish_requested) {
                if self.completed > self.published {
                    self.start_summary(work.staging);
                } else if self.cancelled {
                    self.stage = Stage::Done;
                    break;
                }
            }
            if let Err(e) = self.unit(work, published) {
                self.failed = true;
                return Err(e);
            }
            self.work_units = self
                .work_units
                .checked_add(1)
                .ok_or(Error::ArithmeticOverflow)?;
        }
        Ok(self.progress())
    }
    fn count(&self) -> Count {
        Count {
            running: self.tracker.running_count(),
            undealt: (self.game.total_cards() - self.game.position) as u16,
            decks: self.tracker.decks(),
            observed: self.tracker.observed_count(),
            shoe: self.tracker.shoe_number(),
        }
    }
    fn exposed(&mut self) {
        if self.config.plan == Plan::Basic {
            return;
        }
        if self.game.uses_extended_shoe() {
            // Discard recovery changes the count epoch. The engine ledger
            // retains held exposed faces and excludes old mixed review cards.
            self.game.observe_exposed(&mut self.tracker);
            return;
        }
        self.tracker
            .ensure_shoe(self.game.rules.decks, self.game.shoe_number);
        for hand in &self.game.hands[..self.game.hand_count] {
            for (&position, &card) in hand.positions().iter().zip(hand.cards()) {
                self.tracker.observe(position, card);
            }
        }
        for (i, (&position, &card)) in self
            .game
            .dealer
            .positions()
            .iter()
            .zip(self.game.dealer.cards())
            .enumerate()
        {
            if i == 0 || self.game.hole_visible {
                self.tracker.observe(position, card);
            }
        }
    }
    fn start_summary(&mut self, staging: &mut Report) {
        self.resume_stage = self.stage;
        self.stage = Stage::Collect;
        self.point = 0;
        self.reset_statistics();
        staging.reset(self.config, self.window);
        staging.completed_sessions = self.completed;
        staging.actual_rounds = self.completed_rounds;
        staging.stopped_sessions = self.stopped;
        staging.point_count = self.len;
        self.publish_requested = false;
    }
    fn reset_statistics(&mut self) {
        self.collected = 0;
        self.sum = 0;
        self.sum_squares = 0;
        self.below = 0;
        self.ahead = 0;
    }
    fn unit(&mut self, work: &mut Workspace<'_>, published: &mut Report) -> Result<(), Error> {
        match self.stage {
            Stage::Init => {
                self.game = Engine::new(
                    session_seed(self.config.seed, self.completed),
                    self.config.rules,
                )
                .ok_or(Error::EngineRejected)?;
                // The simulation's initial condition is not a cash transaction.
                // Exact cents, including zero, use the same consistent engine ledger.
                self.game.bankroll = self.config.starting_bankroll;
                self.game.deposits = self.config.starting_bankroll;
                self.tracker = Tracker::EMPTY;
                self.next_point = 0;
                self.accounted_round = 0;
                self.stage = Stage::Record;
            }
            Stage::Record => {
                if self.game.rounds != self.accounted_round {
                    self.exposed();
                    let played = self
                        .game
                        .rounds
                        .checked_sub(self.accounted_round)
                        .ok_or(Error::ArithmeticOverflow)?;
                    self.actual_rounds = self
                        .actual_rounds
                        .checked_add(u64::from(played))
                        .ok_or(Error::ArithmeticOverflow)?;
                    self.accounted_round = self.game.rounds;
                }
                let stopped = self.game.bankroll < self.config.rules.minimum;
                let finished = stopped || self.game.rounds >= self.config.rounds;
                if self.next_point < self.len
                    && (finished || self.indices[self.next_point] <= self.game.rounds)
                {
                    let at = usize::from(self.completed) * self.len + self.next_point;
                    work.samples[at] = self.game.bankroll;
                    self.next_point += 1;
                } else if finished {
                    self.completed += 1;
                    self.stopped += u16::from(stopped);
                    self.completed_rounds = self
                        .completed_rounds
                        .checked_add(u64::from(self.game.rounds))
                        .ok_or(Error::ArithmeticOverflow)?;
                    self.stage = Stage::Init;
                    if self.completed == self.config.sessions
                        || self.completed.is_multiple_of(self.config.publish_every)
                    {
                        self.start_summary(work.staging);
                    }
                } else {
                    self.stage = Stage::Play;
                }
            }
            Stage::Play => {
                self.exposed();
                let ok = match self.game.phase {
                    Phase::Cut => {
                        let cut = self.game.bounded(17).ok_or(Error::EngineRejected)? as u8;
                        self.game.cut(self.config.rules.player_cut_position(cut))
                            && self
                                .tracker
                                .reset(self.config.rules.decks, self.game.shoe_number)
                    }
                    Phase::Ready | Phase::Result => {
                        if self.game.needs_shuffle() {
                            self.game.shuffle()
                        } else {
                            let units = if self.config.plan == Plan::HiLoRamp {
                                let tc = self
                                    .count()
                                    .integer_true_count(self.config.rules)
                                    .ok_or(Error::EngineRejected)?;
                                self.config.ramp[Band::from_index(tc) as usize]
                            } else {
                                1
                            };
                            let wanted = self
                                .config
                                .base_unit
                                .checked_mul(i64::from(units))
                                .ok_or(Error::ArithmeticOverflow)?;
                            let bet = wanted
                                .max(self.config.rules.minimum)
                                .min(self.config.rules.maximum)
                                .min(self.game.bankroll)
                                / self.config.wager_increment
                                * self.config.wager_increment;
                            self.game.set_bet(bet) && self.game.deal()
                        }
                    }
                    Phase::Insurance => {
                        let yes = if self.config.plan == Plan::Basic {
                            strategy::recommend_insurance()
                        } else {
                            deviations::insurance(
                                self.game.bankroll >= self.game.hands[0].bet / 2,
                                self.config.rules,
                                self.count(),
                            )
                            .unwrap_or(false)
                        };
                        self.game.insure(yes)
                    }
                    Phase::Player => {
                        let hand = &self.game.hands[self.game.active];
                        let up = self.game.dealer.cards()[0];
                        let legal = self.game.legal_mask();
                        let advice = if self.config.plan == Plan::Basic {
                            strategy::recommend(hand, up, legal, self.config.rules)
                        } else {
                            deviations::recommend(hand, up, legal, self.config.rules, self.count())
                                .play
                        };
                        self.game.act(advice.ok_or(Error::EngineRejected)?.best)
                    }
                    Phase::Dealer => self.game.dealer_step(),
                    _ => false,
                };
                if !ok {
                    return Err(Error::EngineRejected);
                }
                if self.game.phase == Phase::Result && self.game.rounds != self.accounted_round {
                    self.stage = Stage::Record;
                }
            }
            Stage::Collect => {
                let n = usize::from(self.completed);
                if self.collected < n {
                    let v = work.samples[self.collected * self.len + self.point];
                    work.scratch[self.collected] = v;
                    self.sum = self
                        .sum
                        .checked_add(i128::from(v))
                        .ok_or(Error::ArithmeticOverflow)?;
                    let square = i128::from(v)
                        .checked_mul(i128::from(v))
                        .ok_or(Error::ArithmeticOverflow)?;
                    self.sum_squares = self
                        .sum_squares
                        .checked_add(square)
                        .ok_or(Error::ArithmeticOverflow)?;
                    self.below += u16::from(v < self.config.rules.minimum);
                    self.ahead += u16::from(v > self.config.starting_bankroll);
                    self.collected += 1;
                } else {
                    self.build = n / 2;
                    self.end = n;
                    self.limit = n;
                    self.sifting = false;
                    self.stage = Stage::Sort;
                }
            }
            Stage::Sort => {
                if self.sifting {
                    let child = self.root * 2 + 1;
                    if child >= self.limit {
                        self.sifting = false;
                    } else {
                        let largest = if child + 1 < self.limit
                            && work.scratch[child + 1] > work.scratch[child]
                        {
                            child + 1
                        } else {
                            child
                        };
                        if work.scratch[self.root] < work.scratch[largest] {
                            work.scratch.swap(self.root, largest);
                            self.root = largest;
                        } else {
                            self.sifting = false;
                        }
                    }
                } else if self.build > 0 {
                    self.build -= 1;
                    self.root = self.build;
                    self.limit = usize::from(self.completed);
                    self.sifting = true;
                } else if self.end > 1 {
                    self.end -= 1;
                    work.scratch.swap(0, self.end);
                    self.root = 0;
                    self.limit = self.end;
                    self.sifting = true;
                } else {
                    self.stage = Stage::Point;
                }
            }
            Stage::Point => {
                let n = i128::from(self.completed);
                let values = &work.scratch[..usize::from(self.completed)];
                let se = if n > 1 {
                    let numerator = n
                        .checked_mul(self.sum_squares)
                        .and_then(|a| {
                            self.sum
                                .checked_mul(self.sum)
                                .and_then(|b| a.checked_sub(b))
                        })
                        .ok_or(Error::ArithmeticOverflow)?;
                    if numerator < 0 {
                        return Err(Error::ArithmeticOverflow);
                    }
                    Some(sqrt(numerator as f64 / (n * n * (n - 1)) as f64))
                } else {
                    None
                };
                work.staging.points[self.point] = Point {
                    round: self.indices[self.point],
                    mean: round_ratio(self.sum, n)?,
                    median: quantile_sorted(values, 50)?,
                    p10: quantile_sorted(values, 10)?,
                    p25: quantile_sorted(values, 25)?,
                    p75: quantile_sorted(values, 75)?,
                    p90: quantile_sorted(values, 90)?,
                    standard_error: se,
                    below_minimum: self.below,
                    ahead: Some(self.ahead),
                };
                self.point += 1;
                self.reset_statistics();
                self.stage = if self.point == self.len {
                    Stage::Publish
                } else {
                    Stage::Collect
                };
            }
            Stage::Publish => {
                published.copy_from(work.staging);
                self.published = self.completed;
                self.stage = if self.cancelled || self.completed == self.config.sessions {
                    Stage::Done
                } else {
                    self.resume_stage
                };
            }
            Stage::Done => {}
        }
        Ok(())
    }
}

/// SplitMix64 session seed. The cohort depends on master seed/session index,
/// never horizon, plan, window, chunk size, completion speed or rendering.
pub fn session_seed(master: u64, session_index: u16) -> u64 {
    let mut z =
        master.wrapping_add((u64::from(session_index) + 1).wrapping_mul(0x9e3779b97f4a7c15));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// R7 / PERCENTILE.INC, from an ascending nonempty slice. Result is cents,
/// rounded nearest/ties-even; interpolation is done exactly in i128 first.
pub fn quantile_sorted(sorted: &[i64], percentile: u8) -> Result<i64, Error> {
    if sorted.is_empty() || percentile > 100 {
        return Err(Error::InvalidConfig);
    }
    let rank = (sorted.len() - 1)
        .checked_mul(usize::from(percentile))
        .ok_or(Error::ArithmeticOverflow)?;
    let i = rank / 100;
    let remainder = (rank % 100) as i128;
    let a = i128::from(sorted[i]);
    let b = i128::from(sorted[(i + 1).min(sorted.len() - 1)]);
    round_ratio(a * 100 + (b - a) * remainder, 100)
}
fn round_ratio(n: i128, d: i128) -> Result<i64, Error> {
    let q = n.div_euclid(d);
    let r = n.rem_euclid(d);
    let result = q + i128::from(r * 2 > d || r * 2 == d && q % 2 != 0);
    i64::try_from(result).map_err(|_| Error::ArithmeticOverflow)
}
fn sqrt(v: f64) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    // Exponent-based initial estimate; eight Newton iterations suffice for the
    // finite nonnegative variance range admitted by Config and Engine limits.
    let mut x = f64::from_bits((v.to_bits() >> 1) + 0x1ff8000000000000);
    for _ in 0..8 {
        x = 0.5 * (x + v / x);
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn r7_exact_fractional_cents_and_ties_even() {
        assert_eq!(quantile_sorted(&[0, 5, 10, 15], 25), Ok(4));
        assert_eq!(quantile_sorted(&[0, 1], 50), Ok(0));
        assert_eq!(quantile_sorted(&[1, 2], 50), Ok(2));
        assert_eq!(quantile_sorted(&[-2, -1], 50), Ok(-2));
        assert_eq!(quantile_sorted(&[-1, 0], 50), Ok(0));
        assert_eq!(quantile_sorted(&[i64::MIN, i64::MAX], 50), Ok(0));
        assert_eq!(quantile_sorted(&[], 50), Err(Error::InvalidConfig));
    }
    #[test]
    fn bounded_sqrt_matches_host_reference() {
        for v in [0.0_f64, 1e-12, 0.5, 1.0, 2.0, 1e12, 1e36] {
            assert!((sqrt(v) - v.sqrt()).abs() <= v.sqrt().max(1.0) * 1e-14);
        }
    }
    #[test]
    fn cooperative_heap_r7_and_centered_variance_keep_large_offset_precision() {
        let config = Config {
            rounds: 1,
            sessions: 5,
            publish_every: 5,
            ..Config::DEFAULT
        };
        let mut runner = Runner::new(config, None).unwrap();
        let offset = 1_000_000_000_000_000_i64;
        let mut samples = [0; 10];
        for (i, value) in [9, 1, 4, 2, 3].into_iter().enumerate() {
            samples[i * 2] = config.starting_bankroll;
            samples[i * 2 + 1] = offset + value;
        }
        let mut scratch = [0; 5];
        let mut staging = Report::EMPTY;
        let mut report = Report::EMPTY;
        runner.completed = 5;
        runner.completed_rounds = 5;
        runner.start_summary(&mut staging);
        let mut work = Workspace {
            samples: &mut samples,
            scratch: &mut scratch,
            staging: &mut staging,
        };
        while !runner.progress().done() {
            runner.step(&mut work, &mut report, 1).unwrap();
        }
        let p = report.points()[1];
        assert_eq!(p.mean, offset + 4);
        assert_eq!(
            [p.p10, p.p25, p.median, p.p75, p.p90],
            [offset + 1, offset + 2, offset + 3, offset + 4, offset + 7]
        );
        assert!((p.standard_error.unwrap() - 1.94_f64.sqrt()).abs() < 1e-14);
    }
}

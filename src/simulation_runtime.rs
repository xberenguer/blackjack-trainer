//! Safe, allocation-free owner of simulation work outside the live App.
//!
//! The adapters supply separate persistent storage. Reference data is inflated
//! lazily on first use; custom sample storage can be attached later, so browsing
//! reference studies does not initialize a megabyte of unnecessary samples.
use crate::{
    reference_studies::{self, Bank, DecompressorOxide, Selection},
    simulation::{
        self, Config, MAX_POINTS, MAX_SESSIONS, Progress, Report, Runner, SamplingWindow, Workspace,
    },
};
use core::mem::MaybeUninit;

pub const SAMPLE_VALUES: usize = MAX_POINTS * MAX_SESSIONS as usize;
pub const SCRATCH_VALUES: usize = MAX_SESSIONS as usize;
pub const REFERENCE_BYTES: usize = reference_studies::UNPACKED_BYTES;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Recorded(Selection),
    Computed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Begin {
        config: Config,
        window: Option<SamplingWindow>,
    },
    Cancel,
    RequestPublish,
    Pause(bool),
    Recorded(Selection),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Simulation(simulation::Error),
    Reference(reference_studies::Error),
    MissingCustomStorage,
    MissingPresentationStorage,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Update {
    pub report_changed: bool,
    pub progress: Option<Progress>,
}

struct CustomStorage<'a> {
    samples: &'a mut [i64],
    scratch: &'a mut [i64],
}

pub struct Runtime<'a> {
    runner: Option<Runner>,
    custom: Option<CustomStorage<'a>>,
    reference: &'a mut [u8],
    decoder: &'a mut DecompressorOxide,
    published: &'a mut Report,
    staging: &'a mut Report,
    presentation: Option<&'a mut Report>,
    bank_ready: bool,
    selected: bool,
    user_paused: bool,
    origin: Origin,
}
impl<'a> Runtime<'a> {
    pub fn new(
        reference: &'a mut [u8],
        decoder: &'a mut DecompressorOxide,
        published: &'a mut Report,
        staging: &'a mut Report,
    ) -> Result<Self, Error> {
        if reference.len() < REFERENCE_BYTES {
            return Err(Error::Reference(reference_studies::Error::StorageTooSmall));
        }
        published.reset(
            Config::DEFAULT,
            SamplingWindow::full(Config::DEFAULT.rounds),
        );
        Ok(Self {
            runner: None,
            custom: None,
            reference,
            decoder,
            published,
            staging,
            presentation: None,
            bank_ready: false,
            selected: false,
            user_paused: false,
            origin: Origin::Recorded(Selection::DEFAULT),
        })
    }
    /// Attach initialized and exclusive samples only when a custom run is needed.
    pub fn attach_custom_storage(
        &mut self,
        samples: &'a mut [i64],
        scratch: &'a mut [i64],
    ) -> Result<(), Error> {
        if samples.len() < SAMPLE_VALUES || scratch.len() < SCRATCH_VALUES {
            return Err(Error::Simulation(simulation::Error::StorageTooSmall));
        }
        self.custom = Some(CustomStorage { samples, scratch });
        Ok(())
    }
    pub fn has_custom_storage(&self) -> bool {
        self.custom.is_some()
    }
    /// The lesson never borrows the custom runner's partially written staging
    /// report. This separate host buffer keeps both in-progress work and the
    /// user's published graph intact.
    pub fn attach_presentation_storage(&mut self, report: &'a mut Report) {
        report.point_count = 0;
        self.presentation = Some(report);
    }
    pub fn presentation_report(&self, selection: Selection) -> Option<&Report> {
        let config = reference_studies::configuration(selection).ok()?;
        self.presentation.as_deref().filter(|r| {
            reference_studies::is_comparison(selection)
                && r.config == config
                && r.point_count == reference_studies::CHECKPOINTS
                && r.completed_sessions == config.sessions
        })
    }
    /// Loads one genuine paired study without changing the active simulation,
    /// its origin, or either of its output buffers. Returns whether it changed.
    pub fn prepare_presentation(&mut self, selection: Selection) -> Result<bool, Error> {
        if !reference_studies::is_comparison(selection) {
            return Err(Error::Reference(reference_studies::Error::InvalidSelection));
        }
        if self.presentation_report(selection).is_some() {
            return Ok(false);
        }
        if self.presentation.is_none() {
            return Err(Error::MissingPresentationStorage);
        }
        self.ensure_reference()?;
        Bank::from_uncompressed(&self.reference[..REFERENCE_BYTES])
            .and_then(|bank| bank.fill_report(selection, self.presentation.as_deref_mut().unwrap()))
            .map_err(Error::Reference)?;
        Ok(true)
    }
    pub fn reference_ready(&self) -> bool {
        self.bank_ready
    }
    pub fn has_selection(&self) -> bool {
        self.selected
    }
    pub fn report(&self) -> &Report {
        self.published
    }
    pub const fn origin(&self) -> Origin {
        self.origin
    }
    pub fn progress(&self) -> Option<Progress> {
        self.runner.as_ref().map(Runner::progress)
    }

    /// A fresh/loaded game drops simulation work without freeing or clearing the
    /// reusable buffers. No live-game RNG or saved-game field is inspected.
    pub fn reset(&mut self) {
        self.runner = None;
        self.selected = false;
        self.user_paused = false;
        self.origin = Origin::Recorded(Selection::DEFAULT);
        self.published.reset(
            Config::DEFAULT,
            SamplingWindow::full(Config::DEFAULT.rounds),
        );
        if let Some(report) = &mut self.presentation {
            report.point_count = 0;
        }
    }
    fn ensure_reference(&mut self) -> Result<(), Error> {
        if !self.bank_ready {
            reference_studies::load_with_decoder(self.reference, self.decoder)
                .map_err(Error::Reference)?;
            self.bank_ready = true;
        }
        Ok(())
    }
    fn recorded(&mut self, selection: Selection) -> Result<(), Error> {
        self.ensure_reference()?;
        // The Bank exists only during this borrow: no self-referential owner.
        Bank::from_uncompressed(&self.reference[..REFERENCE_BYTES])
            .and_then(|bank| bank.fill_report(selection, self.staging))
            .map_err(Error::Reference)?;
        self.published.copy_from(self.staging);
        self.runner = None;
        self.origin = Origin::Recorded(selection);
        self.selected = true;
        self.user_paused = false;
        Ok(())
    }
    /// Commands and references are serviced once. Monte Carlo and sorting use
    /// at most budget bounded units, and pause automatically outside the UI.
    pub fn service(
        &mut self,
        command: Option<Command>,
        active: bool,
        budget: u32,
    ) -> Result<Update, Error> {
        let mut changed = false;
        match command {
            Some(Command::Begin { config, window }) => {
                let runner = Runner::new(config, window).map_err(Error::Simulation)?;
                if self.custom.is_none() {
                    return Err(Error::MissingCustomStorage);
                }
                self.published.reset(config, runner.window());
                self.runner = Some(runner);
                self.origin = Origin::Computed;
                self.selected = true;
                self.user_paused = false;
                changed = true;
            }
            Some(Command::Recorded(selection)) => {
                self.recorded(selection)?;
                changed = true;
            }
            Some(Command::Cancel) => {
                if let Some(runner) = &mut self.runner {
                    runner.cancel();
                }
                self.user_paused = false;
            }
            Some(Command::Pause(paused)) => self.user_paused = paused,
            Some(Command::RequestPublish) => {
                if let Some(runner) = &mut self.runner {
                    runner.request_publish();
                }
            }
            None => {}
        }
        if active && !self.selected {
            self.recorded(Selection::DEFAULT)?;
            changed = true;
        }
        if let Some(runner) = &mut self.runner {
            runner.pause(!active || self.user_paused);
            if active {
                let before = self.published.completed_sessions;
                let custom = self.custom.as_mut().ok_or(Error::MissingCustomStorage)?;
                let mut work = Workspace {
                    samples: custom.samples,
                    scratch: custom.scratch,
                    staging: self.staging,
                };
                runner
                    .step(&mut work, self.published, budget)
                    .map_err(Error::Simulation)?;
                changed |= before != self.published.completed_sessions;
            }
        }
        Ok(Update {
            report_changed: changed,
            progress: self.progress(),
        })
    }
}

/// Platform adapters reserve this separately from App, render snapshots, asset
/// banks and private-save work. Its fields are individually initialized by the
/// platform before creating references; MaybeUninit avoids startup megabyte
/// constructors/memsets. Safe Runtime itself never reads uninitialized storage.
#[repr(C, align(64))]
pub struct HostStorage {
    pub runtime: MaybeUninit<Runtime<'static>>,
    pub published: MaybeUninit<Report>,
    pub staging: MaybeUninit<Report>,
    pub presentation: MaybeUninit<Report>,
    pub decoder: MaybeUninit<DecompressorOxide>,
    pub reference: MaybeUninit<[u8; REFERENCE_BYTES]>,
    pub samples: MaybeUninit<[i64; SAMPLE_VALUES]>,
    pub scratch: MaybeUninit<[i64; SCRATCH_VALUES]>,
}

/// High-end PSRAM reservation shared by native adapters and memory tests.
/// Low App/USB/round/asset regions must all end before this boundary.
pub const PSRAM_REGION_OFFSET: usize = 0x600000;
pub const PSRAM_REGION_BYTES: usize = 0x200000;
pub const fn psram_layout_valid(psram_bytes: usize, low_end: usize) -> bool {
    psram_bytes >= PSRAM_REGION_OFFSET + PSRAM_REGION_BYTES
        && low_end <= PSRAM_REGION_OFFSET
        && core::mem::size_of::<HostStorage>() <= PSRAM_REGION_BYTES
}

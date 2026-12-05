//! Platform-only ownership of separately reserved simulation memory.
//! Also compiled by the single-threaded WASM adapter and native ownership tests.
#![allow(dead_code)] // Each adapter uses a different subset of this shared owner.
use core::{
    mem::{MaybeUninit, align_of},
    ptr,
};
use stardust_blackjack::{
    app::App,
    reference_studies::DecompressorOxide,
    round::{RoundCanvas, RoundRenderer},
    simulation::{Config, MAX_POINTS, Point, Report, SamplingWindow},
    simulation_runtime::{
        self as runtime, Command, HostStorage, REFERENCE_BYTES, Runtime, SAMPLE_VALUES,
        SCRATCH_VALUES,
    },
};

pub struct Host {
    storage: *mut HostStorage,
    ready: bool,
    custom_ready: bool,
    last_active: bool,
    progress_at: u32,
}
impl Host {
    /// Reserve high PSRAM without touching it. All existing App, snapshots,
    /// framebuffers and decoded asset banks must end below the high reservation.
    ///
    /// # Safety
    /// base is exclusively owned PSRAM of psram_bytes bytes for the program's
    /// lifetime. No other owner may access the reserved high region afterwards.
    pub unsafe fn reserve(base: *mut u8, psram_bytes: usize, low_end: usize) -> Self {
        assert!(runtime::psram_layout_valid(psram_bytes, low_end));
        let storage = unsafe { base.add(runtime::PSRAM_REGION_OFFSET).cast::<HostStorage>() };
        unsafe { Self::from_storage(storage) }
    }
    /// # Safety
    /// storage is aligned, exclusively reserved, never moved, and outlives this
    /// host and every borrow it owns. It may initially be entirely uninitialized.
    pub unsafe fn from_storage(storage: *mut HostStorage) -> Self {
        assert!(!storage.is_null());
        assert_eq!(storage.align_offset(align_of::<HostStorage>()), 0);
        Self {
            storage,
            ready: false,
            custom_ready: false,
            last_active: false,
            progress_at: 0,
        }
    }
    pub const fn initialized(&self) -> bool {
        self.ready
    }
    pub const fn custom_initialized(&self) -> bool {
        self.custom_ready
    }
    fn runtime(&self) -> &Runtime<'static> {
        assert!(self.ready);
        // SAFETY: initialization precedes ready, and callers hold an exclusive
        // Host for mutation or an immutable Host for rendering.
        unsafe { &*ptr::addr_of!((*self.storage).runtime).cast::<Runtime<'static>>() }
    }
    fn runtime_mut(&mut self) -> &mut Runtime<'static> {
        assert!(self.ready);
        unsafe { &mut *ptr::addr_of_mut!((*self.storage).runtime).cast::<Runtime<'static>>() }
    }
    #[inline(never)]
    fn initialize(&mut self) {
        if self.ready {
            return;
        }
        // SAFETY: each disjoint field is initialized before references exist.
        // No reference to the whole partially initialized HostStorage is made.
        unsafe {
            let published = ptr::addr_of_mut!((*self.storage).published).cast::<Report>();
            let staging = ptr::addr_of_mut!((*self.storage).staging).cast::<Report>();
            let presentation = ptr::addr_of_mut!((*self.storage).presentation).cast::<Report>();
            initialize_report(published);
            initialize_report(staging);
            initialize_report(presentation);
            let decoder = ptr::addr_of_mut!((*self.storage).decoder).cast::<DecompressorOxide>();
            decoder.write(DecompressorOxide::new());
            let bank = ptr::addr_of_mut!((*self.storage).reference).cast::<[u8; REFERENCE_BYTES]>();
            ptr::write_bytes(bank.cast::<u8>(), 0, REFERENCE_BYTES);
            let mut owner = Runtime::new(&mut *bank, &mut *decoder, &mut *published, &mut *staging)
                .expect("fixed simulation reference storage");
            owner.attach_presentation_storage(&mut *presentation);
            ptr::addr_of_mut!((*self.storage).runtime)
                .cast::<Runtime<'static>>()
                .write(owner);
        }
        self.ready = true;
    }
    #[inline(never)]
    fn initialize_custom(&mut self) {
        if self.custom_ready {
            return;
        }
        // SAFETY: these fields have never been borrowed. Each is fully written
        // once before the permanent exclusive slices enter Runtime.
        unsafe {
            let samples = ptr::addr_of_mut!((*self.storage).samples).cast::<[i64; SAMPLE_VALUES]>();
            let scratch =
                ptr::addr_of_mut!((*self.storage).scratch).cast::<[i64; SCRATCH_VALUES]>();
            ptr::write_bytes(samples.cast::<i64>(), 0, SAMPLE_VALUES);
            ptr::write_bytes(scratch.cast::<i64>(), 0, SCRATCH_VALUES);
            self.runtime_mut()
                .attach_custom_storage(&mut *samples, &mut *scratch)
                .expect("fixed simulation sample storage");
        }
        self.custom_ready = true;
    }
    /// Call after input and an audio pump. Zero budget permits metadata/control
    /// updates, but defers initialization and Begin/Recorded without consuming
    /// the pending command. Work is bounded; progress text is
    /// refreshed at most five times per second unless a command/report changes.
    pub fn service(&mut self, app: &mut App, now: u32, budget: u32) {
        let active = app.simulation_active();
        let engine_active = active && !app.simulation_presentation_pauses_runner();
        let presentation = app.simulation_presentation_selection();
        let pending = app.simulation.command;
        if !active && pending.is_none() && !self.ready {
            return;
        }
        let needs_work = !self.ready
            || matches!(pending, Some(Command::Begin { .. } | Command::Recorded(_)))
            || active && !self.runtime().has_selection()
            || presentation.is_some_and(|s| self.runtime().presentation_report(s).is_none());
        if budget == 0 && needs_work {
            if self.ready {
                // Pausing on exit or inside the presentation never performs
                // initialization, simulation, or an unfinished summary step.
                let _ = self.runtime_mut().service(None, engine_active, 0);
                if active && self.runtime().has_selection() {
                    let owner = self.runtime();
                    app.simulation_publish_metadata(owner.report(), owner.origin());
                }
            }
            self.last_active = active;
            return;
        }
        let command = app.simulation_request();
        self.initialize();
        if matches!(command, Some(Command::Begin { .. })) {
            self.initialize_custom();
        }
        let update = self.runtime_mut().service(command, engine_active, budget);
        match update {
            Ok(update) => {
                if budget > 0
                    && let Some(selection) = presentation
                {
                    match self.runtime_mut().prepare_presentation(selection) {
                        Ok(true) => app.dirty = true,
                        Ok(false) => {}
                        Err(error) => app.simulation_error(error),
                    }
                }
                if active {
                    let owner = self.runtime();
                    app.simulation_publish_metadata(owner.report(), owner.origin());
                    if update.report_changed
                        || command.is_some()
                        || !self.last_active
                        || now.wrapping_sub(self.progress_at) >= 200
                    {
                        if let Some(progress) = update.progress {
                            app.simulation_progress(progress);
                        }
                        self.progress_at = now;
                    }
                }
            }
            Err(error) => app.simulation_error(error),
        }
        self.last_active = active;
    }
    pub fn render(&self, app: &mut App) {
        if self.ready && app.simulation_active() {
            if app.simulation_presentation_active() {
                let report = app
                    .simulation_presentation_selection()
                    .and_then(|s| self.runtime().presentation_report(s));
                app.render_with_presentation(report);
            } else {
                app.render_with_simulation(self.runtime().report());
            }
        } else {
            app.render();
        }
    }
    pub fn render_round(&self, renderer: &mut RoundRenderer, app: &App, frame: &mut RoundCanvas) {
        if self.ready && app.simulation_active() {
            if app.simulation_presentation_active() {
                let report = app
                    .simulation_presentation_selection()
                    .and_then(|s| self.runtime().presentation_report(s));
                renderer.render_presentation(app, report, frame);
            } else {
                renderer.render_with_simulation(app, self.runtime().report(), frame);
            }
        } else {
            renderer.render(app, frame);
        }
    }
    pub fn report(&self) -> Option<&Report> {
        self.ready.then(|| self.runtime().report())
    }
    pub fn progress(&self) -> Option<stardust_blackjack::simulation::Progress> {
        self.ready.then(|| self.runtime().progress()).flatten()
    }
    pub fn presentation_report(
        &self,
        selection: stardust_blackjack::reference_studies::Selection,
    ) -> Option<&Report> {
        self.ready
            .then(|| self.runtime().presentation_report(selection))
            .flatten()
    }
    /// Reuse storage after browser boot/restore without a megabyte reset.
    pub fn reset(&mut self) {
        if self.ready {
            self.runtime_mut().reset();
        }
        self.last_active = false;
        self.progress_at = 0;
    }
}

/// Initialize individual fields, avoiding a report-sized return temporary.
unsafe fn initialize_report(out: *mut Report) {
    unsafe {
        ptr::addr_of_mut!((*out).config).write(Config::DEFAULT);
        ptr::addr_of_mut!((*out).window).write(SamplingWindow::full(Config::DEFAULT.rounds));
        ptr::addr_of_mut!((*out).completed_sessions).write(0);
        ptr::addr_of_mut!((*out).actual_rounds).write(0);
        ptr::addr_of_mut!((*out).stopped_sessions).write(0);
        ptr::addr_of_mut!((*out).point_count).write(0);
        let points = ptr::addr_of_mut!((*out).points).cast::<Point>();
        for i in 0..MAX_POINTS {
            points.add(i).write(Point::EMPTY);
        }
    }
}

// Keep platform BSS construction explicit; a host never constructs HostStorage
// on the stack or copies its megabyte arrays through a return value.
const _: () =
    assert!(core::mem::size_of::<MaybeUninit<HostStorage>>() <= runtime::PSRAM_REGION_BYTES);

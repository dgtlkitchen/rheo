//! `FrameDriver`: `frame_pre_draw` hook, `call_on_render_thread`, at most 4 steps per frame.
//!
//! The one way a Rheo module runs compute on the main device (spec §5.1, TQI-005).
//!
//! - `RenderingServer.frame_pre_draw` fires on the main thread, under both thread models. The
//!   driver's main-thread half ([`Driver`]) then queues one job through `call_on_render_thread`.
//! - The job runs on the render thread: at once under "Safe", where that is the main thread, and
//!   before the frame's draw under "Separate". Either way the work is drawn in the same frame
//!   (WT-078), so readers blend with the share of the step that has passed in this very frame.
//! - On the render thread each module ([`RenderModule`]) records its passes into a [`Frame`], in
//!   the order of spec §5.2. The frame keeps a list of them for debugging. A module that records
//!   nothing costs nothing: no pass, no timestamp.
//!
//! What crosses between the threads is plain data behind two locks: the render state (modules,
//! kernels, view slots), which only render-thread jobs lock, and the report, which the render
//! thread writes and the main thread reads.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use godot::classes::rendering_device::DataFormat;
use godot::global::{godot_error, godot_print, godot_warn};

use super::GpuError;
use super::device::{Gpu, run_on_render_thread};
use super::dispatch::{How, TileTable};
use super::kernels::{KernelLibrary, KernelSources, Prepared};
use super::probe::{Formats, probe};
use super::timestamps;
use super::view_slots::{ViewSlots, ViewTexture};

pub mod passes;

pub use self::passes::{Label, PassGroup, PassRecord};

/// Most field steps a frame runs (spec §5.7). A module carries the rest to the next frame.
pub const MAX_STEPS_PER_FRAME: u32 = 4;

/// What a module records into, once per frame, on the render thread.
pub struct Frame<'a> {
    /// The main device.
    pub gpu: &'a mut Gpu,
    /// The kernel library.
    pub library: &'a KernelLibrary,
    /// The view slots.
    pub views: &'a mut ViewSlots,
    /// The frame's serial, counted by the main thread.
    pub serial: u64,
    records: &'a mut Vec<PassRecord>,
    module: &'static str,
    domain: u32,
    step: u32,
    group: PassGroup,
    timed: bool,
}

impl Frame<'_> {
    /// Starts a step of a domain. The groups of a step are entered in the order of spec §5.2.
    pub fn begin_step(&mut self, domain: u32, step: u32) {
        self.domain = domain;
        self.step = step;
        self.group = PassGroup::Upload;
    }

    /// Enters a pass group. Going back inside a step is a bug in the module: it is logged, and
    /// the debug list shows it.
    pub fn group(&mut self, group: PassGroup) {
        if group < self.group {
            godot_error!(
                "Rheo: {} enters the {} passes after the {} passes (spec §5.2)",
                self.module,
                group.name(),
                self.group.name()
            );
        }
        self.group = group;
    }

    fn record(&mut self, label: Label) {
        if !self.timed {
            // One timestamp pair per module, and only in a frame where it does something.
            timestamps::begin(self.gpu, self.module);
            self.timed = true;
        }
        self.records.push(PassRecord {
            module: self.module,
            domain: self.domain,
            step: self.step,
            group: self.group,
            label,
        });
    }

    /// Runs one prepared kernel pass over every tile of `table` and lists it.
    pub fn run(&mut self, prepared: &Prepared, push: &[u8], table: &TileTable, how: How) {
        self.record(Label::Kernel(prepared.spec()));
        self.library.run(self.gpu, prepared, push, table, how);
    }

    /// Lists device work that is not a kernel pass (an upload, a copy). Call it before the work.
    pub fn note(&mut self, label: &'static str) {
        self.record(Label::Note(label));
    }
}

/// What a module needs to make its resources, once, on the render thread.
pub struct Setup<'a> {
    /// The main device.
    pub gpu: &'a mut Gpu,
    /// The kernel library.
    pub library: &'a KernelLibrary,
    /// The formats the probe chose.
    pub formats: &'a Formats,
    /// The view slots.
    pub views: &'a mut ViewSlots,
}

/// A module's render-thread half. It owns its RIDs and is only ever used on the render thread;
/// its main-thread half talks to it through a channel or a lock of its own.
pub trait RenderModule: Send + 'static {
    /// The module's name: its timestamp group and its name in the debug list.
    fn name(&self) -> &'static str;

    /// Makes the module's resources. Called once, when the module is added.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when something cannot be made; the module is then left out
    /// (spec §13).
    fn prepare(&mut self, setup: &mut Setup<'_>) -> Result<(), GpuError>;

    /// Records this frame's passes, in the order of spec §5.2. Called once per frame.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the module cannot go on (a kernel that did not build, a
    /// refused texture). The driver then logs it once, removes the module and lists the failure:
    /// the module is off and the game runs without it (spec §13).
    fn record(&mut self, frame: &mut Frame<'_>) -> Result<(), GpuError>;

    /// Gives back what the module registered with the view slots. Called once, on the render
    /// thread, when the module is removed; its own RIDs are freed when it drops.
    fn retire(&mut self, _views: &mut ViewSlots) {}
}

/// Everything on the render thread. The fields drop in this order: modules (their uniform sets
/// and textures), view slots, then the pipelines.
#[derive(Default)]
struct RenderState {
    modules: Vec<Box<dyn RenderModule>>,
    views: Option<ViewSlots>,
    library: Option<KernelLibrary>,
    formats: Option<Formats>,
    passes: Vec<PassRecord>,
}

/// What the render thread tells the main thread.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Whether the kernels are built and the probe has run.
    pub ready: bool,
    /// Kernels that did not build, modules that failed, and other errors.
    pub failures: Vec<String>,
    /// The format probe's lines.
    pub formats: Vec<String>,
    /// The serial of the last frame the render thread recorded.
    pub frame: u64,
    /// The passes of that frame.
    pub passes: Vec<PassRecord>,
    /// The view textures with their list's generation, set whenever a RID changed. The main
    /// thread takes it, moves its wrappers and acknowledges the generation.
    pub view_textures: Option<(u64, Vec<ViewTexture>)>,
    /// View slots in use.
    pub slots: u32,
    /// CPU time each module spent recording that frame, in milliseconds (wall clock on the
    /// render thread; for the budget view's CPU side, never a GPU figure).
    pub cpu_ms: Vec<(&'static str, f64)>,
}

struct Shared {
    render: Mutex<RenderState>,
    report: Mutex<Report>,
    poison_logged: AtomicBool,
}

impl Shared {
    /// The render state. A poisoned lock means a module panicked while it held it: the driver
    /// stops recording, and says so once instead of going quiet.
    fn lock_render(&self) -> Option<std::sync::MutexGuard<'_, RenderState>> {
        let state = self.render.lock().ok();
        if state.is_none() && !self.poison_logged.swap(true, Ordering::Relaxed) {
            godot_error!(
                "Rheo: the GPU driver stopped: a module panicked on the render thread; \
                 stop and start RheoGpu to run it again"
            );
        }
        state
    }

    fn with_report(&self, change: impl FnOnce(&mut Report)) {
        if let Ok(mut report) = self.report.lock() {
            change(&mut report);
        }
    }
}

/// The driver's main-thread half. `RheoGpu` owns it and calls [`frame_pre_draw`] from the
/// `RenderingServer.frame_pre_draw` signal.
///
/// [`frame_pre_draw`]: Self::frame_pre_draw
pub struct Driver {
    shared: Arc<Shared>,
    frame: u64,
    /// View-state texels set since the last frame; they go to the render thread with the frame.
    texels: Vec<(u32, u32, [f32; 4])>,
}

impl Driver {
    /// Loads the kernels' SPIR-V (main thread), then builds the pipelines, probes the formats and
    /// makes the view slots on the render thread. `forced_off` are formats the probe treats as
    /// unsupported.
    pub fn start(forced_off: Vec<DataFormat>) -> Self {
        let shared = Arc::new(Shared {
            render: Mutex::new(RenderState::default()),
            report: Mutex::new(Report::default()),
            poison_logged: AtomicBool::new(false),
        });
        let sources = KernelSources::load();
        let job = Arc::clone(&shared);
        run_on_render_thread("rheo_gpu_start", move || {
            start_on_render_thread(&job, &sources, &forced_off);
        });
        Self {
            shared,
            frame: 0,
            texels: Vec::new(),
        }
    }

    /// Adds a module. Its `prepare` runs on the render thread; if that fails the module is left
    /// out and the report says why.
    pub fn add_module(&mut self, module: Box<dyn RenderModule>) {
        self.replace_module(None, module);
    }

    /// Removes the module named `old`, if any, and adds `module`, in one job on the render
    /// thread. A tier change is this: the same module with other sizes. Because nothing reaches
    /// the main thread in between, the arrays the new module registers under the old names keep
    /// their wrapper objects; only the textures behind them change.
    pub fn replace_module(&mut self, old: Option<&'static str>, mut module: Box<dyn RenderModule>) {
        let shared = Arc::clone(&self.shared);
        run_on_render_thread("rheo_gpu_add_module", move || {
            let Some(mut gpu) = Gpu::main() else { return };
            let Some(mut state) = shared.lock_render() else {
                return;
            };
            let state = &mut *state;
            if let Some(old) = old
                && let Some(index) = state.modules.iter().position(|m| m.name() == old)
            {
                let mut removed = state.modules.remove(index);
                if let Some(views) = state.views.as_mut() {
                    removed.retire(views);
                }
                drop(removed);
            }
            let (Some(library), Some(formats), Some(views)) = (
                state.library.as_ref(),
                state.formats.as_ref(),
                state.views.as_mut(),
            ) else {
                shared.with_report(|r| {
                    r.failures
                        .push(format!("{}: the GPU driver is not ready", module.name()));
                });
                return;
            };
            let mut setup = Setup {
                gpu: &mut gpu,
                library,
                formats,
                views,
            };
            match module.prepare(&mut setup) {
                Ok(()) => {
                    // An earlier failure of a module of this name is history now.
                    let prefix = format!("{}:", module.name());
                    shared.with_report(|r| r.failures.retain(|f| !f.starts_with(&prefix)));
                    state.modules.push(module);
                }
                Err(error) => {
                    godot_error!("Rheo: module {} is off: {error}", module.name());
                    shared.with_report(|r| {
                        r.failures.push(format!("{}: {error}", module.name()));
                    });
                }
            }
            publish_views(&shared, state);
        });
    }

    /// Removes a module by name (a tier change removes a module and adds it again with other
    /// sizes). On the render thread the module gives back its published arrays and drops, which
    /// frees its uniform sets, then its textures and buffers.
    pub fn remove_module(&mut self, name: &'static str) {
        let shared = Arc::clone(&self.shared);
        run_on_render_thread("rheo_gpu_remove_module", move || {
            let Some(mut state) = shared.lock_render() else {
                return;
            };
            let state = &mut *state;
            if let Some(index) = state.modules.iter().position(|m| m.name() == name) {
                let mut module = state.modules.remove(index);
                if let Some(views) = state.views.as_mut() {
                    module.retire(views);
                }
                drop(module);
            }
            publish_views(&shared, state);
        });
    }

    /// Takes or gives back view slot 1 (spec §5.9).
    pub fn set_slots(&mut self, slots: u32) {
        let shared = Arc::clone(&self.shared);
        run_on_render_thread("rheo_gpu_set_slots", move || {
            let Some(mut gpu) = Gpu::main() else { return };
            let Some(mut state) = shared.lock_render() else {
                return;
            };
            if let Some(views) = state.views.as_mut()
                && let Err(error) = views.set_slots(&mut gpu, slots)
            {
                godot_error!("Rheo: cannot change the view slots: {error}");
            }
            publish_views(&shared, &mut state);
        });
    }

    /// Sets one texel of a slot's row of the view-state texture (`gpu::view_slots`). It goes to
    /// the render thread with the next frame's job and is uploaded with that frame.
    pub fn set_view_texel(&mut self, slot: u32, column: u32, value: [f32; 4]) {
        // The newest value of a texel wins; a frame sends each texel once.
        match self
            .texels
            .iter_mut()
            .find(|(s, c, _)| *s == slot && *c == column)
        {
            Some(entry) => entry.2 = value,
            None => self.texels.push((slot, column, value)),
        }
    }

    /// Queues this frame's work. Main thread, from `RenderingServer.frame_pre_draw`.
    pub fn frame_pre_draw(&mut self) {
        self.frame += 1;
        let shared = Arc::clone(&self.shared);
        let serial = self.frame;
        let texels = std::mem::take(&mut self.texels);
        run_on_render_thread("rheo_gpu_frame", move || {
            render_frame(&shared, serial, &texels);
        });
    }

    /// The serial of the last frame queued.
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// What the render thread last reported.
    pub fn report(&self) -> Report {
        self.shared
            .report
            .lock()
            .map_or_else(|_| Report::default(), |report| report.clone())
    }

    /// Whether the kernels are built and the probe has run.
    pub fn ready(&self) -> bool {
        self.shared.report.lock().is_ok_and(|report| report.ready)
    }

    /// The serial of the last frame the render thread recorded, and the view slots in use.
    pub fn recorded(&self) -> (u64, u32) {
        self.shared
            .report
            .lock()
            .map_or((0, 0), |report| (report.frame, report.slots))
    }

    /// Says that the main thread's wrappers show the textures of the list of `generation`, so
    /// the textures that list replaced can be freed. The job runs on the render thread after the
    /// wrappers' own switch, which the engine queued there first.
    pub fn acknowledge_views(&mut self, generation: u64) {
        let shared = Arc::clone(&self.shared);
        run_on_render_thread("rheo_gpu_views_switched", move || {
            if let Some(mut state) = shared.lock_render()
                && let Some(views) = state.views.as_mut()
            {
                views.acknowledge(generation);
            }
        });
    }

    /// Takes the view textures, with their list's generation, if a RID changed since the last
    /// call.
    pub fn take_view_textures(&mut self) -> Option<(u64, Vec<ViewTexture>)> {
        self.shared
            .report
            .lock()
            .ok()
            .and_then(|mut report| report.view_textures.take())
    }

    /// Frees everything on the render thread, in the fixed order: the modules with their uniform
    /// sets and textures, the view slots, then the pipelines.
    pub fn shutdown(self) {
        let shared = self.shared;
        run_on_render_thread("rheo_gpu_shutdown", move || {
            // Also after a panic: the resources are still there to free.
            let state = shared
                .render
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            {
                let mut state = state;
                let RenderState {
                    modules,
                    views,
                    library,
                    ..
                } = std::mem::take(&mut *state);
                drop(modules);
                drop(views);
                drop(library);
            }
            shared.with_report(|r| *r = Report::default());
        });
    }
}

fn start_on_render_thread(shared: &Shared, sources: &KernelSources, forced_off: &[DataFormat]) {
    let Some(mut gpu) = Gpu::main() else {
        shared.with_report(|r| {
            r.failures
                .push("no main rendering device (headless, or the Compatibility renderer)".into());
        });
        return;
    };
    let Some(mut state) = shared.lock_render() else {
        return;
    };
    // Wall clock, for the log only: how long the load takes, never a budget figure (E11).
    let began = std::time::Instant::now();
    let mut failures = Vec::new();
    let formats = probe(&mut gpu, forced_off);
    for line in formats.report() {
        if line.starts_with("module ") || line.contains("32-bit twin") {
            godot_warn!("Rheo: {line}");
        }
    }
    match KernelLibrary::build(&mut gpu, sources) {
        Ok(library) => {
            for failure in library.failures() {
                godot_error!("Rheo: kernel {failure}");
                failures.push(failure.clone());
            }
            state.library = Some(library);
        }
        Err(error) => failures.push(error.to_string()),
    }
    match ViewSlots::new(&mut gpu) {
        Ok(views) => state.views = Some(views),
        Err(error) => failures.push(error.to_string()),
    }
    let ready = state.library.is_some() && state.views.is_some();
    let lines = formats.report();
    state.formats = Some(formats);
    publish_views(shared, &mut state);
    shared.with_report(|r| {
        r.ready = ready;
        r.failures = failures;
        r.formats = lines;
    });
    if ready {
        godot_print!(
            "Rheo: GPU driver ready: {} kernel pipelines built in {} ms",
            super::kernels::SPECS.len(),
            began.elapsed().as_millis()
        );
    }
}

/// Hands the view textures to the main thread if a RID changed.
fn publish_views(shared: &Shared, state: &mut RenderState) {
    if let Some(views) = state.views.as_mut() {
        let slots = views.slots();
        let changed = views.take_changed();
        shared.with_report(|r| {
            r.slots = slots;
            if changed.is_some() {
                r.view_textures = changed;
            }
        });
    }
}

fn render_frame(shared: &Shared, serial: u64, texels: &[(u32, u32, [f32; 4])]) {
    let Some(mut gpu) = Gpu::main() else { return };
    let Some(mut state) = shared.lock_render() else {
        return;
    };
    let state = &mut *state;
    let (Some(library), Some(views)) = (state.library.as_ref(), state.views.as_mut()) else {
        return;
    };
    timestamps::collect(&mut gpu);
    for (slot, column, value) in texels {
        views.set_texel(*slot, *column, *value);
    }
    state.passes.clear();
    let mut cpu_ms = Vec::with_capacity(state.modules.len());
    let mut failed = Vec::new();
    for (index, module) in state.modules.iter_mut().enumerate() {
        let began = std::time::Instant::now();
        let mut frame = Frame {
            gpu: &mut gpu,
            library,
            views: &mut *views,
            serial,
            records: &mut state.passes,
            module: module.name(),
            domain: 0,
            step: 0,
            group: PassGroup::Upload,
            timed: false,
        };
        let result = module.record(&mut frame);
        if frame.timed {
            frame.group(PassGroup::Timestamps);
            frame.note("timestamp pair");
            timestamps::end(frame.gpu, module.name());
        }
        cpu_ms.push((module.name(), began.elapsed().as_secs_f64() * 1000.0));
        if let Err(error) = result {
            failed.push((index, format!("{}: {error}", module.name())));
        }
    }
    // A module that cannot go on is turned off, once, and the game runs without it (spec §13).
    for (index, failure) in failed.iter().rev() {
        godot_error!("Rheo: module {failure}; it is off");
        let mut module = state.modules.remove(*index);
        module.retire(views);
    }
    if let Err(error) = views.flush(&mut gpu) {
        godot_error!("Rheo: cannot update the view state: {error}");
    }
    let passes = if state.passes.is_empty() {
        Vec::new()
    } else {
        state.passes.clone()
    };
    publish_views(shared, state);
    shared.with_report(|r| {
        r.frame = serial;
        r.passes = passes;
        r.cpu_ms = cpu_ms;
        r.failures
            .extend(failed.into_iter().map(|(_, failure)| failure));
    });
}

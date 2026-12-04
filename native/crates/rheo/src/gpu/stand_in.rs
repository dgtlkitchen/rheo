//! A stand-in field: one small window per view slot, built from the kernel library.
//!
//! The field module comes with WT-035. Until then nothing would record a pass, so the driver,
//! the pass order of spec §5.2, the view slots and the answer to "is work queued in
//! `frame_pre_draw` drawn in the same frame" could not be shown. This module is that proof, in
//! the way RQ-75's stand-in rule is for the physics adapter, with one difference: it is in the
//! default (debug) library only, behind the cargo feature `stand_in`, and never in a release
//! library. It is off until `RheoGpu.stand_in_start` switches it on. WT-035 replaces it.
//!
//! Each slot's window is 64² cells with ripples, a staggered velocity with red-black pressure,
//! and dye. A disturber circles in it, at a place and with a dye colour of the slot's own, so
//! two views show two different fields.
//!
//! It also shows how a module keeps a step cheap: every layer takes one pass per step (its
//! disturbers and its fade are gathered in that pass), passes are prepared once and looked up by
//! plain numbers, the buffers are uploaded once per frame, and the pressure sweeps read the cell
//! mask and visit only their own colour. A Low step is 21 kernel passes.

use std::sync::{Arc, Mutex};

use godot::builtin::Rid;
use godot::classes::rendering_device::DataFormat;

use super::GpuError;
use super::buffer::Buffer;
use super::device::Gpu;
use super::dispatch::{Edge, TileTable};
use super::driver::{Frame, MAX_STEPS_PER_FRAME, PassGroup, RenderModule, Setup};
use super::kernels::cache::PassCache;
use super::kernels::params::{
    AdvectParams, FadeParams, KernelParams, RelaxParams, RipplesParams, ShiftParams,
};
use super::kernels::{Kernel, precision};
use super::probe::{Layer, Module};
use super::texture::{PingPong, Texture, TextureDesc};
use super::view_slots::{COLUMN_WINDOW, GROUP_FIELD, MAX_SLOTS, ViewSlots};
use super::walls::Walls;

mod strokes;

use self::strokes::{Segments, disturber};

/// The module's name: its timestamp group and its name in the debug list.
pub const NAME: &str = "stand_in";

/// Cells per side of a stand-in window, unless another size is asked for.
pub const CELLS: u32 = 64;

/// The cell size written into the view state, in metres (the Low tier's, spec §5.4).
const CELL_SIZE: f32 = 0.25;

/// Red-black iterations per step (the Low tier's, spec §5.3).
const ITERATIONS: u32 = 8;

/// The global shader parameters the stand-in publishes: ripples and dye, one array each.
pub const RIPPLES_GLOBAL: &str = "rheo_stand_in_ripples";
/// See [`RIPPLES_GLOBAL`].
pub const DYE_GLOBAL: &str = "rheo_stand_in_dye";

/// Side of the stamp texture.
const STAMP_SIZE: u32 = 16;

/// What the main thread asks of the stand-in. Shared behind a lock.
#[derive(Clone, Debug, Default)]
pub struct Control {
    /// Steps still to run. A frame runs at most [`MAX_STEPS_PER_FRAME`]; the rest is carried.
    pub steps: u32,
    /// The share of the next step that has passed, for the readers' blend (§5.7).
    pub fraction: f32,
    /// Whole cells each slot's window moves with its next step.
    pub moves: [[i32; 2]; 2],
    /// Whether every frame stamps its serial into the stamp texture with a compute pass.
    pub stamp: bool,
    /// The stamp texture's RID, once it exists. Written by the render thread.
    pub stamp_rid: Option<Rid>,
    /// Steps run so far, per slot. Written by the render thread.
    pub steps_done: [u32; 2],
}

/// The kernel versions for the formats the probe chose.
#[derive(Clone, Copy)]
struct Versions {
    ripples: &'static str,
    advect: &'static str,
    project: &'static str,
}

/// The formats of a window's layers, as the probe chose them.
#[derive(Clone, Copy)]
struct Formats {
    ripples: DataFormat,
    velocity: DataFormat,
    pressure: DataFormat,
    divergence: DataFormat,
    dye: DataFormat,
    mask: DataFormat,
}

/// One slot's window.
struct Window {
    // Dropped first: the passes bind everything below.
    passes: PassCache,
    table: TileTable,
    /// What the disturber adds to the ripples, to the flow and to the dye.
    segments: [Buffer; 3],
    ripples: PingPong,
    velocity: [Texture; 2],
    pressure: PingPong,
    divergence: Texture,
    dye: PingPong,
    walls: Walls,
    ground: Texture,
}

impl Window {
    fn new(gpu: &mut Gpu, formats: &Formats, cells: u32) -> Result<Self, GpuError> {
        let plain = |format: DataFormat| TextureDesc::plain(format, cells, cells);
        let empty = Segments::default();
        let segments = |gpu: &mut _| {
            Buffer::storage(gpu, bytemuck::bytes_of(&empty), false, "stand_in:segments")
        };
        Ok(Self {
            passes: PassCache::default(),
            table: TileTable::single(gpu, cells, cells, Edge::Open, "stand_in:tiles")?,
            segments: [segments(gpu)?, segments(gpu)?, segments(gpu)?],
            ripples: PingPong::new(gpu, plain(formats.ripples), "stand_in:ripples")?,
            velocity: [
                Texture::new(gpu, plain(formats.velocity), "stand_in:velocity")?,
                Texture::new(gpu, plain(formats.velocity), "stand_in:velocity")?,
            ],
            pressure: PingPong::new(gpu, plain(formats.pressure), "stand_in:pressure")?,
            divergence: Texture::new(gpu, plain(formats.divergence), "stand_in:divergence")?,
            dye: PingPong::new(gpu, plain(formats.dye), "stand_in:dye")?,
            // No wall: the mask still marks the outside cells and the solved ones.
            walls: Walls::new(gpu, cells, cells, formats.mask, "stand_in:walls")?,
            ground: Texture::new(
                gpu,
                TextureDesc::input(DataFormat::R32_SFLOAT, cells, cells),
                "stand_in:ground",
            )?,
        })
    }
}

/// The stand-in field's render-thread half.
pub struct StandIn {
    control: Arc<Mutex<Control>>,
    windows: Vec<Window>,
    stamp: Option<(PassCache, TileTable, PingPong)>,
    arrays: [usize; 2],
    versions: Versions,
    formats: Option<Formats>,
    cells: u32,
}

impl StandIn {
    /// A stand-in that takes its orders from `control`, with windows of `cells` cells per side
    /// (16 to 1024).
    pub fn new(control: Arc<Mutex<Control>>, cells: u32) -> Self {
        Self {
            cells: cells.clamp(16, 1024),
            formats: None,
            control,
            windows: Vec::new(),
            stamp: None,
            arrays: [0; 2],
            versions: Versions {
                ripples: "half",
                advect: "velocity_half",
                project: "half",
            },
        }
    }

    /// Uploads a slot's disturber for this frame: one `buffer_update` per layer, once per frame
    /// and not per step (WT-031).
    fn upload(
        &mut self,
        frame: &mut Frame<'_>,
        slot: u32,
        steps_done: u32,
    ) -> Result<(), GpuError> {
        let Some(window) = self.windows.get_mut(usize::try_from(slot).unwrap_or(0)) else {
            return Ok(());
        };
        frame.begin_step(slot, 0);
        frame.note("buffer_update/segments");
        let strokes = disturber(slot, steps_done, self.cells);
        for (buffer, segments) in window.segments.iter().zip(strokes) {
            buffer.update(frame.gpu, bytemuck::bytes_of(&segments))?;
        }
        Ok(())
    }

    /// One step of one slot's window, in the order of spec §5.2: the shift and the ripples here,
    /// the rest in [`step_flow`](Self::step_flow).
    fn step(
        &mut self,
        frame: &mut Frame<'_>,
        slot: u32,
        step: u32,
        shift: [i32; 2],
    ) -> Result<(), GpuError> {
        let versions = self.versions;
        let Some(window) = self.windows.get_mut(usize::try_from(slot).unwrap_or(0)) else {
            return Ok(());
        };
        let Window {
            passes,
            table,
            segments,
            ..
        } = window;
        frame.begin_step(slot, step);

        // 2. Shift: folded into each layer's one pass below; only pressure is copied (TQ-31).
        // A window that moves sees other obstacles, so its cell mask is made again.
        frame.group(PassGroup::Shift);
        if shift != [0, 0] {
            window.walls.tiles_changed();
        }
        window.walls.refresh(frame, passes, table)?;
        if shift != [0, 0] {
            let push = ShiftParams {
                shift_x: shift[0],
                shift_y: shift[1],
                ..ShiftParams::default()
            };
            let rids = [window.pressure.front().rid(), window.pressure.back().rid()];
            passes.run(frame, table, Kernel::Shift, "r_full", &rids, push.bytes())?;
            window.pressure.swap();
        }

        // 3 and 4. Ripples: the wave step, with the disturbers gathered in the same pass.
        frame.group(PassGroup::Ripples);
        let push = RipplesParams {
            shift_x: shift[0],
            shift_y: shift[1],
            courant2: 0.2,
            damping: 0.985,
            sponge: 8,
            ..RipplesParams::default()
        };
        let rids = [
            segments[0].rid(),
            window.ripples.front().rid(),
            window.walls.mask(),
            window.ripples.back().rid(),
        ];
        passes.run(
            frame,
            table,
            Kernel::Ripples,
            versions.ripples,
            &rids,
            push.bytes(),
        )?;
        window.ripples.swap();

        self.step_flow(frame, slot, shift)
    }

    /// Passes 5 and 6 of a step: the velocity and the scalars.
    fn step_flow(
        &mut self,
        frame: &mut Frame<'_>,
        slot: u32,
        shift: [i32; 2],
    ) -> Result<(), GpuError> {
        let versions = self.versions;
        let Some(window) = self.windows.get_mut(usize::try_from(slot).unwrap_or(0)) else {
            return Ok(());
        };
        let Window {
            passes,
            table,
            segments,
            ..
        } = window;
        let mask = window.walls.mask();

        // 5. Velocity: advect (with the disturbers), divergence, pressure, projection. The dye
        // the downhill pull reads is still last step's, so it takes the shift too.
        frame.group(PassGroup::Velocity);
        let push = AdvectParams {
            shift_x: shift[0],
            shift_y: shift[1],
            dt_over_dx: 4.0 / 30.0,
            damping: 0.98,
            density_shift_x: shift[0],
            density_shift_y: shift[1],
            ..AdvectParams::default()
        };
        let (v0, v1) = (window.velocity[0].rid(), window.velocity[1].rid());
        let divergence = window.divergence.rid();
        let rids = [
            segments[1].rid(),
            v0,
            mask,
            window.ground.rid(),
            window.dye.front().rid(),
            v1,
        ];
        passes.run(
            frame,
            table,
            Kernel::Advect,
            versions.advect,
            &rids,
            push.bytes(),
        )?;
        passes.run(
            frame,
            table,
            Kernel::Divergence,
            "",
            &[v1, mask, divergence],
            &[],
        )?;
        let pressure = window.pressure.front().rid();
        let sweeps = [0, 1].map(|parity| RelaxParams {
            parity,
            omega: 1.6,
            ..RelaxParams::default()
        });
        for _ in 0..ITERATIONS {
            for push in &sweeps {
                let rids = [divergence, mask, pressure];
                passes.run(frame, table, Kernel::PressureRb, "", &rids, push.bytes())?;
            }
        }
        let rids = [v1, pressure, mask, v0];
        passes.run(frame, table, Kernel::Project, versions.project, &rids, &[])?;

        // 6. Scalars: the dye is carried, fed by the disturber and faded, in one pass.
        frame.group(PassGroup::Scalars);
        let fade = 1.02 / 255.0;
        let push = AdvectParams {
            shift_x: shift[0],
            shift_y: shift[1],
            dt_over_dx: 4.0 / 30.0,
            fade_factor: 1.0,
            fade_r: fade,
            fade_g: fade,
            fade_b: fade,
            fade_a: fade,
            ..AdvectParams::default()
        };
        let rids = [
            segments[2].rid(),
            window.dye.front().rid(),
            mask,
            v0,
            window.dye.back().rid(),
        ];
        passes.run(
            frame,
            table,
            Kernel::Advect,
            "scalar_rgba8",
            &rids,
            push.bytes(),
        )?;
        window.dye.swap();

        Ok(())
    }

    /// Pass 10 of a step: the current state into the slot's layers. Readers blend the last two
    /// steps, so a frame with more steps publishes only its last two.
    fn publish(&mut self, frame: &mut Frame<'_>, slot: u32) -> Result<(), GpuError> {
        let arrays = self.arrays;
        let Some(window) = self.windows.get(usize::try_from(slot).unwrap_or(0)) else {
            return Ok(());
        };
        frame.group(PassGroup::Publish);
        frame.note("texture_copy/ripples");
        frame.note("texture_copy/dye");
        frame.views.begin_publish(GROUP_FIELD, slot);
        frame
            .views
            .publish(frame.gpu, arrays[0], slot, window.ripples.front())?;
        frame
            .views
            .publish(frame.gpu, arrays[1], slot, window.dye.front())
    }

    /// Stamps the frame's serial into the stamp texture with a compute pass: `fade` with a factor
    /// of 0 and a negative amount stores the amount. Red is the serial's low byte, green the next.
    fn stamp(&mut self, frame: &mut Frame<'_>) -> Result<(), GpuError> {
        let Some((passes, table, stamp)) = self.stamp.as_mut() else {
            return Ok(());
        };
        let serial = frame.serial;
        let byte = |shift: u32| {
            let value = u8::try_from((serial >> shift) & 0xFF).unwrap_or(0);
            -f32::from(value) / 255.0
        };
        let push = FadeParams {
            factor: 0.0,
            amount_r: byte(0),
            amount_g: byte(8),
            amount_b: 0.0,
            amount_a: -1.0,
            ..FadeParams::default()
        };
        frame.begin_step(MAX_SLOTS, 0);
        frame.group(PassGroup::Publish);
        let rids = [stamp.back().rid(), stamp.front().rid()];
        passes.run(frame, table, Kernel::Fade, "rgba8", &rids, push.bytes())
    }
}

impl RenderModule for StandIn {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prepare(&mut self, setup: &mut Setup<'_>) -> Result<(), GpuError> {
        if !setup.formats.module_on(Module::Field) || !setup.formats.module_on(Module::Views) {
            return Err(GpuError::new(
                "a format the field needs is missing on this device (spec §13)",
            ));
        }
        let ripples = setup.formats.of(Layer::Ripples);
        let velocity = setup.formats.of(Layer::Velocity);
        let dye = setup.formats.of(Layer::Scalars);
        let (Some(ripples), Some(velocity), Some(dye)) = (ripples, velocity, dye) else {
            return Err(GpuError::new("the probe chose no format for a field layer"));
        };
        let half = |format| precision(format) == "half";
        self.versions = Versions {
            ripples: if half(ripples) { "half" } else { "full" },
            advect: if half(velocity) {
                "velocity_half"
            } else {
                "velocity_full"
            },
            project: if half(velocity) { "half" } else { "full" },
        };
        let layer = |layer: Layer| {
            setup
                .formats
                .of(layer)
                .ok_or_else(|| GpuError::new(format!("no format for {layer:?} on this device")))
        };
        let formats = Formats {
            ripples,
            velocity,
            pressure: layer(Layer::Pressure)?,
            divergence: layer(Layer::Divergence)?,
            dye,
            mask: layer(Layer::Mask)?,
        };
        self.formats = Some(formats);
        // Slot 0's window now; slot 1's when the slot is taken, and gone when it is given back.
        self.windows.clear();
        self.windows
            .push(Window::new(setup.gpu, &formats, self.cells)?);
        self.arrays = [
            setup.views.register(
                setup.gpu,
                RIPPLES_GLOBAL,
                GROUP_FIELD,
                ripples,
                self.cells,
                self.cells,
            )?,
            setup.views.register(
                setup.gpu,
                DYE_GLOBAL,
                GROUP_FIELD,
                dye,
                self.cells,
                self.cells,
            )?,
        ];
        let stamp = PingPong::new(
            setup.gpu,
            TextureDesc::plain(DataFormat::R8G8B8A8_UNORM, STAMP_SIZE, STAMP_SIZE),
            "stand_in:stamp",
        )?;
        let table = TileTable::single(
            setup.gpu,
            STAMP_SIZE,
            STAMP_SIZE,
            Edge::Open,
            "stand_in:tiles",
        )?;
        if let Ok(mut control) = self.control.lock() {
            control.stamp_rid = Some(stamp.front().rid());
        }
        self.stamp = Some((PassCache::default(), table, stamp));
        Ok(())
    }

    fn retire(&mut self, views: &mut ViewSlots) {
        views.unregister(RIPPLES_GLOBAL);
        views.unregister(DYE_GLOBAL);
    }

    fn record(&mut self, frame: &mut Frame<'_>) -> Result<(), GpuError> {
        // Take this frame's orders in one go: the main thread may ask for more at any moment.
        let (mut control, steps) = {
            let Ok(mut shared) = self.control.lock() else {
                return Err(GpuError::new(
                    "the stand-in field's control lock is poisoned",
                ));
            };
            let taken = shared.clone();
            let steps = taken.steps.min(MAX_STEPS_PER_FRAME);
            shared.steps -= steps;
            if steps > 0 {
                shared.moves = [[0; 2]; 2];
            }
            (taken, steps)
        };
        let slots = frame.views.slots();
        let live = usize::try_from(slots).unwrap_or(1);
        self.windows.truncate(live);
        while self.windows.len() < live {
            let formats = self
                .formats
                .ok_or_else(|| GpuError::new("the stand-in field was not prepared"))?;
            self.windows
                .push(Window::new(frame.gpu, &formats, self.cells)?);
        }
        let mut result = Ok(());
        // 1. Upload: once per frame, before the frame's steps.
        if steps > 0 {
            for slot in 0..slots {
                let index = usize::try_from(slot).unwrap_or(0);
                result = result.and_then(|()| self.upload(frame, slot, control.steps_done[index]));
            }
        }
        'steps: for step in 0..steps {
            if result.is_err() {
                break;
            }
            for slot in 0..slots {
                let index = usize::try_from(slot).unwrap_or(0);
                // A window moves with the first step of the frame only.
                let shift = if step == 0 {
                    control.moves[index]
                } else {
                    [0, 0]
                };
                result = self.step(frame, slot, step, shift);
                if result.is_ok() && step + 2 >= steps {
                    result = self.publish(frame, slot);
                }
                if result.is_err() {
                    break 'steps;
                }
                control.steps_done[index] += 1;
            }
        }
        if result.is_ok() && control.stamp {
            result = self.stamp(frame);
        }
        // Every frame, also one without a step: the window and the blend of each slot.
        let cells = f32::from(u16::try_from(self.cells).unwrap_or(0));
        for slot in 0..slots {
            frame
                .views
                .set_texel(slot, COLUMN_WINDOW, [0.0, 0.0, CELL_SIZE, cells]);
            frame.views.set_blend(GROUP_FIELD, slot, control.fraction);
        }
        if let Ok(mut shared) = self.control.lock() {
            shared.steps_done = control.steps_done;
        }
        result
    }
}

//! `RheoLensFlareEffect`: draws the sun's lens flare after the transparent pass, in linear colour
//! before tonemapping (WI-133, WX-40). Kernel: `addons/rheo/shaders/compute/lens_flare.glsl`.
//!
//! `RheoSky` makes it, puts it in the environment's compositor beside `RheoSkyEffect`, and hands
//! it the sun and the flare's values through a shared [`FlareLink`]; it never binds the effect.
//! Per view, one work group measures how much of the sun's disc is open sky and where its open
//! part lies, eased over frames in the view's own slot (`occlusion.rs`), then every pixel adds the
//! flare shaped by that. The pipelines are built on the render thread (WT-078).

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use godot::builtin::Rid;
use godot::classes::compositor_effect::EffectCallbackType;
use godot::classes::{
    CompositorEffect, ICompositorEffect, RenderData, RenderSceneBuffersRd, RenderingServer,
};
use godot::global::godot_error;
use godot::obj::{Base, Gd, Singleton};
use godot::prelude::{GodotClass, godot_api};

use super::occlusion::{VISIBLE_BYTES, ViewSlots};
use super::{FLARE_FLOATS, FlareFrame, ViewEase, may_show, params_bytes};
use crate::frozen::ADDON_FOLDER;
use crate::gpu::GpuError;
use crate::gpu::buffer::Buffer;
use crate::gpu::device::{Gpu, run_on_render_thread};
use crate::gpu::pipeline::{Bind, Pipeline, load_spirv, nearest_sampler, uniform_set};
use crate::gpu::resource::OwnedRid;
use crate::gpu::timestamps;
use crate::sky::effect::{Camera, PassState};

const STATE_READY: u8 = 1;
const STATE_FAILED: u8 = 2;

/// The kernel's work group edge (`RHEO_GROUP_SIZE`).
const GROUP: u32 = 8;

/// The kernel's path.
fn kernel_path() -> String {
    format!("res://{ADDON_FOLDER}/shaders/compute/lens_flare.glsl")
}

/// What the render thread holds. Fields are freed in this order (`gpu::resource`).
struct FlareDevice {
    sets: [Option<(Vec<Bind>, OwnedRid)>; 2],
    visibility: Pipeline,
    draw: Pipeline,
    params: Buffer,
    visible: Buffer,
    sampler: OwnedRid,
    slots: ViewSlots,
}

/// What `RheoSky` and the effect share: the flare of the current frame, and the device objects.
#[derive(Default)]
pub struct FlareLink {
    frame: Mutex<Option<FlareFrame>>,
    device: Mutex<Option<FlareDevice>>,
    state: AtomicU8,
}

impl FlareLink {
    /// Sets the flare the next frames draw; `None` draws none.
    pub fn set(&self, frame: Option<FlareFrame>) {
        *self.frame.lock().unwrap_or_else(PoisonError::into_inner) = frame;
    }

    /// Where the pass stands.
    pub fn state(&self) -> PassState {
        match self.state.load(Ordering::Acquire) {
            STATE_READY => PassState::Ready,
            STATE_FAILED => PassState::Failed,
            _ => PassState::Building,
        }
    }

    fn mark(&self, state: u8) {
        self.state.store(state, Ordering::Release);
    }

    fn frame(&self) -> Option<FlareFrame> {
        *self.frame.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The lens flare pass. Made by `RheoSky`; an effect made any other way draws nothing.
#[derive(GodotClass)]
#[class(tool, init, base = CompositorEffect)]
pub struct RheoLensFlareEffect {
    link: Arc<FlareLink>,
    base: Base<CompositorEffect>,
}

impl RheoLensFlareEffect {
    /// Makes the effect and starts building its pipelines. Main thread. `None` without a
    /// rendering device or when the kernel does not load.
    pub fn create(link: &Arc<FlareLink>) -> Option<Gd<Self>> {
        RenderingServer::singleton().get_rendering_device()?;
        let path = kernel_path();
        let spirv =
            load_spirv(&path, "visibility").and_then(|v| load_spirv(&path, "draw").map(|d| (v, d)));
        let (vis_spirv, draw_spirv) = match spirv {
            Ok(s) => s,
            Err(e) => {
                godot_error!("RheoLensFlareEffect: {e}");
                return None;
            }
        };
        let shared = Arc::clone(link);
        run_on_render_thread("rheo_lens_flare_build", move || {
            let built = Gpu::main()
                .ok_or_else(|| GpuError::new("no main device"))
                .and_then(|mut gpu| build(&mut gpu, &vis_spirv, &draw_spirv));
            match built {
                Ok(device) => {
                    *shared.device.lock().unwrap_or_else(PoisonError::into_inner) = Some(device);
                    shared.mark(STATE_READY);
                }
                Err(e) => {
                    godot_error!("RheoLensFlareEffect: {e}");
                    shared.mark(STATE_FAILED);
                }
            }
        });
        let link = Arc::clone(link);
        let mut effect = Gd::from_init_fn(|base| Self { link, base });
        effect.set_effect_callback_type(EffectCallbackType::POST_TRANSPARENT);
        effect.set_access_resolved_color(true);
        effect.set_access_resolved_depth(true);
        Some(effect)
    }

    fn draw(&mut self, render_data: &Gd<RenderData>) -> Result<(), GpuError> {
        if self.link.state() != PassState::Ready {
            return Ok(());
        }
        let Some(frame) = self.link.frame() else {
            return Ok(());
        };
        let Some(buffers) = render_data
            .get_render_scene_buffers()
            .and_then(|b| b.try_cast::<RenderSceneBuffersRd>().ok())
        else {
            return Ok(());
        };
        let Some(scene) = render_data.get_render_scene_data() else {
            return Ok(());
        };
        let size = buffers.get_internal_size();
        let (Ok(w), Ok(h)) = (u16::try_from(size.x), u16::try_from(size.y)) else {
            return Ok(());
        };
        if w == 0 || h == 0 {
            return Ok(());
        }
        let cam = Camera {
            transform: scene.get_cam_transform(),
            projection: scene.get_cam_projection(),
            size: [w, h],
        };
        if !may_show(&frame, &cam) {
            return Ok(());
        }
        let mut gpu = Gpu::main().ok_or_else(|| GpuError::new("no main device"))?;
        let mut guard = self
            .link
            .device
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(device) = guard.as_mut() else {
            return Ok(());
        };
        let id = buffers.instance_id().to_i64();
        // Stereo views share the first view's camera, each with its own easing slot.
        for view in 0..buffers.get_view_count() {
            let (slot, step) = device.slots.claim(
                (id, view),
                frame.tick,
                frame.dt,
                frame.settings.occlusion2[2],
            );
            device.params.update(
                &mut gpu,
                &params_bytes(&frame, &cam, ViewEase { slot, step }),
            )?;
            let color = buffers.get_color_layer(view);
            let depth = buffers.get_depth_layer(view);
            timestamps::begin(&mut gpu, "lens_flare");
            let drawn = draw_view(&mut gpu, device, color, depth, [w, h]);
            timestamps::end(&mut gpu, "lens_flare");
            drawn?;
        }
        Ok(())
    }
}

/// Measures the sun's visibility, then draws the flare into `color`.
fn draw_view(
    gpu: &mut Gpu,
    device: &mut FlareDevice,
    color: Rid,
    depth: Rid,
    size: [u16; 2],
) -> Result<(), GpuError> {
    let params = device.params.rid();
    let visible = device.visible.rid();
    let sampler = device.sampler.rid();
    let FlareDevice {
        sets,
        visibility,
        draw,
        ..
    } = device;
    let binds = [
        Bind::Storage(params),
        Bind::Sampled(depth),
        Bind::Storage(visible),
    ];
    let set = cached_set(gpu, &mut sets[0], visibility, sampler, &binds)?;
    run(gpu, visibility, set, [1, 1]);
    let binds = [
        Bind::Storage(params),
        Bind::Image(color),
        Bind::Storage(visible),
    ];
    let set = cached_set(gpu, &mut sets[1], draw, sampler, &binds)?;
    let groups = [
        u32::from(size[0]).div_ceil(GROUP),
        u32::from(size[1]).div_ceil(GROUP),
    ];
    run(gpu, draw, set, groups);
    Ok(())
}

/// A set, remade when any of its resources changed.
fn cached_set(
    gpu: &mut Gpu,
    entry: &mut Option<(Vec<Bind>, OwnedRid)>,
    pipeline: &Pipeline,
    sampler: Rid,
    binds: &[Bind],
) -> Result<Rid, GpuError> {
    if let Some((key, set)) = entry.as_ref()
        && key.as_slice() == binds
    {
        return Ok(set.rid());
    }
    *entry = None;
    let set = uniform_set(gpu, pipeline, sampler, binds)?;
    let rid = set.rid();
    *entry = Some((binds.to_vec(), set));
    Ok(rid)
}

fn run(gpu: &mut Gpu, pipeline: &Pipeline, set: Rid, groups: [u32; 2]) {
    let rd = gpu.rd();
    let list = rd.compute_list_begin();
    rd.compute_list_bind_compute_pipeline(list, pipeline.rid());
    rd.compute_list_bind_uniform_set(list, set, 0);
    rd.compute_list_dispatch(list, groups[0], groups[1], 1);
    rd.compute_list_end();
}

fn build(gpu: &mut Gpu, vis_spirv: &[u8], draw_spirv: &[u8]) -> Result<FlareDevice, GpuError> {
    let visibility = Pipeline::build(gpu, vis_spirv, "lens_flare visibility")?;
    let draw = Pipeline::build(gpu, draw_spirv, "lens_flare draw")?;
    let params = Buffer::storage(gpu, &[0; FLARE_FLOATS * 4], false, "lens_flare_params")?;
    let visible = Buffer::storage(gpu, &[0; VISIBLE_BYTES], false, "lens_flare_visible")?;
    let sampler = nearest_sampler(gpu)?;
    Ok(FlareDevice {
        sets: [None, None],
        visibility,
        draw,
        params,
        visible,
        sampler,
        slots: ViewSlots::default(),
    })
}

#[godot_api]
impl ICompositorEffect for RheoLensFlareEffect {
    fn render_callback(&mut self, _effect_callback_type: i32, render_data: Option<Gd<RenderData>>) {
        let Some(render_data) = render_data else {
            return;
        };
        // Render thread: only the device is touched here (RQ-81).
        if let Err(e) = self.draw(&render_data) {
            godot_error!("RheoLensFlareEffect: {e}");
            self.link.mark(STATE_FAILED);
        }
    }
}

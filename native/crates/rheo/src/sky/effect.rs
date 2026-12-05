//! `RheoSkyEffect`: Rheo's own fog and light shafts, drawn after the opaque geometry and the sky,
//! so shafts also brighten the sky around the sun (WI-131, WI-132; research 15 §7.3.7). The
//! kernel is `addons/rheo/shaders/compute/sky_fog.glsl`: a half-resolution shaft mask, three
//! radial blur passes towards the sun, and a full-resolution pass that adds the fog and the
//! shafts (`effect/passes.rs`).
//!
//! `RheoSky` makes the effect, puts it in the `WorldEnvironment`'s compositor and hands it the
//! fog of each sky step through a shared [`Link`]; it never binds the effect, which the render
//! thread may hold. The pipeline is built on the render thread when the effect is made, from
//! SPIR-V read on the main thread (WT-078). Godot's own fog is turned off while the pass runs,
//! or fog would be applied twice. Transparent surfaces do not get this fog.
//!
//! With MSAA the pass runs after the transparent pass instead (`follow_msaa`): Godot resolves the
//! multisampled colour again after the transparent pass, which would wipe a `POST_SKY` pass's
//! writes. Transparent surfaces then take the fog and shafts of what lies behind them.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use godot::builtin::{Projection, Transform3D, Vector3};
use godot::classes::compositor_effect::EffectCallbackType;
use godot::classes::{
    CompositorEffect, ICompositorEffect, RenderData, RenderSceneBuffersRd, RenderingServer,
};
use godot::global::godot_error;
use godot::obj::{Base, Gd, Singleton};
use godot::prelude::{GodotClass, godot_api};

use crate::frozen::ADDON_FOLDER;
use crate::gpu::GpuError;
use crate::gpu::device::{Gpu, run_on_render_thread};
use crate::gpu::pipeline::load_spirv;
use crate::gpu::timestamps;

mod passes;

use passes::{Device, Kernels, View};

/// The pass's fog and shafts for one sky step, in linear colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FogPass {
    /// Towards the sun.
    pub sun_direction: Vector3,
    /// How far the sun is up: 0 below the horizon, 1 a few degrees above it.
    pub sun_up: f32,
    /// The sunlight after the air.
    pub sun_color: Vector3,
    /// The fog's forward lobe towards the sun.
    pub sun_lobe: f32,
    /// The fog's own colour: the sky's at the horizon.
    pub fog_color: Vector3,
    /// The haze's density at the base height, per metre.
    pub haze_density: f32,
    /// How fast the haze thins with height, per metre.
    pub haze_falloff: f32,
    /// The ground mist's density at the base height, per metre.
    pub mist_density: f32,
    /// How fast the mist thins with height, per metre.
    pub mist_falloff: f32,
    /// The height both layers are measured from, metres.
    pub base_height: f32,
    /// The most the fog may cover, `0..=1`.
    pub max_cover: f32,
    /// The light the shafts add.
    pub shaft_strength: f32,
    /// Taps of each of the three blur passes; 0 turns the shafts off.
    pub shaft_steps: u8,
    /// How far towards the sun each texel's blur reaches, in screen heights.
    pub shaft_reach: f32,
}

/// The camera of one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The camera's place and axes in the world.
    pub transform: Transform3D,
    /// Godot's camera projection (`RenderSceneData.get_cam_projection`).
    pub projection: Projection,
    /// The colour buffer's size in pixels.
    pub size: [u16; 2],
}

const STATE_READY: u8 = 1;
const STATE_FAILED: u8 = 2;

/// Floats per parameter block: ten `vec4`s.
const PARAM_FLOATS: usize = 40;

/// The kernel's parameter block (`Params` in `sky_fog.glsl`), little-endian `std430`.
#[must_use]
pub fn params_bytes(fog: &FogPass, cam: &Camera) -> Vec<u8> {
    let basis = cam.transform.basis;
    let right = basis.col_a();
    let up = basis.col_b();
    let forward = -basis.col_c();
    let p = cam.projection.cols;
    let tan_x = if p[0].x == 0.0 { 1.0 } else { 1.0 / p[0].x };
    let tan_y = if p[1].y == 0.0 { 1.0 } else { 1.0 / p[1].y };
    let o = cam.transform.origin;
    let v = |a: Vector3, w: f32| [a.x, a.y, a.z, w];
    let blocks: [[f32; 4]; 10] = [
        v(o, tan_x),
        v(right, tan_y),
        v(up, 1.0 + p[2].z),
        v(forward, p[3].z),
        v(fog.sun_direction, fog.sun_up),
        v(fog.sun_color, fog.sun_lobe),
        v(fog.fog_color, fog.haze_density),
        [
            fog.mist_density,
            fog.mist_falloff,
            fog.haze_falloff,
            fog.base_height,
        ],
        [
            fog.shaft_strength,
            0.0,
            f32::from(fog.shaft_steps),
            fog.shaft_reach,
        ],
        [
            fog.max_cover,
            f32::from(cam.size[0]),
            f32::from(cam.size[1]),
            0.0,
        ],
    ];
    let mut bytes = Vec::with_capacity(PARAM_FLOATS * 4);
    for x in blocks.iter().flatten() {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    bytes
}

/// What `RheoSky` and the effect share: the fog of the current step, and the device objects.
#[derive(Default)]
pub struct Link {
    fog: Mutex<Option<FogPass>>,
    device: Mutex<Option<Device>>,
    state: AtomicU8,
}

/// Where the pass stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassState {
    /// The pipeline is still being built.
    Building,
    /// The pass draws.
    Ready,
    /// The pass failed and draws nothing: Godot's fog must take over.
    Failed,
}

impl Link {
    /// Sets the fog the next frames draw; `None` stops the pass.
    pub fn set(&self, fog: Option<FogPass>) {
        *self.fog.lock().unwrap_or_else(PoisonError::into_inner) = fog;
    }

    /// Moves the sun of the fog already set, every frame (WX-41); its other values stay.
    pub fn set_sun_direction(&self, direction: Vector3) {
        if let Some(fog) = self
            .fog
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            fog.sun_direction = direction;
        }
    }

    /// Where the pass stands. `RheoSky` drives Godot's fog until it is `Ready`.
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

    fn fog(&self) -> Option<FogPass> {
        *self.fog.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The kernel's path.
fn kernel_path() -> String {
    format!("res://{ADDON_FOLDER}/shaders/compute/sky_fog.glsl")
}

/// The fog and light-shaft pass. Made by `RheoSky`; an effect made any other way draws nothing.
#[derive(GodotClass)]
#[class(tool, init, base = CompositorEffect)]
pub struct RheoSkyEffect {
    link: Arc<Link>,
    base: Base<CompositorEffect>,
}

impl RheoSkyEffect {
    /// Makes the effect and starts building its pipeline. Main thread. `None` when the renderer
    /// has no rendering device (`--headless`, the Compatibility renderer) or the kernel does not
    /// load.
    pub fn create(link: &Arc<Link>) -> Option<Gd<Self>> {
        RenderingServer::singleton().get_rendering_device()?;
        let path = kernel_path();
        let load = || -> Result<Kernels, GpuError> {
            Ok(Kernels {
                mask: load_spirv(&path, "mask")?,
                blur: load_spirv(&path, "blur")?,
                composite: load_spirv(&path, "composite")?,
            })
        };
        let kernels = match load() {
            Ok(k) => k,
            Err(e) => {
                godot_error!("RheoSkyEffect: {e}");
                return None;
            }
        };
        let shared = Arc::clone(link);
        run_on_render_thread("rheo_sky_effect_build", move || {
            let built = Gpu::main()
                .ok_or_else(|| GpuError::new("no main device"))
                .and_then(|mut gpu| Device::build(&mut gpu, &kernels));
            match built {
                Ok(device) => {
                    *shared.device.lock().unwrap_or_else(PoisonError::into_inner) = Some(device);
                    shared.mark(STATE_READY);
                }
                Err(e) => {
                    godot_error!("RheoSkyEffect: {e}");
                    shared.mark(STATE_FAILED);
                }
            }
        });
        let link = Arc::clone(link);
        let mut effect = Gd::from_init_fn(|base| Self { link, base });
        effect.set_effect_callback_type(EffectCallbackType::POST_SKY);
        // With MSAA on, Godot resolves colour and depth before the callback, so the pass reads and
        // writes the resolved buffers that `get_color_layer` and `get_depth_layer` return.
        effect.set_access_resolved_color(true);
        effect.set_access_resolved_depth(true);
        Some(effect)
    }

    /// Runs the pass after the sky, or after the transparent pass when the viewport uses MSAA.
    /// Main thread.
    pub fn follow_msaa(effect: &mut Gd<Self>, msaa: bool) {
        let wanted = if msaa {
            EffectCallbackType::POST_TRANSPARENT
        } else {
            EffectCallbackType::POST_SKY
        };
        if effect.get_effect_callback_type() != wanted {
            effect.set_effect_callback_type(wanted);
        }
    }

    fn draw(&mut self, render_data: &Gd<RenderData>) -> Result<(), GpuError> {
        if self.link.state() != PassState::Ready {
            return Ok(());
        }
        let Some(fog) = self.link.fog() else {
            return Ok(());
        };
        let Some(mut buffers) = render_data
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
        let mut gpu = Gpu::main().ok_or_else(|| GpuError::new("no main device"))?;
        let cam = Camera {
            transform: scene.get_cam_transform(),
            projection: scene.get_cam_projection(),
            size: [w, h],
        };
        let mut guard = self
            .link
            .device
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(device) = guard.as_mut() else {
            return Ok(());
        };
        device.update_params(&mut gpu, &params_bytes(&fog, &cam))?;
        // Stereo views share the first view's camera: good enough for fog, not for shafts.
        for view in 0..buffers.get_view_count() {
            let frame = View {
                color: buffers.get_color_layer(view),
                depth: buffers.get_depth_layer(view),
                size: [u32::from(w), u32::from(h)],
                taps: fog.shaft_steps,
            };
            timestamps::begin(&mut gpu, "sky_fog");
            let drawn = device.draw(&mut gpu, &mut buffers, &frame);
            timestamps::end(&mut gpu, "sky_fog");
            drawn?;
        }
        Ok(())
    }
}

#[godot_api]
impl ICompositorEffect for RheoSkyEffect {
    fn render_callback(&mut self, _effect_callback_type: i32, render_data: Option<Gd<RenderData>>) {
        let Some(render_data) = render_data else {
            return;
        };
        // Render thread: only the device is touched here (RQ-81). A failure is marked in the link;
        // `RheoSky` sees it on the main thread and drives Godot's fog instead.
        if let Err(e) = self.draw(&render_data) {
            godot_error!("RheoSkyEffect: {e}");
            self.link.mark(STATE_FAILED);
        }
    }
}

#[cfg(test)]
mod tests {
    use godot::builtin::{Basis, Projection, Transform3D, Vector3};

    use super::{Camera, FogPass, PARAM_FLOATS, params_bytes};

    fn floats(bytes: &[u8]) -> Vec<f32> {
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect()
    }

    #[test]
    fn params_follow_the_kernel_layout() {
        let fog = FogPass {
            sun_direction: Vector3::UP,
            sun_up: 1.0,
            haze_density: 0.25,
            shaft_steps: 24,
            max_cover: 0.9,
            ..FogPass::default()
        };
        let cam = Camera {
            transform: Transform3D::new(Basis::IDENTITY, Vector3::new(1.0, 2.0, 3.0)),
            projection: Projection::create_perspective(90.0, 1.0, 0.1, 100.0, false),
            size: [320, 180],
        };
        let f = floats(&params_bytes(&fog, &cam));
        assert_eq!(f.len(), PARAM_FLOATS);
        assert_eq!(&f[0..3], &[1.0, 2.0, 3.0]);
        // A 90 degree field of view: the half-angle's tangent is 1.
        assert!((f[3] - 1.0).abs() < 1e-5);
        // The camera looks down −Z.
        assert_eq!(&f[12..15], &[0.0, 0.0, -1.0]);
        assert_eq!(&f[16..20], &[0.0, 1.0, 0.0, 1.0]);
        assert!((f[27] - 0.25).abs() < 1e-6);
        assert!((f[34] - 24.0).abs() < 1e-6);
        assert_eq!(&f[36..40], &[0.9, 320.0, 180.0, 0.0]);
    }

    #[test]
    fn reverse_z_depth_gives_the_distance() {
        // The kernel's forward_distance: t = B / ((1 + A) − 2·depth), where Godot's reverse-Z
        // depth is (1 − z_ndc) / 2.
        let p = Projection::create_perspective(70.0, 16.0 / 9.0, 0.05, 4000.0, false).cols;
        let (one_plus_a, b) = (1.0 + p[2].z, p[3].z);
        for t in [0.05_f32, 1.0, 10.0, 100.0, 1000.0] {
            let depth = (1.0 - (b / t - p[2].z)) / 2.0;
            let back = b / (one_plus_a - 2.0 * depth);
            assert!((back - t).abs() / t < 0.01, "{t} came back as {back}");
        }
    }
}

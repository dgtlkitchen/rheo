//! What `RheoSky` does every frame besides the step: the sun and moon move to the exact world
//! time (WX-41), the next step's sky view is built ahead, and the world time and the bodies
//! reach the view state the sky shader reads. Also starts the GPU frame driver for that.

use godot::classes::{Engine, RenderingServer};
use godot::obj::Singleton;
use rheo_sim::core::sky_time::sky_time;
use rheo_sim::core::world_time::WorldTime;
use rheo_sim::math::int::{bits_u64, floor_div};
use rheo_sim::units::WorldMs;

use super::RheoSky;
use crate::gpu::api::RheoGpu;
use crate::gpu::view_slots::{COLUMN_MOON, COLUMN_SUN, COLUMN_TIME};
use crate::sky::values::time_texel;
use crate::sky::{lights, sun_moon};

/// The w of the sun's and moon's view-state texels once written. Not 1: a global whose texture
/// is missing reads Godot's default white texture, 1 in every channel.
const BODY_WRITTEN: f32 = 2.0;

/// Starts Rheo's GPU frame driver in a running game, if a rendering device exists, so the view
/// state the sky reads (world time, the sun and moon, WX-41) is live. Never in the editor; a
/// driver already running is left as it is.
pub(super) fn start_gpu_driver() {
    if Engine::singleton().is_editor_hint()
        || RenderingServer::singleton()
            .get_rendering_device()
            .is_none()
    {
        return;
    }
    if let Some(mut gpu) = RheoGpu::singleton() {
        gpu.call("start", &[]);
    }
}

impl RheoSky {
    /// Moves the sun and moon to the exact world time, every frame (WX-41): the lights'
    /// directions, the discs the sky draws (view-state columns `COLUMN_SUN` and `COLUMN_MOON`,
    /// which refresh no radiance, E24), the lens flare and the light shafts. Colours, energies
    /// and the sky's colours stay with the step.
    pub(super) fn follow_time(&mut self) {
        if self.applied.is_none() {
            return;
        }
        let Ok(t) = WorldTime::normalised(self.day, WorldMs(self.time_of_day_ms)) else {
            return;
        };
        let Ok(sky) = sky_time(bits_u64(self.seed), t.day, t.time_of_day) else {
            return;
        };
        let sun_basis = sun_moon::light_basis(&sky.sun);
        let moon_basis = sun_moon::light_basis(&sky.moon);
        if let Some(l) = self.sun_light.as_mut() {
            lights::aim(l, sun_basis);
        }
        if let Some(l) = self.moon_light.as_mut() {
            lights::aim(l, moon_basis);
        }
        let sun = sun_moon::body_direction(&sky.sun);
        let moon = sun_moon::body_direction(&sky.moon);
        if let Ok(slot) = u32::try_from(self.view_slot)
            && let Some(mut gpu) = RheoGpu::singleton()
        {
            let mut gpu = gpu.bind_mut();
            gpu.set_view_texel(slot, COLUMN_SUN, [sun.x, sun.y, sun.z, BODY_WRITTEN]);
            gpu.set_view_texel(slot, COLUMN_MOON, [moon.x, moon.y, moon.z, BODY_WRITTEN]);
        }
        if let Some(f) = self.flare_sun.as_mut() {
            f.direction = sun;
        }
        self.link.set_sun_direction(sun);
        self.travel = Some((-sun_basis.col_c(), -moon_basis.col_c()));
    }

    /// Writes the world time to this sky's view slot (column `COLUMN_TIME`), so shaders can read
    /// it without `TIME` (spec E15). Does nothing while the GPU driver is not running.
    pub(super) fn publish_time(&self) {
        let Ok(slot) = u32::try_from(self.view_slot) else {
            return;
        };
        let Ok(t) = WorldTime::normalised(self.day, WorldMs(self.time_of_day_ms)) else {
            return;
        };
        if let Some(mut gpu) = RheoGpu::singleton() {
            gpu.bind_mut()
                .set_view_texel(slot, COLUMN_TIME, time_texel(t.day, t.time_of_day.0));
        }
    }

    /// Builds part of the next step's sky view each frame, spread over the frames until it is
    /// due at the speed time runs now, so a step costs a frame little when it arrives. Paused,
    /// it is spread over `PAUSED_FRAMES`.
    pub(super) fn prepare_next_step(&mut self) {
        const PAUSED_FRAMES: i64 = 30;
        let day_ms = WorldMs::DAY.0;
        let now = self
            .day
            .saturating_mul(day_ms)
            .saturating_add(self.time_of_day_ms);
        let advance = self
            .last_world_ms
            .map_or(0, |last| now.saturating_sub(last));
        self.last_world_ms = Some(now);
        let Some(a) = self.applied else {
            return;
        };
        let next_ms = a.step.saturating_add(1).saturating_mul(a.step_ms);
        let Ok(next) = WorldTime::normalised(a.day, WorldMs(next_ms)) else {
            return;
        };
        let Ok(sky) = sky_time(bits_u64(a.seed), next.day, next.time_of_day) else {
            return;
        };
        let due = a
            .day
            .saturating_mul(day_ms)
            .saturating_add(next_ms)
            .saturating_sub(now);
        let frames = if advance > 0 {
            floor_div(due.saturating_add(advance - 1), advance).unwrap_or(1)
        } else {
            PAUSED_FRAMES
        };
        self.physical
            .prepare(&sky, usize::try_from(frames.max(1)).unwrap_or(1));
    }
}

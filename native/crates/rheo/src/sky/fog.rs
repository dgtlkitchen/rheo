//! Height fog, haze and the sun lobe, per sky step (research 15 §3, §7.3.5).
//!
//! Rheo's own pass (`RheoSkyEffect`, WI-131, WI-132) draws the fog and light shafts when the
//! renderer has a rendering device; otherwise Rheo drives Godot's built-in fog. Both come from the
//! same environment state as the sky: sky-coloured distance haze (aerial perspective), a ground
//! mist at dawn, and a sun lobe strongest at golden hour. Thicker on dusty days (WI-130). It never
//! touches the tonemapper or exposure (WI-122).

use godot::builtin::{Color, Vector3};
use godot::classes::Environment;
use godot::obj::Gd;

use super::effect::FogPass;
use super::physical::V3;

/// Godot's fog values for one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogValues {
    /// The fog's colour (sRGB), from the physical sky just above the horizon.
    pub color: Color,
    /// Exponential distance density, per metre.
    pub density: f32,
    /// The sun lobe's strength.
    pub sun_scatter: f32,
    /// How much the fog takes the sky's own colour along the view.
    pub aerial_perspective: f32,
    /// How much the fog covers the sky.
    pub sky_affect: f32,
    /// The height below which the height fog thickens, metres.
    pub height: f32,
    /// The height fog's density.
    pub height_density: f32,
}

/// Linear to sRGB for one channel.
pub(super) fn to_srgb(x: f32) -> f32 {
    let x = x.max(0.0);
    if x <= 0.003_130_8 {
        12.92 * x
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

/// The fog for one step.
///
/// `horizon` is the physical sky's linear colour at the horizon, already scaled to the sky's
/// brightness; `aerosols` is `0..=1`; `golden` is 1 at golden hour and 0 at noon or night;
/// `mist` is 1 at dawn and 0 otherwise.
#[must_use]
pub fn values(horizon: V3, aerosols: f32, golden: f32, mist: f32) -> FogValues {
    let peak = horizon.max_component().max(1e-4);
    // Fog brightness follows the sky but stays under white, so AgX keeps its hue.
    let scale = (peak.min(0.8)) / peak;
    let c = horizon * scale;
    FogValues {
        color: Color::from_rgb(to_srgb(c.0), to_srgb(c.1), to_srgb(c.2)),
        density: 0.0015 + 0.004 * aerosols,
        sun_scatter: 0.08 + 0.4 * golden,
        aerial_perspective: 0.9,
        sky_affect: 0.0,
        height: 1.5,
        height_density: 0.02 + 0.25 * mist,
    }
}

/// Applies the fog to an environment and turns its fog on.
pub fn apply(env: &mut Gd<Environment>, v: &FogValues) {
    env.set_fog_enabled(true);
    env.set_fog_light_color(v.color);
    env.set_fog_light_energy(1.0);
    env.set_fog_density(v.density);
    env.set_fog_sun_scatter(v.sun_scatter);
    env.set_fog_aerial_perspective(v.aerial_perspective);
    env.set_fog_sky_affect(v.sky_affect);
    env.set_fog_height(v.height);
    env.set_fog_height_density(v.height_density);
}

/// sRGB to linear for one channel.
pub(super) fn to_linear(x: f32) -> f32 {
    let x = x.max(0.0);
    if x <= 0.040_45 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

/// What a step gives Rheo's fog pass, beside the fog's colour and density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassInputs {
    /// The physical sky's linear colour at the horizon, scaled to the sky's brightness.
    pub horizon: V3,
    /// The day's aerosols, `0..=1`.
    pub aerosols: f32,
    /// 1 at golden hour, 0 at noon or night.
    pub golden: f32,
    /// 1 at dawn, 0 otherwise.
    pub mist: f32,
    /// Towards the sun.
    pub sun_direction: Vector3,
    /// How far the sun is up, `0..=1`.
    pub sun_up: f32,
    /// The sun light's colour (sRGB) and energy.
    pub sun_light: (Color, f32),
    /// Taps of each of the shafts' three blur passes; 0 turns them off.
    pub shaft_steps: u8,
}

/// Rheo's fog pass for one step. The densities are per metre, measured from height 0.
#[must_use]
pub fn pass(i: &PassInputs) -> FogPass {
    let (color, energy) = i.sun_light;
    let sun = Vector3::new(to_linear(color.r), to_linear(color.g), to_linear(color.b)) * energy;
    FogPass {
        sun_direction: i.sun_direction,
        sun_up: i.sun_up,
        sun_color: sun,
        sun_lobe: 0.15 + 0.6 * i.golden,
        fog_color: Vector3::new(i.horizon.0, i.horizon.1, i.horizon.2),
        haze_density: 0.0012 + 0.004 * i.aerosols,
        haze_falloff: 0.004,
        mist_density: 0.004 + 0.12 * i.mist,
        mist_falloff: 0.35,
        base_height: 0.0,
        max_cover: 0.97,
        shaft_strength: 0.12 + (0.25 + 0.25 * i.aerosols) * i.golden,
        shaft_steps: i.shaft_steps,
        shaft_reach: 2.0,
    }
}

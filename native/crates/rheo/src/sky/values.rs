//! The values one sky step gives the lights, the sky material and the fog: pure functions of the
//! sky clock, the palette and the physical step, used by `RheoSky` (`node.rs`).

use godot::builtin::{Color, Transform3D, Vector3};
use godot::classes::sky::RadianceSize;
use rheo_sim::core::sky_time::{LookKey, SkyTime};

use super::ambient::Light;
use super::atmosphere::{Palette, Tint, q16};
use super::environment::{self, Step};
use super::fog;
use super::lights::LightValues;
use super::material::Uniforms;
use super::{stars, sun_moon};

pub(super) fn light_values(
    sky: &SkyTime,
    pal: &Palette,
    tint: Tint,
    step: Option<&Step>,
) -> (LightValues, LightValues) {
    let (sun_color, sun_strength) = step.map_or((pal.sun, 1.0), |s| {
        (
            environment::graded_light(s.sun_at_ground, pal.sun, pal.grade),
            environment::light_strength(s.sun_at_ground, environment::SUN_ILLUMINANCE),
        )
    });
    let sun = LightValues {
        transform: Transform3D::new(sun_moon::light_basis(&sky.sun), Vector3::ZERO),
        color: sun_color * tint.color,
        energy: pal.sun_energy
            * (0.35 + 0.65 * sun_strength)
            * sun_moon::horizon_fade(&sky.sun)
            * tint.value,
    };
    let moon = LightValues {
        transform: Transform3D::new(sun_moon::light_basis(&sky.moon), Vector3::ZERO),
        color: MOONLIGHT * tint.color,
        energy: pal.moon_energy
            * q16(sky.moon_lit.0).max(0.15)
            * sun_moon::horizon_fade(&sky.moon)
            * tint.value,
    };
    (sun, moon)
}

/// The colour of moonlight.
pub(super) const MOONLIGHT: Color = Color::from_rgb(0.72, 0.8, 1.0);

/// Inspector values that reach the shader.
pub(super) struct Extras {
    pub(super) sky_scale: f32,
    pub(super) city_glow: f32,
    pub(super) city_glow_color: Color,
    pub(super) airglow: f32,
    pub(super) serial: f32,
    pub(super) twinkle: f32,
    pub(super) view_slot: i32,
}

/// World time as the view-state texel: day, whole seconds of the day, milliseconds of that
/// second (an f32 cannot hold the milliseconds of a day exactly).
#[expect(
    clippy::cast_precision_loss,
    reason = "days are far below 2^24, seconds below 86400 and milliseconds below 1000: exact"
)]
pub(super) fn time_texel(day: i64, ms_of_day: i64) -> [f32; 4] {
    let seconds = ms_of_day.div_euclid(1000);
    let ms = ms_of_day.rem_euclid(1000);
    [day as f32, seconds as f32, ms as f32, 0.0]
}

/// A bump: 0 below `lo`, 1 at `peak`, 0 again above `hi`.
pub(super) fn bump(x: f32, lo: f32, peak: f32, hi: f32) -> f32 {
    if x <= lo || x >= hi {
        0.0
    } else if x < peak {
        (x - lo) / (peak - lo)
    } else {
        (hi - x) / (hi - peak)
    }
}

pub(super) fn uniforms(
    sky: &SkyTime,
    pal: &Palette,
    tint: Tint,
    step: Option<&Step>,
    extras: &Extras,
    sun: &LightValues,
) -> Uniforms {
    let e = sun_moon::elevation_rad(sky.sun.elevation).to_degrees();
    Uniforms {
        zenith: pal.zenith,
        horizon: pal.horizon,
        ground: pal.ground,
        glow: pal.glow,
        glow_strength: pal.glow_strength,
        sun_direction: sun_moon::body_direction(&sky.sun),
        sun_color: sun.color,
        moon_direction: sun_moon::body_direction(&sky.moon),
        moon_phase: q16(sky.moon_phase.0),
        star_rotation: stars::rotation_turns(sky),
        star_strength: stars::strength(sky, pal),
        tint,
        sky_view: step.map(|s| s.texture.clone()),
        sky_scale: extras.sky_scale / environment::VIEW_GAIN,
        grade: pal.grade,
        floor: pal.floor,
        night: 1.0 - q16(sky.daylight.0),
        moon_lit: q16(sky.moon_lit.0),
        belt: bump(e, -7.0, -2.0, 3.0),
        city_glow: extras.city_glow,
        city_glow_color: extras.city_glow_color,
        airglow: extras.airglow,
        serial: extras.serial,
        twinkle: extras.twinkle,
        view_slot: extras.view_slot,
    }
}

pub(super) fn fog_values(sky: &SkyTime, step: &Step, brightness: f32) -> fog::FogValues {
    let e = sun_moon::elevation_rad(sky.sun.elevation).to_degrees();
    let dawn = [sky.look_from, sky.look_to]
        .iter()
        .any(|l| l.key == LookKey::Dawn);
    fog::values(
        step.horizon * brightness,
        q16(sky.aerosols.0),
        bump(e, -4.0, 4.0, 18.0),
        if dawn { bump(e, -8.0, 2.0, 14.0) } else { 0.0 },
    )
}

pub(super) fn pass_inputs(
    sky: &SkyTime,
    step: &Step,
    brightness: f32,
    sun: &LightValues,
    shaft_steps: u8,
) -> fog::PassInputs {
    let e = sun_moon::elevation_rad(sky.sun.elevation).to_degrees();
    let dawn = [sky.look_from, sky.look_to]
        .iter()
        .any(|l| l.key == LookKey::Dawn);
    fog::PassInputs {
        horizon: step.horizon * brightness,
        aerosols: q16(sky.aerosols.0),
        golden: bump(e, -4.0, 4.0, 18.0),
        mist: if dawn { bump(e, -8.0, 2.0, 14.0) } else { 0.0 },
        sun_direction: sun_moon::body_direction(&sky.sun),
        sun_up: ((e + 2.0) / 6.0).clamp(0.0, 1.0),
        sun_light: (sun.color, sun.energy),
        shaft_steps,
    }
}

pub(super) fn shaft_steps(quality: i32) -> u8 {
    match quality {
        0 => 0,
        1 => 5,
        3 => 8,
        _ => 6,
    }
}

pub(super) fn radiance_size(index: i32) -> RadianceSize {
    match index {
        0 => RadianceSize::SIZE_32,
        1 => RadianceSize::SIZE_64,
        3 => RadianceSize::SIZE_256,
        4 => RadianceSize::SIZE_512,
        _ => RadianceSize::SIZE_128,
    }
}

pub(super) fn luminance(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

/// The light reaching the ground: the sun scaled so a clear noon is about 1, a little of the
/// moon, and the sky itself.
pub(super) fn light_level(
    pal: &Palette,
    sun: &LightValues,
    moon: &LightValues,
    tint: Tint,
) -> Light {
    let sun_part = luminance(sun.color) * sun.energy / 2.2;
    let moon_part = 0.3 * luminance(moon.color) * moon.energy;
    let sky_part = 0.15 * luminance(pal.zenith) * tint.value;
    let main = if sun.energy >= moon.energy { sun } else { moon };
    Light {
        level: sun_part + moon_part + sky_part,
        direction: main.direction(),
        radiance: main.color * main.energy,
    }
}

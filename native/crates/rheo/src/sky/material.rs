//! The sky `ShaderMaterial`: found on or added to the environment, and its uniforms.
//!
//! Every sky value is a uniform of this material, set only when a sky step changes: a changed
//! sky material uniform refreshes the sky's radiance, a changed global shader parameter never
//! does (E24, spec §6).

use godot::builtin::{Color, StringName, Variant, Vector3};
use godot::classes::environment::BgMode;
use godot::classes::sky::{ProcessMode, RadianceSize};
use godot::classes::{Environment, ImageTexture, Shader, ShaderMaterial, Sky};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewGd};
use godot::tools::try_load;

use super::atmosphere::Tint;

/// Rheo's sky shader.
pub const SHADER_PATH: &str = "res://addons/rheo/shaders/sky.gdshader";

/// Every uniform of `sky.gdshader` for one step.
#[derive(Clone, Debug, PartialEq)]
pub struct Uniforms {
    /// Sky colour straight up (sRGB).
    pub zenith: Color,
    /// Sky colour at the horizon.
    pub horizon: Color,
    /// Colour below the horizon.
    pub ground: Color,
    /// The sun's halo and horizon band.
    pub glow: Color,
    /// The glow's strength.
    pub glow_strength: f32,
    /// Towards the sun, as drawn.
    pub sun_direction: Vector3,
    /// The sun disc's colour.
    pub sun_color: Color,
    /// Towards the moon, as drawn.
    pub moon_direction: Vector3,
    /// Moon phase, `0..1`, full at 0.5.
    pub moon_phase: f32,
    /// The star field's rotation in turns.
    pub star_rotation: f32,
    /// The stars' brightness.
    pub star_strength: f32,
    /// The weather tint.
    pub tint: Tint,
    /// The physical sky view of this step (WX-37).
    pub sky_view: Option<Gd<ImageTexture>>,
    /// The physical sky's brightness scale (an art control, not exposure).
    pub sky_scale: f32,
    /// How far the authored gradient steers the physical sky's colour.
    pub grade: f32,
    /// How much of the authored gradient is added on top (the night's floor).
    pub floor: f32,
    /// 1 at night, 0 by day.
    pub night: f32,
    /// The lit part of the moon, `0..=1`.
    pub moon_lit: f32,
    /// The Belt of Venus above the antisolar horizon around sunset (WI-130).
    pub belt: f32,
    /// Its colour.
    pub belt_color: Color,
    /// The earth's shadow on the antisolar horizon at twilight.
    pub shadow_color: Color,
    /// How far the sky is split into a warm side towards the sun and a cool side away from it:
    /// 1 from sunset to the sun 6 degrees down, 0 by day and at night.
    pub twilight: f32,
    /// City skyglow at the horizon at night (WI-129).
    pub city_glow: f32,
    /// Its colour.
    pub city_glow_color: Color,
    /// Airglow at night (WI-129).
    pub airglow: f32,
    /// A counter that changes every step, so the radiance always refreshes (E24).
    pub serial: f32,
    /// Star twinkles per game minute; the phase comes from world time in `rheo_view_state`.
    pub twinkle: f32,
    /// The view slot whose world time the stars read (spec §5.9).
    pub view_slot: i32,
    /// The sun disc's angular radius, radians.
    pub sun_radius: f32,
    /// The moon disc's angular radius, radians.
    pub moon_radius: f32,
}

/// The sky material of `env`: Rheo's own if it is there; otherwise a new sky with Rheo's
/// shader is set on the environment and its background is switched to the sky. Returns `None`
/// when the shader cannot be loaded.
pub fn ensure(env: &mut Gd<Environment>) -> Option<Gd<ShaderMaterial>> {
    let existing = env
        .get_sky()
        .and_then(|sky| sky.get_material())
        .and_then(|m| m.try_cast::<ShaderMaterial>().ok())
        .filter(|m| m.get_shader().is_some_and(|s| s.get_path() == SHADER_PATH));
    if existing.is_some() {
        return existing;
    }
    let shader = try_load::<Shader>(SHADER_PATH).ok()?;
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(&shader);
    let mut sky = Sky::new_gd();
    sky.set_material(&material);
    env.set_sky(&sky);
    env.set_background(BgMode::SKY);
    Some(material)
}

/// The sky light's refresh (research 15 §7.3.3): incremental, one roughness layer per frame,
/// at `size` texels a face.
pub fn configure_radiance(env: &Gd<Environment>, size: RadianceSize) {
    if let Some(mut sky) = env.get_sky() {
        sky.set_process_mode(ProcessMode::INCREMENTAL);
        sky.set_radiance_size(size);
    }
}

fn set(m: &mut Gd<ShaderMaterial>, name: &str, value: &Variant) {
    m.set_shader_parameter(&StringName::from(name), value);
}

/// Every uniform [`apply`] sets; keep the two lists together.
const UNIFORMS: [&str; 32] = [
    "zenith_color",
    "horizon_color",
    "ground_color",
    "glow_color",
    "glow_strength",
    "sun_direction",
    "sun_color",
    "moon_direction",
    "moon_phase",
    "star_rotation",
    "star_strength",
    "tint_color",
    "tint_saturation",
    "tint_value",
    "sky_view",
    "sky_scale",
    "grade",
    "floor_amount",
    "night",
    "moon_lit",
    "belt",
    "belt_color",
    "shadow_color",
    "twilight",
    "city_glow",
    "city_glow_color",
    "airglow",
    "serial",
    "twinkle_rate",
    "view_slot",
    "sun_radius",
    "moon_radius",
];

/// Takes every uniform [`apply`] set off the material, back to the shader's defaults, so an
/// editor save keeps no per-step values in the scene. The next refresh sets them again.
pub fn clear(m: &mut Gd<ShaderMaterial>) {
    for name in UNIFORMS {
        set(m, name, &Variant::nil());
    }
}

/// Sets every uniform.
pub fn apply(m: &mut Gd<ShaderMaterial>, u: &Uniforms) {
    set(m, "zenith_color", &u.zenith.to_variant());
    set(m, "horizon_color", &u.horizon.to_variant());
    set(m, "ground_color", &u.ground.to_variant());
    set(m, "glow_color", &u.glow.to_variant());
    set(m, "glow_strength", &u.glow_strength.to_variant());
    set(m, "sun_direction", &u.sun_direction.to_variant());
    set(m, "sun_color", &u.sun_color.to_variant());
    set(m, "moon_direction", &u.moon_direction.to_variant());
    set(m, "moon_phase", &u.moon_phase.to_variant());
    set(m, "star_rotation", &u.star_rotation.to_variant());
    set(m, "star_strength", &u.star_strength.to_variant());
    set(m, "tint_color", &u.tint.color.to_variant());
    set(m, "tint_saturation", &u.tint.saturation.to_variant());
    set(m, "tint_value", &u.tint.value.to_variant());
    if let Some(t) = u.sky_view.as_ref() {
        set(m, "sky_view", &t.to_variant());
    }
    set(m, "sky_scale", &u.sky_scale.to_variant());
    set(m, "grade", &u.grade.to_variant());
    set(m, "floor_amount", &u.floor.to_variant());
    set(m, "night", &u.night.to_variant());
    set(m, "moon_lit", &u.moon_lit.to_variant());
    set(m, "belt", &u.belt.to_variant());
    set(m, "belt_color", &u.belt_color.to_variant());
    set(m, "shadow_color", &u.shadow_color.to_variant());
    set(m, "twilight", &u.twilight.to_variant());
    set(m, "city_glow", &u.city_glow.to_variant());
    set(m, "city_glow_color", &u.city_glow_color.to_variant());
    set(m, "airglow", &u.airglow.to_variant());
    set(m, "serial", &u.serial.to_variant());
    set(m, "twinkle_rate", &u.twinkle.to_variant());
    set(m, "view_slot", &u.view_slot.to_variant());
    set(m, "sun_radius", &u.sun_radius.to_variant());
    set(m, "moon_radius", &u.moon_radius.to_variant());
}

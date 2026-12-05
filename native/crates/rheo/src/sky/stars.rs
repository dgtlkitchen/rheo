//! The star field and the night look: the field's rotation from the sky clock (WI-112).
//!
//! The stars themselves are drawn by `sky.gdshader` from a fixed hash of the view direction,
//! so the field is the same on every machine and needs no texture.

use rheo_sim::core::sky_time::SkyTime;

use super::atmosphere::Palette;

/// The star field's rotation in turns, `0..1`.
#[must_use]
pub fn rotation_turns(sky: &SkyTime) -> f32 {
    f32::from(sky.star_rotation.0) / 65_536.0
}

/// How bright the stars are: the look's star strength, dimmed by moonlight.
#[must_use]
pub fn strength(sky: &SkyTime, palette: &Palette) -> f32 {
    let moon = super::atmosphere::q16(sky.moon_lit.0) * super::sun_moon::horizon_fade(&sky.moon);
    palette.stars * (1.0 - 0.45 * moon)
}

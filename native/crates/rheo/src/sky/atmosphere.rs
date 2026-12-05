//! Sky looks per key time and variant (WI-102), their blend, and the weather tint (WI-103).
//!
//! Colours are authored in sRGB (the sky shader's `source_color` uniforms convert them). The
//! plugin offers these values only; it never sets the tonemapper or exposure (WI-122). They are
//! tuned under `AgX`.

use godot::builtin::Color;
use rheo_sim::core::sky_time::{Look, LookKey, SkyTime};

/// One authored look: the sky's colours and the light it gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Straight up.
    pub zenith: Color,
    /// At the horizon.
    pub horizon: Color,
    /// Below the horizon.
    pub ground: Color,
    /// The halo around the sun and the bright band of the horizon under it.
    pub glow: Color,
    /// How strong the glow is.
    pub glow_strength: f32,
    /// The colour of the sun's disc and its light.
    pub sun: Color,
    /// The sun light's energy when the sun is up.
    pub sun_energy: f32,
    /// The moon light's energy for a full moon.
    pub moon_energy: f32,
    /// How bright the stars are, `0..=1`.
    pub stars: f32,
    /// How much of the physical sky's colour the authored gradient replaces, keeping the
    /// physical brightness (WX-37): 0 is fully physical, 1 fully authored colour.
    pub grade: f32,
    /// How much of the authored gradient is added on top of the physical sky: the night's floor
    /// of light that a physical moonlit sky lacks under `AgX`.
    pub floor: f32,
}

const fn rgb(hex: u32) -> Color {
    // The bytes of a 0xRRGGBB literal; `to_be_bytes` keeps this free of casts.
    let [_, r, g, b] = hex.to_be_bytes();
    Color::from_rgba8(r, g, b, 255)
}

const fn look(
    zenith: u32,
    horizon: u32,
    ground: u32,
    glow: u32,
    glow_strength: f32,
    sun: u32,
    (sun_energy, moon_energy, stars): (f32, f32, f32),
) -> Palette {
    Palette {
        zenith: rgb(zenith),
        horizon: rgb(horizon),
        ground: rgb(ground),
        glow: rgb(glow),
        glow_strength,
        sun: rgb(sun),
        sun_energy,
        moon_energy,
        stars,
        grade: 0.0,
        floor: 0.0,
    }
}

/// The grade and floor of each key time: how far the authored look steers the physical sky.
fn grade(key: LookKey) -> (f32, f32) {
    match key {
        LookKey::Dawn => (0.4, 0.0),
        LookKey::Day => (0.25, 0.0),
        LookKey::Dusk => (0.5, 0.0),
        LookKey::Night => (0.75, 1.0),
    }
}

/// Dawn: cool blue above, peach and rose at the horizon.
#[rustfmt::skip]
const DAWN: [Palette; 4] = [
    look(0x3a_5c_b8_u32, 0xff_b4_88_u32, 0x5a_52_60_u32, 0xff_a0_70_u32, 1.2, 0xff_c8_90_u32, (1.4, 0.0, 0.0)),
    look(0x4a_5c_b0_u32, 0xff_a8_b8_u32, 0x5c_54_64_u32, 0xff_90_a8_u32, 1.1, 0xff_c8_b8_u32, (1.4, 0.0, 0.0)),
    look(0x2e_62_b0_u32, 0xff_d0_8a_u32, 0x54_56_5a_u32, 0xff_c0_60_u32, 1.2, 0xff_d8_90_u32, (1.5, 0.0, 0.0)),
    look(0x50_60_a8_u32, 0xf0_90_7e_u32, 0x5a_50_62_u32, 0xff_78_60_u32, 1.3, 0xff_b8_90_u32, (1.3, 0.0, 0.0)),
];

/// Day: clear blues from deep to pale.
#[rustfmt::skip]
const DAY: [Palette; 4] = [
    look(0x16_58_d4_u32, 0x7c_bc_f2_u32, 0x6a_6e_70_u32, 0xff_e8_c0_u32, 0.45, 0xff_f0_dc_u32, (2.2, 0.0, 0.0)),
    look(0x12_4c_c4_u32, 0x88_c4_ee_u32, 0x6c_6e_6c_u32, 0xff_e4_c0_u32, 0.4, 0xff_ec_d4_u32, (2.2, 0.0, 0.0)),
    look(0x1e_6a_e4_u32, 0x70_b8_f6_u32, 0x68_6e_74_u32, 0xff_ee_d8_u32, 0.5, 0xff_f4_e4_u32, (2.3, 0.0, 0.0)),
    look(0x10_48_bc_u32, 0x84_c0_e8_u32, 0x6e_6e_6a_u32, 0xff_e0_b4_u32, 0.45, 0xff_e8_cc_u32, (2.1, 0.0, 0.0)),
];

/// Dusk: the seeded sunsets. Amber, crimson, violet and lemon.
#[rustfmt::skip]
const DUSK: [Palette; 4] = [
    look(0x2a_3a_8a_u32, 0xff_80_30_u32, 0x4a_3a_38_u32, 0xff_90_20_u32, 1.6, 0xff_9a_48_u32, (1.5, 0.0, 0.0)),
    look(0x30_1e_6a_u32, 0xff_4a_30_u32, 0x4a_30_38_u32, 0xff_50_20_u32, 1.7, 0xff_70_40_u32, (1.4, 0.0, 0.0)),
    look(0x24_28_7a_u32, 0xf0_60_a8_u32, 0x40_34_4c_u32, 0xff_70_90_u32, 1.5, 0xff_90_78_u32, (1.3, 0.0, 0.0)),
    look(0x2c_54_98_u32, 0xff_c8_50_u32, 0x4c_48_40_u32, 0xff_d0_60_u32, 1.5, 0xff_c8_68_u32, (1.5, 0.0, 0.0)),
];

/// Night: deep blues and violets, stars out.
#[rustfmt::skip]
const NIGHT: [Palette; 4] = [
    look(0x06_0a_1c_u32, 0x1a_24_44_u32, 0x0a_0c_12_u32, 0x30_40_6a_u32, 0.2, 0xb8_c8_ff_u32, (0.0, 0.35, 1.0)),
    look(0x0a_08_20_u32, 0x24_1e_48_u32, 0x0c_0a_14_u32, 0x40_38_78_u32, 0.2, 0xc0_b8_ff_u32, (0.0, 0.32, 1.0)),
    look(0x04_0c_18_u32, 0x14_28_3c_u32, 0x08_0c_10_u32, 0x24_48_6a_u32, 0.2, 0xa8_d0_ff_u32, (0.0, 0.38, 0.9)),
    look(0x08_0a_14_u32, 0x20_24_38_u32, 0x0a_0a_10_u32, 0x34_3c_5c_u32, 0.2, 0xc8_cc_f0_u32, (0.0, 0.3, 0.8)),
];

/// The most a day's shade moves a variant towards the next one.
const SHADE_REACH: f32 = 0.4;

fn table(key: LookKey) -> &'static [Palette; 4] {
    match key {
        LookKey::Dawn => &DAWN,
        LookKey::Day => &DAY,
        LookKey::Dusk => &DUSK,
        LookKey::Night => &NIGHT,
    }
}

/// A Q16 fraction as a float.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "Q16 fractions are at most 65536, exact in f32"
)]
pub fn q16(x: i32) -> f32 {
    x as f32 / 65_536.0
}

/// The palette of one key time for one day: its variant, moved towards the next variant by the
/// day's shade.
#[must_use]
pub fn palette(look: Look) -> Palette {
    let looks = table(look.key);
    let index = usize::from(look.variant) % looks.len();
    let first = looks.get(index).copied().unwrap_or(looks[0]);
    let next = looks
        .get((index + 1) % looks.len())
        .copied()
        .unwrap_or(first);
    let mut out = mix(&first, &next, q16(look.shade.0) * SHADE_REACH);
    (out.grade, out.floor) = grade(look.key);
    out
}

/// The blended palette at one moment.
#[must_use]
pub fn blended(sky: &SkyTime) -> Palette {
    mix(
        &palette(sky.look_from),
        &palette(sky.look_to),
        smooth(q16(sky.look_blend.0)),
    )
}

/// The blend between two palettes.
#[must_use]
pub fn mix(a: &Palette, b: &Palette, t: f32) -> Palette {
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Palette {
        zenith: lerp_color(a.zenith, b.zenith, t),
        horizon: lerp_color(a.horizon, b.horizon, t),
        ground: lerp_color(a.ground, b.ground, t),
        glow: lerp_color(a.glow, b.glow, t),
        glow_strength: lerp(a.glow_strength, b.glow_strength),
        sun: lerp_color(a.sun, b.sun, t),
        sun_energy: lerp(a.sun_energy, b.sun_energy),
        moon_energy: lerp(a.moon_energy, b.moon_energy),
        stars: lerp(a.stars, b.stars),
        grade: lerp(a.grade, b.grade),
        floor: lerp(a.floor, b.floor),
    }
}

/// A component-wise colour blend in pure Rust (`Color::lerp` calls the engine).
#[must_use]
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The weather tint (WI-103): weather changes the time-of-day look, it does not replace it.
/// Neutral by default; stage 2 sets it per preset (WT-011).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    /// A colour multiplier.
    pub color: Color,
    /// Saturation, 1 = unchanged, 0 = grey.
    pub saturation: f32,
    /// Brightness, 1 = unchanged.
    pub value: f32,
}

impl Default for Tint {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            saturation: 1.0,
            value: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DAWN, DAY, DUSK, NIGHT, palette};
    use rheo_sim::core::sky_time::{Look, LookKey};
    use rheo_sim::units::Q16;

    #[test]
    fn every_variant_differs_and_shade_moves_it() {
        for t in [&DAWN, &DAY, &DUSK, &NIGHT] {
            for (i, a) in t.iter().enumerate() {
                for b in t.iter().skip(i + 1) {
                    assert_ne!(a, b);
                }
            }
        }
        let at = |shade| {
            palette(Look {
                key: LookKey::Dusk,
                variant: 1,
                shade: Q16(shade),
            })
        };
        assert_eq!(at(0).zenith, DUSK[1].zenith);
        assert!((at(0).grade - 0.5).abs() < 1e-6);
        assert_ne!(at(0), at(65_536));
    }
}

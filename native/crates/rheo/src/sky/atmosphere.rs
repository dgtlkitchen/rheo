//! Sky looks per key time and variant (WI-102), their blend, and the weather tint (WI-103).
//!
//! Colours are authored in sRGB (the sky shader's `source_color` uniforms convert them). The
//! plugin offers these values only; it never sets the tonemapper or exposure (WI-122). They are
//! tuned under `AgX`.

use std::f32::consts::{PI, TAU};

use godot::builtin::Color;
use rheo_sim::core::sky_time::{Look, LookKey, SkyTime};

use super::fog::{to_linear, to_srgb};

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
    look(0x2a_3a_8a_u32, 0xff_80_30_u32, 0x3a_38_4a_u32, 0xff_90_20_u32, 1.6, 0xff_9a_48_u32, (1.5, 0.0, 0.0)),
    look(0x30_1e_6a_u32, 0xff_4a_30_u32, 0x3c_30_48_u32, 0xff_50_20_u32, 1.7, 0xff_70_40_u32, (1.4, 0.0, 0.0)),
    look(0x24_28_7a_u32, 0xf0_60_a8_u32, 0x38_32_4c_u32, 0xff_70_90_u32, 1.5, 0xff_90_78_u32, (1.3, 0.0, 0.0)),
    look(0x2c_54_98_u32, 0xff_c8_50_u32, 0x40_42_52_u32, 0xff_d0_60_u32, 1.5, 0xff_c8_68_u32, (1.5, 0.0, 0.0)),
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
///
/// Twilight into night blends in Oklch around the warm side of the hue circle ([`mix_hue`]): an
/// orange horizon passes through rose and violet into the night's blue instead of through brown.
/// Day into twilight keeps the plain blend, so golden hour stays as authored.
#[must_use]
pub fn blended(sky: &SkyTime) -> Palette {
    let (from, to) = (palette(sky.look_from), palette(sky.look_to));
    let t = smooth(q16(sky.look_blend.0));
    if (sky.look_from.key == LookKey::Night) == (sky.look_to.key == LookKey::Night) {
        return mix(&from, &to, t);
    }
    mix_with(&from, &to, t, mix_hue)
}

/// The blend between two palettes.
#[must_use]
pub fn mix(a: &Palette, b: &Palette, t: f32) -> Palette {
    mix_with(a, b, t, lerp_color)
}

/// The blend between two palettes, colours blended by `blend`.
fn mix_with(a: &Palette, b: &Palette, t: f32, blend: fn(Color, Color, f32) -> Color) -> Palette {
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Palette {
        zenith: blend(a.zenith, b.zenith, t),
        horizon: blend(a.horizon, b.horizon, t),
        ground: blend(a.ground, b.ground, t),
        glow: blend(a.glow, b.glow, t),
        glow_strength: lerp(a.glow_strength, b.glow_strength),
        sun: blend(a.sun, b.sun, t),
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

/// A colour in Oklab (Ottosson 2020): perceptual lightness `l` and two opponent axes, `a` from
/// green to red and `b` from blue to yellow. Its polar form, Oklch, has chroma and hue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lab {
    /// Lightness, 0 black to 1 white.
    pub l: f32,
    /// Green (negative) to red (positive).
    pub a: f32,
    /// Blue (negative) to yellow (positive).
    pub b: f32,
}

impl Lab {
    /// Chroma: how colourful.
    #[must_use]
    pub fn chroma(self) -> f32 {
        self.a.hypot(self.b)
    }

    /// Hue in radians, `-PI..=PI`: red near 0.5, yellow near 1.9, green near 2.5, blue near
    /// -1.7 (4.6) and magenta near -0.6.
    #[must_use]
    pub fn hue(self) -> f32 {
        self.b.atan2(self.a)
    }

    /// The colour with lightness `l`, chroma `c` and hue `h` (radians).
    #[must_use]
    pub fn lch(l: f32, c: f32, h: f32) -> Self {
        Self {
            l,
            a: c * h.cos(),
            b: c * h.sin(),
        }
    }
}

/// An sRGB colour in Oklab, from the published matrices (linear sRGB to cone response, a cube
/// root, then to Lab).
#[must_use]
pub fn oklab(c: Color) -> Lab {
    let (red, green, blue) = (to_linear(c.r), to_linear(c.g), to_linear(c.b));
    let long = (0.412_221_47 * red + 0.536_332_54 * green + 0.051_445_99 * blue).cbrt();
    let medium = (0.211_903_5 * red + 0.680_699_5 * green + 0.107_396_96 * blue).cbrt();
    let short = (0.088_302_46 * red + 0.281_718_85 * green + 0.629_978_7 * blue).cbrt();
    Lab {
        l: 0.210_454_26 * long + 0.793_617_8 * medium - 0.004_072_047 * short,
        a: 1.977_998_5 * long - 2.428_592_2 * medium + 0.450_593_7 * short,
        b: 0.025_904_037 * long + 0.782_771_77 * medium - 0.808_675_77 * short,
    }
}

/// An Oklab colour back in sRGB, each channel clipped to `0..=1`.
#[must_use]
pub fn from_oklab(c: Lab) -> Color {
    let long = (c.l + 0.396_337_78 * c.a + 0.215_803_76 * c.b).powi(3);
    let medium = (c.l - 0.105_561_35 * c.a - 0.063_854_17 * c.b).powi(3);
    let short = (c.l - 0.089_484_18 * c.a - 1.291_485_5 * c.b).powi(3);
    let channel = |x: f32| to_srgb(x).clamp(0.0, 1.0);
    Color::from_rgb(
        channel(4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short),
        channel(-1.268_438 * long + 2.609_757_4 * medium - 0.341_319_38 * short),
        channel(-0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short),
    )
}

/// The hue a sky blend never passes through: yellow-green, where warm light meeting the cool
/// sky turns olive and, darkened, brown (about 140 degrees in Oklch).
const AVOID_HUE: f32 = 2.44;
/// Below this chroma a colour is grey: its hue does not count.
const GREY: f32 = 0.02;

/// The hue `t` of the way from `from` to `to` (radians), the short way round unless that
/// crosses [`AVOID_HUE`]; then the long way, through red and magenta.
#[must_use]
pub fn hue_path(from: f32, to: f32, t: f32) -> f32 {
    let mut d = (to - from + PI).rem_euclid(TAU) - PI;
    let to_avoid = (AVOID_HUE - from).rem_euclid(TAU);
    if (d > 0.0 && to_avoid < d) || (d < 0.0 && TAU - to_avoid < -d) {
        d -= TAU.copysign(d);
    }
    from + d * t
}

/// A colour blend in Oklch: lightness and chroma blend straight, the hue goes round the hue
/// circle by [`hue_path`]. An orange sunset horizon going to a navy night passes through rose
/// and violet; a plain blend of the two would pass through brown.
#[must_use]
pub fn mix_hue(from: Color, to: Color, t: f32) -> Color {
    let (p, q) = (oklab(from), oklab(to));
    let (cp, cq) = (p.chroma(), q.chroma());
    let hp = if cp < GREY { q.hue() } else { p.hue() };
    let hq = if cq < GREY { hp } else { q.hue() };
    from_oklab(Lab::lch(
        p.l + (q.l - p.l) * t,
        cp + (cq - cp) * t,
        hue_path(hp, hq, t),
    ))
}

/// The earth's shadow above the horizon away from the sun at twilight: the zenith's blue,
/// greyed and a little lighter.
#[must_use]
pub fn earth_shadow(p: &Palette) -> Color {
    let (z, h) = (oklab(p.zenith), oklab(p.horizon));
    from_oklab(Lab {
        l: z.l + (h.l - z.l) * 0.35,
        a: z.a * 0.6,
        b: z.b * 0.6,
    })
}

/// Rose, the Belt of Venus's hue (radians).
const ROSE: f32 = 0.2;

/// The Belt of Venus: the pink band above the earth's shadow, a rose leaning a little towards
/// the sunset's own glow.
#[must_use]
pub fn belt_color(p: &Palette) -> Color {
    let g = oklab(p.glow);
    let hue = if g.chroma() < GREY {
        ROSE
    } else {
        hue_path(ROSE, g.hue(), 0.3)
    };
    let l = oklab(p.horizon).l.clamp(0.7, 0.82);
    from_oklab(Lab::lch(l, 0.09, hue))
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
    use super::{
        AVOID_HUE, DAWN, DAY, DUSK, NIGHT, belt_color, earth_shadow, hue_path, mix_hue, oklab,
        palette, rgb,
    };
    use rheo_sim::core::sky_time::{Look, LookKey};
    use rheo_sim::units::Q16;

    #[test]
    fn oklab_round_trips_and_knows_its_hues() {
        for hex in [
            0xff_80_30_u32,
            0x1a_24_44,
            0x7c_bc_f2,
            0x00_00_00,
            0xff_ff_ff,
            0x40_34_4c,
        ] {
            let c = rgb(hex);
            let back = super::from_oklab(oklab(c));
            for (x, y) in [(c.r, back.r), (c.g, back.g), (c.b, back.b)] {
                assert!((x - y).abs() < 2e-3, "{hex:06x}: {c:?} -> {back:?}");
            }
        }
        assert!((oklab(rgb(0xff_ff_ff)).l - 1.0).abs() < 1e-3);
        assert!(oklab(rgb(0xff_ff_ff)).chroma() < 1e-3);
        // Orange is warm (between red and yellow), navy blue, green near the avoided hue.
        let orange = oklab(rgb(0xff_80_30)).hue().to_degrees();
        assert!((40.0..70.0).contains(&orange), "{orange}");
        let navy = oklab(rgb(0x1a_24_44)).hue().to_degrees();
        assert!((-110.0..-80.0).contains(&navy), "{navy}");
        let green = oklab(rgb(0x30_c0_30)).hue();
        assert!((green - AVOID_HUE).abs() < 0.2, "{green}");
    }

    #[test]
    fn the_hue_path_goes_round_the_warm_side() {
        let deg = f32::to_radians;
        // Orange to blue: the short way already runs through red and magenta.
        let mid = hue_path(deg(55.0), deg(-96.0), 0.5).to_degrees();
        assert!((mid + 20.5).abs() < 0.1, "{mid}");
        // Lemon to blue is nearly opposite: the short way would cross green; it goes through red.
        let mid = hue_path(deg(85.0), deg(-96.0), 0.5).to_degrees();
        assert!((mid + 5.5).abs() < 0.1, "{mid}");
        // Blue to cyan is short and far from green: straight.
        let mid = hue_path(deg(-96.0), deg(-150.0), 0.5).to_degrees();
        assert!((mid + 123.0).abs() < 0.1, "{mid}");
        assert!((hue_path(1.0, 2.0, 0.0) - 1.0).abs() < 1e-6);
    }

    /// Every twilight variant blended into every night variant: no step of the way is olive or
    /// brown (yellow-green at any lightness, or a dark orange), and lightness falls steadily.
    #[test]
    fn twilight_into_night_never_turns_brown() {
        for twilight in DUSK.iter().chain(DAWN.iter()) {
            for night in &NIGHT {
                for (a, b) in [
                    (twilight.horizon, night.horizon),
                    (twilight.zenith, night.zenith),
                    (twilight.glow, night.glow),
                ] {
                    let mut last = oklab(a).l;
                    for i in 1..=9_u8 {
                        let t = f32::from(i) / 10.0;
                        let c = oklab(mix_hue(a, b, t));
                        let hue = c.hue().to_degrees();
                        assert!(
                            c.chroma() < 0.03 || !(95.0..170.0).contains(&hue),
                            "olive: {a:?} -> {b:?} at {t}: hue {hue}, chroma {}",
                            c.chroma()
                        );
                        // Brown is a dark orange: once darker, the blend has left orange.
                        assert!(
                            c.chroma() < 0.03 || c.l >= 0.55 || !(30.0..90.0).contains(&hue),
                            "brown: {a:?} -> {b:?} at {t}: hue {hue}, lightness {}",
                            c.l
                        );
                        assert!(c.l <= last + 0.01, "{a:?} -> {b:?} at {t}");
                        last = c.l;
                    }
                }
            }
        }
    }

    #[test]
    fn the_shadow_is_cool_and_the_belt_is_rose() {
        for p in DUSK.iter().chain(DAWN.iter()) {
            let shadow = earth_shadow(p);
            assert!(shadow.b > shadow.r, "{shadow:?}");
            let belt = oklab(belt_color(p));
            let hue = belt.hue().to_degrees();
            assert!((-20.0..50.0).contains(&hue), "{hue}");
            assert!(belt.l >= 0.69);
        }
    }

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

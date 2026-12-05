//! One environment state per sky step (research 15 §7.3.1): the physical sky view, the lights'
//! colours after the air, and the horizon colour the fog takes, from one evaluation (WX-37).

use godot::builtin::{Color, PackedByteArray};
use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture};
use godot::obj::Gd;
use rheo_sim::core::sky_time::SkyTime;

use super::atmosphere::q16;
use super::physical::sky_view::{self, Light, Partial};
use super::physical::{Luts, Medium, SkyView, Sources, V3};
use super::sun_moon;

/// The sun's illuminance above the air, in the sky view's units.
pub const SUN_ILLUMINANCE: f32 = 1.0;
/// The full moon's illuminance relative to the sun: stylized, far brighter than the real ratio,
/// so moonlit air shows a hint of colour.
pub const MOON_ILLUMINANCE: f32 = 0.004;
/// The sky view is stored as half floats times this gain, so the faint night sky keeps its
/// precision; the sky material divides it out (`sky_scale`).
pub const VIEW_GAIN: f32 = 256.0;
/// The aerosol multiplier of the crispest and the dustiest day (WI-130).
const AEROSOLS: (f32, f32) = (0.6, 5.0);

/// What one step produced.
#[derive(Clone, Debug)]
pub struct Step {
    /// The sky view, as a texture for the sky material.
    pub texture: Gd<ImageTexture>,
    /// The sun's light at the ground after the air.
    pub sun_at_ground: V3,
    /// The moon's light at the ground after the air.
    pub moon_at_ground: V3,
    /// The sky's colour just above the horizon, averaged around it (linear).
    pub horizon: V3,
    /// The physical sky straight up (linear), to check brightness.
    pub zenith: V3,
}

/// The cached tables and the texture they fill, and the next step's view as far as it is built.
#[derive(Default)]
pub struct Physical {
    luts: Option<(i32, Luts)>,
    texture: Option<Gd<ImageTexture>>,
    ahead: Option<Partial>,
}

/// The air of a day with `aerosols` in Q16 (0 crisp, 65536 dusty).
#[must_use]
pub fn medium_for(aerosols: i32) -> Medium {
    let a = q16(aerosols).clamp(0.0, 1.0);
    Medium::EARTH.with_aerosols(AEROSOLS.0 + (AEROSOLS.1 - AEROSOLS.0) * a)
}

/// The two lights for the sky view.
#[must_use]
pub fn sources(sky: &SkyTime) -> Sources {
    let v = |d: godot::builtin::Vector3| V3(d.x, d.y, d.z);
    Sources {
        sun: Light {
            direction: v(sun_moon::body_direction(&sky.sun)),
            illuminance: V3::splat(SUN_ILLUMINANCE),
            multiple: true,
        },
        moon: Light {
            direction: v(sun_moon::body_direction(&sky.moon)),
            illuminance: V3::splat(MOON_ILLUMINANCE * q16(sky.moon_lit.0)),
            multiple: false,
        },
    }
}

impl Physical {
    /// Evaluates the air at one step. The two static tables are rebuilt only when the day's
    /// aerosols change. Returns `None` if the texture cannot be made.
    pub fn step(&mut self, sky: &SkyTime) -> Option<Step> {
        let aerosols = sky.aerosols.0;
        if self.luts.as_ref().is_none_or(|(a, _)| *a != aerosols) {
            self.luts = Some((aerosols, Luts::build(medium_for(aerosols))));
        }
        let (_, luts) = self.luts.as_ref()?;
        let wanted = sources(sky);
        // The view made ahead is the same function of the same lights, so using it changes
        // nothing but when the work was done.
        let view = match self.ahead.take() {
            Some(partial) if *partial.sources() == wanted => partial.finish(luts),
            _ => SkyView::build(luts, &wanted),
        };
        let (width, height) = sky_view::SIZE;
        let bytes = PackedByteArray::from(view.rgbaf_bytes(VIEW_GAIN).as_slice());
        let mut image = Image::create_from_data(
            i32::try_from(width).ok()?,
            i32::try_from(height).ok()?,
            false,
            Format::RGBAF,
            &bytes,
        )?;
        // Half floats: every back end can filter them linearly. Lavapipe cannot sample the
        // three-channel 32-bit format Godot would otherwise upload (WT-004 image tests).
        image.convert(Format::RGBAH);
        match self.texture.as_mut() {
            Some(t) => t.update(&image),
            None => self.texture = ImageTexture::create_from_image(&image),
        }
        let horizon_v = sky_view::elevation_to_v(2.0_f32.to_radians());
        let mut horizon = V3::default();
        for i in 0..16_u8 {
            horizon = horizon + view.table.sample((f32::from(i) + 0.5) / 16.0, horizon_v);
        }
        Some(Step {
            texture: self.texture.clone()?,
            sun_at_ground: view.sun_at_ground,
            moon_at_ground: view.moon_at_ground,
            horizon: horizon * (1.0 / 16.0),
            zenith: view.table.sample(0.5, 0.999),
        })
    }
}

impl Physical {
    /// Builds part of the view of a coming step `sky`, so that [`Physical::step`] finds most of
    /// it done: the rows left are spread evenly over the `frames` before it is due. Nothing is
    /// made ahead across a change of the day's air; that step builds in full.
    pub fn prepare(&mut self, sky: &SkyTime, frames: usize) {
        let Some((aerosols, luts)) = self.luts.as_ref() else {
            return;
        };
        if *aerosols != sky.aerosols.0 {
            return;
        }
        let wanted = sources(sky);
        let partial = match &mut self.ahead {
            Some(p) if *p.sources() == wanted => p,
            slot => slot.insert(Partial::new(wanted)),
        };
        let rows = partial.rows_left().div_ceil(frames.max(1));
        partial.advance(luts, rows);
    }
}

/// A light's colour from its physical colour after the air, steered towards the authored colour
/// by `grade` (WX-37). The result is normalised to its largest channel.
#[must_use]
pub fn graded_light(physical: V3, authored: Color, grade: f32) -> Color {
    let peak = physical.max_component();
    let p = if peak > 0.0 {
        physical * (1.0 / peak)
    } else {
        V3::splat(1.0)
    };
    let g = grade.clamp(0.0, 1.0);
    Color::from_rgb(
        p.0 + (authored.r - p.0) * g,
        p.1 + (authored.g - p.1) * g,
        p.2 + (authored.b - p.2) * g,
    )
}

/// How bright a light still is after the air, `0..=1`: 1 overhead, less near the horizon.
#[must_use]
pub fn light_strength(physical: V3, illuminance: f32) -> f32 {
    if illuminance <= 0.0 {
        return 0.0;
    }
    (physical.luminance() / illuminance).clamp(0.0, 1.0).sqrt()
}

//! The sky-view table: the sky around the viewer, in a latitude–longitude image, rebuilt once per
//! sky step (research 15 §1.3; Hillaire 2020). Also the colour of each light after the air.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::luts::{Luts, Table, par_rows, to_f32};
use super::medium::{mie_phase, rayleigh_phase};
use super::vec3::{V3, ray_sphere};

/// Sky-view size: world azimuth × elevation.
pub const SIZE: (usize, usize) = (128, 64);
/// Steps along each view ray.
const STEPS: usize = 24;
/// The viewer's height above the ground, km: street level.
pub const VIEWER_HEIGHT: f32 = 0.05;
/// The lowest elevation a light's colour is computed for, radians: the light keeps a little
/// colour just after its body has set (research 15 §1.6).
const LOWEST_LIGHT_ELEVATION: f32 = 0.5 * PI / 180.0;

/// One light the atmosphere scatters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    /// Unit vector towards the light (Godot axes: +X east, +Y up, −Z north).
    pub direction: V3,
    /// Its illuminance above the atmosphere, per channel.
    pub illuminance: V3,
    /// Whether light scattered more than once is added (the moon skips it, research 15 §1.3).
    pub multiple: bool,
}

/// What lights the sky at one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sources {
    /// The sun.
    pub sun: Light,
    /// The moon.
    pub moon: Light,
}

/// The sky view and the lights' colours at one step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyView {
    /// Radiance per texel: `u` is the world azimuth (0 north, a quarter turn east), `v` the
    /// elevation, mapped so texels crowd at the horizon ([`elevation_to_v`]).
    pub table: Table,
    /// The sun's light at the ground after the air.
    pub sun_at_ground: V3,
    /// The moon's light at the ground after the air.
    pub moon_at_ground: V3,
}

/// Maps an elevation in radians to `v` in `[0, 1]`: the horizon at 0.5, denser near it.
#[must_use]
pub fn elevation_to_v(e: f32) -> f32 {
    0.5 + 0.5 * e.signum() * (e.abs() / FRAC_PI_2).sqrt()
}

fn v_to_elevation(v: f32) -> f32 {
    let s = 2.0 * v - 1.0;
    s.signum() * s * s * FRAC_PI_2
}

/// The unit direction for a world azimuth `a` (clockwise from north) and elevation `e`.
#[must_use]
pub fn direction(a: f32, e: f32) -> V3 {
    V3(e.cos() * a.sin(), e.sin(), -e.cos() * a.cos())
}

/// A sky view built a few rows at a time, so the next step can be made ahead over several
/// frames. Each row is the same function of `sources` as in [`SkyView::build`], so a view made
/// this way is identical to one made at once.
#[derive(Clone, Debug, PartialEq)]
pub struct Partial {
    sources: Sources,
    data: Vec<V3>,
    done: usize,
}

impl Partial {
    /// An empty view for `sources`.
    #[must_use]
    pub fn new(sources: Sources) -> Self {
        let (width, height) = SIZE;
        Self {
            sources,
            data: vec![V3::default(); width * height],
            done: 0,
        }
    }

    /// The lights this view is for.
    #[must_use]
    pub fn sources(&self) -> &Sources {
        &self.sources
    }

    /// Rows still to build.
    #[must_use]
    pub fn rows_left(&self) -> usize {
        SIZE.1.saturating_sub(self.done)
    }

    /// Builds up to `rows` more rows over the air of `luts`, rows in parallel.
    pub fn advance(&mut self, luts: &Luts, rows: usize) {
        let (width, height) = SIZE;
        let first = self.done;
        let last = (first + rows).min(height);
        if last <= first {
            return;
        }
        let r0 = luts.medium.ground_radius + VIEWER_HEIGHT;
        let sources = &scattering(&self.sources);
        let Some(slice) = self.data.get_mut(first * width..last * width) else {
            return;
        };
        par_rows(slice, width, |i, row| {
            let elevation = v_to_elevation((to_f32(first + i) + 0.5) / to_f32(height));
            for (x, t) in row.iter_mut().enumerate() {
                let azimuth = (to_f32(x) + 0.5) / to_f32(width) * TAU;
                *t = radiance(luts, r0, direction(azimuth, elevation), sources);
            }
        });
        self.done = last;
    }

    /// Builds the rows left and returns the view.
    #[must_use]
    pub fn finish(mut self, luts: &Luts) -> SkyView {
        self.advance(luts, SIZE.1);
        let r0 = luts.medium.ground_radius + VIEWER_HEIGHT;
        let (width, height) = SIZE;
        SkyView {
            table: Table {
                width,
                height,
                data: self.data,
            },
            sun_at_ground: at_ground(luts, r0, &self.sources.sun),
            moon_at_ground: at_ground(luts, r0, &self.sources.moon),
        }
    }
}

impl SkyView {
    /// Builds the sky view for `sources` over the air of `luts`.
    #[must_use]
    pub fn build(luts: &Luts, sources: &Sources) -> Self {
        Partial::new(*sources).finish(luts)
    }

    /// The table times `gain` as RGBA 32-bit floats (alpha 1), row by row, for an `Image` in
    /// `FORMAT_RGBAF`.
    #[must_use]
    pub fn rgbaf_bytes(&self, gain: f32) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.table.data.len() * 16);
        for t in &self.table.data {
            for c in [t.0 * gain, t.1 * gain, t.2 * gain, 1.0] {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
        out
    }
}

/// The sun's elevation (as a sine) below which no air under the atmosphere's top sees it, so
/// its light adds nothing visible (under 0.01% of the night sky): 20° below the horizon.
const SUN_GONE: f32 = -0.342;
/// The sun's elevation (as a sine) above which the moon's light is lost in daylight: 10° up,
/// where the moon adds about 1% or less to the sky.
const DAYLIGHT: f32 = 0.174;

/// The lights that visibly scatter: the moon is left out in daylight and the sun once nothing
/// it lights is in the air. Each light left out roughly halves the sky view's work.
fn scattering(sources: &Sources) -> Sources {
    let mut s = *sources;
    if s.sun.direction.1 > DAYLIGHT {
        s.moon.illuminance = V3::default();
    }
    if s.sun.direction.1 < SUN_GONE {
        s.sun.illuminance = V3::default();
    }
    s
}

/// A light's colour at the ground, after the air, never below its lowest elevation.
fn at_ground(luts: &Luts, r0: f32, light: &Light) -> V3 {
    let lowest = LOWEST_LIGHT_ELEVATION.sin();
    let mu = light.direction.1.max(lowest);
    light.illuminance.mul_v(luts.transmittance_to_top(r0, mu))
}

/// The light scattered towards the viewer along `dir`, single scattering from both lights and
/// multiple scattering from the sun.
fn radiance(luts: &Luts, r0: f32, dir: V3, sources: &Sources) -> V3 {
    let air = &luts.medium;
    let mu = dir.1;
    let ground = if mu < 0.0 {
        ray_sphere(r0, mu, air.ground_radius)
    } else {
        None
    };
    let length = ground
        .or_else(|| ray_sphere(r0, mu, air.top_radius))
        .unwrap_or(0.0);
    let lights = [sources.sun, sources.moon];
    let phases = lights.map(|l| {
        let c = dir.dot(l.direction);
        (rayleigh_phase(c), mie_phase(c, air.mie_g))
    });
    let mut sum = V3::default();
    let mut through = V3::splat(1.0);
    let steps = to_f32(STEPS);
    for i in 0..STEPS {
        // Denser near the viewer, where the air is thickest.
        let t0 = length * (to_f32(i) / steps).powi(2);
        let t1 = length * ((to_f32(i) + 1.0) / steps).powi(2);
        let dt = t1 - t0;
        let t = f32::midpoint(t0, t1);
        let p = V3(dir.0 * t, r0 + dir.1 * t, dir.2 * t);
        let pr = p.length();
        let up = p * (1.0 / pr);
        let (ray, mie, ext) = air.at(pr - air.ground_radius);
        let step_t = (ext * dt).exp_neg();
        let integ = V3(
            (1.0 - step_t.0) / ext.0.max(1e-9),
            (1.0 - step_t.1) / ext.1.max(1e-9),
            (1.0 - step_t.2) / ext.2.max(1e-9),
        );
        let scattering = ray + V3::splat(mie);
        let mut s = V3::default();
        for (light, (pr_phase, pm_phase)) in lights.iter().zip(phases) {
            if light.illuminance.max_component() <= 0.0 {
                continue;
            }
            let mu_l = up.dot(light.direction);
            let to_light = luts.transmittance_to_top(pr, mu_l);
            let mut l = to_light.mul_v(ray * pr_phase + V3::splat(mie * pm_phase));
            if light.multiple {
                l = l + luts.multi_scattering(pr, mu_l).mul_v(scattering);
            }
            s = s + l.mul_v(light.illuminance);
        }
        sum = sum + through.mul_v(s).mul_v(integ);
        through = through.mul_v(step_t);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::{Light, Partial, SkyView, Sources, direction, elevation_to_v, v_to_elevation};
    use crate::sky::physical::{Luts, Medium, V3};

    fn sun_at(e_deg: f32) -> Sources {
        Sources {
            sun: Light {
                direction: direction(std::f32::consts::FRAC_PI_2, e_deg.to_radians()),
                illuminance: V3::splat(1.0),
                multiple: true,
            },
            moon: Light::default(),
        }
    }

    #[test]
    fn a_view_built_in_parts_is_the_same() {
        let luts = Luts::build(Medium::EARTH);
        let sources = sun_at(8.0);
        let mut partial = Partial::new(sources);
        partial.advance(&luts, 5);
        partial.advance(&luts, 17);
        assert_eq!(partial.rows_left(), super::SIZE.1 - 22);
        assert_eq!(partial.finish(&luts), SkyView::build(&luts, &sources));
    }

    /// A sun 21° down lights no air: leaving it out changes no texel by 0.01%.
    #[test]
    fn leaving_out_a_sun_well_below_the_horizon_changes_nothing() {
        let luts = Luts::build(Medium::EARTH);
        let mut sources = sun_at(-21.0);
        sources.moon = Light {
            direction: direction(1.0, 0.5),
            illuminance: V3::splat(0.004),
            multiple: false,
        };
        let view = SkyView::build(&luts, &sources);
        let r0 = luts.medium.ground_radius + super::VIEWER_HEIGHT;
        let (width, height) = super::SIZE;
        for (x, y) in [(0, 40), (31, 33), (64, 50), (100, 63), (127, 20)] {
            let azimuth = (super::to_f32(x) + 0.5) / super::to_f32(width) * std::f32::consts::TAU;
            let elevation = v_to_elevation((super::to_f32(y) + 0.5) / super::to_f32(height));
            let full = super::radiance(&luts, r0, direction(azimuth, elevation), &sources);
            let got = view.table.data[y * width + x];
            let off = (got - full)
                .max_component()
                .max((full - got).max_component());
            assert!(
                off <= full.max_component() * 1e-4,
                "texel {x} {y}: {got:?} {full:?}"
            );
        }
    }

    #[test]
    fn the_mapping_round_trips() {
        for e in [-1.2_f32, -0.1, 0.0, 0.05, 0.7, 1.5] {
            assert!((v_to_elevation(elevation_to_v(e)) - e).abs() < 1e-5);
        }
    }

    #[test]
    fn noon_is_blue_and_sunset_is_red() {
        let luts = Luts::build(Medium::EARTH);
        let noon = SkyView::build(&luts, &sun_at(60.0));
        let zenith = noon.table.sample(0.5, 0.99);
        assert!(zenith.2 > zenith.1 && zenith.1 > zenith.0, "{zenith:?}");
        let low = SkyView::build(&luts, &sun_at(2.0));
        assert!(
            low.sun_at_ground.0 > low.sun_at_ground.2 * 1.5,
            "{:?}",
            low.sun_at_ground
        );
        // Near the sun at the horizon the sky is warmer than overhead.
        let near_sun = low.table.sample(0.25, 0.52);
        assert!(near_sun.0 / near_sun.2 > zenith.0 / zenith.2);
    }

    #[test]
    fn the_sky_is_dark_after_dusk() {
        let luts = Luts::build(Medium::EARTH);
        let dusk = SkyView::build(&luts, &sun_at(-12.0));
        let day = SkyView::build(&luts, &sun_at(30.0));
        let a = dusk.table.sample(0.5, 0.9).luminance();
        let b = day.table.sample(0.5, 0.9).luminance();
        assert!(a < b * 0.05, "{a} vs {b}");
    }
}

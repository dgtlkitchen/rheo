//! The two tables that change only with the air: transmittance and multiple scattering
//! (research 15 §1.3). Rebuilt when the day's aerosols change, not per step.

use std::f32::consts::PI;

use super::medium::Medium;
use super::vec3::{V3, ray_sphere};

/// Transmittance table size: cosine of the view zenith angle × altitude.
pub const TRANSMITTANCE: (usize, usize) = (64, 32);
/// Multiple-scattering table size: cosine of the sun zenith angle × altitude.
pub const MULTI: (usize, usize) = (32, 32);
/// Directions per multiple-scattering entry.
const MULTI_DIRECTIONS: usize = 64;
/// Steps along each ray for the static tables.
const STEPS: usize = 32;

/// A small RGB table with bilinear reads over `[0, 1]²`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    /// Width.
    pub width: usize,
    /// Height.
    pub height: usize,
    /// Row-major texels.
    pub data: Vec<V3>,
}

impl Table {
    /// A table filled row by row, rows in parallel.
    pub fn build(width: usize, height: usize, texel: impl Fn(usize, usize) -> V3 + Sync) -> Self {
        let mut data = vec![V3::default(); width * height];
        par_rows(&mut data, width, |y, row| {
            for (x, t) in row.iter_mut().enumerate() {
                *t = texel(x, y);
            }
        });
        Self {
            width,
            height,
            data,
        }
    }

    fn at(&self, x: usize, y: usize) -> V3 {
        let x = x.min(self.width.saturating_sub(1));
        let y = y.min(self.height.saturating_sub(1));
        self.data
            .get(y * self.width + x)
            .copied()
            .unwrap_or_default()
    }

    /// The bilinear read at `u`, `v` in `[0, 1]`, on texel centres.
    #[must_use]
    pub fn sample(&self, u: f32, v: f32) -> V3 {
        let fx = (u.clamp(0.0, 1.0) * to_f32(self.width) - 0.5).max(0.0);
        let fy = (v.clamp(0.0, 1.0) * to_f32(self.height) - 0.5).max(0.0);
        let (x0, y0) = (to_usize(fx), to_usize(fy));
        let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
        let top = self.at(x0, y0) * (1.0 - tx) + self.at(x0 + 1, y0) * tx;
        let bottom = self.at(x0, y0 + 1) * (1.0 - tx) + self.at(x0 + 1, y0 + 1) * tx;
        top * (1.0 - ty) + bottom * ty
    }
}

/// Runs `f` on each row of `data` (rows of `width`), spread over the available cores on scoped
/// worker threads that call no engine API (RQ-83). Threads take the next free row until none is
/// left, so slower cores (the M1's efficiency cores) take fewer rows and nobody waits on them.
/// The calling thread works too, so a thread the OS refuses only means fewer hands.
pub fn par_rows(data: &mut [V3], width: usize, f: impl Fn(usize, &mut [V3]) + Sync) {
    let width = width.max(1);
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    // Each row sits in a slot, so exactly one thread takes it.
    let slots: Vec<std::sync::Mutex<Option<&mut [V3]>>> = data
        .chunks_mut(width)
        .map(|c| std::sync::Mutex::new(Some(c)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        loop {
            let y = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(slot) = slots.get(y) else {
                break;
            };
            if let Some(row) = take(slot) {
                f(y, row);
            }
        }
    };
    let helpers = threads.clamp(1, 8).saturating_sub(1).min(slots.len());
    std::thread::scope(|scope| {
        for _ in 0..helpers {
            // A refused thread is not an error: the others take its rows.
            let _ = std::thread::Builder::new()
                .name("rheo-sky-table".into())
                .spawn_scoped(scope, work);
        }
        work();
    });
}

/// Takes the row out of its slot, once.
fn take<'a>(slot: &std::sync::Mutex<Option<&'a mut [V3]>>) -> Option<&'a mut [V3]> {
    slot.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
}

/// A `usize` index as a float (table sizes are small).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "table sizes and indices are far below 2^24"
)]
pub fn to_f32(x: usize) -> f32 {
    x as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "callers pass small non-negative texel coordinates"
)]
fn to_usize(x: f32) -> usize {
    x as usize
}

/// Maps an altitude to `[0, 1]`, denser near the ground.
#[must_use]
pub fn altitude_to_v(m: &Medium, r: f32) -> f32 {
    ((r - m.ground_radius) / (m.top_radius - m.ground_radius))
        .clamp(0.0, 1.0)
        .sqrt()
}

fn v_to_altitude(m: &Medium, v: f32) -> f32 {
    m.ground_radius + v * v * (m.top_radius - m.ground_radius)
}

/// Maps a cosine to `[0, 1]`, denser near the horizon.
#[must_use]
pub fn mu_to_u(mu: f32) -> f32 {
    0.5 + 0.5 * mu.signum() * mu.abs().sqrt()
}

fn u_to_mu(u: f32) -> f32 {
    let s = 2.0 * u - 1.0;
    s.signum() * s * s
}

/// Optical depth from radius `r` along cosine `mu` to the top of the atmosphere, or `None` if
/// the ray meets the ground.
fn optical_depth(m: &Medium, r: f32, mu: f32) -> Option<V3> {
    if mu < 0.0 && ray_sphere(r, mu, m.ground_radius).is_some() {
        return None;
    }
    let length = ray_sphere(r, mu, m.top_radius).unwrap_or(0.0);
    let dt = length / to_f32(STEPS);
    let mut depth = V3::default();
    for i in 0..STEPS {
        let t = (to_f32(i) + 0.5) * dt;
        let h = (r * r + t * t + 2.0 * r * mu * t).sqrt() - m.ground_radius;
        depth = depth + m.at(h).2 * dt;
    }
    Some(depth)
}

/// The tables for one air.
#[derive(Clone, Debug, PartialEq)]
pub struct Luts {
    /// The air they were built for.
    pub medium: Medium,
    /// Transmittance to the top of the atmosphere.
    pub transmittance: Table,
    /// Light scattered twice and more, for a unit sun.
    pub multi: Table,
}

impl Luts {
    /// Builds both tables.
    #[must_use]
    pub fn build(medium: Medium) -> Self {
        let m = medium;
        let (tw, th) = TRANSMITTANCE;
        let transmittance = Table::build(tw, th, |x, y| {
            let mu = u_to_mu((to_f32(x) + 0.5) / to_f32(tw));
            let r = v_to_altitude(&m, (to_f32(y) + 0.5) / to_f32(th));
            optical_depth(&m, r, mu).map_or(V3::default(), V3::exp_neg)
        });
        let mut luts = Self {
            medium,
            transmittance,
            multi: Table::default(),
        };
        let (mw, mh) = MULTI;
        let multi = Table::build(mw, mh, |x, y| {
            let mu_s = 2.0 * (to_f32(x) + 0.5) / to_f32(mw) - 1.0;
            let r = v_to_altitude(&m, (to_f32(y) + 0.5) / to_f32(mh));
            luts.multi_entry(r, mu_s)
        });
        luts.multi = multi;
        luts
    }

    /// Transmittance from radius `r` towards cosine `mu`, zero when the planet is in the way.
    #[must_use]
    pub fn transmittance_to_top(&self, r: f32, mu: f32) -> V3 {
        if mu < 0.0 && ray_sphere(r, mu, self.medium.ground_radius).is_some() {
            return V3::default();
        }
        self.transmittance
            .sample(mu_to_u(mu), altitude_to_v(&self.medium, r))
    }

    /// Multiply scattered light at radius `r` for a sun at cosine `mu_s`, per unit sun.
    #[must_use]
    pub fn multi_scattering(&self, r: f32, mu_s: f32) -> V3 {
        self.multi
            .sample(0.5 + 0.5 * mu_s, altitude_to_v(&self.medium, r))
    }

    /// One multiple-scattering entry: second-order light over the sphere and its transfer
    /// ratio, summed as a geometric series (Hillaire 2020).
    fn multi_entry(&self, radius: f32, mu_s: f32) -> V3 {
        let air = &self.medium;
        let sun = V3((1.0 - mu_s * mu_s).max(0.0).sqrt(), mu_s, 0.0);
        let isotropic = 1.0 / (4.0 * PI);
        let mut second = V3::default();
        let mut ratio = V3::default();
        for i in 0..MULTI_DIRECTIONS {
            // Fibonacci sphere.
            let along = (to_f32(i) + 0.5) / to_f32(MULTI_DIRECTIONS);
            let y = 1.0 - 2.0 * along;
            let ring = (1.0 - y * y).max(0.0).sqrt();
            let phi = to_f32(i) * PI * (3.0 - 5.0_f32.sqrt());
            let dir = V3(ring * phi.cos(), y, ring * phi.sin());
            let ground = if y < 0.0 {
                ray_sphere(radius, y, air.ground_radius)
            } else {
                None
            };
            let length = ground
                .or_else(|| ray_sphere(radius, y, air.top_radius))
                .unwrap_or(0.0);
            let dt = length / to_f32(STEPS);
            let mut through = V3::splat(1.0);
            for s in 0..STEPS {
                let t = (to_f32(s) + 0.5) * dt;
                let p = V3(dir.0 * t, radius + dir.1 * t, dir.2 * t);
                let pr = p.length();
                let up = p * (1.0 / pr);
                let (ray, mie, ext) = air.at(pr - air.ground_radius);
                let scattering = ray + V3::splat(mie);
                let step_t = (ext * dt).exp_neg();
                let absorbed = V3::splat(1.0) - step_t;
                let integ = V3(
                    absorbed.0 / ext.0.max(1e-9),
                    absorbed.1 / ext.1.max(1e-9),
                    absorbed.2 / ext.2.max(1e-9),
                );
                let sun_t = self.transmittance_to_top(pr, up.dot(sun));
                second = second + through.mul_v(scattering.mul_v(sun_t).mul_v(integ)) * isotropic;
                ratio = ratio + through.mul_v(scattering.mul_v(integ));
                through = through.mul_v(step_t);
            }
            if let Some(g) = ground {
                let p = V3(dir.0 * g, radius + dir.1 * g, dir.2 * g);
                let up = p.normalized();
                let n_dot_l = up.dot(sun).max(0.0);
                let sun_t = self.transmittance_to_top(air.ground_radius, up.dot(sun));
                second = second + through.mul_v(sun_t).mul_v(air.ground_albedo) * (n_dot_l / PI);
            }
        }
        let count = to_f32(MULTI_DIRECTIONS);
        let second = second * (1.0 / count);
        let ratio = ratio * (isotropic * 4.0 * PI / count);
        V3(
            second.0 / (1.0 - ratio.0).max(0.05),
            second.1 / (1.0 - ratio.1).max(0.05),
            second.2 / (1.0 - ratio.2).max(0.05),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Luts, Medium};

    #[test]
    fn air_reddens_towards_the_horizon_and_the_ground_blocks() {
        let luts = Luts::build(Medium::EARTH);
        let r = Medium::EARTH.ground_radius + 0.2;
        let up = luts.transmittance_to_top(r, 1.0);
        let low = luts.transmittance_to_top(r, 0.05);
        assert!(up.0 > 0.9 && up.2 > 0.7, "{up:?}");
        assert!(low.0 > low.2, "red survives a long path better: {low:?}");
        assert_eq!(luts.transmittance_to_top(r, -0.5), super::V3::default());
        let ms = luts.multi_scattering(r, 0.5);
        assert!(
            ms.2 > ms.0 && ms.2 > 0.0,
            "multiple scattering is blue: {ms:?}"
        );
    }
}

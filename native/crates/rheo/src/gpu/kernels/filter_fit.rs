//! Our own fit of the separable pressure filter (TQ-16, TQ-31).
//!
//! Written from the idea in the public Poisson filter papers (research 13), never from another
//! product's filters. The steps:
//! 1. Run a few damped Jacobi sweeps of the pressure equation on one cell of divergence. The
//!    result is how pressure answers a unit of residual, as a small square table.
//! 2. Keep the table's leading separable part (power iteration): one row of taps, applied along x
//!    and then along y.
//! 3. Scale the taps so the step removes as much residual as it can on average, but never more
//!    than the whole residual at any wavelength: at most 98 % at each of 96² checked wavelengths,
//!    which keeps it at or below 100 % between them.
//!
//! Why the cap: the projection runs in the same step, so pressure and velocity form a loop. With
//! `g` the share one step removes at a wavelength, the residual follows
//! `e(n) = (1 - g) (2 e(n-1) - e(n-2))`. It settles in one step at `g = 1`, oscillates more and
//! more up to `g = 4/3`, and grows beyond that, or when `g` is 0 or less. WT-031 saw a fit with
//! `g` up to 1.6 blow up. The fit keeps `g` above 0 as well: every tap response is positive.

/// Most taps on each side of the centre that `pressure_filter.glsl` takes.
pub const MAX_RADIUS: usize = 7;

/// Damping of the Jacobi sweeps. Plain Jacobi (1.0) does not damp the checkerboard mode.
const JACOBI_WEIGHT: f64 = 0.8;

/// Wavelengths checked per axis for the gain.
const WAVES: usize = 96;

/// The largest share of a residual a step may remove at a checked wavelength. Just under 1, so
/// the share stays at or below 1 between the checked wavelengths too.
const GAIN_CAP: f64 = 0.98;

/// A fitted filter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Taps on each side of the centre.
    pub radius: usize,
    /// `taps[0]` is the centre tap; taps beyond the radius are 0.
    pub taps: [f32; 8],
    /// The largest share of a residual that one step removes, over the checked wavelengths. At
    /// most 0.98.
    pub peak_gain: f64,
}

/// Fits a filter of `radius` taps per side (1 to 7) from `sweeps` relaxation sweeps (at least 1).
pub fn fit(radius: usize, sweeps: usize) -> Fit {
    let radius = radius.clamp(1, MAX_RADIUS);
    let sweeps = sweeps.max(1);
    let table = response(radius, sweeps);
    let mut taps = leading_taps(&table, radius);
    let gains = gains(&taps);
    let sum: f64 = gains.iter().sum();
    let squares: f64 = gains.iter().map(|x| x * x).sum();
    let peak = gains.iter().copied().fold(0.0, f64::max);
    // Least squares: the scale that brings the removed share closest to 1 on average.
    let mut scale = if squares > 0.0 { sum / squares } else { 1.0 };
    if peak * scale > GAIN_CAP {
        scale = GAIN_CAP / peak;
    }
    for tap in &mut taps {
        *tap *= scale.sqrt();
    }
    let mut out = [0.0_f32; 8];
    for (slot, tap) in out.iter_mut().zip(&taps) {
        *slot = to_f32(*tap);
    }
    Fit {
        radius,
        taps: out,
        peak_gain: peak * scale,
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a tap computed in f64 is stored as the nearest f32"
)]
fn to_f32(value: f64) -> f32 {
    value as f32
}

/// Minus the pressure after `sweeps` damped Jacobi sweeps on a unit of divergence in the centre
/// cell, cut to `(2 radius + 1)²`. Every entry is 0 or more.
fn response(radius: usize, sweeps: usize) -> Vec<Vec<f64>> {
    // One sweep spreads the answer by one cell, so this grid never feels its border.
    let centre = radius.max(sweeps) + 1;
    let n = 2 * centre + 1;
    let mut pressure = vec![vec![0.0_f64; n]; n];
    for _ in 0..sweeps {
        let mut next = pressure.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let neighbours = pressure[y][x - 1]
                    + pressure[y][x + 1]
                    + pressure[y - 1][x]
                    + pressure[y + 1][x];
                let divergence = if x == centre && y == centre { 1.0 } else { 0.0 };
                let solved = (neighbours - divergence) / 4.0;
                next[y][x] = pressure[y][x] + JACOBI_WEIGHT * (solved - pressure[y][x]);
            }
        }
        pressure = next;
    }
    let side = 2 * radius + 1;
    (0..side)
        .map(|y| {
            (0..side)
                .map(|x| -pressure[centre - radius + y][centre - radius + x])
                .collect()
        })
        .collect()
}

/// The taps `t` (centre first) whose outer product `t tᵀ` is the leading part of `table`.
fn leading_taps(table: &[Vec<f64>], radius: usize) -> Vec<f64> {
    let side = table.len();
    let mut vector = vec![1.0_f64; side];
    let mut strength = 0.0;
    for _ in 0..200 {
        let product: Vec<f64> = table
            .iter()
            .map(|row| row.iter().zip(&vector).map(|(a, b)| a * b).sum())
            .collect();
        let norm = product.iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm <= 0.0 {
            break;
        }
        strength = norm;
        vector = product.iter().map(|v| v / norm).collect();
    }
    // The table is symmetric, so the vector is too; average out the rounding.
    (0..=radius)
        .map(|k| strength.sqrt() * 0.5 * (vector[radius + k] + vector[radius - k]))
        .collect()
}

/// The share of a residual one step removes, at each wavelength of a `WAVES`² grid. For a wave
/// with wave numbers (a, b) that share is `(4 - 2 cos a - 2 cos b) · T(a) · T(b)`, with `T` the
/// taps' response `t0 + 2 Σ tk cos(k a)`.
fn gains(taps: &[f64]) -> Vec<f64> {
    let wave = |i: usize| std::f64::consts::PI * count(i + 1) / count(WAVES);
    let response = |angle: f64| {
        taps.iter()
            .enumerate()
            .skip(1)
            .fold(taps[0], |sum, (k, tap)| {
                sum + 2.0 * tap * (count(k) * angle).cos()
            })
    };
    let mut out = Vec::with_capacity(WAVES * WAVES);
    for i in 0..WAVES {
        for j in 0..WAVES {
            let (a, b) = (wave(i), wave(j));
            out.push((4.0 - 2.0 * a.cos() - 2.0 * b.cos()) * response(a) * response(b));
        }
    }
    out
}

/// A small count as a float.
fn count(value: usize) -> f64 {
    u16::try_from(value).map_or(f64::MAX, f64::from)
}

#[cfg(test)]
mod tests {
    use super::{fit, gains};

    #[test]
    fn the_gain_is_capped_and_positive() {
        for (radius, sweeps) in [(3, 6), (5, 8), (7, 16), (1, 1), (7, 40), (5, 60)] {
            let fitted = fit(radius, sweeps);
            assert!(
                fitted.peak_gain <= 0.98 + 1.0e-9,
                "radius {radius}: {}",
                fitted.peak_gain
            );
            let taps: Vec<f64> = fitted.taps[..=radius]
                .iter()
                .map(|t| f64::from(*t))
                .collect();
            let all = gains(&taps);
            let peak = all.iter().copied().fold(0.0, f64::max);
            assert!(
                peak <= 0.98 + 1.0e-4,
                "radius {radius}: stored taps give {peak}"
            );
            // A share of 0 or less would make the loop with the projection grow.
            let least = all.iter().copied().fold(f64::MAX, f64::min);
            assert!(
                least > 0.0,
                "radius {radius}: a wavelength with share {least}"
            );
            // Between the checked wavelengths too: a grid four times as fine stays at or below 1.
            let fine = fine_peak(&taps);
            assert!(
                fine <= 1.0,
                "radius {radius}: {fine} between the checked wavelengths"
            );
        }
    }

    /// The largest share on a grid four times as fine as the one the fit checks.
    fn fine_peak(taps: &[f64]) -> f64 {
        let steps = 384_u16;
        let response = |angle: f64| {
            taps.iter()
                .enumerate()
                .skip(1)
                .fold(taps[0], |sum, (k, tap)| {
                    sum + 2.0 * tap * (f64::from(u16::try_from(k).unwrap_or(0)) * angle).cos()
                })
        };
        let mut peak = 0.0_f64;
        for i in 1..=steps {
            for j in 1..=steps {
                let a = std::f64::consts::PI * f64::from(i) / f64::from(steps);
                let b = std::f64::consts::PI * f64::from(j) / f64::from(steps);
                peak = peak.max((4.0 - 2.0 * a.cos() - 2.0 * b.cos()) * response(a) * response(b));
            }
        }
        peak
    }

    #[test]
    fn taps_fall_from_the_centre_and_stop_at_the_radius() {
        let fitted = fit(5, 8);
        assert_eq!(fitted.radius, 5);
        for k in 0..5 {
            assert!(fitted.taps[k] > fitted.taps[k + 1], "tap {k}");
            assert!(fitted.taps[k + 1] >= 0.0);
        }
        assert_eq!(&fitted.taps[6..], &[0.0, 0.0]);
    }

    #[test]
    fn a_step_removes_a_real_share_of_the_residual() {
        // On average over all wavelengths the fitted step removes more than a third.
        let fitted = fit(5, 8);
        let taps: Vec<f64> = fitted.taps[..=5].iter().map(|t| f64::from(*t)).collect();
        let all = gains(&taps);
        let mean = all.iter().sum::<f64>() / f64::from(u16::try_from(all.len()).unwrap_or(1));
        assert!(mean > 0.33, "mean share {mean}");
    }
}

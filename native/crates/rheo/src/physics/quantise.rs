//! The only float-to-integer boundary of the simulation: states in, impulses out (spec §2.5,
//! §8.2, RQ-76, RQ-77).
//!
//! Pure functions over gdext builtins, so their vectors run under nextest without an engine.
//! Every conversion rounds half away from zero and saturates at the integer range; a NaN becomes
//! 0. Conversions:
//!
//! | In (engine) | Out (rules) | Factor |
//! |---|---|---|
//! | m | mm (`Mm`) | ×1000 |
//! | m/s | mm per tick (`MmPerTick`) | ×1000 / 120 |
//! | rad/s | 1/65536 turn per tick (`TurnPerTick`) | ×65536 / 2π / 120 |
//! | basis element | Q16 (`Basis16`) | ×65536, clamped to ±65536 |
//! | kg | g (`Grams`) | ×1000 |
//! | g·mm/tick (`GMmPerTick`) | kg·m/s | ×120 / 10^6 |
//! | g·mm²·turn16/tick (`AngImpulse`) | kg·m²·rad/s | ×120 · 2π / 65536 / 10^9 |

use std::f64::consts::TAU;

use godot::builtin::{Basis, Transform3D, Vector3};
use rheo_sim::rules::body::{Basis16, Proxy, QuantBody};
use rheo_sim::units::{
    AngImpulse, BodyId, GMmPerTick, Grams, Mm, MmPerTick, OwnerId, Q16, Tick, TurnPerTick,
};

/// Ticks per second as a float.
const TICKS: f64 = 120.0;

/// Rounds half away from zero and saturates at the `i64` range; NaN is 0.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a float-to-int `as` saturates and maps NaN to 0, which is the rule here"
)]
fn round_i64(x: f64) -> i64 {
    x.round() as i64
}

/// Rounds and saturates at the `i32` range.
fn round_i32(x: f64) -> i32 {
    let v = round_i64(x);
    i32::try_from(v).unwrap_or(if v < 0 { i32::MIN } else { i32::MAX })
}

/// Metres to mm.
#[must_use]
pub fn mm(metres: f32) -> Mm {
    Mm(round_i64(f64::from(metres) * 1000.0))
}

/// A position in metres to mm per axis.
#[must_use]
pub fn position(v: Vector3) -> [Mm; 3] {
    [mm(v.x), mm(v.y), mm(v.z)]
}

/// A velocity in m/s to mm per tick per axis.
#[must_use]
pub fn velocity(v: Vector3) -> [MmPerTick; 3] {
    let f = |c: f32| MmPerTick(round_i32(f64::from(c) * 1000.0 / TICKS));
    [f(v.x), f(v.y), f(v.z)]
}

/// An angular velocity in rad/s to 1/65536 turn per tick per axis.
#[must_use]
pub fn angular_velocity(v: Vector3) -> [TurnPerTick; 3] {
    let f = |c: f32| TurnPerTick(round_i32(f64::from(c) * 65_536.0 / TAU / TICKS));
    [f(v.x), f(v.y), f(v.z)]
}

/// A basis to Q16, element by element, clamped to ±1.0 (a rotation has no larger element; a
/// scaled basis is clamped).
#[must_use]
pub fn basis(b: &Basis) -> Basis16 {
    let q = |c: f32| Q16(round_i32(f64::from(c) * 65_536.0).clamp(-65_536, 65_536));
    let row = |v: Vector3| [q(v.x), q(v.y), q(v.z)];
    let [r0, r1, r2] = b.rows;
    Basis16 {
        rows: [row(r0), row(r1), row(r2)],
    }
}

/// Kilograms to grams, at least 0.
#[must_use]
pub fn mass(kg: f32) -> Grams {
    Grams(round_i64(f64::from(kg) * 1000.0).max(0))
}

/// A whole body: ids and proxy as registered, the rest from the engine's state.
#[must_use]
pub fn body(
    id: BodyId,
    owner: OwnerId,
    proxy: Proxy,
    transform: &Transform3D,
    linear: Vector3,
    angular: Vector3,
    mass_kg: f32,
) -> QuantBody {
    QuantBody {
        id,
        owner,
        position: position(transform.origin),
        velocity: velocity(linear),
        angular: angular_velocity(angular),
        basis: basis(&transform.basis),
        mass: mass(mass_kg),
        proxy,
    }
}

/// A linear impulse to kg·m/s.
#[must_use]
pub fn linear_impulse(i: &[GMmPerTick; 3]) -> Vector3 {
    let f = |c: GMmPerTick| to_f32(lossy(c.0) * TICKS / 1.0e6);
    let [ix, iy, iz] = *i;
    Vector3::new(f(ix), f(iy), f(iz))
}

/// An angular impulse to kg·m²·rad/s.
#[must_use]
pub fn angular_impulse(i: &[AngImpulse; 3]) -> Vector3 {
    let f = |c: AngImpulse| to_f32(lossy(c.0) * TICKS * TAU / 65_536.0 / 1.0e9);
    let [ix, iy, iz] = *i;
    Vector3::new(f(ix), f(iy), f(iz))
}

/// mm to metres, for presentation output (disturbers).
#[must_use]
pub fn metres(v: Mm) -> f32 {
    to_f32(lossy(v.0) / 1000.0)
}

/// mm per tick to m/s, for presentation output (disturbers).
#[must_use]
pub fn metres_per_second(v: MmPerTick) -> f32 {
    to_f32(f64::from(v.0) * TICKS / 1000.0)
}

/// A tick as seconds, for presentation output.
#[must_use]
pub fn seconds(t: Tick) -> f64 {
    lossy(t.0) / TICKS
}

#[expect(
    clippy::cast_precision_loss,
    reason = "outputs only: an impulse or length past 2^53 has no meaningful precision anyway"
)]
fn lossy(v: i64) -> f64 {
    v as f64
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "engine vectors are f32; the f64 intermediate only keeps the factor exact"
)]
fn to_f32(v: f64) -> f32 {
    v as f32
}

#[cfg(test)]
mod tests {
    use godot::builtin::{Basis, Vector3};
    use rheo_sim::units::{AngImpulse, GMmPerTick, Grams, Mm, MmPerTick, Q16, TurnPerTick};

    use super::{
        angular_impulse, angular_velocity, basis, linear_impulse, mass, metres, mm, velocity,
    };

    #[test]
    fn lengths_round_half_away_from_zero() {
        assert_eq!(mm(1.0), Mm(1000));
        assert_eq!(mm(-0.0015), Mm(-2));
        assert_eq!(mm(0.0004), Mm(0));
        // Exact halves (0.0625 m is exact in f32): away from zero on both sides.
        assert_eq!(mm(0.0625), Mm(63));
        assert_eq!(mm(-0.0625), Mm(-63));
        assert_eq!(mm(-2.5), Mm(-2500));
        assert_eq!(mm(f32::NAN), Mm(0));
        assert_eq!(mm(f32::INFINITY), Mm(i64::MAX));
        assert_eq!(mm(f32::NEG_INFINITY), Mm(i64::MIN));
    }

    #[test]
    fn velocities_become_mm_per_tick() {
        assert_eq!(
            velocity(Vector3::new(1.2, -0.07, 14.4)),
            [MmPerTick(10), MmPerTick(-1), MmPerTick(120)]
        );
        assert_eq!(
            velocity(Vector3::new(1.0e30, 0.0, 0.0)),
            [MmPerTick(i32::MAX), MmPerTick(0), MmPerTick(0)]
        );
    }

    #[test]
    fn angular_velocity_becomes_turn16_per_tick() {
        // One turn per second: 65536 / 120 = 546.13.
        let one_turn = std::f32::consts::TAU;
        assert_eq!(
            angular_velocity(Vector3::new(one_turn, -one_turn, 0.0)),
            [TurnPerTick(546), TurnPerTick(-546), TurnPerTick(0)]
        );
    }

    #[test]
    fn basis_becomes_q16_and_clamps() {
        assert_eq!(
            basis(&Basis::IDENTITY).rows,
            rheo_sim::rules::body::Basis16::IDENTITY.rows
        );
        let quarter = Basis::from_axis_angle(Vector3::UP, std::f32::consts::FRAC_PI_2);
        let q = basis(&quarter);
        assert_eq!(q.rows[0], [Q16(0), Q16(0), Q16(65_536)]);
        assert_eq!(q.rows[2], [Q16(-65_536), Q16(0), Q16(0)]);
        let scaled = Basis::from_scale(Vector3::new(2.0, 0.5, 1.0));
        assert_eq!(basis(&scaled).rows[0][0], Q16(65_536));
        assert_eq!(basis(&scaled).rows[1][1], Q16(32_768));
    }

    #[test]
    fn mass_is_grams_and_never_negative() {
        assert_eq!(mass(2.0), Grams(2000));
        assert_eq!(mass(0.0004), Grams(0));
        assert_eq!(mass(-1.0), Grams(0));
    }

    #[test]
    fn impulses_convert_back_to_si() {
        // 240 000 g·mm/tick on 2 kg is 120 mm/tick = 14.4 m/s, so 28.8 kg·m/s.
        let i = linear_impulse(&[GMmPerTick(240_000), GMmPerTick(-1), GMmPerTick(0)]);
        assert!((i.x - 28.8).abs() < 1.0e-5);
        assert!((i.y + 1.2e-4).abs() < 1.0e-9);
        // 1 kg·m² is 10^9 g·mm²; a change of 65536 turn16 per tick (one turn per tick) on it is
        // an angular impulse of 2π·120 kg·m²·rad/s.
        let a = angular_impulse(&[AngImpulse(65_536_000_000_000), AngImpulse(0), AngImpulse(0)]);
        assert!((a.x - std::f32::consts::TAU * 120.0).abs() < 1.0e-2);
        assert!((metres(Mm(-1500)) + 1.5).abs() < f32::EPSILON);
    }

    #[test]
    fn a_round_trip_of_velocity_through_an_impulse_is_exact() {
        // What the itest checks on both engines: Δv = impulse / mass, read back in mm per tick.
        let impulse = linear_impulse(&[GMmPerTick(0), GMmPerTick(240_000), GMmPerTick(0)]);
        let dv = impulse / 2.0;
        assert_eq!(velocity(dv), [MmPerTick(0), MmPerTick(120), MmPerTick(0)]);
    }
}

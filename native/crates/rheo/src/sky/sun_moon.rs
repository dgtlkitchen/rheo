//! Sun and moon directions from the sky clock's integer angles (`rheo_sim::core::sky_time`).

use godot::builtin::{Basis, Vector3};
use rheo_sim::core::sky_time::{Body, Elevation};
use rheo_sim::units::Turn16;

/// Radians in one turn16 step.
const TURN16_RAD: f32 = std::f32::consts::TAU / 65_536.0;

/// An elevation in radians.
#[must_use]
pub fn elevation_rad(e: Elevation) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "elevations are within ±16384, exact in f32"
    )]
    let x = e.0 as f32;
    x * TURN16_RAD
}

/// The unit vector from the ground towards a point at `elevation` and `azimuth` (clockwise from
/// north, Godot's −Z; a quarter turn is east, +X).
#[must_use]
pub fn direction(elevation: Elevation, azimuth: Turn16) -> Vector3 {
    let e = elevation_rad(elevation);
    let a = f32::from(azimuth.0) * TURN16_RAD;
    Vector3::new(e.cos() * a.sin(), e.sin(), -e.cos() * a.cos())
}

/// The unit vector towards the body itself, as drawn in the sky.
#[must_use]
pub fn body_direction(body: &Body) -> Vector3 {
    direction(body.elevation, body.azimuth)
}

/// The basis of a `DirectionalLight3D` that shines from the body's light angle (WI-116): the
/// light travels along its −Z, away from the body.
#[must_use]
pub fn light_basis(body: &Body) -> Basis {
    let z = direction(body.light_elevation, body.azimuth);
    // The light angle stays between 15 and 60 degrees, so `z` is never vertical.
    let x = Vector3::new(z.z, 0.0, -z.x).normalized();
    let y = z.cross(x);
    Basis::from_cols(x, y, z)
}

/// How much of a body's light reaches the ground as it nears the horizon: 0 from 3 degrees
/// below it, 1 from 6 degrees above it. The light angle is clamped, so its energy fades instead.
#[must_use]
pub fn horizon_fade(body: &Body) -> f32 {
    let deg = elevation_rad(body.elevation).to_degrees();
    let t = ((deg + 3.0) / 9.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::{direction, light_basis};
    use godot::builtin::Vector3;
    use rheo_sim::core::sky_time::{Body, Elevation};
    use rheo_sim::units::Turn16;

    fn near(a: Vector3, b: Vector3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn compass_and_up() {
        assert!(near(
            direction(Elevation(0), Turn16(0)),
            Vector3::new(0.0, 0.0, -1.0)
        ));
        assert!(near(
            direction(Elevation(0), Turn16(16_384)),
            Vector3::new(1.0, 0.0, 0.0)
        ));
        assert!(near(
            direction(Elevation(16_384), Turn16(0)),
            Vector3::new(0.0, 1.0, 0.0)
        ));
    }

    #[test]
    fn the_light_points_away_from_the_body() {
        let body = Body {
            elevation: Elevation(0),
            azimuth: Turn16(16_384),
            light_elevation: Elevation(2730),
        };
        let b = light_basis(&body);
        let towards = direction(body.light_elevation, body.azimuth);
        assert!(near(b.col_c(), towards));
        assert!((b.determinant() - 1.0).abs() < 1e-4);
    }
}

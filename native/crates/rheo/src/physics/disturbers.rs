//! Packs the field's disturber batch (spec §2.3) from the states the last step already read, so
//! GDScript does not read every body again (E22). `rig` wraps the arrays in `RheoDisturbers`
//! (RQ-80); `physics` may not reference `rig` (spec §2.1).

use godot::builtin::{PackedFloat32Array, PackedInt32Array};
use godot::prelude::godot_api;
use rheo_sim::rules::body::QuantBody;
use rheo_sim::units::{Mm, MmPerTick};

use super::{RheoPhysics, quantise};

/// Floats per disturber segment.
pub const SEGMENT_FLOATS: usize = 16;

/// The segment of a body that moved in the last step: from where it was one tick ago to where it
/// is, with the largest proxy radius, its velocity, strength 1, kind 0 (a body), flags 0, and
/// three reserved zeros (the 16 floats of spec §2.3 name 13 values).
/// `None` for a body at rest.
#[must_use]
pub fn segment(body: &QuantBody) -> Option<[f32; SEGMENT_FLOATS]> {
    if body.velocity.iter().all(|v| v.0 == 0) {
        return None;
    }
    let end = body.position.map(quantise::metres);
    let mut start = [0.0; 3];
    for ((s, p), v) in start.iter_mut().zip(&body.position).zip(&body.velocity) {
        *s = quantise::metres(Mm(p.0.saturating_sub(i64::from(v.0))));
    }
    let radius = body
        .proxy
        .points()
        .iter()
        .map(|p| p.radius)
        .max()
        .unwrap_or(Mm(0));
    let [vx, vy, vz] = body.velocity.map(quantise::metres_per_second);
    let [sx, sy, sz] = start;
    let [ex, ey, ez] = end;
    Some([
        sx,
        sy,
        sz,
        ex,
        ey,
        ez,
        quantise::metres(radius),
        vx,
        vy,
        vz,
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
    ])
}

/// Whether a velocity is zero, for callers that filter.
#[must_use]
pub fn at_rest(v: &[MmPerTick; 3]) -> bool {
    v.iter().all(|c| c.0 == 0)
}

#[godot_api(secondary)]
impl RheoPhysics {
    /// The disturber segments of the bodies that moved in the last step, 16 floats each (spec
    /// §2.3: start xyz, end xyz, radius, velocity xyz, strength, kind, flags, reserved).
    #[func]
    fn get_disturbers(&self) -> PackedFloat32Array {
        self.last_states
            .iter()
            .filter_map(segment)
            .flatten()
            .collect()
    }

    /// The owner id of each segment of `get_disturbers()`, in the same order.
    #[func]
    fn get_disturber_owners(&self) -> PackedInt32Array {
        self.last_states
            .iter()
            .filter(|b| !at_rest(&b.velocity))
            .map(|b| i32::try_from(b.owner.0).unwrap_or(i32::MAX))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use rheo_sim::rules::body::{Proxy, ProxyPoint, QuantBody};
    use rheo_sim::units::{Mm, Mm3, MmPerTick};

    use super::segment;

    #[test]
    fn a_moving_body_spans_one_tick() {
        let body = QuantBody {
            position: [Mm(1_000), Mm(0), Mm(0)],
            velocity: [MmPerTick(10), MmPerTick(0), MmPerTick(0)],
            proxy: Proxy::new(&[ProxyPoint {
                offset: [Mm(0); 3],
                radius: Mm(250),
                volume: Mm3(1),
            }])
            .unwrap_or_default(),
            ..QuantBody::default()
        };
        let s = segment(&body).unwrap_or_default();
        assert!((s[0] - 0.99).abs() < 1.0e-6);
        assert!((s[3] - 1.0).abs() < 1.0e-6);
        assert!((s[6] - 0.25).abs() < 1.0e-6);
        assert!((s[7] - 1.2).abs() < 1.0e-6);
        assert!(segment(&QuantBody::default()).is_none());
    }
}

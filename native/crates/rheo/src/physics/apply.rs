//! Applying impulses through `PhysicsServer3D`: at most one linear and one angular impulse per
//! body per step (spec §8.2, E21, RQ-76).

use godot::builtin::Rid;
use godot::classes::PhysicsServer3D;
use rheo_sim::rules::impulse::BodyImpulse;

use super::quantise;

/// Applies each body's summed impulse. `rids` and `impulses` are in the same body order.
/// Returns how many bodies got an impulse.
pub fn apply(server: &mut PhysicsServer3D, rids: &[Rid], impulses: &[BodyImpulse]) -> usize {
    let mut applied = 0;
    for (rid, impulse) in rids.iter().zip(impulses) {
        let mut any = false;
        if impulse.has_linear() {
            server.body_apply_central_impulse(*rid, quantise::linear_impulse(&impulse.linear));
            any = true;
        }
        if impulse.has_angular() {
            server.body_apply_torque_impulse(*rid, quantise::angular_impulse(&impulse.angular));
            any = true;
        }
        applied += usize::from(any);
    }
    applied
}

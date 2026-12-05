//! One step: read the bodies, quantise them, run the plugin's rules then the custom rules, apply
//! one impulse per body (spec §8.2).

use godot::builtin::{Rid, Transform3D, Vector3};
use godot::classes::PhysicsServer3D;
use godot::classes::physics_server_3d::{BodyParameter, BodyState};
use godot::obj::Singleton;
use godot::prelude::Gd;
use rheo_sim::rules::body::QuantBody;
use rheo_sim::units::{BodyId, Tick};

use super::env_events::RheoEnvEvents;
use super::{RheoPhysics, apply, quantise};

/// The bodies of one step, sorted by id as the registry is, their RIDs in the same order, and
/// the ids whose RID no longer names a body.
struct ReadBodies {
    bodies: Vec<QuantBody>,
    rids: Vec<Rid>,
    gone: Vec<BodyId>,
}

/// Reads every registered body through `PhysicsServer3D` and quantises it. A body whose
/// transform cannot be read (its RID was freed) is left out and listed in `gone`.
fn read_bodies(physics: &RheoPhysics) -> ReadBodies {
    let server = PhysicsServer3D::singleton();
    let entries = physics.bodies.entries();
    let mut bodies = Vec::with_capacity(entries.len());
    let mut rids = Vec::with_capacity(entries.len());
    let mut gone = Vec::new();
    for entry in entries {
        let rid = entry.payload;
        let Ok(transform) = server
            .body_get_state(rid, BodyState::TRANSFORM)
            .try_to::<Transform3D>()
        else {
            gone.push(entry.id);
            continue;
        };
        let linear = server
            .body_get_state(rid, BodyState::LINEAR_VELOCITY)
            .try_to::<Vector3>()
            .unwrap_or_default();
        let angular = server
            .body_get_state(rid, BodyState::ANGULAR_VELOCITY)
            .try_to::<Vector3>()
            .unwrap_or_default();
        let mass = server
            .body_get_param(rid, BodyParameter::MASS)
            .try_to::<f32>()
            .unwrap_or_default();
        bodies.push(quantise::body(
            entry.id,
            entry.owner,
            entry.proxy,
            &transform,
            linear,
            angular,
            mass,
        ));
        rids.push(rid);
    }
    ReadBodies { bodies, rids, gone }
}

impl RheoPhysics {
    /// Runs one step for `tick` and returns its closed event batch. On a rule error nothing is
    /// applied, the batch is empty and `last_error()` says why.
    pub(super) fn run_step(&mut self, tick: Tick) -> Gd<RheoEnvEvents> {
        let ReadBodies { bodies, rids, gone } = read_bodies(self);
        for id in gone {
            self.bodies.unregister(id);
            self.fail(&format!(
                "body {}: its RID no longer names a physics body; it is unregistered \
                 (call unregister_body before freeing a body)",
                id.0
            ));
        }
        let mut out = match self.world.begin(tick, &bodies) {
            Ok(out) => out,
            Err(e) => {
                self.fail(&format!("step {}: {e}", tick.0));
                return RheoEnvEvents::make(tick, Vec::new(), false);
            }
        };
        if !self.custom.is_empty() {
            let open = RheoEnvEvents::make(tick, std::mem::take(&mut out.events), true);
            // What a rule sees if it calls back: this step's states and the plugin rules' impulses.
            self.last_states.clone_from(&bodies);
            self.last_impulses.clone_from(&out.impulses);
            self.run_custom_rules(tick, &bodies, &mut out.impulses, &open);
            out.events = open.clone().bind_mut().take();
        }
        self.world.finish(tick, &mut out);
        self.applied_last_step =
            apply::apply(&mut PhysicsServer3D::singleton(), &rids, &out.impulses);
        self.last_states = bodies;
        self.last_impulses = out.impulses;
        let batch = RheoEnvEvents::make(tick, out.events, false);
        self.last_events = Some(batch.clone());
        batch
    }
}

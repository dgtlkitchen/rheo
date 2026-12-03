//! `RheoPhysics`: the adapter over `PhysicsServer3D` (spec §8.2).

pub mod apply;
pub mod bodies;
pub mod custom_rules;
pub mod data_load;
pub mod disturbers;
pub mod env_events;
pub mod quantise;
pub mod queries;
pub mod state_io;
pub mod step;

use godot::prelude::{Base, GodotClass, Node};

/// Environment physics over `PhysicsServer3D`: water volumes, force cones, spills, valves and fire (spec §8).
#[derive(GodotClass)]
#[class(tool, init, base = Node)]
pub struct RheoPhysics {
    base: Base<Node>,
}

//! `RheoFire`: fire drawing only; the rules live in `rheo_sim::rules::fire`.

pub mod flames;
pub mod ground_fire;
pub mod scorch;
pub mod sparks;

use godot::prelude::{Base, GodotClass, Node3D};

/// Fire drawing: flames, sparks, ground fire, scorch. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node3D)]
pub struct RheoFire {
    base: Base<Node3D>,
}

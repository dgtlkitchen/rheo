//! `RheoWater`: water drawing only.

pub mod bodies;
pub mod jets;
pub mod open_water;
pub mod river;
pub mod spill_play;
pub mod splash;
pub mod surface;
pub mod thick;
pub mod underwater;
pub mod wakes;

use godot::prelude::{Base, GodotClass, Node3D};

/// Water drawing: surfaces, bodies, splashes, jets, wakes. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node3D)]
pub struct RheoWater {
    base: Base<Node3D>,
}

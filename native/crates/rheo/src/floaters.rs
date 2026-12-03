//! `RheoFloaters`: GPU floaters (spec §5.10).

pub mod buffer;
pub mod cheap_mode;
pub mod multimesh;
pub mod spawn;

use godot::prelude::{Base, GodotClass, Node3D};

/// GPU floaters drawn through a `MultiMesh`. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node3D)]
pub struct RheoFloaters {
    base: Base<Node3D>,
}

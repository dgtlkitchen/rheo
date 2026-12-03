//! `RheoGas`: containers, cards, loops (spec §7).

pub mod cards;
pub mod containers;
pub mod loops;
pub mod mist;
pub mod presets;

use godot::prelude::{Base, GodotClass, Node3D};

/// Gas containers and cards. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node3D)]
pub struct RheoGas {
    base: Base<Node3D>,
}

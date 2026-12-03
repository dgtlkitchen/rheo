//! `RheoClouds`: cloud map, baked loops, ray-march, shadows (spec §6).

pub mod accumulate;
pub mod cloud_map;
pub mod history;
pub mod loops;
pub mod noise;
pub mod probe;
pub mod raymarch;
pub mod shadows;

use godot::prelude::{Base, GodotClass, Node};

/// Volumetric clouds and their shadows. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node)]
pub struct RheoClouds {
    base: Base<Node>,
}

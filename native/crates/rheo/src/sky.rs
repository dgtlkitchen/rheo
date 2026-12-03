//! `RheoSky`: time of day, sun, moon, stars, atmosphere, ambient, fog.

pub mod ambient;
pub mod atmosphere;
pub mod fog;
pub mod lights;
pub mod material;
pub mod stars;
pub mod sun_moon;

use godot::prelude::{Base, GodotClass, Node};

/// Time of day, sun, moon, stars, atmosphere, ambient and fog. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node)]
pub struct RheoSky {
    base: Base<Node>,
}

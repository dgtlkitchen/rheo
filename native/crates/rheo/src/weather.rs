//! `RheoWeather`: stage 2 weather.

pub mod audio;
pub mod cover;
pub mod frost;
pub mod lightning;
pub mod precipitation;
pub mod tracks;
pub mod wetness;
pub mod wind;

use godot::prelude::{Base, GodotClass, Node};

/// Stage 2 weather: precipitation, wind, wetness, lightning. A child of `RheoRig`.
#[derive(GodotClass)]
#[class(tool, init, base = Node)]
pub struct RheoWeather {
    base: Base<Node>,
}

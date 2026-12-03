//! `RheoEnvEvents`: packed event batches.

use godot::prelude::GodotClass;

/// One step's environment events as a packed array of 8 integers per event (spec §8.2).
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoEnvEvents;

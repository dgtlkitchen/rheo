//! `RheoCore`: the GDScript face of `rheo_sim::core`.

use godot::prelude::GodotClass;

/// Pure functions of seed and time: `state_at`, `time_of_day_at`, `forecast` (spec §2.3).
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoCore;

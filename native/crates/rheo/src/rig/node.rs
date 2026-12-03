//! The `RheoRig` node and its authored start state (RQ-25).
#![expect(
    missing_docs,
    reason = "gdext generates undocumented accessors for #[export] fields"
)]

use godot::prelude::{Base, GodotClass, Node3D, StringName};

/// Owns Rheo's module children and holds the scene's authored start state (RQ-25).
///
/// The properties below are saved with the scene and update the editor live. At run time the
/// game's clock overrides them through `set_clock`.
#[derive(GodotClass)]
#[class(tool, init, base = Node3D)]
pub struct RheoRig {
    /// The world seed.
    #[export]
    seed: i64,
    /// The world day.
    #[export]
    day: i64,
    /// Time of day in milliseconds after midnight.
    #[export(range = (0.0, 86_399_999.0))]
    time_of_day_ms: i64,
    /// The weather preset id.
    #[export]
    weather_preset: StringName,
    /// Cloud cover in `Q16` (65536 = overcast).
    #[export(range = (0.0, 65536.0))]
    cover_q16: i32,
    /// Wind direction in eight steps (0 = north, clockwise).
    #[export(range = (0.0, 7.0))]
    wind_dir8: i32,
    /// Wind strength in millimetres per tick.
    #[export]
    wind_mm_per_tick: i32,
    /// The quality tier id.
    #[export]
    tier: StringName,
    base: Base<Node3D>,
}

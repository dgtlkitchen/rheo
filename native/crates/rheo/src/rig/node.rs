//! The `RheoRig` node and its authored start state (RQ-25).
#![expect(
    missing_docs,
    reason = "gdext generates undocumented accessors for #[export] fields"
)]

use godot::classes::{INode3D, Node};
use godot::obj::WithBaseField;
use godot::prelude::{Base, GodotClass, Node3D, StringName, godot_api};

use super::children;
use crate::sky::RheoSky;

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
    /// Cloud cover in `Q16` (65536 = overcast), as `RheoState.cloud_q16()`.
    #[export(range = (0.0, 65536.0))]
    cloud_q16: i32,
    /// Wind direction in eight steps (0 = north, clockwise); -1 = calm, as
    /// `RheoState.wind_dir8()`.
    #[export(range = (-1.0, 7.0))]
    wind_dir8: i32,
    /// Wind strength in millimetres per tick.
    #[export]
    wind_mm_per_tick: i32,
    /// The quality tier id; a new rig starts at the project's `rheo/quality/default_tier`.
    #[export]
    #[init(val = StringName::from(crate::settings::default_tier().id()))]
    tier: StringName,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for RheoRig {
    fn ready(&mut self) {
        self.push_time();
    }

    fn process(&mut self, _delta: f64) {
        self.push_time();
    }
}

impl RheoRig {
    /// Hands the authored world time to the sky (WT-004). WT-008's `set_clock` replaces the
    /// authored values at run time; the sky refreshes only when a step passes.
    fn push_time(&self) {
        let (seed, day, time) = (self.seed, self.day, self.time_of_day_ms);
        let rig = self.to_gd().upcast::<Node>();
        for child in children::module_children(&rig) {
            if let Ok(mut sky) = child.try_cast::<RheoSky>() {
                sky.bind_mut().set_world_time(seed, day, time);
            }
        }
    }
}

#[godot_api]
impl RheoRig {
    /// The number of module children this rig drives. Zero is valid: the plugin runs with no
    /// modules.
    #[func]
    fn module_count(&self) -> i64 {
        let rig = self.to_gd().upcast::<Node>();
        i64::try_from(children::module_children(&rig).len()).unwrap_or(i64::MAX)
    }
}

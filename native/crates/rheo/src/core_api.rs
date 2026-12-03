//! `RheoCore` and `RheoState`: the GDScript face of `rheo_sim::core` (spec §2.3).
//!
//! `RheoCore` holds pure static functions of seed and world time; `RheoState` is a read-only
//! snapshot of the quantised weather state. Every value crosses as an integer (Q16 fractions,
//! millimetres per tick), so GDScript game code can stay deterministic too.

use godot::prelude::{GString, Gd, GodotClass, PackedStringArray, godot_api, godot_error};
use rheo_sim::core::presets;
use rheo_sim::core::state::RheoState as SimState;
use rheo_sim::core::state_at::state_at;
use rheo_sim::math::int::{bits_i64, bits_u64};
use rheo_sim::units::WorldMs;

/// Pure functions of seed and world time (spec §2.3). No node, no signal, no engine time.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoCore;

#[godot_api]
impl RheoCore {
    /// One game day in world milliseconds (24 game hours).
    #[constant]
    const DAY_MS: i64 = WorldMs::DAY.0;

    /// The weather state at `day` and `time_of_day_ms` for `seed`. A time outside one day rolls
    /// into the previous or next days. Returns null (and logs an error) only when the time is
    /// too far from day 0 to represent.
    #[func]
    fn state_at(seed: i64, day: i64, time_of_day_ms: i64) -> Option<Gd<RheoState>> {
        match state_at(bits_u64(seed), day, WorldMs(time_of_day_ms)) {
            Ok(state) => Some(RheoState::wrap(state)),
            Err(e) => {
                godot_error!("RheoCore.state_at({seed}, {day}, {time_of_day_ms}): {e}");
                None
            }
        }
    }

    /// The ids of the built-in weather presets, in their fixed order.
    #[func]
    fn preset_ids() -> PackedStringArray {
        presets::PRESETS
            .iter()
            .map(|p| GString::from(p.id))
            .collect()
    }

    /// The state of the built-in preset `id`, or null for an unknown id.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn preset(id: GString) -> Option<Gd<RheoState>> {
        presets::by_id(&id.to_string()).map(|p| RheoState::wrap(p.state))
    }

    /// Whether `id` is a valid stable preset id (`snake_case`, 1 to 64 characters), the rule
    /// "save current state as preset" applies.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn is_valid_preset_id(id: GString) -> bool {
        presets::is_stable_id(&id.to_string())
    }
}

/// A read-only snapshot of the weather state (WI-001). Fractions are Q16 (65536 = 1.0); the wind
/// is in millimetres per tick, Godot axes (`x` east, `z` south).
///
/// It has no constructor in GDScript: only `RheoCore` makes one (RQ-50).
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct RheoState {
    inner: SimState,
}

impl RheoState {
    /// Wraps a core state for GDScript.
    #[must_use]
    pub fn wrap(inner: SimState) -> Gd<Self> {
        Gd::from_object(Self { inner })
    }

    /// The core state inside.
    #[must_use]
    pub fn inner(&self) -> &SimState {
        &self.inner
    }
}

#[godot_api]
impl RheoState {
    /// Cloud cover, Q16.
    #[func]
    fn cloud_q16(&self) -> i32 {
        self.inner.cloud.0
    }

    /// Fog density, Q16.
    #[func]
    fn fog_q16(&self) -> i32 {
        self.inner.fog.0
    }

    /// Rain intensity, Q16.
    #[func]
    fn rain_q16(&self) -> i32 {
        self.inner.rain.0
    }

    /// Snow intensity, Q16.
    #[func]
    fn snow_q16(&self) -> i32 {
        self.inner.snow.0
    }

    /// Dust in the air, Q16.
    #[func]
    fn dust_q16(&self) -> i32 {
        self.inner.dust.0
    }

    /// Thunder activity, Q16.
    #[func]
    fn thunder_q16(&self) -> i32 {
        self.inner.thunder.0
    }

    /// Wind toward the east, millimetres per tick.
    #[func]
    fn wind_x_mm_per_tick(&self) -> i32 {
        self.inner.wind.x.0
    }

    /// Wind toward the south, millimetres per tick.
    #[func]
    fn wind_z_mm_per_tick(&self) -> i32 {
        self.inner.wind.z.0
    }

    /// The wind's direction in eight steps (0 north, clockwise), or −1 for no wind.
    #[func]
    fn wind_dir8(&self) -> i32 {
        self.inner.wind.dir8().map_or(-1, |d| i32::from(d.get()))
    }

    /// An FNV-1a 64 checksum of every field, as a signed 64-bit integer.
    #[func]
    fn checksum(&self) -> i64 {
        bits_i64(self.inner.checksum())
    }

    /// Whether both states hold the same values. False for null.
    #[func]
    fn equals(&self, other: Option<Gd<RheoState>>) -> bool {
        other.is_some_and(|o| self.inner == o.bind().inner)
    }
}

//! Weather presets: named states with stable `snake_case` ids (WI-005, spec §2.4).
//!
//! A preset holds state values only. The built-in table is fixed and ordered; its ids are listed
//! in `frozen_names.toml` and freeze when WT-002 lands. A user preset is captured from any state
//! with [`UserPreset::capture`] ("save current state as preset"). The Godot `Resource` that
//! stores user presets in a project belongs to `rheo::authoring::presets` (WT-004, WT-008).
//!
//! The values and weights are Rheo's own first guesses, tuned later by WT-010 and WT-011.

use crate::core::state::{RheoState, Wind};
use crate::error::SimError;
use crate::units::{Dir8, MmPerTick, Q16};

/// A built-in preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    /// The stable id.
    pub id: &'static str,
    /// The relative chance that the timeline picks this preset for a keyframe. Mild weather is
    /// more common than bad weather (WX-06).
    pub weight: u32,
    /// The state values. The wind blows toward the south-east at [`Preset::wind_speed`].
    pub state: RheoState,
    /// The wind speed; the timeline turns the wind per keyframe and keeps this speed.
    pub wind_speed: MmPerTick,
}

/// A percentage as Q16. Input range: `0..=100`.
const fn pct(p: i32) -> Q16 {
    Q16(p * 65_536 / 100)
}

/// A built-in preset from percentages (cloud, fog, rain, snow, dust, thunder) and a wind speed.
const fn preset(id: &'static str, weight: u32, f: [i32; 6], wind_mm_per_tick: i32) -> Preset {
    let [cloud, fog, rain, snow, dust, thunder] = f;
    // South-east: equal east and south parts, |v| / √2 each (46341 is 1/√2 in Q16).
    let axis = wind_mm_per_tick * 46_341 / 65_536;
    Preset {
        id,
        weight,
        state: RheoState {
            cloud: pct(cloud),
            fog: pct(fog),
            rain: pct(rain),
            snow: pct(snow),
            dust: pct(dust),
            thunder: pct(thunder),
            wind: Wind {
                x: MmPerTick(axis),
                z: MmPerTick(axis),
            },
        },
        wind_speed: MmPerTick(wind_mm_per_tick),
    }
}

/// The built-in presets, in a fixed order. Never reorder or remove one; add new ones at the end.
/// Fractions: cloud, fog, rain, snow, dust, thunder in percent; wind in mm per tick
/// (8 mm per tick is about 1 m/s).
pub const PRESETS: [Preset; 8] = [
    preset("clear", 30, [8, 0, 0, 0, 0, 0], 17),
    preset("partly_cloudy", 30, [40, 0, 0, 0, 0, 0], 25),
    preset("overcast", 15, [90, 10, 0, 0, 0, 0], 33),
    preset("fog", 6, [60, 85, 0, 0, 0, 0], 8),
    preset("rain", 10, [95, 20, 60, 0, 0, 0], 42),
    preset("storm", 3, [100, 25, 95, 0, 0, 80], 117),
    preset("snow", 3, [90, 25, 0, 70, 0, 0], 25),
    preset("dust", 3, [20, 30, 0, 0, 80, 0], 75),
];

/// The built-in preset with id `id`.
#[must_use]
pub fn by_id(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// The built-in preset at `index` in [`PRESETS`].
#[must_use]
pub fn by_index(index: usize) -> Option<&'static Preset> {
    PRESETS.get(index)
}

/// Picks a built-in preset by weight from `roll` in `0..total_weight()`.
///
/// # Errors
///
/// [`SimError::OutOfRange`] when `roll` is not below the total weight.
pub fn pick(roll: u32) -> Result<&'static Preset, SimError> {
    let mut left = roll;
    for preset in &PRESETS {
        if left < preset.weight {
            return Ok(preset);
        }
        left -= preset.weight;
    }
    Err(SimError::OutOfRange("presets::pick roll"))
}

/// The sum of all preset weights.
#[must_use]
pub fn total_weight() -> u32 {
    PRESETS.iter().map(|p| p.weight).sum()
}

/// A preset saved from a state at run time or in the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserPreset {
    id: String,
    state: RheoState,
}

impl UserPreset {
    /// "Save current state as preset": captures `state`, clamped, under `id`.
    ///
    /// # Errors
    ///
    /// [`SimError::InvalidId`] when `id` is not a stable id (see [`is_stable_id`]).
    pub fn capture(id: &str, state: &RheoState) -> Result<Self, SimError> {
        if is_stable_id(id) {
            Ok(Self {
                id: id.to_owned(),
                state: state.clamped(),
            })
        } else {
            Err(SimError::InvalidId)
        }
    }

    /// The id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The state values.
    #[must_use]
    pub fn state(&self) -> &RheoState {
        &self.state
    }
}

/// Whether `id` is a stable `snake_case` id: 1 to 64 characters of `a-z`, `0-9` and `_`,
/// starting with a letter, with no doubled or trailing `_`.
#[must_use]
pub fn is_stable_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    let starts_with_letter = bytes.first().is_some_and(u8::is_ascii_lowercase);
    starts_with_letter
        && bytes.len() <= 64
        && !id.ends_with('_')
        && !id.contains("__")
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

/// The wind of `preset` turned toward `dir`, at the preset's speed.
#[must_use]
pub fn wind_toward(preset: &Preset, dir: Dir8) -> Wind {
    Wind::from_dir8(dir, preset.wind_speed)
}

#[cfg(test)]
mod tests {
    use super::{PRESETS, UserPreset, by_id, is_stable_id, pick, total_weight};
    use crate::core::state::RheoState;
    use crate::units::Q16;

    #[test]
    fn ids_are_unique_and_stable() {
        for (i, a) in PRESETS.iter().enumerate() {
            assert!(is_stable_id(a.id), "{}", a.id);
            assert!(PRESETS.iter().skip(i + 1).all(|b| b.id != a.id));
        }
        assert_eq!(by_id("storm").map(|p| p.id), Some("storm"));
        assert!(by_id("Storm").is_none());
    }

    #[test]
    fn pick_covers_every_weight() {
        let total = total_weight();
        assert_eq!(pick(0).map(|p| p.id), Ok("clear"));
        assert_eq!(pick(total - 1).map(|p| p.id), Ok("dust"));
        assert!(pick(total).is_err());
    }

    #[test]
    fn capture_checks_the_id_and_clamps() {
        let s = RheoState {
            fog: Q16(80_000),
            ..RheoState::default()
        };
        let p = UserPreset::capture("my_fog_2", &s);
        assert_eq!(p.as_ref().map(|p| p.state().fog), Ok(Q16::ONE));
        assert!(UserPreset::capture("My Fog", &s).is_err());
        assert!(UserPreset::capture("fog_", &s).is_err());
        assert!(UserPreset::capture("", &s).is_err());
    }
}

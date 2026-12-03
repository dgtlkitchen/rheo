//! Game-defined weather values (WI-019): a game declares its own value (pedestrian density, a
//! view boost), sets it per preset, and gets it blended by the preset weights like the built-in
//! values.

use std::collections::BTreeMap;

use crate::core::presets::{PresetSet, is_stable_id};
use crate::core::schedule::Mix;
use crate::error::SimError;
use crate::units::Q16;

/// One declared value.
#[derive(Clone, Debug, PartialEq, Eq)]
struct GameValue {
    default: Q16,
    per_preset: BTreeMap<String, Q16>,
}

/// The values a game declared, by stable id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameValues {
    values: BTreeMap<String, GameValue>,
}

impl GameValues {
    /// Declares the value `id` with the value it has under every preset that sets none.
    /// Declaring it again resets it.
    ///
    /// # Errors
    ///
    /// [`SimError::InvalidId`] when `id` is not a stable `snake_case` id.
    pub fn declare(&mut self, id: &str, default: Q16) -> Result<(), SimError> {
        if !is_stable_id(id) {
            return Err(SimError::InvalidId);
        }
        self.values.insert(
            id.to_owned(),
            GameValue {
                default,
                per_preset: BTreeMap::new(),
            },
        );
        Ok(())
    }

    /// Sets the value `id` under the preset `preset`. The preset may join the set later.
    ///
    /// # Errors
    ///
    /// [`SimError::UnknownId`] for an undeclared value, [`SimError::InvalidId`] for a preset id
    /// that is not stable.
    pub fn set(&mut self, id: &str, preset: &str, value: Q16) -> Result<(), SimError> {
        if !is_stable_id(preset) {
            return Err(SimError::InvalidId);
        }
        let entry = self.values.get_mut(id).ok_or(SimError::UnknownId)?;
        entry.per_preset.insert(preset.to_owned(), value);
        Ok(())
    }

    /// The declared ids, sorted.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.values.keys().map(String::as_str)
    }

    /// The value `id` under the preset at `index` of `presets`.
    fn under(value: &GameValue, presets: &PresetSet, index: usize) -> Q16 {
        presets
            .get(index)
            .ok()
            .and_then(|p| value.per_preset.get(p.id.as_ref()))
            .copied()
            .unwrap_or(value.default)
    }

    /// The value `id` for the preset weights `mix`: the blend of the two presets' values.
    ///
    /// # Errors
    ///
    /// [`SimError::UnknownId`] for an undeclared value.
    pub fn at(&self, id: &str, mix: &Mix, presets: &PresetSet) -> Result<Q16, SimError> {
        let value = self.values.get(id).ok_or(SimError::UnknownId)?;
        Ok(Q16::lerp(
            Self::under(value, presets, mix.from),
            Self::under(value, presets, mix.to),
            mix.t,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::GameValues;
    use crate::core::presets::PresetSet;
    use crate::core::schedule::Mix;
    use crate::error::SimError;
    use crate::units::Q16;

    #[test]
    fn a_game_value_blends_with_the_preset_weights() {
        let set = PresetSet::BUILTIN;
        let mut values = GameValues::default();
        assert_eq!(values.declare("pedestrians", Q16::ONE), Ok(()));
        assert_eq!(values.set("pedestrians", "storm", Q16(6_554)), Ok(()));
        assert_eq!(
            values.set("nope", "storm", Q16(1)),
            Err(SimError::UnknownId)
        );
        assert_eq!(values.declare("Bad Id", Q16(0)), Err(SimError::InvalidId));
        let clear = set.index_of("clear").unwrap_or(0);
        let storm = set.index_of("storm").unwrap_or(0);
        let mix = |t: i32| Mix {
            from: clear,
            to: storm,
            t: Q16(t),
        };
        assert_eq!(values.at("pedestrians", &mix(0), &set), Ok(Q16::ONE));
        assert_eq!(values.at("pedestrians", &mix(65_536), &set), Ok(Q16(6_554)));
        assert_eq!(
            values.at("pedestrians", &mix(32_768), &set),
            Ok(Q16(36_045))
        );
        assert_eq!(values.ids().collect::<Vec<_>>(), vec!["pedestrians"]);
    }
}

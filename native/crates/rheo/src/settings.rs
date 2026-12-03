//! Project settings registration (RQ-35 to RQ-37).
//!
//! Keys are grouped by concern under `rheo/`: `general`, `quality`, `data`, `accessibility`,
//! `debug`. No setting changes what the simulation computes; such values live on the rig or in a
//! Resource and enter the content hash.
//!
//! Every setting is registered with an initial value, so Godot writes it to `project.godot` only
//! when a project changes it. Registration runs when the library loads and again when the plugin
//! is enabled; it is idempotent. Nothing is ever removed: a project may still use a setting.
//!
//! Only `rig`, `debug`, `authoring` and the crate root may read settings (`cargo xtask check
//! modules`); other modules are handed the values.

use godot::builtin::{GString, VarDictionary, Variant, VariantType};
use godot::classes::ProjectSettings;
use godot::meta::ToGodot;
use godot::obj::{EngineEnum, Singleton};
use godot::register::info::PropertyHint;

use crate::tier::Tier;

/// One project setting.
pub struct Setting {
    /// The full name, starting with `rheo/`.
    pub name: &'static str,
    /// The default value.
    pub default: SettingDefault,
    /// Shown without "Advanced Settings" in the project settings dialog.
    pub basic: bool,
}

/// The default value of a setting, which also fixes its type and editor hint.
#[derive(Clone, Copy)]
pub enum SettingDefault {
    /// One of a fixed list of string ids.
    Enum {
        /// The default id.
        value: &'static str,
        /// The ids, comma-separated, as the editor's enum hint takes them.
        ids: &'static str,
    },
    /// A folder path inside the project.
    Dir(&'static str),
}

impl SettingDefault {
    fn to_variant(self) -> Variant {
        match self {
            Self::Enum { value, .. } | Self::Dir(value) => GString::from(value).to_variant(),
        }
    }

    fn hint(self) -> (PropertyHint, &'static str) {
        match self {
            Self::Enum { ids, .. } => (PropertyHint::ENUM, ids),
            Self::Dir(_) => (PropertyHint::DIR, ""),
        }
    }
}

/// The tier a rig starts in until the game calls `set_tier` (RQ-36).
pub const DEFAULT_TIER: &str = "rheo/quality/default_tier";

/// Where `.ovcd` data and bakes are loaded from; the game owns the folder (RQ-36).
pub const DATA_FOLDER: &str = "rheo/data/folder";

/// The unit a game shows temperatures in (WX-32). Display only: the core always computes in
/// hundredths of a degree Celsius, and `RheoState` offers both units.
pub const TEMPERATURE_UNIT: &str = "rheo/general/temperature_unit";

/// Every project setting Rheo registers.
pub const SETTINGS: [Setting; 3] = [
    Setting {
        name: DEFAULT_TIER,
        default: SettingDefault::Enum {
            value: "medium",
            ids: "low,medium,high,very_high,ultra",
        },
        basic: true,
    },
    Setting {
        name: DATA_FOLDER,
        default: SettingDefault::Dir("res://rheo_data/"),
        basic: true,
    },
    Setting {
        name: TEMPERATURE_UNIT,
        default: SettingDefault::Enum {
            value: "celsius",
            ids: "celsius,fahrenheit",
        },
        basic: true,
    },
];

/// Registers every setting with its default, type, hint and initial value.
pub fn register() {
    let mut project = ProjectSettings::singleton();
    for setting in &SETTINGS {
        let default = setting.default.to_variant();
        if !project.has_setting(setting.name) {
            project.set_setting(setting.name, &default);
        }
        project.set_initial_value(setting.name, &default);
        project.set_as_basic(setting.name, setting.basic);
        let (hint, hint_string) = setting.default.hint();
        let mut info = VarDictionary::new();
        info.set("name", &GString::from(setting.name).to_variant());
        info.set("type", VariantType::STRING.ord);
        info.set("hint", hint.ord());
        info.set("hint_string", &GString::from(hint_string).to_variant());
        project.add_property_info(&info);
    }
}

/// The value of a string setting, or `default` when it is missing or not a string.
#[must_use]
pub fn get_string(name: &str, default: &str) -> GString {
    ProjectSettings::singleton()
        .get_setting(name)
        .try_to::<GString>()
        .unwrap_or_else(|_| GString::from(default))
}

/// The project's default tier; an unknown id gives `Tier::default()`.
#[must_use]
pub fn default_tier() -> Tier {
    Tier::from_id(&get_string(DEFAULT_TIER, Tier::default().id()).to_string()).unwrap_or_default()
}

/// Whether the project shows temperatures in degrees Fahrenheit; Celsius is the default and the
/// fallback for an unknown value.
#[must_use]
pub fn shows_fahrenheit() -> bool {
    get_string(TEMPERATURE_UNIT, "celsius") == "fahrenheit"
}

#[cfg(test)]
mod tests {
    use super::{SETTINGS, SettingDefault};
    use crate::tier::Tier;

    #[test]
    fn tier_ids_match_the_enum() {
        let Some(SettingDefault::Enum { value, ids }) = SETTINGS.first().map(|s| s.default) else {
            panic!("the first setting is the default tier");
        };
        let listed: Vec<&str> = ids.split(',').collect();
        let known: Vec<&str> = Tier::ALL.iter().map(|t| t.id()).collect();
        assert_eq!(listed, known);
        assert_eq!(value, Tier::default().id());
    }
}

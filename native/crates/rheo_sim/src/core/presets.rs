//! Weather presets: named states with stable `snake_case` ids (WI-005, spec §2.4), their
//! schedule data (WI-006) and the preset set the schedule draws from (WX-35).
//!
//! The preset system is modular. A preset is one table entry: its state values, its schedule
//! data (chance per season, spell length, tags, a temperature shift) and its wind speed. Follow
//! rules speak in tags, never in preset names, so adding a preset is adding one entry: to
//! [`PRESETS`] for a built-in one, or with [`PresetSet::with_preset`] for a game's own.
//!
//! The built-in ids are frozen in `frozen_names.toml`. A user preset is captured from any state
//! with [`UserPreset::capture`] ("save current state as preset"). The Godot `Resource` that
//! stores presets in a project belongs to `rheo::authoring::presets` (WT-008, RQ-51).
//!
//! The values, chances and lengths are Rheo's own first guesses, tuned by WT-011.

use std::borrow::Cow;

use crate::core::calendar::Season;
use crate::core::state::{RheoState, Wind};
use crate::error::SimError;
use crate::units::{CentiC, Dir8, MmPerTick, Q16, WorldMs};

/// A set of tags on a preset (WI-006). Follow rules and limiters read tags only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Tags(pub u16);

impl Tags {
    /// No tag.
    pub const NONE: Self = Self(0);
    /// A mostly open sky.
    pub const FAIR: Self = Self(1);
    /// Rain falls.
    pub const RAINY: Self = Self(1 << 1);
    /// Thunder and heavy rain.
    pub const STORMY: Self = Self(1 << 2);
    /// Fog on the ground.
    pub const FOGGY: Self = Self(1 << 3);
    /// Strong wind.
    pub const WINDY: Self = Self(1 << 4);
    /// Snow falls.
    pub const SNOWY: Self = Self(1 << 5);
    /// Dust or haze in the air.
    pub const DUSTY: Self = Self(1 << 6);
    /// Bad weather: short, rarer than mild weather, never twice in a row (WX-06).
    pub const BAD: Self = Self(1 << 7);

    /// Both sets together.
    #[must_use]
    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether the two sets share a tag.
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

/// The schedule data of a preset (WI-006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScheduleData {
    /// The relative chance of a spell of this preset, per season in [`Season::index`] order.
    /// Zero keeps the preset out of that season.
    pub chance: [u32; 4],
    /// The shortest spell, in game time.
    pub min_len: WorldMs,
    /// The longest spell, in game time.
    pub max_len: WorldMs,
    /// The weakest a spell may be: rain, snow, dust and thunder are scaled by a strength drawn
    /// per spell from this value up to 1.
    pub strength_min: Q16,
    /// The tags.
    pub tags: Tags,
    /// How much a spell of this preset shifts the air temperature.
    pub temperature: CentiC,
}

impl ScheduleData {
    /// The chance in `season`.
    #[must_use]
    pub fn chance_in(&self, season: Season) -> u32 {
        self.chance.get(season.index()).copied().unwrap_or(0)
    }
}

/// A preset: one entry of a preset set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    /// The stable id.
    pub id: Cow<'static, str>,
    /// The state values. The wind blows toward the south-east at [`Preset::wind_speed`].
    pub state: RheoState,
    /// The wind speed; the schedule turns the wind per spell and keeps this speed.
    pub wind_speed: MmPerTick,
    /// The schedule data.
    pub schedule: ScheduleData,
}

impl Preset {
    /// A preset from a state, a wind speed and schedule data, for a game's own entries.
    ///
    /// # Errors
    ///
    /// [`SimError::InvalidId`] when `id` is not a stable id (see [`is_stable_id`]).
    pub fn new(
        id: &str,
        state: &RheoState,
        wind_speed: MmPerTick,
        schedule: ScheduleData,
    ) -> Result<Self, SimError> {
        if !is_stable_id(id) {
            return Err(SimError::InvalidId);
        }
        Ok(Self {
            id: Cow::Owned(id.to_owned()),
            state: state.clamped(),
            wind_speed,
            schedule,
        })
    }

    /// Whether the preset carries any of `tags`.
    #[must_use]
    pub fn has(&self, tags: Tags) -> bool {
        self.schedule.tags.intersects(tags)
    }
}

/// A percentage as Q16. Input range: `0..=100`.
const fn pct(p: i32) -> Q16 {
    Q16(p * 65_536 / 100)
}

/// Game hours as world milliseconds.
const fn hours(h: i64) -> WorldMs {
    WorldMs(h * WorldMs::HOUR.0)
}

/// Schedule data from chances (spring, summer, autumn, winter), a spell length range in game
/// hours, the weakest strength in percent, tags and a temperature shift in degrees.
const fn sched(
    chance: [u32; 4],
    len_hours: (i64, i64),
    strength_min_pct: i32,
    tags: Tags,
    degrees: i32,
) -> ScheduleData {
    ScheduleData {
        chance,
        min_len: hours(len_hours.0),
        max_len: hours(len_hours.1),
        strength_min: pct(strength_min_pct),
        tags,
        temperature: CentiC::from_degrees(degrees),
    }
}

/// A built-in preset from percentages (cloud, fog, rain, snow, dust, thunder), a wind speed and
/// schedule data.
const fn preset(
    id: &'static str,
    f: [i32; 6],
    wind_mm_per_tick: i32,
    schedule: ScheduleData,
) -> Preset {
    let [cloud, fog, rain, snow, dust, thunder] = f;
    // South-east: equal east and south parts, |v| / √2 each (46341 is 1/√2 in Q16).
    let axis = wind_mm_per_tick * 46_341 / 65_536;
    Preset {
        id: Cow::Borrowed(id),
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
        schedule,
    }
}

/// Mild weather lasts 3 to 9 game hours: 5 to 15 real minutes at the game's rate (WX-15, WX-34).
const MILD: (i64, i64) = (3, 9);
/// Bad weather lasts 3 to 6 game hours: 5 to 10 real minutes (WX-06, WX-34).
const SHORT: (i64, i64) = (3, 6);

/// The built-in presets, in a fixed order. Never reorder or remove one; add new ones at the end.
///
/// Per entry: the id; cloud, fog, rain, snow, dust, thunder in percent; the wind in mm per tick
/// (8 mm per tick is about 1 m/s); then the schedule data: chances for spring, summer, autumn
/// and winter, the spell length in game hours, the weakest strength in percent, the tags and the
/// temperature shift in degrees Celsius.
pub static PRESETS: [Preset; 8] = [
    preset(
        "clear",
        [8, 0, 0, 0, 0, 0],
        17,
        sched([30, 36, 26, 24], MILD, 100, Tags::FAIR, 1),
    ),
    preset(
        "partly_cloudy",
        [40, 0, 0, 0, 0, 0],
        25,
        sched([30, 32, 28, 26], MILD, 100, Tags::NONE, 0),
    ),
    preset(
        "overcast",
        [90, 10, 0, 0, 0, 0],
        33,
        sched([16, 10, 20, 22], MILD, 100, Tags::NONE, -1),
    ),
    preset(
        "fog",
        [60, 85, 0, 0, 0, 0],
        8,
        sched([3, 1, 5, 5], MILD, 100, Tags::FOGGY, -1),
    ),
    preset(
        "rain",
        [95, 20, 60, 0, 0, 0],
        42,
        sched([9, 6, 10, 5], SHORT, 25, Tags::RAINY.with(Tags::BAD), -2),
    ),
    preset(
        "storm",
        [100, 25, 95, 0, 0, 80],
        117,
        sched(
            [2, 3, 2, 1],
            SHORT,
            80,
            Tags::RAINY
                .with(Tags::STORMY)
                .with(Tags::WINDY)
                .with(Tags::BAD),
            -3,
        ),
    ),
    preset(
        "snow",
        [90, 25, 0, 70, 0, 0],
        25,
        sched([0, 0, 1, 8], SHORT, 30, Tags::SNOWY.with(Tags::BAD), -7),
    ),
    preset(
        "dust",
        [20, 30, 0, 0, 80, 0],
        75,
        sched(
            [1, 4, 1, 0],
            SHORT,
            50,
            Tags::DUSTY.with(Tags::WINDY).with(Tags::BAD),
            3,
        ),
    ),
];

/// A follow rule (WI-008): after a preset with any tag of `after`, no preset with any tag of
/// `never` may come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FollowRule {
    /// The tags of the earlier preset.
    pub after: Tags,
    /// The tags the next preset must not have.
    pub never: Tags,
}

/// The built-in follow rules.
pub static RULES: [FollowRule; 4] = [
    // No storm out of a blue sky, and no blue sky right after one.
    FollowRule {
        after: Tags::FAIR,
        never: Tags::STORMY,
    },
    FollowRule {
        after: Tags::STORMY,
        never: Tags::FAIR,
    },
    // Snow and dust never meet.
    FollowRule {
        after: Tags::SNOWY,
        never: Tags::DUSTY,
    },
    FollowRule {
        after: Tags::DUSTY,
        never: Tags::SNOWY,
    },
];

/// The presets and rules a schedule draws from (WX-35).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetSet {
    presets: Cow<'static, [Preset]>,
    rules: Cow<'static, [FollowRule]>,
    max_cloud_jump: Q16,
}

impl PresetSet {
    /// The largest set: preset indices fit comfortably in every table.
    pub const MAX_PRESETS: usize = 256;

    /// The built-in set: [`PRESETS`], [`RULES`] and a cloud-cover jump of at most 62 % between
    /// two spells.
    pub const BUILTIN: Self = Self {
        presets: Cow::Borrowed(&PRESETS),
        rules: Cow::Borrowed(&RULES),
        max_cloud_jump: pct(62),
    };

    /// A set from presets and rules. `max_cloud_jump` is the largest step in cloud cover
    /// between two spells that follow each other.
    ///
    /// # Errors
    ///
    /// [`SimError::InvalidId`] for an id that is not stable or is used twice,
    /// [`SimError::OutOfRange`] for an empty or over-large set.
    pub fn new(
        presets: Vec<Preset>,
        rules: Vec<FollowRule>,
        max_cloud_jump: Q16,
    ) -> Result<Self, SimError> {
        if presets.is_empty() || presets.len() > Self::MAX_PRESETS {
            return Err(SimError::OutOfRange("PresetSet size"));
        }
        for (i, a) in presets.iter().enumerate() {
            if !is_stable_id(&a.id) || presets.iter().skip(i + 1).any(|b| b.id == a.id) {
                return Err(SimError::InvalidId);
            }
        }
        Ok(Self {
            presets: Cow::Owned(presets),
            rules: Cow::Owned(rules),
            max_cloud_jump: max_cloud_jump.clamp_unit(),
        })
    }

    /// This set with one more preset at the end.
    ///
    /// # Errors
    ///
    /// As [`PresetSet::new`].
    pub fn with_preset(self, preset: Preset) -> Result<Self, SimError> {
        let mut presets = self.presets.into_owned();
        presets.push(preset);
        Self::new(presets, self.rules.into_owned(), self.max_cloud_jump)
    }

    /// This set with one more follow rule.
    #[must_use]
    pub fn with_rule(mut self, rule: FollowRule) -> Self {
        self.rules.to_mut().push(rule);
        self
    }

    /// The presets, in index order.
    #[must_use]
    pub fn presets(&self) -> &[Preset] {
        &self.presets
    }

    /// The follow rules.
    #[must_use]
    pub fn rules(&self) -> &[FollowRule] {
        &self.rules
    }

    /// The largest step in cloud cover between two spells.
    #[must_use]
    pub fn max_cloud_jump(&self) -> Q16 {
        self.max_cloud_jump
    }

    /// The preset at `index`.
    ///
    /// # Errors
    ///
    /// [`SimError::UnknownId`] for an index outside the set.
    pub fn get(&self, index: usize) -> Result<&Preset, SimError> {
        self.presets.get(index).ok_or(SimError::UnknownId)
    }

    /// The index of the preset with id `id`.
    #[must_use]
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.presets.iter().position(|p| p.id == id)
    }
}

impl Default for PresetSet {
    fn default() -> Self {
        Self::BUILTIN
    }
}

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
    use super::{PRESETS, Preset, PresetSet, Tags, UserPreset, by_id, is_stable_id};
    use crate::core::state::RheoState;
    use crate::units::{MmPerTick, Q16};

    #[test]
    fn ids_are_unique_and_stable() {
        for (i, a) in PRESETS.iter().enumerate() {
            assert!(is_stable_id(&a.id), "{}", a.id);
            assert!(PRESETS.iter().skip(i + 1).all(|b| b.id != a.id));
        }
        assert_eq!(by_id("storm").map(|p| p.id.as_ref()), Some("storm"));
        assert!(by_id("Storm").is_none());
    }

    #[test]
    fn bad_weather_is_shorter_and_rarer_than_mild() {
        let bad: Vec<&Preset> = PRESETS.iter().filter(|p| p.has(Tags::BAD)).collect();
        let mild: Vec<&Preset> = PRESETS.iter().filter(|p| !p.has(Tags::BAD)).collect();
        for season in 0..4 {
            let sum = |ps: &[&Preset]| -> u32 {
                ps.iter()
                    .filter_map(|p| p.schedule.chance.get(season))
                    .sum()
            };
            assert!(sum(&bad) * 4 < sum(&mild), "season {season}");
        }
        let longest_bad = bad.iter().map(|p| p.schedule.max_len).max();
        let longest_mild = mild.iter().map(|p| p.schedule.max_len).max();
        assert!(longest_bad < longest_mild);
    }

    #[test]
    fn a_set_takes_a_new_preset() {
        let haze = RheoState {
            dust: Q16(20_000),
            ..RheoState::default()
        };
        let schedule = PRESETS.first().map(|p| p.schedule);
        let preset = schedule.and_then(|s| Preset::new("haze", &haze, MmPerTick(20), s).ok());
        assert!(preset.is_some());
        let set = preset.and_then(|p| PresetSet::BUILTIN.with_preset(p).ok());
        assert_eq!(set.as_ref().and_then(|s| s.index_of("haze")), Some(8));
        assert_eq!(set.as_ref().and_then(|s| s.index_of("clear")), Some(0));
        // The same id twice is refused.
        let twice = schedule
            .and_then(|s| Preset::new("clear", &haze, MmPerTick(20), s).ok())
            .map(|p| PresetSet::BUILTIN.with_preset(p));
        assert!(twice.is_some_and(|r| r.is_err()));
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

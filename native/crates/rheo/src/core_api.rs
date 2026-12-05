//! `RheoCore`, `RheoState`, `RheoSpell` and `RheoTimeOfDay`: the GDScript face of
//! `rheo_sim::core` (spec §2.3).
//!
//! `RheoCore` holds pure static functions of seed and world time; `RheoState` is a read-only
//! snapshot of the weather at one moment; `RheoSpell` is one spell of a forecast. Every value
//! crosses as an integer (Q16 fractions, millimetres per tick, hundredths of a degree), so
//! GDScript game code can stay deterministic too.

pub mod time_of_day;

pub use time_of_day::RheoTimeOfDay;

use godot::prelude::{
    Array, GString, Gd, GodotClass, PackedInt32Array, PackedStringArray, godot_api, godot_error,
};
use rheo_sim::core::ambience;
use rheo_sim::core::forecast::{ForecastSpell, forecast};
use rheo_sim::core::presets::{self, PresetSet};
use rheo_sim::core::schedule::{Config, Mix, check};
use rheo_sim::core::signals::RainClass;
use rheo_sim::core::sky_time::sky_time;
use rheo_sim::core::state::RheoState as SimState;
use rheo_sim::core::state_at::weather_at;
use rheo_sim::core::timeline::Weather;
use rheo_sim::math::int::{bits_i64, bits_u64};
use rheo_sim::units::{Q16, WorldMs};

/// The id of the built-in preset at `index`, or an empty string.
fn preset_id(index: usize) -> GString {
    presets::by_index(index).map_or_else(GString::new, |p| GString::from(p.id.as_ref()))
}

/// Pure functions of seed and world time (spec §2.3). No node, no signal, no engine time.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoCore;

#[godot_api]
impl RheoCore {
    /// One game day in world milliseconds (24 game hours).
    #[constant]
    const DAY_MS: i64 = WorldMs::DAY.0;

    /// The weather at `day` and `time_of_day_ms` for `seed`. A time outside one day rolls
    /// into the previous or next days. Day 0 is 1 June 2027 (WX-31). Returns null (and logs an
    /// error) only when the time is too far from day 0 to represent.
    #[func]
    fn state_at(seed: i64, day: i64, time_of_day_ms: i64) -> Option<Gd<RheoState>> {
        match weather_at(bits_u64(seed), day, WorldMs(time_of_day_ms)) {
            Ok(weather) => Some(RheoState::wrap_weather(weather)),
            Err(e) => {
                godot_error!("RheoCore.state_at({seed}, {day}, {time_of_day_ms}): {e}");
                None
            }
        }
    }

    /// Sun, moon, stars and the sky look at `day` and `time_of_day_ms` for `seed` (WT-004). A
    /// time outside one day rolls into the previous or next days. Returns null (and logs an
    /// error) only when the time is too far from day 0 to represent.
    #[func]
    fn time_of_day_at(seed: i64, day: i64, time_of_day_ms: i64) -> Option<Gd<RheoTimeOfDay>> {
        match sky_time(bits_u64(seed), day, WorldMs(time_of_day_ms)) {
            Ok(sky) => Some(RheoTimeOfDay::wrap(sky)),
            Err(e) => {
                godot_error!("RheoCore.time_of_day_at({seed}, {day}, {time_of_day_ms}): {e}");
                None
            }
        }
    }

    /// The forecast (WI-009, WX-33): the spell that runs at `day` and `time_of_day_ms` and the
    /// spells after it, `count` in all (at most 64). It is exactly what then happens. Returns
    /// an empty array (and logs an error) when the time is too far from day 0 to represent.
    #[func]
    fn forecast(seed: i64, day: i64, time_of_day_ms: i64, count: i64) -> Array<Gd<RheoSpell>> {
        let count = usize::try_from(count).unwrap_or(0);
        match forecast(bits_u64(seed), day, WorldMs(time_of_day_ms), count) {
            Ok(spells) => spells.into_iter().map(RheoSpell::wrap).collect(),
            Err(e) => {
                godot_error!("RheoCore.forecast({seed}, {day}, {time_of_day_ms}, {count}): {e}");
                Array::new()
            }
        }
    }

    /// The schedule check (WI-008): one sentence per dead end, unreachable preset or spell
    /// length problem in the built-in preset set. Empty when the set is sound.
    #[func]
    fn check_schedule() -> PackedStringArray {
        let set = PresetSet::BUILTIN;
        check::check(&set)
            .iter()
            .map(|issue| GString::from(&issue.describe(&set)))
            .collect()
    }

    /// The ids of the ambience items (WI-020), in their fixed order.
    #[func]
    fn ambience_ids() -> PackedStringArray {
        ambience::ITEMS
            .iter()
            .map(|item| GString::from(item.id))
            .collect()
    }

    /// The level of each ambience item (Q16) at `day` and `time_of_day_ms` for `seed`, in the
    /// order of `ambience_ids()`. Empty (with a logged error) when the time cannot be
    /// represented.
    #[func]
    fn ambience_at(seed: i64, day: i64, time_of_day_ms: i64) -> PackedInt32Array {
        let levels =
            rheo_sim::core::world_time::WorldTime::normalised(day, WorldMs(time_of_day_ms))
                .and_then(|t| {
                    let weather = weather_at(bits_u64(seed), t.day, t.time_of_day)?;
                    ambience::levels(
                        &Config::BUILTIN,
                        &ambience::ITEMS,
                        bits_u64(seed),
                        t.day,
                        t.time_of_day,
                        &weather,
                    )
                });
        match levels {
            Ok(levels) => levels.iter().map(|level| level.0).collect(),
            Err(e) => {
                godot_error!("RheoCore.ambience_at({seed}, {day}, {time_of_day_ms}): {e}");
                PackedInt32Array::new()
            }
        }
    }

    /// The ids of the built-in weather presets, in their fixed order.
    #[func]
    fn preset_ids() -> PackedStringArray {
        presets::PRESETS
            .iter()
            .map(|p| GString::from(p.id.as_ref()))
            .collect()
    }

    /// The state of the built-in preset `id`, or null for an unknown id.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn preset(id: GString) -> Option<Gd<RheoState>> {
        let index = PresetSet::BUILTIN.index_of(&id.to_string())?;
        presets::by_index(index).map(|p| RheoState::wrap_preset(index, p.state))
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

/// A read-only snapshot of the weather at one moment (WI-001, WX-17): the small state, the
/// surface state, the temperature and the preset weights. Fractions are Q16 (65536 = 1.0); the
/// wind is in millimetres per tick, Godot axes (`x` east, `z` south); temperatures are in
/// hundredths of a degree.
///
/// It has no constructor in GDScript: only `RheoCore` makes one (RQ-50).
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct RheoState {
    weather: Weather,
}

impl RheoState {
    /// Wraps a moment of weather for GDScript.
    #[must_use]
    pub fn wrap_weather(weather: Weather) -> Gd<Self> {
        Gd::from_object(Self { weather })
    }

    /// Wraps the state of the preset at `index`: a dry surface, 0 °C, the preset at full
    /// weight.
    #[must_use]
    pub fn wrap_preset(index: usize, state: SimState) -> Gd<Self> {
        Self::wrap_weather(Weather {
            state,
            mix: Mix {
                from: index,
                to: index,
                t: Q16::ONE,
            },
            ..Weather::default()
        })
    }

    /// The core state inside.
    #[must_use]
    pub fn inner(&self) -> &SimState {
        &self.weather.state
    }

    /// The whole moment of weather inside.
    #[must_use]
    pub fn weather(&self) -> &Weather {
        &self.weather
    }
}

#[godot_api]
impl RheoState {
    /// Cloud cover, Q16.
    #[func]
    fn cloud_q16(&self) -> i32 {
        self.weather.state.cloud.0
    }

    /// Fog density, Q16.
    #[func]
    fn fog_q16(&self) -> i32 {
        self.weather.state.fog.0
    }

    /// Rain intensity, Q16.
    #[func]
    fn rain_q16(&self) -> i32 {
        self.weather.state.rain.0
    }

    /// Snow intensity, Q16.
    #[func]
    fn snow_q16(&self) -> i32 {
        self.weather.state.snow.0
    }

    /// Dust in the air, Q16.
    #[func]
    fn dust_q16(&self) -> i32 {
        self.weather.state.dust.0
    }

    /// Thunder activity, Q16.
    #[func]
    fn thunder_q16(&self) -> i32 {
        self.weather.state.thunder.0
    }

    /// Wind toward the east, millimetres per tick.
    #[func]
    fn wind_x_mm_per_tick(&self) -> i32 {
        self.weather.state.wind.x.0
    }

    /// Wind toward the south, millimetres per tick.
    #[func]
    fn wind_z_mm_per_tick(&self) -> i32 {
        self.weather.state.wind.z.0
    }

    /// The wind's direction in eight steps (0 north, clockwise), or −1 for no wind.
    #[func]
    fn wind_dir8(&self) -> i32 {
        self.weather
            .state
            .wind
            .dir8()
            .map_or(-1, |d| i32::from(d.get()))
    }

    /// Surface wetness, Q16 (WI-002).
    #[func]
    fn wetness_q16(&self) -> i32 {
        self.weather.surface.wetness.0
    }

    /// Puddle level, Q16.
    #[func]
    fn puddles_q16(&self) -> i32 {
        self.weather.surface.puddles.0
    }

    /// Snow cover on the ground, Q16.
    #[func]
    fn snow_cover_q16(&self) -> i32 {
        self.weather.surface.snow_cover.0
    }

    /// The air temperature in hundredths of a degree Celsius (WX-32).
    #[func]
    fn temperature_centi_c(&self) -> i32 {
        self.weather.temperature.0
    }

    /// The air temperature in hundredths of a degree Fahrenheit, for display. The project
    /// setting `rheo/general/temperature_unit` says which unit a game shows.
    #[func]
    fn temperature_centi_f(&self) -> i32 {
        self.weather.temperature.to_centi_f()
    }

    /// The season: `spring`, `summer`, `autumn` or `winter`.
    #[func]
    fn season(&self) -> GString {
        GString::from(self.weather.season.id())
    }

    /// How hard it rains: `none`, `drizzle`, `light`, `moderate`, `heavy` or `storm` (WI-018).
    #[func]
    fn rain_class(&self) -> GString {
        GString::from(RainClass::of(self.weather.state.rain).id())
    }

    /// The current weather: the id of the preset with the highest weight (WI-007).
    #[func]
    fn current_preset(&self) -> GString {
        preset_id(self.weather.mix.dominant())
    }

    /// The preset the weather is turning into, or has turned into.
    #[func]
    fn next_preset(&self) -> GString {
        preset_id(self.weather.mix.to)
    }

    /// The weight of the preset `id`, Q16. At most two presets have a weight at once, and the
    /// weights add up to 65536. Zero for an unknown id.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn preset_weight_q16(&self, id: GString) -> i32 {
        PresetSet::BUILTIN
            .index_of(&id.to_string())
            .map_or(0, |index| self.weather.mix.weight_of(index).0)
    }

    /// An FNV-1a 64 checksum of every value, as a signed 64-bit integer.
    #[func]
    fn checksum(&self) -> i64 {
        bits_i64(self.weather.checksum())
    }

    /// Whether both snapshots hold the same values. False for null.
    #[func]
    fn equals(&self, other: Option<Gd<RheoState>>) -> bool {
        other.is_some_and(|o| self.weather == o.bind().weather)
    }
}

/// One spell of a forecast (WI-009, WX-33): a preset held for a while, with its times and its
/// strength. Times are a day and world milliseconds within it, as `RheoCore.state_at` takes
/// them.
///
/// It has no constructor in GDScript: only `RheoCore.forecast` makes one.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct RheoSpell {
    spell: ForecastSpell,
}

impl RheoSpell {
    /// Wraps a forecast spell for GDScript.
    #[must_use]
    pub fn wrap(spell: ForecastSpell) -> Gd<Self> {
        Gd::from_object(Self { spell })
    }
}

#[godot_api]
impl RheoSpell {
    /// The id of the spell's preset.
    #[func]
    fn preset(&self) -> GString {
        preset_id(self.spell.preset)
    }

    /// The day the spell starts on: the transition into it begins.
    #[func]
    fn start_day(&self) -> i64 {
        self.spell.start.day
    }

    /// The time of day the spell starts at, in world milliseconds.
    #[func]
    fn start_ms(&self) -> i64 {
        self.spell.start.time_of_day.0
    }

    /// The day the transition is over on.
    #[func]
    fn settled_day(&self) -> i64 {
        self.spell.settled.day
    }

    /// The time of day the transition is over at, in world milliseconds.
    #[func]
    fn settled_ms(&self) -> i64 {
        self.spell.settled.time_of_day.0
    }

    /// The day the spell ends on and the next one starts.
    #[func]
    fn end_day(&self) -> i64 {
        self.spell.end.day
    }

    /// The time of day the spell ends at, in world milliseconds.
    #[func]
    fn end_ms(&self) -> i64 {
        self.spell.end.time_of_day.0
    }

    /// The spell's strength, Q16: the scale of its rain, snow, dust and thunder.
    #[func]
    fn strength_q16(&self) -> i32 {
        self.spell.strength.0
    }

    /// The rain intensity once the spell has settled, Q16.
    #[func]
    fn rain_q16(&self) -> i32 {
        self.spell.peak.rain.0
    }

    /// The snow intensity once the spell has settled, Q16.
    #[func]
    fn snow_q16(&self) -> i32 {
        self.spell.peak.snow.0
    }

    /// Cloud cover once the spell has settled, Q16.
    #[func]
    fn cloud_q16(&self) -> i32 {
        self.spell.peak.cloud.0
    }

    /// Fog density once the spell has settled, Q16.
    #[func]
    fn fog_q16(&self) -> i32 {
        self.spell.peak.fog.0
    }

    /// Dust in the air once the spell has settled, Q16.
    #[func]
    fn dust_q16(&self) -> i32 {
        self.spell.peak.dust.0
    }

    /// Thunder activity once the spell has settled, Q16.
    #[func]
    fn thunder_q16(&self) -> i32 {
        self.spell.peak.thunder.0
    }

    /// How hard it rains once the spell has settled: `none`, `drizzle`, `light`, `moderate`,
    /// `heavy` or `storm`.
    #[func]
    fn rain_class(&self) -> GString {
        GString::from(self.spell.rain.id())
    }

    /// The air temperature once the spell has settled, in hundredths of a degree Celsius.
    #[func]
    fn temperature_centi_c(&self) -> i32 {
        self.spell.temperature.0
    }

    /// The air temperature once the spell has settled, in hundredths of a degree Fahrenheit.
    #[func]
    fn temperature_centi_f(&self) -> i32 {
        self.spell.temperature.to_centi_f()
    }
}

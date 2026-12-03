//! The ambience layer (WI-020): a second, lighter schedule beside the weather, for steam,
//! blowing litter, pollen and fireflies.
//!
//! Each item has a level per two-hour slot, drawn from (seed, day, slot, item) alone, and gates
//! that fade it by time of day, rain, temperature and wind. Like the weather it is a pure
//! function of seed and world time. Adding an item is adding one entry to [`ITEMS`].

use crate::core::calendar::Season;
use crate::core::schedule::Config;
use crate::core::timeline::Weather;
use crate::error::SimError;
use crate::hash::fnv::Fnv64;
use crate::math::int::{floor_div, posmod};
use crate::rng::{Pcg32, streams};
use crate::units::{CentiC, MmPerTick, Q16, WorldMs};

/// The time between two ambience keys: two game hours.
pub const SLOT: WorldMs = WorldMs(2 * WorldMs::HOUR.0);
/// Slots per day.
const SLOTS_PER_DAY: i64 = 12;
/// How long a time-of-day window takes to open and close: one game hour.
const WINDOW_RAMP: i64 = WorldMs::HOUR.0;
/// The weakest an active slot is: 40 %.
const LEVEL_MIN: u32 = 26_214;

/// One ambience item and its gates. `None` means the gate is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmbienceItem {
    /// The stable id.
    pub id: &'static str,
    /// The chance that a slot is active, per season in [`Season::index`] order.
    pub chance: [Q16; 4],
    /// The game hours (from, to) it shows in; the window may wrap past midnight.
    pub hours: Option<(u8, u8)>,
    /// The rain intensity at which it is gone.
    pub gone_in_rain: Option<Q16>,
    /// It needs air warmer than this; it fades in over the 5 °C above.
    pub warmer_than: Option<CentiC>,
    /// It needs air colder than this; it fades in over the 5 °C below.
    pub colder_than: Option<CentiC>,
    /// It needs wind; it is at full strength from this speed on.
    pub full_wind: Option<MmPerTick>,
}

const fn pct(p: i32) -> Q16 {
    Q16(p * 65_536 / 100)
}

/// The built-in items, in a fixed order. Never reorder or remove one; add new ones at the end.
pub const ITEMS: [AmbienceItem; 4] = [
    // Steam from vents and drains: in cool air, any time.
    AmbienceItem {
        id: "steam",
        chance: [pct(40), pct(15), pct(50), pct(70)],
        hours: None,
        gone_in_rain: None,
        warmer_than: None,
        colder_than: Some(CentiC(1_400)),
        full_wind: None,
    },
    // Litter and leaves on the move: needs wind, not rain.
    AmbienceItem {
        id: "litter",
        chance: [pct(40), pct(30), pct(60), pct(40)],
        hours: None,
        gone_in_rain: Some(pct(30)),
        warmer_than: None,
        colder_than: None,
        full_wind: Some(MmPerTick(48)),
    },
    // Pollen: dry, warm days in spring and summer.
    AmbienceItem {
        id: "pollen",
        chance: [pct(60), pct(30), pct(0), pct(0)],
        hours: Some((8, 19)),
        gone_in_rain: Some(pct(10)),
        warmer_than: Some(CentiC(1_000)),
        colder_than: None,
        full_wind: None,
    },
    // Fireflies: warm, dry nights.
    AmbienceItem {
        id: "fireflies",
        chance: [pct(10), pct(55), pct(10), pct(0)],
        hours: Some((21, 3)),
        gone_in_rain: Some(pct(10)),
        warmer_than: Some(CentiC(1_300)),
        colder_than: None,
        full_wind: None,
    },
];

/// `value / full` clamped to `0..=1`, in Q16. `full` is positive.
fn ratio(value: i64, full: i64) -> Q16 {
    let full = full.max(1);
    Q16(i32::try_from((value.clamp(0, full) << Q16::SHIFT) / full).unwrap_or(0))
}

/// How open a time-of-day window is: 1 inside, ramping over an hour at each edge.
fn window(time_of_day: WorldMs, hours: (u8, u8)) -> Q16 {
    let from = i64::from(hours.0) * WorldMs::HOUR.0;
    let to = i64::from(hours.1) * WorldMs::HOUR.0;
    let length = posmod(to - from, WorldMs::DAY.0).unwrap_or(0);
    let into = posmod(time_of_day.0 - from, WorldMs::DAY.0).unwrap_or(0);
    if into >= length {
        return Q16::ZERO;
    }
    ratio(into.min(length - into), WINDOW_RAMP)
}

/// The level of `item` (index `index`) at the start of slot `slot` of `day`.
fn key(
    config: &Config,
    seed: u64,
    day: i64,
    slot: i64,
    index: u64,
    item: &AmbienceItem,
) -> Result<Q16, SimError> {
    let season: Season = config.season_of(day)?;
    let chance = item
        .chance
        .get(season.index())
        .copied()
        .unwrap_or(Q16::ZERO);
    let stream_seed = Fnv64::new()
        .u64(seed)
        .i64(day)
        .i64(slot)
        .u64(index)
        .finish();
    let mut rng = Pcg32::new(stream_seed, streams::AMBIENCE);
    let active = rng.next_bounded(65_536)? < u32::try_from(chance.0).unwrap_or(0);
    let level = LEVEL_MIN + rng.next_bounded(65_536 - LEVEL_MIN + 1)?;
    Ok(if active {
        Q16(i32::try_from(level).unwrap_or(0))
    } else {
        Q16::ZERO
    })
}

/// How open the weather gates of `item` are under `weather`.
fn gates(item: &AmbienceItem, time_of_day: WorldMs, weather: &Weather) -> Q16 {
    let mut open = Q16::ONE;
    if let Some(hours) = item.hours {
        open = open.saturating_mul(window(time_of_day, hours));
    }
    if let Some(gone) = item.gone_in_rain {
        let wet = i64::from(weather.state.rain.0.max(weather.state.snow.0));
        open = open.saturating_mul(Q16(Q16::ONE.0 - ratio(wet, i64::from(gone.0)).0));
    }
    let temperature = i64::from(weather.temperature.0);
    if let Some(floor) = item.warmer_than {
        open = open.saturating_mul(ratio(temperature - i64::from(floor.0), 500));
    }
    if let Some(ceiling) = item.colder_than {
        open = open.saturating_mul(ratio(i64::from(ceiling.0) - temperature, 500));
    }
    if let Some(full) = item.full_wind {
        let wind = weather.state.wind;
        let speed = i64::from(wind.x.0).abs().max(i64::from(wind.z.0).abs());
        open = open.saturating_mul(ratio(speed, i64::from(full.0)));
    }
    open
}

/// The level of each item of `items` at `time_of_day` of `day`, in the order of `items`.
/// Input range: `time_of_day` in `0..WorldMs::DAY`; `weather` is the weather at that moment.
///
/// # Errors
///
/// [`SimError::OutOfRange`] for a time outside the day or a day outside the calendar.
pub fn levels(
    config: &Config,
    items: &[AmbienceItem],
    seed: u64,
    day: i64,
    time_of_day: WorldMs,
    weather: &Weather,
) -> Result<Vec<Q16>, SimError> {
    if !(0..WorldMs::DAY.0).contains(&time_of_day.0) {
        return Err(SimError::OutOfRange("ambience::levels time_of_day"));
    }
    let slot = floor_div(time_of_day.0, SLOT.0)?;
    let t = Q16(i32::try_from(floor_div(
        (time_of_day.0 - slot * SLOT.0) << Q16::SHIFT,
        SLOT.0,
    )?)
    .map_err(|_| SimError::Overflow("ambience::levels"))?);
    // The key after the day's last slot is the next day's first.
    let (next_day, next_slot) = if slot + 1 == SLOTS_PER_DAY {
        (
            day.checked_add(1)
                .ok_or(SimError::Overflow("ambience::levels"))?,
            0,
        )
    } else {
        (day, slot + 1)
    };
    let mut out = Vec::with_capacity(items.len());
    for (index, item) in (0_u64..).zip(items.iter()) {
        let from = key(config, seed, day, slot, index, item)?;
        let to = key(config, seed, next_day, next_slot, index, item)?;
        out.push(Q16::lerp(from, to, t).saturating_mul(gates(item, time_of_day, weather)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{ITEMS, SLOT, levels, window};
    use crate::core::schedule::Config;
    use crate::core::timeline::Weather;
    use crate::units::{CentiC, Q16, WorldMs};

    fn hour(h: i64) -> WorldMs {
        WorldMs(h * WorldMs::HOUR.0)
    }

    #[test]
    fn windows_wrap_past_midnight() {
        assert_eq!(window(hour(12), (8, 19)), Q16::ONE);
        assert_eq!(window(hour(8), (8, 19)), Q16::ZERO);
        assert_eq!(window(hour(20), (8, 19)), Q16::ZERO);
        assert_eq!(window(hour(23), (21, 3)), Q16::ONE);
        assert_eq!(window(hour(1), (21, 3)), Q16::ONE);
        assert_eq!(window(hour(12), (21, 3)), Q16::ZERO);
        assert_eq!(
            window(WorldMs(hour(21).0 + 1_800_000), (21, 3)),
            Q16(32_768)
        );
    }

    #[test]
    fn rain_and_cold_close_the_gates() {
        let cfg = Config::BUILTIN;
        let warm_night = Weather {
            temperature: CentiC(2_200),
            ..Weather::default()
        };
        let wet = {
            let mut w = warm_night;
            w.state.rain = Q16(30_000);
            w
        };
        let firefly = |w: &Weather, day: i64| {
            levels(&cfg, &ITEMS, 5, day, hour(23), w)
                .ok()
                .and_then(|l| l.get(3).copied())
        };
        // Day 0 is in June: some summer night within a month has fireflies.
        assert!((0..30).any(|d| firefly(&warm_night, d).is_some_and(|l| l.0 > 0)));
        assert!((0..30).all(|d| firefly(&wet, d) == Some(Q16::ZERO)));
        // Day 214 is in January: none.
        assert!((214..244).all(|d| firefly(&warm_night, d) == Some(Q16::ZERO)));
    }

    proptest::proptest! {
        /// Pure, in range, and continuous across midnight.
        #[test]
        fn levels_are_pure_and_join(seed in proptest::prelude::any::<u64>(), day in -3_000_i64..3_000) {
            let cfg = Config::BUILTIN;
            let w = Weather { temperature: CentiC(1_500), ..Weather::default() };
            let end = levels(&cfg, &ITEMS, seed, day, WorldMs(WorldMs::DAY.0 - 1), &w);
            let start = levels(&cfg, &ITEMS, seed, day + 1, WorldMs(0), &w);
            proptest::prop_assert!(end.is_ok() && start.is_ok());
            proptest::prop_assert_eq!(&start, &levels(&cfg, &ITEMS, seed, day + 1, WorldMs(0), &w));
            for (a, b) in end.unwrap_or_default().iter().zip(start.unwrap_or_default().iter()) {
                proptest::prop_assert!((0..=65_536).contains(&a.0));
                // Hour windows that open at midnight aside, the levels meet.
                proptest::prop_assert!((a.0 - b.0).abs() <= 2, "{} {}", a.0, b.0);
            }
            proptest::prop_assert!(levels(&cfg, &ITEMS, seed, day, WorldMs(SLOT.0 * 12), &w).is_err());
        }
    }
}

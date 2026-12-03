//! The day timeline (WI-003, WI-004, WI-026): everything about one day's weather, built once
//! from a seed and a day index. Evaluation at any time of day is a lookup and an integer blend.
//!
//! A timeline holds the day's spells (`core::schedule`), its temperature base (`core::climate`)
//! and the surface keyframes (`core::surface`). All of it depends only on the seed, the day and
//! its neighbours, so a seek is free and no save data is needed (WI-024).
//!
//! **The surface without history.** Wetness, puddles and snow cover have a memory, but the
//! timeline must not depend on how one got here. So the surface is stepped along two chains.
//! One starts dry three days before today, the other a day later; both run through today. A
//! keyframe is their blend, shifting from the first to the second over the day. The day's last
//! keyframe is then exactly the next day's first. The surface remembers everything since the
//! start of the day before yesterday in full; what fell the day before that fades out over
//! today, so nothing is older than three to four days. Rain water and puddles dry well within
//! that. Snow cover in a long frost is the one thing that would last longer: it fades when it
//! is three to four days old, even when nothing melts it.

use crate::core::calendar::Season;
use crate::core::climate::{self, ClimateDay};
use crate::core::schedule::{self, Config, DaySchedule, Mix};
use crate::core::state::RheoState;
use crate::core::surface::{STEP, STEPS_PER_DAY, Surface};
use crate::error::SimError;
use crate::hash::fnv::Fnv64;
use crate::math::int::floor_div;
use crate::units::{CentiC, Q16, WorldMs};

/// How many days before today the surface's long chain starts dry.
pub const LOOKBACK_DAYS: i64 = 3;
/// [`STEPS_PER_DAY`] as an `i64`, for the maths below.
const STEPS_PER_DAY_I64: i64 = 96;
const _: () = assert!(STEPS_PER_DAY == 96 && STEPS_PER_DAY_I64 == 96);

/// The weather at one moment: both layers (WX-17), the surface, the temperature and the season.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Weather {
    /// The small state every module reads, with the rain-to-snow shift applied.
    pub state: RheoState,
    /// The slow surface state.
    pub surface: Surface,
    /// The air temperature.
    pub temperature: CentiC,
    /// The preset weights.
    pub mix: Mix,
    /// The season.
    pub season: Season,
}

impl Weather {
    /// An FNV-1a 64 checksum of every value, in declaration order.
    #[must_use]
    pub fn checksum(&self) -> u64 {
        let index = |i: usize| u64::try_from(i).unwrap_or(u64::MAX);
        let h = Fnv64::new().u64(self.state.checksum());
        self.surface
            .hash_into(h)
            .i32(self.temperature.0)
            .u64(index(self.mix.from))
            .u64(index(self.mix.to))
            .i32(self.mix.t.0)
            .u64(index(self.season.index()))
            .finish()
    }
}

/// The air at a time of day: the sky with the climate applied, before the surface.
fn air(
    schedule: &DaySchedule,
    climate: ClimateDay,
    time_of_day: WorldMs,
) -> Result<(RheoState, CentiC, Mix), SimError> {
    let sky = schedule.sky(time_of_day)?;
    let temperature = climate.temperature(time_of_day, sky.state.cloud, sky.temperature);
    Ok((
        climate::shift_rain_to_snow(&sky.state, temperature),
        temperature,
        sky.mix,
    ))
}

/// One day of weather.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayTimeline {
    seed: u64,
    schedule: DaySchedule,
    climate: ClimateDay,
    /// [`STEPS_PER_DAY`] keyframes plus the first of the next day.
    surface: Vec<Surface>,
}

impl DayTimeline {
    /// Builds `day` for `seed` from the built-in presets and the default calendar.
    ///
    /// # Errors
    ///
    /// As [`DayTimeline::build_with`].
    pub fn build(seed: u64, day: i64) -> Result<Self, SimError> {
        Self::build_with(&Config::BUILTIN, seed, day)
    }

    /// Builds `day` for `seed`. Input range: any seed; a day whose neighbours (four days back,
    /// one ahead) the calendar handles.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] or [`SimError::OutOfRange`] outside that range, or for a preset
    /// set that `schedule::check` rejects.
    pub fn build_with(config: &Config, seed: u64, day: i64) -> Result<Self, SimError> {
        let overflow = SimError::Overflow("DayTimeline::build");
        // The spells of the days the surface looks back on, of the day before them (for the
        // first transition), and of today.
        let first = day.checked_sub(LOOKBACK_DAYS).ok_or(overflow)?;
        let mut chains = Vec::new();
        for d in first.checked_sub(1).ok_or(overflow)?..=day {
            chains.push(schedule::chain(config, seed, d)?);
        }
        let mut days = Vec::new();
        for (pair, d) in chains.windows(2).zip(first..) {
            let [before, spells] = pair else {
                return Err(SimError::OutOfRange("DayTimeline::build"));
            };
            days.push((
                DaySchedule::from_chains(config, d, before, spells.clone())?,
                ClimateDay::build(config, seed, d)?,
            ));
        }
        let (schedule, climate) = days
            .pop()
            .ok_or(SimError::OutOfRange("DayTimeline::build"))?;

        // The long chain starts dry at the start of the lookback, the short one a day later.
        let mut long = Surface::DRY;
        let mut short = Surface::DRY;
        for (index, (earlier, its_climate)) in days.iter().enumerate() {
            let mut time = WorldMs(0);
            for _ in 0..STEPS_PER_DAY {
                let (state, temperature, _) = air(earlier, *its_climate, time)?;
                long = long.step(&state, temperature);
                if index > 0 {
                    short = short.step(&state, temperature);
                }
                time = WorldMs(time.0 + STEP.0);
            }
        }
        // Both chains through today; each keyframe shifts from the long to the short one.
        let mut surface = Vec::with_capacity(STEPS_PER_DAY + 1);
        surface.push(long);
        let mut time = WorldMs(0);
        for step in 1..=STEPS_PER_DAY_I64 {
            let (state, temperature, _) = air(&schedule, climate, time)?;
            long = long.step(&state, temperature);
            short = short.step(&state, temperature);
            let t =
                i32::try_from((step << Q16::SHIFT) / STEPS_PER_DAY_I64).map_err(|_| overflow)?;
            surface.push(long.lerp(short, Q16(t)));
            time = WorldMs(time.0 + STEP.0);
        }
        Ok(Self {
            seed,
            schedule,
            climate,
            surface,
        })
    }

    /// The seed this timeline was built from.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The day this timeline covers.
    #[must_use]
    pub fn day(&self) -> i64 {
        self.schedule.day()
    }

    /// The day's spells.
    #[must_use]
    pub fn schedule(&self) -> &DaySchedule {
        &self.schedule
    }

    /// The surface keyframes, [`STEP`] apart; the last is the next day's first.
    #[must_use]
    pub fn surface_keys(&self) -> &[Surface] {
        &self.surface
    }

    /// The weather at `time_of_day`. Input range: `0..WorldMs::DAY`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside that range.
    pub fn evaluate(&self, time_of_day: WorldMs) -> Result<Weather, SimError> {
        if !(0..WorldMs::DAY.0).contains(&time_of_day.0) {
            return Err(SimError::OutOfRange("DayTimeline::evaluate time_of_day"));
        }
        let (state, temperature, mix) = air(&self.schedule, self.climate, time_of_day)?;
        let segment = floor_div(time_of_day.0, STEP.0)?;
        // 0 <= into < STEP (9e5), so `into << 16` fits and the quotient is < 65536.
        let into = time_of_day.0 - segment * STEP.0;
        let t = i32::try_from(floor_div(into << Q16::SHIFT, STEP.0)?)
            .map_err(|_| SimError::Overflow("DayTimeline::evaluate"))?;
        let i = usize::try_from(segment).map_err(|_| SimError::OutOfRange("segment"))?;
        let from = self.surface.get(i).ok_or(SimError::OutOfRange("segment"))?;
        let to = self
            .surface
            .get(i.saturating_add(1))
            .ok_or(SimError::OutOfRange("segment"))?;
        Ok(Weather {
            state,
            surface: from.lerp(*to, Q16(t)),
            temperature,
            mix,
            season: self.schedule.season(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DayTimeline;
    use crate::core::surface::STEP;
    use crate::units::{Q16, WorldMs};

    #[test]
    fn builds_are_pure() {
        assert_eq!(DayTimeline::build(9, -3), DayTimeline::build(9, -3));
        assert_ne!(DayTimeline::build(9, -3), DayTimeline::build(10, -3));
    }

    #[test]
    fn evaluate_hits_surface_keys_exactly() {
        let tl = DayTimeline::build(77, 12).ok();
        let key = tl.as_ref().and_then(|t| t.surface_keys().get(2).copied());
        let at = tl
            .as_ref()
            .and_then(|t| t.evaluate(WorldMs(2 * STEP.0)).ok())
            .map(|w| w.surface);
        assert!(key.is_some());
        assert_eq!(at, key);
    }

    #[test]
    fn evaluate_rejects_out_of_day() {
        let tl = DayTimeline::build(1, 0).ok();
        assert!(tl.is_some_and(|t| t.evaluate(WorldMs::DAY).is_err()));
        assert!(DayTimeline::build(1, i64::MAX).is_err());
        assert!(DayTimeline::build(1, i64::MIN).is_err());
    }

    /// Snow that fell yesterday or the day before is not faded by the blend of the two chains:
    /// a day's keyframes follow one continuous stepping from the day's start. (With a lookback of one day, cover
    /// from yesterday faded to nothing by midnight, also in frost.)
    #[test]
    fn the_blend_leaves_the_last_two_days_alone() {
        use crate::core::state_at::weather_at;
        let mut checked = 0;
        // Day 183 is 1 December.
        for seed in 0..12_u64 {
            for day in 183..273_i64 {
                let Ok(today) = DayTimeline::build(seed, day) else {
                    continue;
                };
                let keys = today.surface_keys();
                let (Some(start), Some(end)) = (keys.first(), keys.last()) else {
                    continue;
                };
                // Snow on the ground this morning, none worth the name two mornings ago: all of
                // it is at most two days old.
                let bare_before = DayTimeline::build(seed, day - 2).is_ok_and(|y| {
                    y.surface_keys()
                        .first()
                        .is_some_and(|s| s.snow_cover.0 < 1_000)
                });
                if start.snow_cover.0 < 30_000 || !bare_before {
                    continue;
                }
                let mut stepped = *start;
                for k in 0..96_i64 {
                    let Ok(w) = weather_at(seed, day, WorldMs(k * STEP.0)) else {
                        continue;
                    };
                    stepped = stepped.step(&w.state, w.temperature);
                }
                let off = (end.snow_cover.0 - stepped.snow_cover.0).abs();
                assert!(off <= 1_000, "seed {seed} day {day}: off by {off}");
                checked += 1;
            }
        }
        assert!(checked > 0, "no day with fresh snow in the sample");
    }

    proptest::proptest! {
        /// The surface keyframes of two days join exactly, and one millisecond before midnight
        /// every value is within a hair of the next day's start.
        #[test]
        fn days_join_without_a_jump(seed in proptest::prelude::any::<u64>(), day in -3_000_i64..3_000) {
            let today = DayTimeline::build(seed, day);
            let tomorrow = DayTimeline::build(seed, day + 1);
            proptest::prop_assert!(today.is_ok() && tomorrow.is_ok());
            let (Ok(today), Ok(tomorrow)) = (today, tomorrow) else { return Ok(()) };
            proptest::prop_assert_eq!(today.surface_keys().last(), tomorrow.surface_keys().first());
            let end = today.evaluate(WorldMs(WorldMs::DAY.0 - 1));
            let start = tomorrow.evaluate(WorldMs(0));
            proptest::prop_assert!(end.is_ok() && start.is_ok());
            let (Ok(end), Ok(start)) = (end, start) else { return Ok(()) };
            // Rain and snow may step by one part in 300 where the temperature, which is in
            // hundredths of a degree, moves by one unit inside the rain-to-snow band.
            let fractions = end.state.fractions();
            for (i, (a, b)) in fractions.iter().zip(start.state.fractions().iter()).enumerate() {
                let hair = if i == 2 || i == 3 { 300 } else { 2 };
                proptest::prop_assert!((a.0 - b.0).abs() <= hair, "{} {}", a.0, b.0);
            }
            proptest::prop_assert!((end.temperature.0 - start.temperature.0).abs() <= 1);
            proptest::prop_assert!((end.surface.wetness.0 - start.surface.wetness.0).abs() <= 1);
            // A new spell starts at weight 0, unless it continues yesterday's last (WX-36).
            let t = if tomorrow.schedule().continues() { Q16::ONE } else { Q16::ZERO };
            proptest::prop_assert_eq!(start.mix.t, t);
        }
    }
}

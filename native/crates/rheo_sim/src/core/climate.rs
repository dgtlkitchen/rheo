//! Season and temperature (WX-09, WI-015) and the rain-to-snow shift (WI-014).
//!
//! Temperature is not simulated. It is a pure function of the date (a mean per month), a seeded
//! offset per day, the time of day (cold before dawn, warm in the afternoon, less so under
//! cloud) and the weather (each preset shifts it). When it falls to about freezing, rain turns
//! into snow without a new schedule roll.

use crate::core::calendar::Date;
use crate::core::schedule::Config;
use crate::core::state::RheoState;
use crate::error::SimError;
use crate::hash::fnv::Fnv64;
use crate::math::int::{floor_div, posmod};
use crate::math::q16::lerp_i32;
use crate::rng::{Pcg32, streams};
use crate::units::{CentiC, Q16, WorldMs};

/// The mean temperature on the first day of each month, January to December, for the northern
/// hemisphere: a temperate city. Rheo's own first guess, tuned by WT-011.
pub const MONTH_MEANS: [CentiC; 12] = [
    CentiC(100),
    CentiC(250),
    CentiC(600),
    CentiC(1_000),
    CentiC(1_500),
    CentiC(1_900),
    CentiC(2_200),
    CentiC(2_150),
    CentiC(1_700),
    CentiC(1_150),
    CentiC(600),
    CentiC(250),
];
/// How far a day's mean strays from the month's: ±3 °C.
const DAY_OFFSET: i32 = 300;
/// Half the swing between the coldest and warmest hour under a clear sky: 5 °C.
const DAY_SWING: i32 = 500;
/// How much of that swing full cloud cover removes: 60 % (in Q16).
const CLOUD_DAMPING: Q16 = Q16(39_322);
/// The coldest time of day: 05:00.
const COLDEST: i64 = 5 * WorldMs::HOUR.0;
/// The warmest time of day: 15:00.
const WARMEST: i64 = 15 * WorldMs::HOUR.0;
/// At or above this, rain stays rain: 2 °C.
pub const RAIN_ABOVE: CentiC = CentiC(200);
/// At or below this, all rain falls as snow: −1 °C.
pub const SNOW_BELOW: CentiC = CentiC(-100);

/// The mean of month index `m` (0 = January), wrapping.
fn month_mean(m: i64) -> i32 {
    usize::try_from(m.rem_euclid(12))
        .ok()
        .and_then(|i| MONTH_MEANS.get(i))
        .map_or(0, |c| c.0)
}

/// The seasonal mean of `day`: the month's mean, blended toward the next month's through the
/// month. With a pinned season it is the mean of that season's middle month, on every day.
///
/// # Errors
///
/// Propagates the calendar's range error.
pub fn seasonal_mean(config: &Config, day: i64) -> Result<CentiC, SimError> {
    let date: Date = config.calendar.date(day)?;
    let half_year = if config.calendar.is_southern() { 6 } else { 0 };
    if let Some(season) = config.season {
        let month = i64::from(season.middle_month()) - 1;
        return Ok(CentiC(month_mean(month)));
    }
    let month = i64::from(date.month) - 1 + half_year;
    let length = i64::from(date.days_in_month());
    let t = floor_div((i64::from(date.day) - 1) << Q16::SHIFT, length)?;
    let t = Q16(i32::try_from(t).map_err(|_| SimError::Overflow("seasonal_mean"))?);
    Ok(CentiC(lerp_i32(
        month_mean(month),
        month_mean(month + 1),
        t,
    )))
}

/// The seeded offset of `day` from the seasonal mean, within ±3 °C.
fn day_offset(seed: u64, day: i64) -> Result<i32, SimError> {
    let stream_seed = Fnv64::new().u64(seed).i64(day).finish();
    Pcg32::new(stream_seed, streams::CLIMATE).next_signed(DAY_OFFSET)
}

/// The temperature base of one day: the day's mean at its start and at its end, which is the
/// next day's start, so days join without a jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClimateDay {
    start: CentiC,
    end: CentiC,
}

impl ClimateDay {
    /// The base of `day` for `seed`.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] or [`SimError::OutOfRange`] for a day outside the calendar.
    pub fn build(config: &Config, seed: u64, day: i64) -> Result<Self, SimError> {
        let tomorrow = day
            .checked_add(1)
            .ok_or(SimError::Overflow("ClimateDay::build"))?;
        let at = |d: i64| -> Result<CentiC, SimError> {
            Ok(CentiC(
                seasonal_mean(config, d)?
                    .0
                    .saturating_add(day_offset(seed, d)?),
            ))
        };
        Ok(Self {
            start: at(day)?,
            end: at(tomorrow)?,
        })
    }

    /// The air temperature at `time_of_day` under `cloud` cover, with the weather's `shift`.
    /// Input range: `0..=WorldMs::DAY`; other times are clamped.
    #[must_use]
    pub fn temperature(&self, time_of_day: WorldMs, cloud: Q16, shift: CentiC) -> CentiC {
        let tod = time_of_day.0.clamp(0, WorldMs::DAY.0);
        // tod / DAY in Q16: tod <= 8.64e7, so the shift fits.
        let t = Q16(i32::try_from((tod << Q16::SHIFT) / WorldMs::DAY.0).unwrap_or(Q16::ONE.0));
        let base = lerp_i32(self.start.0, self.end.0, t);
        let damping = CLOUD_DAMPING.saturating_mul(cloud.clamp_unit());
        let swing = Q16(DAY_SWING).saturating_mul(Q16(Q16::ONE.0 - damping.0));
        let daily = swing.saturating_mul(day_wave(WorldMs(tod)));
        CentiC(base.saturating_add(daily.0).saturating_add(shift.0))
    }
}

/// The daily wave in Q16: −1 at 05:00, +1 at 15:00, straight lines between, the same at 0 and
/// at one day.
fn day_wave(time_of_day: WorldMs) -> Q16 {
    let two = 2 * i64::from(Q16::ONE.0);
    let tod = time_of_day.0;
    let value = if (COLDEST..=WARMEST).contains(&tod) {
        two * (tod - COLDEST) / (WARMEST - COLDEST) - i64::from(Q16::ONE.0)
    } else {
        let since = posmod(tod - WARMEST, WorldMs::DAY.0).unwrap_or(0);
        i64::from(Q16::ONE.0) - two * since / (WorldMs::DAY.0 - (WARMEST - COLDEST))
    };
    Q16(i32::try_from(value).unwrap_or(0))
}

/// The share of rain that falls as snow at `temperature`: 0 at 2 °C and above, 1 at −1 °C and
/// below, a straight line between.
#[must_use]
pub fn snow_share(temperature: CentiC) -> Q16 {
    let band = i64::from(RAIN_ABOVE.0 - SNOW_BELOW.0);
    let below = i64::from(RAIN_ABOVE.0) - i64::from(temperature.0);
    let share = (below.clamp(0, band) << Q16::SHIFT) / band;
    Q16(i32::try_from(share).unwrap_or(0))
}

/// `state` with its rain turned to snow by [`snow_share`] at `temperature` (WI-014). Thunder,
/// cloud, fog, dust and wind stay.
#[must_use]
pub fn shift_rain_to_snow(state: &RheoState, temperature: CentiC) -> RheoState {
    let moved = state.rain.saturating_mul(snow_share(temperature));
    RheoState {
        rain: Q16(state.rain.0 - moved.0).clamp_unit(),
        snow: Q16(state.snow.0.saturating_add(moved.0)).clamp_unit(),
        ..*state
    }
}

#[cfg(test)]
mod tests {
    use super::{ClimateDay, day_wave, seasonal_mean, shift_rain_to_snow, snow_share};
    use crate::core::calendar::Season;
    use crate::core::schedule::Config;
    use crate::core::state::RheoState;
    use crate::units::{CentiC, Q16, WorldMs};

    #[test]
    fn the_day_wave_is_cold_before_dawn_and_warm_in_the_afternoon() {
        assert_eq!(day_wave(WorldMs(5 * WorldMs::HOUR.0)), Q16(-65_536));
        assert_eq!(day_wave(WorldMs(15 * WorldMs::HOUR.0)), Q16::ONE);
        assert_eq!(day_wave(WorldMs(0)), day_wave(WorldMs::DAY));
        assert_eq!(day_wave(WorldMs(10 * WorldMs::HOUR.0)), Q16::ZERO);
    }

    #[test]
    fn summer_is_warmer_than_winter() {
        let cfg = Config::BUILTIN;
        // Day 0 is 1 June; day 214 is 1 January.
        assert_eq!(seasonal_mean(&cfg, 0), Ok(CentiC(1_900)));
        assert_eq!(seasonal_mean(&cfg, 214), Ok(CentiC(100)));
        let pinned = Config {
            season: Some(Season::Winter),
            ..Config::BUILTIN
        };
        assert_eq!(seasonal_mean(&pinned, 0), Ok(CentiC(100)));
    }

    #[test]
    fn rain_turns_to_snow_in_the_cold() {
        assert_eq!(snow_share(CentiC(500)), Q16::ZERO);
        assert_eq!(snow_share(CentiC(200)), Q16::ZERO);
        assert_eq!(snow_share(CentiC(-100)), Q16::ONE);
        assert_eq!(snow_share(CentiC(-2_000)), Q16::ONE);
        let rain = RheoState {
            rain: Q16(40_000),
            thunder: Q16(9),
            ..RheoState::default()
        };
        let cold = shift_rain_to_snow(&rain, CentiC(-500));
        assert_eq!(
            (cold.rain, cold.snow, cold.thunder),
            (Q16::ZERO, Q16(40_000), Q16(9))
        );
        let mild = shift_rain_to_snow(&rain, CentiC(50));
        assert_eq!(mild.rain.0 + mild.snow.0, 40_000);
        assert!(mild.rain.0 > 0 && mild.snow.0 > 0);
        assert_eq!(shift_rain_to_snow(&rain, CentiC(900)), rain);
    }

    proptest::proptest! {
        /// The end of a day's base is the start of the next day's.
        #[test]
        fn days_join(seed in proptest::prelude::any::<u64>(), day in -100_000_i64..100_000) {
            let cfg = Config::BUILTIN;
            let today = ClimateDay::build(&cfg, seed, day);
            let tomorrow = ClimateDay::build(&cfg, seed, day + 1);
            proptest::prop_assert!(today.is_ok());
            proptest::prop_assert_eq!(today.map(|c| c.end), tomorrow.map(|c| c.start));
            let cloud = Q16(30_000);
            let end = today.map(|c| c.temperature(WorldMs::DAY, cloud, CentiC(0)));
            let start = tomorrow.map(|c| c.temperature(WorldMs(0), cloud, CentiC(0)));
            proptest::prop_assert_eq!(end, start);
        }
    }
}

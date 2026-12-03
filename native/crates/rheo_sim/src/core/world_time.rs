//! World time: a game day index plus milliseconds within the day (spec §10, WI-012).
//!
//! World time is game time, not real time: a game day is always [`WorldMs::DAY`] (24 game hours)
//! long, and the clock's rate says how fast it passes in real time. The game's rate is 36, so a
//! game day lasts 40 real minutes (WI-012).

use crate::error::SimError;
use crate::math::int::{floor_div, posmod};
use crate::units::WorldMs;

/// A point in world time: the day index and the time of day within it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldTime {
    /// The game day. Negative days are valid; day 0 starts at world time 0.
    pub day: i64,
    /// Milliseconds after midnight, `0..WorldMs::DAY`.
    pub time_of_day: WorldMs,
}

impl WorldTime {
    /// Splits world milliseconds since day 0 into a day and a time of day.
    ///
    /// Input range: any value; negative times fall on negative days.
    ///
    /// # Errors
    ///
    /// None in practice (the day length is a non-zero constant); the `Result` carries the
    /// `floor_div` contract.
    pub fn from_world_ms(ms: WorldMs) -> Result<Self, SimError> {
        Ok(Self {
            day: floor_div(ms.0, WorldMs::DAY.0)?,
            time_of_day: WorldMs(posmod(ms.0, WorldMs::DAY.0)?),
        })
    }

    /// A day and a time of day that may lie outside `0..DAY`, normalised so that the time rolls
    /// into the previous or next days.
    ///
    /// Input range: any `day` and `time_of_day` whose normalised day (`day` plus the whole days
    /// in `time_of_day`) fits an `i64`. Only the day count is limited, not the total in
    /// milliseconds; use [`WorldTime::to_world_ms`] to check that a time round-trips.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] when the normalised day leaves the `i64` range.
    pub fn normalised(day: i64, time_of_day: WorldMs) -> Result<Self, SimError> {
        let extra = floor_div(time_of_day.0, WorldMs::DAY.0)?;
        Ok(Self {
            day: day
                .checked_add(extra)
                .ok_or(SimError::Overflow("WorldTime::normalised"))?,
            time_of_day: WorldMs(posmod(time_of_day.0, WorldMs::DAY.0)?),
        })
    }

    /// World milliseconds since day 0.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] when the day is too far from day 0 to fit.
    pub fn to_world_ms(self) -> Result<WorldMs, SimError> {
        self.day
            .checked_mul(WorldMs::DAY.0)
            .and_then(|ms| ms.checked_add(self.time_of_day.0))
            .map(WorldMs)
            .ok_or(SimError::Overflow("WorldTime::to_world_ms"))
    }
}

/// How fast world time passes against real time: `num / den` game milliseconds per real
/// millisecond. The game uses 36/1 (a 40-minute day).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    num: i64,
    den: i64,
}

impl Rate {
    /// Real time: one game millisecond per real millisecond.
    pub const REAL_TIME: Self = Self { num: 1, den: 1 };
    /// The game's rate: 36 game days per real day, so one game day lasts 40 real minutes.
    pub const GAME: Self = Self { num: 36, den: 1 };

    /// A rate of `num / den`. Input range: `num` in `0..=MAX_TERM`, `den` in `1..=MAX_TERM`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside those ranges.
    pub fn new(num: i64, den: i64) -> Result<Self, SimError> {
        if (0..=Self::MAX_TERM).contains(&num) && (1..=Self::MAX_TERM).contains(&den) {
            Ok(Self { num, den })
        } else {
            Err(SimError::OutOfRange("Rate"))
        }
    }

    /// The largest numerator or denominator: 10^8, which covers [`Rate::from_day_length`]'s
    /// `WorldMs::DAY` (8.64 × 10^7).
    pub const MAX_TERM: i64 = 100_000_000;

    /// A rate whose game day lasts `real_ms` real milliseconds (`2_400_000` for 40 minutes).
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] when `real_ms` is not in `1..=WorldMs::DAY`.
    pub fn from_day_length(real_ms: i64) -> Result<Self, SimError> {
        if (1..=WorldMs::DAY.0).contains(&real_ms) {
            Ok(Self {
                num: WorldMs::DAY.0,
                den: real_ms,
            })
        } else {
            Err(SimError::OutOfRange("Rate::from_day_length"))
        }
    }

    /// The numerator.
    #[must_use]
    pub fn num(self) -> i64 {
        self.num
    }

    /// The denominator, at least 1.
    #[must_use]
    pub fn den(self) -> i64 {
        self.den
    }

    /// Game milliseconds for `real_ms` real milliseconds, rounded toward negative infinity.
    ///
    /// Input range: `|real_ms| × num` must fit an `i64` (at the game's rate 36, about ±8 million
    /// years of real time).
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] outside that range.
    pub fn scale(self, real_ms: i64) -> Result<WorldMs, SimError> {
        let wide = real_ms
            .checked_mul(self.num)
            .ok_or(SimError::Overflow("Rate::scale"))?;
        Ok(WorldMs(floor_div(wide, self.den)?))
    }
}

#[cfg(test)]
mod tests {
    use super::{Rate, WorldTime};
    use crate::units::WorldMs;

    #[test]
    fn negative_world_time_falls_on_earlier_days() {
        let t = WorldTime::from_world_ms(WorldMs(-1));
        assert_eq!(
            t,
            Ok(WorldTime {
                day: -1,
                time_of_day: WorldMs(86_399_999)
            })
        );
        assert_eq!(t.and_then(WorldTime::to_world_ms), Ok(WorldMs(-1)));
    }

    #[test]
    fn normalised_rolls_into_next_day() {
        let t = WorldTime::normalised(5, WorldMs(WorldMs::DAY.0 + 7));
        assert_eq!(
            t,
            Ok(WorldTime {
                day: 6,
                time_of_day: WorldMs(7)
            })
        );
    }

    #[test]
    fn game_rate_gives_a_forty_minute_day() {
        assert_eq!(Rate::GAME.scale(2_400_000), Ok(WorldMs::DAY));
        assert_eq!(
            Rate::from_day_length(2_400_000).and_then(|r| r.scale(2_400_000)),
            Ok(WorldMs::DAY)
        );
    }
}

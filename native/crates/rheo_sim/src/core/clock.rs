//! The clock interface the host implements, and two clocks that come with it (WI-012).
//!
//! The plugin never owns a clock and never reads the wall clock. The host hands it time:
//!
//! - [`GameClock`]: persistent game time that runs at a set rate while the game runs. The host
//!   saves [`GameClock::world_ms`] and restores it on the next start. This is the clock for the
//!   game's free roam.
//! - [`UtcClock`]: world time derived from a UTC time the host passes in, so that every player
//!   sees the same moment without any sync. An option for hosts that want a shared UTC world
//!   (WX-14 before its revision R1 in interview 20).
//!
//! In multiplayer free roam, the host sends one start time (world ms) at join, and peers derive
//! world time from the shared session tick through [`ticks_to_world_ms`] (WX-14 revision R1).
//!
//! Spots use an authored time; replays derive world time from their stored start and the replay
//! tick through [`ticks_to_world_ms`]. All of them reach the core as plain integers.

use crate::core::world_time::{Rate, WorldTime};
use crate::error::SimError;
use crate::math::int::{floor_div, posmod};
use crate::units::{Tick, WorldMs};

/// A source of world time. The host implements it, or uses one of the clocks below.
pub trait WorldClock {
    /// World milliseconds since day 0.
    fn world_ms(&self) -> WorldMs;

    /// The current day and time of day.
    ///
    /// # Errors
    ///
    /// Propagates [`WorldTime::from_world_ms`].
    fn world_time(&self) -> Result<WorldTime, SimError> {
        WorldTime::from_world_ms(self.world_ms())
    }
}

/// Persistent game time advanced by real time at a fixed rate (free roam).
///
/// The host calls [`GameClock::advance`] with the real milliseconds of each frame (pause and
/// menus may skip it) and saves [`WorldClock::world_ms`]. Sub-millisecond remainders are carried,
/// so many small steps add up to exactly one large step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameClock {
    world: WorldMs,
    rate: Rate,
    /// Real-time remainder in units of `1 / rate.den` game ms, `0..rate.den`.
    carry: i64,
}

impl GameClock {
    /// A clock at `start`, running at `rate`.
    #[must_use]
    pub fn new(start: WorldMs, rate: Rate) -> Self {
        Self {
            world: start,
            rate,
            carry: 0,
        }
    }

    /// Advances by `real_ms` real milliseconds. Input range: `0..=86_400_000` per call.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] for a negative or over-long step, [`SimError::Overflow`] when
    /// world time leaves the `i64` range.
    pub fn advance(&mut self, real_ms: i64) -> Result<(), SimError> {
        if !(0..=WorldMs::DAY.0).contains(&real_ms) {
            return Err(SimError::OutOfRange("GameClock::advance real_ms"));
        }
        // real_ms × num <= 8.64e7 × 1e8 (Rate::MAX_TERM) < 9.2e18, so it fits an i64.
        let total = real_ms
            .checked_mul(self.rate.num())
            .and_then(|v| v.checked_add(self.carry))
            .ok_or(SimError::Overflow("GameClock::advance"))?;
        let whole = floor_div(total, self.rate.den())?;
        self.carry = posmod(total, self.rate.den())?;
        self.world = WorldMs(
            self.world
                .0
                .checked_add(whole)
                .ok_or(SimError::Overflow("GameClock::advance"))?,
        );
        Ok(())
    }

    /// Jumps to `world` (a loaded save, a debug jump) and drops the carried remainder.
    pub fn set(&mut self, world: WorldMs) {
        self.world = world;
        self.carry = 0;
    }
}

impl WorldClock for GameClock {
    fn world_ms(&self) -> WorldMs {
        self.world
    }
}

/// World time derived from UTC: `rate × (utc_ms − origin_utc_ms)`. The host passes the UTC
/// milliseconds; nothing here reads a clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtcClock {
    origin_utc_ms: i64,
    rate: Rate,
    utc_ms: i64,
}

impl UtcClock {
    /// A clock whose day 0 starts at `origin_utc_ms`, running at `rate`.
    #[must_use]
    pub fn new(origin_utc_ms: i64, rate: Rate) -> Self {
        Self {
            origin_utc_ms,
            rate,
            utc_ms: origin_utc_ms,
        }
    }

    /// Sets the current UTC time in milliseconds since the Unix epoch.
    pub fn set_utc_ms(&mut self, utc_ms: i64) {
        self.utc_ms = utc_ms;
    }

    /// World milliseconds for the current UTC time.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] when the scaled time leaves the `i64` range.
    pub fn try_world_ms(&self) -> Result<WorldMs, SimError> {
        let since = self
            .utc_ms
            .checked_sub(self.origin_utc_ms)
            .ok_or(SimError::Overflow("UtcClock"))?;
        self.rate.scale(since)
    }
}

impl WorldClock for UtcClock {
    /// World milliseconds, clamped at the `i64` ends if the scaled time overflows.
    fn world_ms(&self) -> WorldMs {
        self.try_world_ms()
            .unwrap_or(if self.utc_ms < self.origin_utc_ms {
                WorldMs(i64::MIN)
            } else {
                WorldMs(i64::MAX)
            })
    }
}

/// World time at simulation tick `tick`, for a run that started at world time `start` and runs
/// at `rate` (replays and spots). Ticks are 1/120 s, so the conversion is
/// `start + floor(tick × 1000 × num / (120 × den))`, all in integers, computed from the whole tick
/// count each time so no rounding error builds up.
///
/// Input range: `|tick| × 1000 × num` must fit an `i64` (at the game's rate 36, about ±67,000
/// years of ticks).
///
/// # Errors
///
/// [`SimError::Overflow`] outside that range.
pub fn ticks_to_world_ms(start: WorldMs, tick: Tick, rate: Rate) -> Result<WorldMs, SimError> {
    let overflow = SimError::Overflow("ticks_to_world_ms");
    let wide = tick
        .0
        .checked_mul(1000)
        .and_then(|v| v.checked_mul(rate.num()))
        .ok_or(overflow)?;
    let per = Tick::PER_SECOND.checked_mul(rate.den()).ok_or(overflow)?;
    start
        .0
        .checked_add(floor_div(wide, per)?)
        .map(WorldMs)
        .ok_or(overflow)
}

#[cfg(test)]
mod tests {
    use super::{GameClock, UtcClock, WorldClock, ticks_to_world_ms};
    use crate::core::world_time::Rate;
    use crate::units::{Tick, WorldMs};

    #[test]
    fn game_clock_carries_remainders() {
        let rate = Rate::new(1, 3).unwrap_or(Rate::REAL_TIME);
        let mut many = GameClock::new(WorldMs(0), rate);
        for _ in 0..3000 {
            assert!(many.advance(1).is_ok());
        }
        let mut one = GameClock::new(WorldMs(0), rate);
        assert!(one.advance(3000).is_ok());
        assert_eq!(many.world_ms(), WorldMs(1000));
        assert_eq!(one.world_ms(), many.world_ms());
    }

    #[test]
    fn game_clock_forty_minute_day() {
        let mut clock = GameClock::new(WorldMs(0), Rate::GAME);
        assert!(clock.advance(2_400_000).is_ok());
        assert_eq!(clock.world_time().map(|t| t.day), Ok(1));
        assert!(clock.advance(-1).is_err());
    }

    #[test]
    fn utc_clock_scales_from_origin() {
        let mut clock = UtcClock::new(1_000, Rate::GAME);
        clock.set_utc_ms(1_000 + 2_400_000);
        assert_eq!(clock.world_ms(), WorldMs::DAY);
        clock.set_utc_ms(0);
        assert_eq!(clock.world_ms(), WorldMs(-36_000));
    }

    #[test]
    fn ticks_convert_with_floor() {
        // 1 tick is 8.33 ms of real time.
        assert_eq!(
            ticks_to_world_ms(WorldMs(0), Tick(1), Rate::REAL_TIME),
            Ok(WorldMs(8))
        );
        assert_eq!(
            ticks_to_world_ms(WorldMs(0), Tick(-1), Rate::REAL_TIME),
            Ok(WorldMs(-9))
        );
        assert_eq!(
            ticks_to_world_ms(WorldMs(5), Tick(120), Rate::GAME),
            Ok(WorldMs(36_005))
        );
    }
}

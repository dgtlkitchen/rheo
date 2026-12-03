//! The timeline generator (WI-003, WI-026): one day of keyframes from a seed and a day index.
//!
//! Each keyframe is drawn from its own PCG stream, seeded with an FNV-1a checksum of
//! (seed, day, key index). So a keyframe depends on nothing but those three numbers, and the
//! last keyframe of day `d` is by construction the first keyframe of day `d + 1`: days join
//! without a jump. Evaluation at any time of day is a lookup and an integer blend.

use crate::core::presets::{self, Preset};
use crate::core::state::RheoState;
use crate::error::SimError;
use crate::hash::fnv::Fnv64;
use crate::math::int::floor_div;
use crate::rng::{Pcg32, streams};
use crate::units::{Dir8, MmPerTick, Q16, WorldMs};

/// Keyframes per game day, one every three game hours.
pub const KEYS_PER_DAY: usize = 8;
/// Game milliseconds between keyframes.
pub const KEY_SPACING: WorldMs = WorldMs(WorldMs::DAY.0 / KEYS_PER_DAY_I64);
/// [`KEYS_PER_DAY`] as an `i64` and a `u64`, for the maths below.
const KEYS_PER_DAY_I64: i64 = 8;
const KEYS_PER_DAY_U64: u64 = 8;
const _: () = assert!(KEYS_PER_DAY_I64 == 8 && KEYS_PER_DAY_U64 == 8 && KEYS_PER_DAY == 8);
/// How far a keyframe's fractions stray from its preset: ±8 % (in Q16).
const FRACTION_JITTER: i32 = 5_243;
/// How far a keyframe's wind speed strays from its preset: ±25 % (in Q16).
const WIND_JITTER: i32 = 16_384;

/// One day of keyframes: [`KEYS_PER_DAY`] for the day plus the first of the next day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayTimeline {
    seed: u64,
    day: i64,
    keys: [RheoState; KEYS_PER_DAY + 1],
}

impl DayTimeline {
    /// Builds the keyframes of `day` for `seed`. Input range: any seed; `day < i64::MAX`.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] for `day == i64::MAX` (it has no next day).
    pub fn build(seed: u64, day: i64) -> Result<Self, SimError> {
        let next = day
            .checked_add(1)
            .ok_or(SimError::Overflow("DayTimeline::build"))?;
        let mut keys = [RheoState::default(); KEYS_PER_DAY + 1];
        for (index, slot) in (0_u64..).zip(keys.iter_mut()) {
            *slot = if index < KEYS_PER_DAY_U64 {
                keyframe(seed, day, index)?
            } else {
                keyframe(seed, next, 0)?
            };
        }
        Ok(Self { seed, day, keys })
    }

    /// The seed this timeline was built from.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The day this timeline covers.
    #[must_use]
    pub fn day(&self) -> i64 {
        self.day
    }

    /// The keyframes, in time order; the last is the next day's first.
    #[must_use]
    pub fn keys(&self) -> &[RheoState; KEYS_PER_DAY + 1] {
        &self.keys
    }

    /// The state at `time_of_day`: the two keyframes around it, blended linearly.
    ///
    /// Input range: `0..WorldMs::DAY`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside that range.
    pub fn evaluate(&self, time_of_day: WorldMs) -> Result<RheoState, SimError> {
        if !(0..WorldMs::DAY.0).contains(&time_of_day.0) {
            return Err(SimError::OutOfRange("DayTimeline::evaluate time_of_day"));
        }
        let segment = floor_div(time_of_day.0, KEY_SPACING.0)?;
        // 0 <= into < KEY_SPACING (10.8e6), so `into << 16` fits and the quotient is < 65536.
        let into = time_of_day.0 - segment * KEY_SPACING.0;
        let t = i32::try_from(floor_div(into << Q16::SHIFT, KEY_SPACING.0)?)
            .map_err(|_| SimError::Overflow("DayTimeline::evaluate"))?;
        let i = usize::try_from(segment).map_err(|_| SimError::OutOfRange("segment"))?;
        let from = self.keys.get(i).ok_or(SimError::OutOfRange("segment"))?;
        let to = self
            .keys
            .get(i.saturating_add(1))
            .ok_or(SimError::OutOfRange("segment"))?;
        Ok(from.lerp(to, Q16(t)))
    }
}

/// Keyframe `index` of `day` for `seed`: a preset picked by weight, turned and jittered.
///
/// # Errors
///
/// Propagates the PCG and preset helpers (none in practice: every bound is a fixed non-zero
/// constant).
pub fn keyframe(seed: u64, day: i64, index: u64) -> Result<RheoState, SimError> {
    let stream_seed = Fnv64::new().u64(seed).i64(day).u64(index).finish();
    let mut rng = Pcg32::new(stream_seed, streams::TIMELINE);
    let preset: &Preset = presets::pick(rng.next_bounded(presets::total_weight())?)?;
    let dir = Dir8::try_from(u8::try_from(rng.next_bounded(8)?).unwrap_or(0))?;
    // Fractions: jitter only those the preset uses, so clear weather stays dry.
    let mut fractions = preset.state.fractions();
    for f in &mut fractions {
        let jitter = rng.next_signed(FRACTION_JITTER)?;
        if f.0 > 0 {
            *f = Q16(f.0.saturating_add(jitter)).clamp_unit();
        }
    }
    // Wind: the preset speed scaled by 1 ± 25 %.
    let scale = Q16(Q16::ONE.0 + rng.next_signed(WIND_JITTER)?);
    // (mm × Q16) >> 16 is the speed scaled by `scale`, still in mm per tick.
    let jittered = MmPerTick(Q16(preset.wind_speed.0).saturating_mul(scale).0);
    let wind = presets::wind_toward(
        &Preset {
            wind_speed: jittered,
            ..*preset
        },
        dir,
    );
    Ok(RheoState::from_fractions(fractions, wind))
}

#[cfg(test)]
mod tests {
    use super::{DayTimeline, KEY_SPACING, keyframe};
    use crate::units::WorldMs;

    #[test]
    fn keyframes_are_pure() {
        assert_eq!(keyframe(9, -3, 4), keyframe(9, -3, 4));
        assert_ne!(keyframe(9, -3, 4), keyframe(10, -3, 4));
    }

    #[test]
    fn evaluate_hits_keys_exactly() {
        let tl = DayTimeline::build(77, 12);
        let tl = tl.as_ref().ok();
        let key2 = tl.and_then(|t| t.keys().get(2).copied());
        let at = tl.and_then(|t| t.evaluate(WorldMs(2 * KEY_SPACING.0)).ok());
        assert!(key2.is_some());
        assert_eq!(at, key2);
    }

    #[test]
    fn days_join_without_a_jump() {
        let today = DayTimeline::build(5, 100).ok();
        let tomorrow = DayTimeline::build(5, 101).ok();
        assert_eq!(
            today.and_then(|t| t.keys().last().copied()),
            tomorrow.and_then(|t| t.keys().first().copied())
        );
    }

    #[test]
    fn evaluate_rejects_out_of_day() {
        let tl = DayTimeline::build(1, 0).ok();
        assert!(tl.is_some_and(|t| t.evaluate(WorldMs::DAY).is_err()));
        assert!(DayTimeline::build(1, i64::MAX).is_err());
    }
}

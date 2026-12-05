//! The sky clock: sun, moon, stars and the sky look from seed, day and time of day (WT-004).
//!
//! Stylized, not astronomy (WX-19, WI-112). The sun rises at [`SUNRISE`] in the east, passes the
//! south at solar noon at [`SUN_NOON_ELEVATION`] and sets at [`SUNSET`] in the west; its path is
//! a parabola in time, not a circle. The moon runs the same path, late by its phase: a full moon
//! is twelve hours behind the sun. The moon cycle is [`MOON_CYCLE_DAYS`] days. Stars turn once a
//! day plus a small drift per day.
//!
//! The light angle never falls below [`MIN_LIGHT_ELEVATION`], so shadows stay readable (WI-116).
//! The look is blended between authored key times (dawn, day, dusk, night) by the sun's
//! elevation, and each key time has a variant and a shade drawn per day from the seed (WI-102),
//! so sunsets differ from day to day and the same seed gives the same one.
//!
//! Every value is an integer: angles in 1/65536 of a turn, fractions in `Q16`.

use crate::core::world_time::WorldTime;
use crate::error::SimError;
use crate::hash::fnv::Fnv64;
use crate::math::int::posmod;
use crate::rng::{Pcg32, streams};
use crate::units::{Q16, Turn16, WorldMs};

/// One degree in 1/65536 of a turn, rounded down (182.04).
const DEGREE: i32 = 182;

/// Sunrise: 06:00.
pub const SUNRISE: WorldMs = WorldMs(6 * 3_600_000);
/// Sunset: 20:00.
pub const SUNSET: WorldMs = WorldMs(20 * 3_600_000);
/// The sun's elevation at solar noon (13:00): 60 degrees.
pub const SUN_NOON_ELEVATION: Elevation = Elevation(60 * DEGREE);
/// How deep the sun sinks at solar midnight (01:00): 40 degrees below the horizon.
pub const SUN_NIGHT_DEPTH: Elevation = Elevation(40 * DEGREE);
/// The moon's highest elevation: 50 degrees.
pub const MOON_TOP_ELEVATION: Elevation = Elevation(50 * DEGREE);
/// The lowest angle a light shines from: 15 degrees (WI-116).
pub const MIN_LIGHT_ELEVATION: Elevation = Elevation(15 * DEGREE);
/// Days from one new moon to the next.
pub const MOON_CYCLE_DAYS: i64 = 30;
/// How far the stars drift per day: about 1/364 of a turn.
pub const STAR_DRIFT_PER_DAY: i64 = 180;
/// From this sun elevation up the look is the full day look: 24 degrees.
pub const DAY_LOOK_ELEVATION: Elevation = Elevation(24 * DEGREE);
/// From this sun elevation down the look is the full night look: 12 degrees below.
pub const NIGHT_LOOK_ELEVATION: Elevation = Elevation(-12 * DEGREE);
/// Variants per key time. Each day picks one per key time from the seed.
pub const LOOK_VARIANTS: u32 = 4;

/// A signed angle in 1/65536 of a turn (the `turn16` unit), for elevations: positive above the
/// horizon, `-16384..=16384`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Elevation(pub i32);

/// The authored key times of the sky look (WI-102). Ids are `snake_case` and stable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LookKey {
    /// Morning twilight and sunrise.
    Dawn,
    /// Full daylight.
    Day,
    /// Sunset and evening twilight.
    Dusk,
    /// Night.
    Night,
}

impl LookKey {
    /// Every key in its fixed order.
    pub const ALL: [Self; 4] = [Self::Dawn, Self::Day, Self::Dusk, Self::Night];

    /// The stable id.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Dawn => "dawn",
            Self::Day => "day",
            Self::Dusk => "dusk",
            Self::Night => "night",
        }
    }

    /// The index in [`LookKey::ALL`].
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Dawn => 0,
            Self::Day => 1,
            Self::Dusk => 2,
            Self::Night => 3,
        }
    }
}

/// One key time's look for one day: which variant, and a shade within it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The key time.
    pub key: LookKey,
    /// The variant, `0..LOOK_VARIANTS`.
    pub variant: u8,
    /// A seeded shade within the variant, `0..=Q16::ONE`; presentation uses it to vary the
    /// variant's colours a little.
    pub shade: Q16,
}

/// A body in the sky: the sun or the moon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    /// Elevation above the horizon.
    pub elevation: Elevation,
    /// Compass bearing, clockwise from north (Godot's −Z): a quarter turn is east (+X).
    pub azimuth: Turn16,
    /// The elevation its light shines from: never below [`MIN_LIGHT_ELEVATION`] (WI-116).
    pub light_elevation: Elevation,
}

/// Sun, moon, stars and the look at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkyTime {
    /// The sun.
    pub sun: Body,
    /// The moon.
    pub moon: Body,
    /// Moon phase: 0 new, half full, back to new at one (`0..Q16::ONE`).
    pub moon_phase: Q16,
    /// The lit part of the moon's disc: 0 new, `Q16::ONE` full.
    pub moon_lit: Q16,
    /// The rotation of the star field.
    pub star_rotation: Turn16,
    /// The look blended from.
    pub look_from: Look,
    /// The look blended to.
    pub look_to: Look,
    /// The blend from `look_from` to `look_to`, `0..=Q16::ONE`.
    pub look_blend: Q16,
    /// Daylight from the sun's elevation: 0 at [`NIGHT_LOOK_ELEVATION`] and below, `Q16::ONE`
    /// at [`DAY_LOOK_ELEVATION`] and above. Weather does not change it.
    pub daylight: Q16,
    /// The day's aerosols, `0..=Q16::ONE`: 0 is crisp air, 1 dusty haze with deep red sunsets
    /// (WI-130). Drawn per day from the seed, after the looks.
    pub aerosols: Q16,
}

impl SkyTime {
    /// An FNV-1a 64 checksum of every field, in declaration order, as little-endian integers.
    #[must_use]
    pub fn checksum(&self) -> u64 {
        let mut h = Fnv64::new();
        for b in [self.sun, self.moon] {
            h = h
                .i32(b.elevation.0)
                .i32(i32::from(b.azimuth.0))
                .i32(b.light_elevation.0);
        }
        h = h
            .i32(self.moon_phase.0)
            .i32(self.moon_lit.0)
            .i32(i32::from(self.star_rotation.0));
        for l in [self.look_from, self.look_to] {
            h = h
                .i32(i32::from(l.key.index()))
                .i32(i32::from(l.variant))
                .i32(l.shade.0);
        }
        h.i32(self.look_blend.0)
            .i32(self.daylight.0)
            .i32(self.aerosols.0)
            .finish()
    }
}

/// The sky at `time_of_day` on `day` for `seed`.
///
/// Input range: any `day` and `time_of_day` whose normalised day fits an `i64` (see
/// [`WorldTime::normalised`]).
///
/// # Errors
///
/// [`SimError::Overflow`] when the normalised day leaves the `i64` range.
///
/// ```
/// use rheo_sim::core::sky_time::{sky_time, LookKey};
/// use rheo_sim::units::WorldMs;
/// let noon = sky_time(1, 0, WorldMs(13 * 3_600_000)).unwrap();
/// assert_eq!(noon.look_from.key, LookKey::Day);
/// assert_eq!(noon, sky_time(1, 0, WorldMs(13 * 3_600_000)).unwrap());
/// ```
pub fn sky_time(seed: u64, day: i64, time_of_day: WorldMs) -> Result<SkyTime, SimError> {
    let t = WorldTime::normalised(day, time_of_day)?;
    let ms = t.time_of_day.0;
    let sun = sun_path(ms, SUN_NOON_ELEVATION)?;

    let age = posmod(t.day, MOON_CYCLE_DAYS)?;
    let cycle = MOON_CYCLE_DAYS * WorldMs::DAY.0;
    // age × DAY + ms < 2.6e9, so the shift fits easily.
    let moon_phase = q16_fraction(age * WorldMs::DAY.0 + ms, cycle);
    let lag = (i64::from(moon_phase) * WorldMs::DAY.0) >> Q16::SHIFT;
    let moon = sun_path(posmod(ms - lag, WorldMs::DAY.0)?, MOON_TOP_ELEVATION)?;
    let moon_lit = Q16::ONE.0 - (2 * moon_phase - Q16::ONE.0).abs();

    let turn = i64::from(q16_fraction(ms, WorldMs::DAY.0));
    let drift = posmod(t.day, 65_536)? * STAR_DRIFT_PER_DAY;
    let star_rotation = turn16(turn + drift)?;

    let (look_from, look_to, look_blend) = look_blend(seed, t.day, ms, sun.elevation)?;
    let daylight = ramp(
        sun.elevation.0,
        NIGHT_LOOK_ELEVATION.0,
        DAY_LOOK_ELEVATION.0,
    );

    Ok(SkyTime {
        sun,
        moon,
        moon_phase: Q16(moon_phase),
        moon_lit: Q16(moon_lit),
        star_rotation,
        look_from,
        look_to,
        look_blend: Q16(look_blend),
        daylight: Q16(daylight),
        aerosols: day_aerosols(seed, t.day)?,
    })
}

/// The day's aerosols: the next draw of the [`streams::SKY`] stream after [`day_looks`], skewed
/// towards clear air (the square of a uniform draw).
///
/// # Errors
///
/// None in practice; the `Result` carries the PCG bound contract.
pub fn day_aerosols(seed: u64, day: i64) -> Result<Q16, SimError> {
    let stream_seed = Fnv64::new().u64(seed).i64(day).finish();
    let mut rng = Pcg32::new(stream_seed, streams::SKY);
    for _ in 0..2 * LookKey::ALL.len() {
        rng.next_u32();
    }
    let x = i64::from(rng.next_bounded(Q16::ONE.0.unsigned_abs() + 1)?);
    let skewed = (x * x) >> Q16::SHIFT;
    Ok(Q16(
        i32::try_from(skewed).map_err(|_| SimError::Overflow("day_aerosols"))?
    ))
}

/// The picks of one day: the look of each key time, in [`LookKey::ALL`] order, from the seeded
/// stream [`streams::SKY`].
///
/// # Errors
///
/// None in practice; the `Result` carries the PCG bound contract.
pub fn day_looks(seed: u64, day: i64) -> Result<[Look; 4], SimError> {
    let stream_seed = Fnv64::new().u64(seed).i64(day).finish();
    let mut rng = Pcg32::new(stream_seed, streams::SKY);
    let mut out = LookKey::ALL.map(|key| Look {
        key,
        variant: 0,
        shade: Q16::ZERO,
    });
    for look in &mut out {
        let variant = rng.next_bounded(LOOK_VARIANTS)?;
        look.variant = u8::try_from(variant).map_err(|_| SimError::Overflow("day_looks"))?;
        let shade = rng.next_bounded(Q16::ONE.0.unsigned_abs() + 1)?;
        look.shade = Q16(i32::try_from(shade).map_err(|_| SimError::Overflow("day_looks"))?);
    }
    Ok(out)
}

/// The two looks and the blend at one moment. Twilight is dawn from 01:00 to 13:00 (solar
/// midnight to solar noon) and dusk otherwise. The night after midnight is the night of the day
/// before, so the night look runs through midnight unchanged.
fn look_blend(seed: u64, day: i64, ms: i64, sun: Elevation) -> Result<(Look, Look, i32), SimError> {
    let noon = solar_noon();
    let morning = ms >= noon - WorldMs::DAY.0 / 2 && ms < noon;
    let today = day_looks(seed, day)?;
    let pick = |key: LookKey, looks: &[Look; 4]| {
        looks
            .iter()
            .find(|l| l.key == key)
            .copied()
            .ok_or(SimError::UnknownId)
    };
    let night = if ms < noon {
        let yesterday = day_looks(seed, day.checked_sub(1).ok_or(SimError::Overflow("sky"))?)?;
        pick(LookKey::Night, &yesterday)?
    } else {
        pick(LookKey::Night, &today)?
    };
    let twilight = pick(
        if morning {
            LookKey::Dawn
        } else {
            LookKey::Dusk
        },
        &today,
    )?;
    let daylook = pick(LookKey::Day, &today)?;
    let e = sun.0;
    Ok(if e >= DAY_LOOK_ELEVATION.0 {
        (daylook, daylook, 0)
    } else if e >= 0 {
        (twilight, daylook, ramp(e, 0, DAY_LOOK_ELEVATION.0))
    } else if e >= NIGHT_LOOK_ELEVATION.0 {
        (night, twilight, ramp(e, NIGHT_LOOK_ELEVATION.0, 0))
    } else {
        (night, night, 0)
    })
}

/// Solar noon: halfway between sunrise and sunset.
fn solar_noon() -> i64 {
    i64::midpoint(SUNRISE.0, SUNSET.0)
}

/// Position on the stylized path at `ms` after midnight. Above the horizon from sunrise to
/// sunset, highest at `top`; below it the rest of the day, lowest at [`SUN_NIGHT_DEPTH`].
fn sun_path(ms: i64, top: Elevation) -> Result<Body, SimError> {
    let day_span = SUNSET.0 - SUNRISE.0;
    let night_span = WorldMs::DAY.0 - day_span;
    let (p, depth, azimuth_base) = if (SUNRISE.0..SUNSET.0).contains(&ms) {
        (q16_fraction(ms - SUNRISE.0, day_span), top.0, 16_384)
    } else {
        let into_night = posmod(ms - SUNSET.0, WorldMs::DAY.0)?;
        (
            q16_fraction(into_night, night_span),
            -SUN_NIGHT_DEPTH.0,
            49_152,
        )
    };
    let p64 = i64::from(p);
    // 4 p (1 − p) in Q16, at most 2^16; times |depth| < 2^14 fits easily.
    let arc = (4 * p64 * (65_536 - p64)) >> Q16::SHIFT;
    let elevation = i32::try_from((arc * i64::from(depth)) >> Q16::SHIFT)
        .map_err(|_| SimError::Overflow("sun_path"))?;
    // Half a turn across each half of the day: east to west by day, west to east by night.
    let azimuth = turn16(azimuth_base + p64 / 2)?;
    Ok(Body {
        elevation: Elevation(elevation),
        azimuth,
        light_elevation: Elevation(elevation.max(MIN_LIGHT_ELEVATION.0)),
    })
}

/// `part / whole` in Q16, clamped to `0..=Q16::ONE`. Input range: `0 <= part`, `0 < whole`,
/// `part < 2^47`.
fn q16_fraction(part: i64, whole: i64) -> i32 {
    if whole <= 0 {
        return 0;
    }
    let q = (part.clamp(0, whole) << Q16::SHIFT) / whole;
    i32::try_from(q).unwrap_or(Q16::ONE.0)
}

/// A linear ramp from 0 at `lo` to `Q16::ONE` at `hi`, clamped. Input range: `lo < hi`.
fn ramp(x: i32, lo: i32, hi: i32) -> i32 {
    q16_fraction(i64::from(x) - i64::from(lo), i64::from(hi) - i64::from(lo))
}

/// An angle wrapped into one turn.
fn turn16(x: i64) -> Result<Turn16, SimError> {
    u16::try_from(posmod(x, 65_536)?)
        .map(Turn16)
        .map_err(|_| SimError::Overflow("turn16"))
}

#[cfg(test)]
mod tests {
    use super::{
        DAY_LOOK_ELEVATION, LookKey, MIN_LIGHT_ELEVATION, SUN_NOON_ELEVATION, SUNRISE, SUNSET,
        day_looks, sky_time,
    };
    use crate::units::{Q16, WorldMs};
    use proptest::prelude::{ProptestConfig, prop_assert_eq, proptest};

    const HOUR: i64 = 3_600_000;

    fn at(seed: u64, day: i64, ms: i64) -> super::SkyTime {
        sky_time(seed, day, WorldMs(ms)).unwrap_or_else(|e| unreachable!("{e}"))
    }

    #[test]
    fn sun_rises_peaks_and_sets_on_time() {
        assert_eq!(at(1, 0, SUNRISE.0).sun.elevation.0, 0);
        assert_eq!(at(1, 0, 13 * HOUR).sun.elevation, SUN_NOON_ELEVATION);
        assert_eq!(at(1, 0, SUNSET.0).sun.elevation.0, 0);
        assert!(at(1, 0, HOUR).sun.elevation.0 < 0);
        // East at sunrise, south at noon, west at sunset.
        assert_eq!(at(1, 0, SUNRISE.0).sun.azimuth.0, 16_384);
        assert_eq!(at(1, 0, 13 * HOUR).sun.azimuth.0, 32_768);
        assert_eq!(at(1, 0, SUNSET.0).sun.azimuth.0, 49_152);
    }

    #[test]
    fn the_light_never_falls_below_the_lowest_angle() {
        for ms in (0..24 * HOUR).step_by(60_000) {
            let s = at(7, 3, ms);
            assert!(s.sun.light_elevation >= MIN_LIGHT_ELEVATION);
            assert!(s.moon.light_elevation >= MIN_LIGHT_ELEVATION);
            assert!(s.sun.light_elevation >= s.sun.elevation);
        }
    }

    #[test]
    fn the_sun_moves_smoothly_through_midnight_and_the_day() {
        let mut last = at(1, 0, 0);
        for ms in (60_000..48 * HOUR).step_by(60_000) {
            let s = at(1, 0, ms);
            assert!((s.sun.elevation.0 - last.sun.elevation.0).abs() < 200);
            assert!((s.moon.elevation.0 - last.moon.elevation.0).abs() < 200);
            last = s;
        }
    }

    #[test]
    fn moon_phase_cycles_and_is_full_at_half() {
        assert_eq!(at(1, 0, 0).moon_phase, Q16::ZERO);
        assert_eq!(at(1, 15, 0).moon_phase.0, 32_768);
        assert_eq!(at(1, 15, 0).moon_lit, Q16::ONE);
        assert_eq!(at(1, 30, 0).moon_phase, Q16::ZERO);
        assert_eq!(at(1, -30, 0), at(1, -30, 0));
        // A full moon is twelve hours behind the sun: highest near solar midnight.
        assert!(at(1, 15, HOUR).moon.elevation.0 > 50 * 182 - 200);
    }

    #[test]
    fn looks_follow_the_sun() {
        let noon = at(1, 0, 13 * HOUR);
        assert_eq!(
            (noon.look_from.key, noon.look_to.key),
            (LookKey::Day, LookKey::Day)
        );
        assert_eq!(noon.daylight, Q16::ONE);
        let golden = at(1, 0, SUNSET.0 - HOUR);
        assert!(golden.sun.elevation < DAY_LOOK_ELEVATION);
        assert_eq!(
            (golden.look_from.key, golden.look_to.key),
            (LookKey::Dusk, LookKey::Day)
        );
        let morning = at(1, 0, SUNRISE.0 + HOUR / 2);
        assert_eq!(morning.look_from.key, LookKey::Dawn);
        let midnight = at(1, 0, 0);
        assert_eq!(midnight.look_from.key, LookKey::Night);
        assert_eq!(midnight.daylight, Q16::ZERO);
    }

    #[test]
    fn the_night_look_runs_through_midnight() {
        let before = at(9, 4, 24 * HOUR - 1);
        let after = at(9, 5, 0);
        assert_eq!(before.look_from, after.look_from);
    }

    #[test]
    fn seeds_change_sunsets_and_the_same_seed_repeats() {
        let dusk = |seed| at(seed, 10, SUNSET.0 - HOUR / 2).look_from;
        assert_eq!(dusk(1), dusk(1));
        let distinct: std::collections::BTreeSet<_> = (0..64)
            .map(|s| (dusk(s).variant, dusk(s).shade.0))
            .collect();
        assert_eq!(distinct.len(), 64);
        let variants: std::collections::BTreeSet<_> = (0..64).map(|s| dusk(s).variant).collect();
        assert_eq!(variants.len(), 4);
    }

    #[test]
    fn aerosols_vary_by_day_and_stay_in_range() {
        let values: std::collections::BTreeSet<_> =
            (0..32).map(|d| at(5, d, 0).aerosols.0).collect();
        assert!(values.len() > 20);
        assert!(values.iter().all(|v| (0..=Q16::ONE.0).contains(v)));
        assert_eq!(at(5, 3, 0).aerosols, at(5, 3, 80_000_000).aerosols);
    }

    #[test]
    fn day_looks_are_in_key_order_and_in_range() {
        for day in -5..5 {
            let looks = day_looks(3, day).unwrap_or_else(|e| unreachable!("{e}"));
            for (look, key) in looks.iter().zip(LookKey::ALL) {
                assert_eq!(look.key, key);
                assert!(look.variant < 4);
                assert!((0..=Q16::ONE.0).contains(&look.shade.0));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]
        #[test]
        fn same_inputs_same_sky(seed in proptest::num::u64::ANY, day in -1_000_000i64..1_000_000, ms in -100_000_000i64..200_000_000) {
            let a = sky_time(seed, day, WorldMs(ms));
            let b = sky_time(seed, day, WorldMs(ms));
            prop_assert_eq!(a.map(|s| s.checksum()), b.map(|s| s.checksum()));
            // A time past midnight equals the next day at the wrapped time.
            let wrapped = sky_time(seed, day + 1, WorldMs(ms - 86_400_000));
            prop_assert_eq!(a, wrapped);
        }
    }
}

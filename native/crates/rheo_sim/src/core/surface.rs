//! The slow surface state (WI-002, WI-004): wetness, puddle level and snow cover.
//!
//! Each value rises and falls at its own rate: streets get wet fast and stay wet after the
//! rain, puddles fill only in steady rain and dry last, snow cover builds in snowfall and melts
//! above freezing. Nothing integrates per frame. The values are stepped once, in integer maths,
//! when a day's timeline is built, and stored as keyframes (`core::timeline`).

use crate::core::state::RheoState;
use crate::hash::fnv::Fnv64;
use crate::units::{CentiC, Q16, WorldMs};

/// The time between two surface steps and keyframes: 15 game minutes.
pub const STEP: WorldMs = WorldMs(900_000);
/// Surface steps per day.
pub const STEPS_PER_DAY: usize = 96;
const _: () = assert!(STEP.0 * 96 == WorldMs::DAY.0);

/// Wetness gained per step in full rain: soaked after half a game hour.
const WET_GAIN: Q16 = Q16(32_768);
/// Below this much rain the ground dries: 5 %.
const DRY_BELOW: Q16 = Q16(3_277);
/// Drying per step: always, 3 %.
const DRY_BASE: Q16 = Q16(1_966);
/// Extra drying per step at 25 °C and above: 3 %.
const DRY_WARM: Q16 = Q16(1_966);
/// Extra drying per step under an open sky: 2 %.
const DRY_OPEN_SKY: Q16 = Q16(1_311);
/// Puddles fill only above this much rain: 25 %.
const PUDDLE_FROM: Q16 = Q16(16_384);
/// Puddle level gained per step, per unit of rain above [`PUDDLE_FROM`]: 20 %.
const PUDDLE_GAIN: Q16 = Q16(13_107);
/// Snow cover gained per step in full snowfall: 8 %.
const SNOW_GAIN: Q16 = Q16(5_243);
/// Snow cover melted per step at 10 °C and above: 6 %.
const MELT_WARM: Q16 = Q16(3_932);
/// Snow cover washed away per step in full rain: 10 %.
const MELT_RAIN: Q16 = Q16(6_554);

/// The surface state. Every value lies in `0..=65536`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Surface {
    /// How wet the ground is.
    pub wetness: Q16,
    /// How full the puddles are.
    pub puddles: Q16,
    /// How much snow lies on the ground.
    pub snow_cover: Q16,
}

/// `temperature / full`, clamped to `0..=1`. `full` is positive.
fn warmth(temperature: CentiC, full: i32) -> Q16 {
    let t = i64::from(temperature.0.clamp(0, full));
    Q16(i32::try_from((t << Q16::SHIFT) / i64::from(full.max(1))).unwrap_or(0))
}

impl Surface {
    /// A dry, bare ground.
    pub const DRY: Self = Self {
        wetness: Q16::ZERO,
        puddles: Q16::ZERO,
        snow_cover: Q16::ZERO,
    };

    /// The surface one [`STEP`] later, under `state` at `temperature`.
    #[must_use]
    pub fn step(self, state: &RheoState, temperature: CentiC) -> Self {
        let rain = state.rain.clamp_unit();
        let snow = state.snow.clamp_unit();
        let open_sky = Q16(Q16::ONE.0 - state.cloud.clamp_unit().0);
        let drying = if rain < DRY_BELOW {
            DRY_BASE.0
                + DRY_WARM.saturating_mul(warmth(temperature, 2_500)).0
                + DRY_OPEN_SKY.saturating_mul(open_sky).0
        } else {
            0
        };
        // Snow melts above freezing and under rain; half of the melt water wets the ground.
        let melt = if temperature.0 > 0 {
            (MELT_WARM.saturating_mul(warmth(temperature, 1_000)).0
                + MELT_RAIN.saturating_mul(rain).0)
                .min(self.snow_cover.0)
        } else {
            0
        };
        let snow_cover = Q16(self.snow_cover.0 + SNOW_GAIN.saturating_mul(snow).0 - melt);
        let filling = Q16((rain.0 - PUDDLE_FROM.0).max(0));
        let puddles =
            Q16(self.puddles.0 + PUDDLE_GAIN.saturating_mul(filling).0 - drying / 2).clamp_unit();
        // The ground around a puddle stays damp: puddles dry last.
        let wetness = (self.wetness.0 + WET_GAIN.saturating_mul(rain).0 + melt / 2 - drying)
            .max(puddles.0 / 2);
        Self {
            wetness: Q16(wetness).clamp_unit(),
            puddles,
            snow_cover: snow_cover.clamp_unit(),
        }
    }

    /// The blend from `self` to `to` by `t` (clamped to `0..=1`).
    #[must_use]
    pub fn lerp(self, to: Self, t: Q16) -> Self {
        Self {
            wetness: Q16::lerp(self.wetness, to.wetness, t),
            puddles: Q16::lerp(self.puddles, to.puddles, t),
            snow_cover: Q16::lerp(self.snow_cover, to.snow_cover, t),
        }
    }

    /// Feeds the three values into a checksum.
    #[must_use]
    pub fn hash_into(self, h: Fnv64) -> Fnv64 {
        h.i32(self.wetness.0)
            .i32(self.puddles.0)
            .i32(self.snow_cover.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Surface;
    use crate::core::state::RheoState;
    use crate::units::{CentiC, Q16};

    fn run(mut s: Surface, state: &RheoState, temperature: CentiC, steps: usize) -> Surface {
        for _ in 0..steps {
            s = s.step(state, temperature);
        }
        s
    }

    #[test]
    fn streets_stay_wet_after_the_rain_and_puddles_dry_last() {
        let rain = RheoState {
            cloud: Q16::ONE,
            rain: Q16(52_000),
            ..RheoState::default()
        };
        let dry_sky = RheoState::default();
        let warm = CentiC(1_800);
        // One step of rain wets the street; puddles need longer.
        let first = Surface::DRY.step(&rain, warm);
        assert!(first.wetness.0 > 20_000 && first.puddles.0 < 10_000);
        let soaked = run(Surface::DRY, &rain, warm, 16);
        assert_eq!(soaked.wetness, Q16::ONE);
        assert_eq!(soaked.puddles, Q16::ONE);
        // An hour after the rain the street is still wet.
        let later = run(soaked, &dry_sky, warm, 4);
        assert!(later.wetness.0 > 40_000);
        // Five hours later the street is dry but for the last puddles.
        let much_later = run(soaked, &dry_sky, warm, 20);
        assert!(much_later.puddles.0 > 0 && much_later.puddles < soaked.puddles);
        assert_eq!(much_later.wetness.0, much_later.puddles.0 / 2);
        assert_eq!(run(soaked, &dry_sky, warm, 96), Surface::DRY);
    }

    #[test]
    fn snow_builds_in_the_cold_and_melts_in_the_warm() {
        let snowing = RheoState {
            cloud: Q16::ONE,
            snow: Q16(46_000),
            ..RheoState::default()
        };
        let covered = run(Surface::DRY, &snowing, CentiC(-300), 24);
        assert_eq!(covered.snow_cover, Q16::ONE);
        assert_eq!(covered.wetness, Q16::ZERO);
        // Frost keeps it; a thaw melts it and wets the ground.
        let clear = RheoState::default();
        assert_eq!(run(covered, &clear, CentiC(-300), 96).snow_cover, Q16::ONE);
        let thaw = covered.step(&clear, CentiC(800));
        assert!(thaw.snow_cover < covered.snow_cover);
        assert_eq!(run(covered, &clear, CentiC(800), 40).snow_cover, Q16::ZERO);
    }
}

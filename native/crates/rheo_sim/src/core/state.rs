//! `RheoState`: the small quantised weather state every module reads (WI-001, WI-026).
//!
//! Cloud, fog, rain, snow, dust and thunder are fractions in `Q16` (`0..=65536`); wind is a
//! small integer vector in millimetres per tick. Sun and moon angles come from the time of day
//! (WT-004) and are not part of this state.

use crate::hash::fnv::Fnv64;
use crate::math::q16::lerp_i32;
use crate::units::{Dir8, MmPerTick, Q16};

/// tan(22.5°) in Q16: the border between a cardinal and a diagonal direction.
const TAN_22_5_Q16: i64 = 27_146;
/// 1/√2 in Q16: the axis share of a diagonal direction.
const INV_SQRT2_Q16: i64 = 46_341;

/// The wind: the velocity of the air on the ground plane, in millimetres per tick.
///
/// Axes are Godot's: `x` points east, `z` points south. The direction is where the air moves
/// to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Wind {
    /// East component.
    pub x: MmPerTick,
    /// South component.
    pub z: MmPerTick,
}

impl Wind {
    /// A wind of `speed` toward `dir`; `speed` is clamped to `0..=2^20` mm per tick.
    #[must_use]
    pub fn from_dir8(dir: Dir8, speed: MmPerTick) -> Self {
        let s = i64::from(speed.0.clamp(0, 1 << 20));
        let d = (s * INV_SQRT2_Q16) >> Q16::SHIFT;
        // (east, north) per direction, clockwise from north.
        let (east, north) = match dir.get() {
            0 => (0, s),
            1 => (d, d),
            2 => (s, 0),
            3 => (d, -d),
            4 => (0, -s),
            5 => (-d, -d),
            6 => (-s, 0),
            _ => (-d, d),
        };
        // Both stay within ±2^20, so they fit i32.
        Self {
            x: MmPerTick(i32::try_from(east).unwrap_or(0)),
            z: MmPerTick(i32::try_from(-north).unwrap_or(0)),
        }
    }

    /// The nearest of the eight directions, or `None` for no wind.
    #[must_use]
    pub fn dir8(self) -> Option<Dir8> {
        let east = i64::from(self.x.0);
        let north = -i64::from(self.z.0);
        let (ae, an) = (east.abs(), north.abs());
        let step = if ae == 0 && an == 0 {
            return None;
        } else if ae << Q16::SHIFT <= an * TAN_22_5_Q16 {
            if north > 0 { 0 } else { 4 }
        } else if an << Q16::SHIFT <= ae * TAN_22_5_Q16 {
            if east > 0 { 2 } else { 6 }
        } else {
            match (east > 0, north > 0) {
                (true, true) => 1,
                (true, false) => 3,
                (false, false) => 5,
                (false, true) => 7,
            }
        };
        Dir8::try_from(step).ok()
    }

    /// The squared speed in (mm per tick)², saturating at `i64::MAX` (only reached when both
    /// parts are `i32::MIN`).
    #[must_use]
    pub fn length_sq(self) -> i64 {
        let (x, z) = (i64::from(self.x.0), i64::from(self.z.0));
        (x * x).saturating_add(z * z)
    }

    /// Component-wise blend from `self` to `to` by `t` (clamped to `0..=1`).
    #[must_use]
    pub fn lerp(self, to: Self, t: Q16) -> Self {
        Self {
            x: MmPerTick(lerp_i32(self.x.0, to.x.0, t)),
            z: MmPerTick(lerp_i32(self.z.0, to.z.0, t)),
        }
    }
}

/// The weather state every module reads (spec §2.3, WI-001).
///
/// Every fraction is meant to lie in `0..=65536`; [`RheoState::clamped`] enforces that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RheoState {
    /// Cloud cover.
    pub cloud: Q16,
    /// Fog density.
    pub fog: Q16,
    /// Rain intensity.
    pub rain: Q16,
    /// Snow intensity.
    pub snow: Q16,
    /// Dust in the air.
    pub dust: Q16,
    /// Thunder activity.
    pub thunder: Q16,
    /// The wind.
    pub wind: Wind,
}

impl RheoState {
    /// The fractions in a fixed order: cloud, fog, rain, snow, dust, thunder.
    #[must_use]
    pub fn fractions(&self) -> [Q16; 6] {
        [
            self.cloud,
            self.fog,
            self.rain,
            self.snow,
            self.dust,
            self.thunder,
        ]
    }

    /// A state from fractions in the order of [`RheoState::fractions`], and a wind.
    #[must_use]
    pub fn from_fractions(f: [Q16; 6], wind: Wind) -> Self {
        let [cloud, fog, rain, snow, dust, thunder] = f;
        Self {
            cloud,
            fog,
            rain,
            snow,
            dust,
            thunder,
            wind,
        }
    }

    /// Every fraction clamped to `0..=1`.
    #[must_use]
    pub fn clamped(&self) -> Self {
        Self::from_fractions(self.fractions().map(Q16::clamp_unit), self.wind)
    }

    /// The blend from `self` to `to` by `t` (clamped to `0..=1`), field by field.
    #[must_use]
    pub fn lerp(&self, to: &Self, t: Q16) -> Self {
        let a = self.fractions();
        let b = to.fractions();
        let mut out = a;
        for (o, (x, y)) in out.iter_mut().zip(a.iter().zip(b.iter())) {
            *o = Q16::lerp(*x, *y, t);
        }
        Self::from_fractions(out, self.wind.lerp(to.wind, t))
    }

    /// An FNV-1a 64 checksum of every field, in declaration order, as little-endian `i32`s.
    #[must_use]
    pub fn checksum(&self) -> u64 {
        let mut h = Fnv64::new();
        for f in self.fractions() {
            h = h.i32(f.0);
        }
        h.i32(self.wind.x.0).i32(self.wind.z.0).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::{RheoState, Wind};
    use crate::units::{Dir8, MmPerTick, Q16};

    #[test]
    fn wind_direction_round_trips() {
        for step in 0..8 {
            let dir = Dir8::try_from(step).ok();
            let wind = dir.map(|d| Wind::from_dir8(d, MmPerTick(100)));
            assert_eq!(wind.and_then(Wind::dir8), dir);
        }
        assert_eq!(Wind::default().dir8(), None);
    }

    #[test]
    fn north_is_minus_z() {
        let north = Dir8::try_from(0)
            .ok()
            .map(|d| Wind::from_dir8(d, MmPerTick(10)));
        assert_eq!(
            north,
            Some(Wind {
                x: MmPerTick(0),
                z: MmPerTick(-10)
            })
        );
    }

    #[test]
    fn lerp_halfway_and_clamp() {
        let a = RheoState::default();
        let b = RheoState {
            cloud: Q16::ONE,
            wind: Wind {
                x: MmPerTick(100),
                z: MmPerTick(-40),
            },
            ..RheoState::default()
        };
        let mid = a.lerp(&b, Q16(32_768));
        assert_eq!(mid.cloud, Q16(32_768));
        assert_eq!(mid.wind.x, MmPerTick(50));
        assert_eq!(mid.wind.z, MmPerTick(-20));
        let over = RheoState {
            fog: Q16(99_999),
            ..RheoState::default()
        };
        assert_eq!(over.clamped().fog, Q16::ONE);
    }
}

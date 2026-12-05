//! Unit newtypes (spec §3 rule 1, RQ-18, RQ-54): `Mm`, `MmPerTick`, `Tick`, `WorldMs`, `Q16`,
//! `Q14`, `CentiC`, `Turn16`, `Dir8`, `BodyId`, `OwnerId`, and for bodies `Mm3`, `Grams`, `GMmPerTick`,
//! `TurnPerTick`, `AngImpulse` (RQ-76). Conversions go through
//! `From`/`TryFrom` only.
//!
//! The frozen unit names are listed in `frozen_names.toml` under `[frozen.units]`.

use crate::error::SimError;

/// A length in millimetres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mm(pub i64);

/// A speed in millimetres per simulation tick (120 ticks per second).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MmPerTick(pub i32);

/// A simulation tick. The simulation runs at [`Tick::PER_SECOND`] ticks per second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(pub i64);

impl Tick {
    /// Simulation ticks per second at normal speed (spec §3 rule 1).
    pub const PER_SECOND: i64 = 120;
}

/// World time in milliseconds of game time (spec §10). A game day is [`WorldMs::DAY`] long.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldMs(pub i64);

impl WorldMs {
    /// One game day: 24 hours of game time. How fast it passes in real time is the clock's rate.
    pub const DAY: Self = Self(86_400_000);
    /// One game hour.
    pub const HOUR: Self = Self(3_600_000);
}

/// A fraction in 16.16 fixed point: 65536 is 1.0 (spec §3 rule 1). Arithmetic is in `math::q16`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Q16(pub i32);

impl Q16 {
    /// 0.0.
    pub const ZERO: Self = Self(0);
    /// 1.0.
    pub const ONE: Self = Self(65_536);
    /// The number of fraction bits.
    pub const SHIFT: u32 = 16;

    /// The value clamped to `0.0..=1.0`.
    #[must_use]
    pub fn clamp_unit(self) -> Self {
        Self(self.0.clamp(0, Self::ONE.0))
    }
}

/// A fraction in 2.14 fixed point: 16384 is 1.0 (RQ-54). Used for unit vectors, such as the axis
/// of a force cone, whose components lie in `-1.0..=1.0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Q14(pub i16);

impl Q14 {
    /// 0.0.
    pub const ZERO: Self = Self(0);
    /// 1.0.
    pub const ONE: Self = Self(16_384);
    /// The number of fraction bits.
    pub const SHIFT: u32 = 14;
}

/// A temperature in hundredths of a degree Celsius (WX-32): `2150` is 21.5 °C.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CentiC(pub i32);

impl CentiC {
    /// A whole number of degrees Celsius. Input range: any `i32`; the result saturates.
    #[must_use]
    pub const fn from_degrees(degrees: i32) -> Self {
        Self(degrees.saturating_mul(100))
    }

    /// The same temperature in hundredths of a degree Fahrenheit, rounded toward negative
    /// infinity and saturating at the `i32` range.
    #[must_use]
    pub fn to_centi_f(self) -> i32 {
        let f = (i64::from(self.0) * 9).div_euclid(5) + 3_200;
        i32::try_from(f).unwrap_or(if f < 0 { i32::MIN } else { i32::MAX })
    }
}

/// An angle in 1/65536 of a turn. Wraps at a full turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Turn16(pub u16);

/// One of eight compass directions, clockwise in steps of 45 degrees (FQ-17): 0 is north
/// (Godot's −Z), 2 is east (+X), 4 is south (+Z), 6 is west (−X).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dir8(u8);

impl Dir8 {
    /// The direction number, `0..8`.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }

    /// The direction `n` steps further clockwise, wrapping at eight.
    #[must_use]
    pub fn rotated(self, n: u8) -> Self {
        Self(self.0.wrapping_add(n) & 7)
    }
}

impl TryFrom<u8> for Dir8 {
    type Error = SimError;

    /// Accepts `0..8`.
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value < 8 {
            Ok(Self(value))
        } else {
            Err(SimError::OutOfRange("Dir8"))
        }
    }
}

impl From<Dir8> for Turn16 {
    fn from(dir: Dir8) -> Self {
        // 8192 = 65536 / 8; at most 7 * 8192 = 57344, which fits u16.
        Self(u16::from(dir.0).wrapping_mul(8192))
    }
}

/// The stable id of a simulated body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BodyId(pub u32);

/// The stable id of a world event's owner (a player id, spec §9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnerId(pub u32);

/// A volume in cubic millimetres: a proxy point's share of a body's volume (spec §8.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mm3(pub i64);

/// A mass in grams (RQ-76).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Grams(pub i64);

/// A linear impulse in gram millimetres per tick: a mass in grams times a change of velocity in
/// mm per tick (RQ-76).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GMmPerTick(pub i64);

/// An angular velocity in 1/65536 of a turn per tick (RQ-76). Signed, unlike [`Turn16`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TurnPerTick(pub i32);

/// An angular impulse in g·mm²·(1/65536 turn) per tick: a moment of inertia times a change of
/// [`TurnPerTick`] (RQ-76).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AngImpulse(pub i64);

#[cfg(test)]
mod tests {
    use super::{Dir8, Q16, Turn16};

    #[test]
    fn dir8_accepts_only_eight_values() {
        assert!(Dir8::try_from(7).is_ok());
        assert!(Dir8::try_from(8).is_err());
    }

    #[test]
    fn dir8_rotates_and_converts() {
        let west = Dir8::try_from(6).ok().unwrap_or_default();
        assert_eq!(west.rotated(3).get(), 1);
        assert_eq!(Turn16::from(west), Turn16(49_152));
    }

    #[test]
    fn celsius_converts_to_fahrenheit() {
        assert_eq!(super::CentiC(0).to_centi_f(), 3_200);
        assert_eq!(super::CentiC(10_000).to_centi_f(), 21_200);
        assert_eq!(super::CentiC(-4_000).to_centi_f(), -4_000);
        assert_eq!(super::CentiC::from_degrees(21), super::CentiC(2_100));
    }

    #[test]
    fn q16_clamps_to_unit() {
        assert_eq!(Q16(-5).clamp_unit(), Q16::ZERO);
        assert_eq!(Q16(70_000).clamp_unit(), Q16::ONE);
    }
}

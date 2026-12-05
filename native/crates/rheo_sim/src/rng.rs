//! PCG32 streams, seeded per system (spec §3 rule 5).
//!
//! The generator is the published PCG32 (XSH RR, 64-bit state, 32-bit output), written from its
//! description by M. E. O'Neill (<https://www.pcg-random.org/>). All arithmetic is on unsigned
//! integers with explicit wrapping, so the stream is the same on every platform.

use crate::error::SimError;
use crate::math::int::low_u32;

/// The 64-bit LCG multiplier of PCG32.
const MULTIPLIER: u64 = 6_364_136_223_846_793_005;

/// Stream ids, one per system that draws numbers. Never reuse or renumber one: a changed id
/// changes every value that system produces.
pub mod streams {
    /// The keyframe timeline of WT-002, replaced by the spell schedule (WT-010). Retired; the
    /// id stays taken.
    pub const TIMELINE: u64 = 1;
    /// The anchor spell at each day's start (`core::schedule`).
    pub const ANCHOR: u64 = 2;
    /// The spells of a day after its anchor (`core::schedule`).
    pub const SCHEDULE: u64 = 3;
    /// The temperature offset of a day (`core::climate`).
    pub const CLIMATE: u64 = 4;
    /// The ambience schedule (`core::ambience`).
    pub const AMBIENCE: u64 = 5;
    /// The sky look variants of a day (`core::sky_time`, WT-004).
    pub const SKY: u64 = 6;
}

/// One PCG32 stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    /// A stream seeded with `seed` on stream `stream`. Only the low 63 bits of `stream` count:
    /// ids that differ there give different sequences. Input range: any `seed` and `stream`.
    ///
    /// ```
    /// use rheo_sim::rng::Pcg32;
    /// let mut rng = Pcg32::new(42, 54);
    /// assert_eq!(rng.next_u32(), 0xa15c_02b7);
    /// ```
    #[must_use]
    pub fn new(seed: u64, stream: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: (stream << 1) | 1,
        };
        rng.step();
        rng.state = rng.state.wrapping_add(seed);
        rng.step();
        rng
    }

    fn step(&mut self) {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(self.inc);
    }

    /// The next 32-bit output.
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.step();
        // The output permutation: xorshift high bits down, then a data-dependent rotation.
        // `>>` on u64 is logical (spec §3 rule 4).
        let xorshifted = low_u32(((old >> 18) ^ old) >> 27);
        let rot = low_u32(old >> 59);
        xorshifted.rotate_right(rot)
    }

    /// A uniform value in `0..bound` with no modulo bias.
    ///
    /// Input range: `bound` from 1 to `u32::MAX`. Rejects the few raw outputs below
    /// `2^32 mod bound`, so the loop ends with probability 1 and is deterministic.
    ///
    /// # Errors
    ///
    /// [`SimError::DivisionByZero`] when `bound` is 0.
    pub fn next_bounded(&mut self, bound: u32) -> Result<u32, SimError> {
        let threshold = bound
            .wrapping_neg()
            .checked_rem(bound)
            .ok_or(SimError::DivisionByZero)?;
        loop {
            let r = self.next_u32();
            if r >= threshold {
                return r.checked_rem(bound).ok_or(SimError::DivisionByZero);
            }
        }
    }

    /// A uniform value in `-span..=span`. Input range: `span` from 0 to 2^30.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] when `span` is outside that range.
    pub fn next_signed(&mut self, span: i32) -> Result<i32, SimError> {
        if !(0..=1 << 30).contains(&span) {
            return Err(SimError::OutOfRange("Pcg32::next_signed span"));
        }
        let width = u32::try_from(span)
            .ok()
            .and_then(|s| s.checked_mul(2))
            .and_then(|s| s.checked_add(1))
            .ok_or(SimError::OutOfRange("Pcg32::next_signed span"))?;
        centre(self.next_bounded(width)?, span)
    }
}

/// Maps a draw `r` in `0..=2·span` to `r − span` in `−span..=span`. Formed in `i64`, so the
/// largest draw (2^31 at span 2^30) narrows without error.
fn centre(r: u32, span: i32) -> Result<i32, SimError> {
    i32::try_from(i64::from(r) - i64::from(span))
        .map_err(|_| SimError::Overflow("Pcg32::next_signed"))
}

#[cfg(test)]
mod tests {
    use super::{Pcg32, centre};

    #[test]
    fn bounded_stays_in_range() {
        let mut rng = Pcg32::new(7, 3);
        for _ in 0..1000 {
            assert!(rng.next_bounded(10).is_ok_and(|v| v < 10));
            assert!(rng.next_signed(5).is_ok_and(|v| (-5..=5).contains(&v)));
        }
        assert!(rng.next_bounded(0).is_err());
        assert!(rng.next_signed(-1).is_err());
    }

    #[test]
    fn signed_works_at_the_top_of_its_range() {
        let span = 1 << 30;
        let mut rng = Pcg32::new(1, 9);
        for _ in 0..10_000 {
            assert!(
                rng.next_signed(span)
                    .is_ok_and(|v| (-span..=span).contains(&v))
            );
        }
        assert!(rng.next_signed(span + 1).is_err());
        // The two extreme draws at the top span, which `next_bounded` can return.
        assert_eq!(centre(1 << 31, span), Ok(span));
        assert_eq!(centre(0, span), Ok(-span));
    }

    #[test]
    fn streams_differ() {
        let mut a = Pcg32::new(1, 1);
        let mut b = Pcg32::new(1, 2);
        assert_ne!(a.next_u32(), b.next_u32());
    }
}

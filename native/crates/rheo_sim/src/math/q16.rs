//! `Q16` fixed point (65536 = 1.0): multiply, divide and blend with 64-bit intermediates
//! (spec §3 rule 3).
//!
//! A `Q16` holds an `i32`, so it spans about −32768.0 to +32768.0. Products and quotients are
//! formed in `i64`, where they cannot overflow, and rounded toward negative infinity on the way
//! back. A result that does not fit an `i32` is an error (`checked_*`) or clamped
//! (`saturating_*`); the caller picks which by name.

use crate::error::SimError;
use crate::math::int::floor_div;
use crate::units::Q16;

/// Narrows an `i64` Q16 result, or reports which operation overflowed.
fn narrow(value: i64, op: &'static str) -> Result<Q16, SimError> {
    i32::try_from(value)
        .map(Q16)
        .map_err(|_| SimError::Overflow(op))
}

/// Narrows by clamping to the `i32` range.
fn clamp(value: i64) -> Q16 {
    Q16(i32::try_from(value).unwrap_or(if value < 0 { i32::MIN } else { i32::MAX }))
}

impl Q16 {
    /// A whole number as Q16.
    ///
    /// Input range: −32768..=32767.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] outside that range.
    pub fn from_int(n: i32) -> Result<Self, SimError> {
        narrow(i64::from(n) << Self::SHIFT, "Q16::from_int")
    }

    /// `self × rhs`, rounded toward negative infinity.
    ///
    /// Input range: any two `Q16`. The `i64` product (at most 2^62 in size) cannot overflow;
    /// the result must fit an `i32` after the shift back.
    ///
    /// ```
    /// use rheo_sim::units::Q16;
    /// let half = Q16(32_768);
    /// assert_eq!(half.checked_mul(half), Ok(Q16(16_384)));
    /// ```
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] when the product leaves the `Q16` range.
    pub fn checked_mul(self, rhs: Self) -> Result<Self, SimError> {
        narrow(Self::wide_mul(self, rhs), "Q16::checked_mul")
    }

    /// `self × rhs`, clamped to the `Q16` range. Input range: any two `Q16`.
    #[must_use]
    pub fn saturating_mul(self, rhs: Self) -> Self {
        clamp(Self::wide_mul(self, rhs))
    }

    /// `self ÷ rhs`, rounded toward negative infinity.
    ///
    /// Input range: any `self`; any `rhs` except 0. `self` is widened to `i64` and shifted
    /// left 16 bits (at most 2^47 in size), so the shift cannot overflow.
    ///
    /// ```
    /// use rheo_sim::units::Q16;
    /// assert_eq!(Q16::ONE.checked_div(Q16(131_072)), Ok(Q16(32_768)));
    /// ```
    ///
    /// # Errors
    ///
    /// [`SimError::DivisionByZero`] when `rhs` is 0, [`SimError::Overflow`] when the quotient
    /// leaves the `Q16` range.
    pub fn checked_div(self, rhs: Self) -> Result<Self, SimError> {
        let q = floor_div(i64::from(self.0) << Self::SHIFT, i64::from(rhs.0))?;
        narrow(q, "Q16::checked_div")
    }

    /// The blend `a + (b − a) × t` with `t` clamped to `0.0..=1.0`.
    ///
    /// Input range: any `a`, `b` and `t`. The difference (at most 2^32) times `t` (at most 2^16)
    /// fits an `i64`, and the result lies between `a` and `b`, so it never overflows.
    ///
    /// ```
    /// use rheo_sim::units::Q16;
    /// assert_eq!(Q16::lerp(Q16(0), Q16(100), Q16(32_768)), Q16(50));
    /// ```
    #[must_use]
    pub fn lerp(a: Self, b: Self, t: Self) -> Self {
        Self(lerp_i32(a.0, b.0, t))
    }

    fn wide_mul(a: Self, b: Self) -> i64 {
        // |a × b| <= 2^62, so the product fits; `>>` on i64 is arithmetic (floor).
        (i64::from(a.0) * i64::from(b.0)) >> Self::SHIFT
    }
}

/// The blend `a + (b − a) × t` for plain integers in a unit (mm, mm per tick), `t` clamped to
/// `0.0..=1.0`. Input range: any `a`, `b`, `t`; the result lies between `a` and `b`.
#[must_use]
pub fn lerp_i32(a: i32, b: i32, t: Q16) -> i32 {
    let t = i64::from(t.clamp_unit().0);
    let (a64, b64) = (i64::from(a), i64::from(b));
    // |b − a| <= 2^32 and t <= 2^16, so the product fits easily.
    let step = ((b64 - a64) * t) >> Q16::SHIFT;
    // |step| <= |b − a| with the sign of b − a, so a + step lies between a and b and fits i32.
    i32::try_from(a64 + step).unwrap_or(a)
}

#[cfg(test)]
mod tests {
    use super::lerp_i32;
    use crate::error::SimError;
    use crate::units::Q16;

    #[test]
    fn mul_rounds_toward_negative_infinity() {
        assert_eq!(Q16(-1).checked_mul(Q16(1)), Ok(Q16(-1)));
        assert_eq!(Q16(1).checked_mul(Q16(1)), Ok(Q16(0)));
        assert_eq!(Q16::ONE.checked_mul(Q16(-3)), Ok(Q16(-3)));
    }

    #[test]
    fn lerp_ends_and_clamps() {
        assert_eq!(lerp_i32(10, 20, Q16::ZERO), 10);
        assert_eq!(lerp_i32(10, 20, Q16::ONE), 20);
        assert_eq!(lerp_i32(10, 20, Q16(200_000)), 20);
        assert_eq!(lerp_i32(i32::MIN, i32::MAX, Q16::ONE), i32::MAX);
        assert_eq!(lerp_i32(i32::MAX, i32::MIN, Q16::ONE), i32::MIN);
    }

    #[test]
    fn div_by_zero() {
        assert_eq!(
            Q16::ONE.checked_div(Q16::ZERO),
            Err(SimError::DivisionByZero)
        );
    }
}

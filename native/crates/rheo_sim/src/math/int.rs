//! `floor_div`, `posmod` and named narrowing helpers with stated input ranges (spec §3 rules 2
//! and 3).
//!
//! Plain `/` and `%` truncate toward zero, which is wrong for grid and cell maths on values that
//! can be negative. These functions round toward negative infinity instead.

use crate::error::SimError;

/// `a / b` rounded toward negative infinity.
///
/// Input range: any `a`; any `b` except 0. `i64::MIN / -1` is the one overflow.
///
/// ```
/// use rheo_sim::math::int::floor_div;
/// assert_eq!(floor_div(-7, 2), Ok(-4));
/// assert_eq!(floor_div(7, -2), Ok(-4));
/// assert_eq!(floor_div(-8, 2), Ok(-4));
/// ```
///
/// # Errors
///
/// [`SimError::DivisionByZero`] when `b` is 0, [`SimError::Overflow`] for `i64::MIN / -1`.
pub fn floor_div(a: i64, b: i64) -> Result<i64, SimError> {
    if b == 0 {
        return Err(SimError::DivisionByZero);
    }
    let q = a.checked_div(b).ok_or(SimError::Overflow("floor_div"))?;
    let r = a.checked_rem(b).ok_or(SimError::Overflow("floor_div"))?;
    // Truncation rounded up when the signs differ and there is a remainder; step down once.
    if r != 0 && ((r < 0) != (b < 0)) {
        q.checked_sub(1).ok_or(SimError::Overflow("floor_div"))
    } else {
        Ok(q)
    }
}

/// The remainder that goes with [`floor_div`]: `a == b * floor_div(a, b) + posmod(a, b)`.
///
/// The result has the sign of `b`: it lies in `0..b` for a positive `b` and in `b+1..=0` for a
/// negative `b`. Input range: any `a`; any `b` except 0.
///
/// ```
/// use rheo_sim::math::int::posmod;
/// assert_eq!(posmod(-7, 3), Ok(2));
/// assert_eq!(posmod(7, -3), Ok(-2));
/// ```
///
/// # Errors
///
/// [`SimError::DivisionByZero`] when `b` is 0.
pub fn posmod(a: i64, b: i64) -> Result<i64, SimError> {
    if b == 0 {
        return Err(SimError::DivisionByZero);
    }
    // `i64::MIN % -1` overflows in Rust; its true remainder is 0.
    let r = a.checked_rem(b).unwrap_or(0);
    if r != 0 && ((r < 0) != (b < 0)) {
        // |r| < |b| and the signs differ, so `r + b` cannot overflow.
        Ok(r.wrapping_add(b))
    } else {
        Ok(r)
    }
}

/// The low 32 bits of `x`, by definition a wrapping narrowing (PCG output, checksums).
#[must_use]
pub fn low_u32(x: u64) -> u32 {
    let [b0, b1, b2, b3, ..] = x.to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Reinterprets the bits of `x` as unsigned (seeds handed over from GDScript's signed `int`).
#[must_use]
pub fn bits_u64(x: i64) -> u64 {
    u64::from_le_bytes(x.to_le_bytes())
}

/// Reinterprets the bits of `x` as signed.
#[must_use]
pub fn bits_i64(x: u64) -> i64 {
    i64::from_le_bytes(x.to_le_bytes())
}

#[cfg(test)]
mod tests {
    use super::{bits_i64, bits_u64, floor_div, low_u32, posmod};
    use crate::error::SimError;

    #[test]
    fn floor_div_on_every_sign() {
        assert_eq!(floor_div(7, 2), Ok(3));
        assert_eq!(floor_div(-7, 2), Ok(-4));
        assert_eq!(floor_div(7, -2), Ok(-4));
        assert_eq!(floor_div(-7, -2), Ok(3));
        assert_eq!(floor_div(-1, 1000), Ok(-1));
        assert_eq!(floor_div(0, -3), Ok(0));
    }

    #[test]
    fn floor_div_edges() {
        assert_eq!(floor_div(1, 0), Err(SimError::DivisionByZero));
        assert!(floor_div(i64::MIN, -1).is_err());
        assert_eq!(floor_div(i64::MIN, 1), Ok(i64::MIN));
        assert_eq!(floor_div(i64::MIN, 2), Ok(i64::MIN / 2));
        assert_eq!(floor_div(i64::MAX, -1), Ok(-i64::MAX));
    }

    #[test]
    fn posmod_on_every_sign() {
        assert_eq!(posmod(7, 3), Ok(1));
        assert_eq!(posmod(-7, 3), Ok(2));
        assert_eq!(posmod(7, -3), Ok(-2));
        assert_eq!(posmod(-7, -3), Ok(-1));
        assert_eq!(posmod(-3, 3), Ok(0));
        assert_eq!(posmod(i64::MIN, -1), Ok(0));
        assert_eq!(posmod(i64::MIN, i64::MAX), Ok(i64::MAX - 1));
        assert_eq!(posmod(1, 0), Err(SimError::DivisionByZero));
    }

    #[test]
    fn narrowing_helpers() {
        assert_eq!(low_u32(0x1234_5678_9abc_def0), 0x9abc_def0);
        assert_eq!(bits_u64(-1), u64::MAX);
        assert_eq!(bits_i64(u64::MAX), -1);
    }
}

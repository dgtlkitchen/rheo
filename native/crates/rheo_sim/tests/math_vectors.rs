//! `math_vectors`: golden vectors and properties for `floor_div`, `posmod` and `Q16` (spec §3).
//!
//! Properties compare against a reference computed in `i128`, where nothing can overflow.

#[path = "vectors/math.rs"]
mod vectors;

use proptest::prelude::{any, prop_assert, prop_assert_eq, prop_assume, proptest};
use rheo_sim::math::int::{floor_div, posmod};
use rheo_sim::math::q16::lerp_i32;
use rheo_sim::units::Q16;

/// Floor division in `i128`: the reference.
fn floor_div_ref(a: i128, b: i128) -> i128 {
    a.div_euclid(b) - i128::from(b < 0 && a.rem_euclid(b) != 0)
}

#[test]
fn floor_div_and_posmod_vectors() {
    for &(a, b, q, r) in vectors::FLOOR_DIV {
        assert_eq!(floor_div(a, b), Ok(q), "floor_div({a}, {b})");
        assert_eq!(posmod(a, b), Ok(r), "posmod({a}, {b})");
    }
    for &(a, b) in vectors::FLOOR_DIV_ERRORS {
        assert!(floor_div(a, b).is_err(), "floor_div({a}, {b})");
    }
}

#[test]
fn q16_mul_vectors() {
    for &(a, b, want) in vectors::Q16_MUL {
        assert_eq!(Q16(a).checked_mul(Q16(b)).ok(), want.map(Q16), "{a} × {b}");
    }
}

#[test]
fn q16_div_vectors() {
    for &(a, b, want) in vectors::Q16_DIV {
        assert_eq!(Q16(a).checked_div(Q16(b)).ok(), want.map(Q16), "{a} ÷ {b}");
    }
}

#[test]
fn q16_saturating_mul_clamps_at_both_ends() {
    assert_eq!(Q16(i32::MAX).saturating_mul(Q16(i32::MAX)), Q16(i32::MAX));
    assert_eq!(Q16(i32::MIN).saturating_mul(Q16(i32::MAX)), Q16(i32::MIN));
    assert_eq!(Q16(i32::MIN).saturating_mul(Q16(-65_536)), Q16(i32::MAX));
}

proptest! {
    /// `floor_div` rounds toward negative infinity for every sign, and `posmod` completes it.
    #[test]
    fn floor_div_matches_reference(a in any::<i64>(), b in any::<i64>()) {
        prop_assume!(b != 0 && !(a == i64::MIN && b == -1));
        let q = floor_div(a, b);
        let r = posmod(a, b);
        let q_ref = floor_div_ref(i128::from(a), i128::from(b));
        prop_assert_eq!(q.map(i128::from), Ok(q_ref));
        let r = r.map_or(i128::MAX, i128::from);
        prop_assert_eq!(i128::from(b) * q_ref + r, i128::from(a));
        prop_assert!(r == 0 || (r < 0) == (b < 0));
        prop_assert!(r.abs() < i128::from(b).abs());
    }

    /// Negative values near a cell border land in the right cell (window and grid maths).
    #[test]
    fn negative_cells(a in -1_000_000_i64..0, b in 1_i64..10_000) {
        let q = floor_div(a, b).unwrap_or(0);
        let r = posmod(a, b).unwrap_or(-1);
        prop_assert!(q < 0);
        prop_assert!((0..b).contains(&r));
        prop_assert!(q * b <= a && a < (q + 1) * b);
    }

    /// `Q16` products are floored in `i128` and fail exactly when they leave the `i32` range.
    #[test]
    fn q16_mul_matches_reference(a in any::<i32>(), b in any::<i32>()) {
        let wide = (i128::from(a) * i128::from(b)) >> 16;
        let want = i32::try_from(wide).ok().map(Q16);
        prop_assert_eq!(Q16(a).checked_mul(Q16(b)).ok(), want);
        let clamped = i32::try_from(wide.clamp(i128::from(i32::MIN), i128::from(i32::MAX)))
            .unwrap_or(0);
        prop_assert_eq!(Q16(a).saturating_mul(Q16(b)), Q16(clamped));
    }

    /// `Q16` quotients are floored and fail exactly on zero or when they leave the range.
    #[test]
    fn q16_div_matches_reference(a in any::<i32>(), b in any::<i32>()) {
        let got = Q16(a).checked_div(Q16(b)).ok();
        if b == 0 {
            prop_assert_eq!(got, None);
        } else {
            let wide = floor_div_ref(i128::from(a) << 16, i128::from(b));
            prop_assert_eq!(got, i32::try_from(wide).ok().map(Q16));
        }
    }

    /// A blend stays between its ends for every input.
    #[test]
    fn lerp_stays_between(a in any::<i32>(), b in any::<i32>(), t in any::<i32>()) {
        let v = lerp_i32(a, b, Q16(t));
        prop_assert!(a.min(b) <= v && v <= a.max(b));
    }
}

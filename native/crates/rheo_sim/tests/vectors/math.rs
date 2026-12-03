//! Golden vectors for `math::int` and `math::q16`, checked on every platform (spec §3).
//!
//! Each row is worked out by hand from the definitions: floor division rounds toward negative
//! infinity, and the remainder takes the sign of the divisor.

/// `(a, b, floor_div(a, b), posmod(a, b))`.
pub const FLOOR_DIV: &[(i64, i64, i64, i64)] = &[
    (7, 2, 3, 1),
    (-7, 2, -4, 1),
    (7, -2, -4, -1),
    (-7, -2, 3, -1),
    (-1, 1000, -1, 999),
    (-1000, 1000, -1, 0),
    (-1001, 1000, -2, 999),
    (0, 5, 0, 0),
    (0, -5, 0, 0),
    (i64::MAX, 1, i64::MAX, 0),
    (i64::MIN, 1, i64::MIN, 0),
    (i64::MIN, 2, -4_611_686_018_427_387_904, 0),
    (i64::MIN, -2, 4_611_686_018_427_387_904, 0),
    (i64::MIN, i64::MAX, -2, i64::MAX - 1),
    (i64::MAX, i64::MIN, -1, -1),
    (-86_400_001, 86_400_000, -2, 86_399_999),
];

/// `(a, b)` for which `floor_div` must fail: division by zero and `i64::MIN / -1`.
pub const FLOOR_DIV_ERRORS: &[(i64, i64)] = &[(1, 0), (0, 0), (i64::MIN, -1)];

/// `(a, b, a × b)` in Q16 raw values, `None` where the product leaves the `i32` range.
pub const Q16_MUL: &[(i32, i32, Option<i32>)] = &[
    (65_536, 65_536, Some(65_536)),
    (32_768, 32_768, Some(16_384)),
    (-1, 1, Some(-1)),
    (1, 1, Some(0)),
    (-65_536, 65_536, Some(-65_536)),
    // 32767.99… × 1.0 is the top of the range.
    (i32::MAX, 65_536, Some(i32::MAX)),
    (i32::MIN, 65_536, Some(i32::MIN)),
    // −32768.0 × −1.0 = +32768.0, one past the top.
    (i32::MIN, -65_536, None),
    // 256.0 × 128.0 = 32768.0, one past the top; 256.0 × −128.0 = −32768.0 fits.
    (16_777_216, 8_388_608, None),
    (16_777_216, -8_388_608, Some(i32::MIN)),
    (i32::MAX, i32::MAX, None),
    (i32::MIN, i32::MIN, None),
];

/// `(a, b, a ÷ b)` in Q16 raw values, `None` where the quotient overflows or `b` is 0.
pub const Q16_DIV: &[(i32, i32, Option<i32>)] = &[
    (65_536, 131_072, Some(32_768)),
    (-65_536, 131_072, Some(-32_768)),
    (1, 3, Some(21_845)),
    (-1, 3, Some(-21_846)),
    (65_536, 0, None),
    // 32768.0 ÷ 1.0 does not fit; −32768.0 ÷ 1.0 does.
    (i32::MIN, -65_536, None),
    (i32::MIN, 65_536, Some(i32::MIN)),
    (65_536, 1, None),
];

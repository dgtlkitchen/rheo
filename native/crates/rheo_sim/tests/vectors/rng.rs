//! Published reference values for PCG32 and FNV-1a 64, checked on every platform.

/// The seed and stream of the PCG reference demo: `pcg32_srandom_r(&rng, 42u, 54u)`
/// (`pcg32-demo.c` in <https://github.com/imneme/pcg-c-basic>).
pub const PCG32_SEED: u64 = 42;
/// See [`PCG32_SEED`].
pub const PCG32_STREAM: u64 = 54;

/// The first six outputs of round 1 of that demo, from the expected output file
/// `test-high/expected/check-pcg32.out` in <https://github.com/imneme/pcg-c>, also shown at
/// <https://www.pcg-random.org/using-pcg-c-basic.html>.
pub const PCG32_OUTPUTS: [u32; 6] = [
    0xa15c_02b7,
    0x7b47_f409,
    0xba1d_3330,
    0x83d2_f293,
    0xbfa4_784b,
    0xcbed_606e,
];

/// FNV-1a 64 of strings without a terminating NUL: IETF draft-eastlake-fnv-21, appendix C,
/// table 3 (<https://datatracker.ietf.org/doc/html/draft-eastlake-fnv-21>).
pub const FNV1A64: &[(&[u8], u64)] = &[
    (b"", 0xcbf2_9ce4_8422_2325),
    (b"a", 0xaf63_dc4c_8601_ec8c),
    (b"foobar", 0x8594_4171_f739_67e8),
];

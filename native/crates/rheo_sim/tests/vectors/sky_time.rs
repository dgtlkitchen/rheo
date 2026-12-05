//! Golden sky clock checksums (WT-004; the pattern of RQ-52), included by `sky_time_vectors.rs`.
//!
//! Every platform must reproduce these values. A changed value is a behaviour change of the sky
//! (sun and moon paths, looks, variants, aerosols): say so in the task Log. On a mismatch the
//! failing test prints the new values in this file's form.

/// The seeds of the golden grid.
pub const SEEDS: [u64; 3] = [0, 1, u64::MAX];

/// `(seed, day, time_of_day_ms, SkyTime::checksum)`: single moments.
pub const MOMENTS: &[(u64, i64, i64, u64)] = &[
    (0, 0, 0, 0x4479_dc20_35d6_a829),
    (1, 12, 27_000_000, 0xdec7_fd8b_bb00_2da8),
    (1, 12, 46_800_000, 0x521c_1a39_743e_f873),
    (1, 12, 70_680_000, 0xd53c_3aab_0964_e719),
    (1, 15, 84_600_000, 0xedc9_89ca_f962_58de),
    (1, 16, 1_800_000, 0x0298_e863_4692_ecc8),
    (u64::MAX, -400, 1, 0xf077_43e8_858d_47d1),
    (u64::MAX, 1_000_000, 64_800_000, 0xcbcf_4eb6_4d60_67e6),
];

/// One running FNV-1a 64 over the checksums of the whole grid: every seed in [`SEEDS`], days
/// −365 to 364 in steps of 7, and every half hour of the day.
pub const GRID_DIGEST: u64 = 0x58de_762e_a3aa_a931;

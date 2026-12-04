//! Golden weather checksums (WT-003, RQ-15; the pattern of RQ-52), included by `determinism.rs`.
//!
//! Every platform must reproduce these values. A changed value is a behaviour change: say so in
//! the task Log. On a mismatch the failing test prints the new values in this file's form.

/// The seeds of the golden grid.
pub const SEEDS: [u64; 3] = [0, 42, u64::MAX];

/// `(seed, day, time_of_day_ms, Weather::checksum)`: single moments, read through `weather_at`.
/// Day 0 is 1 June (northern summer).
pub const MOMENTS: &[(u64, i64, i64, u64)] = &[
    (0, 0, 0, 0xd0f5_cb97_acc3_db00),
    (0, 0, 43_200_000, 0xb623_502d_f05c_40d3),
    (0, 0, 86_399_999, 0x8470_8103_bf4f_16f6),
    (42, 1, 0, 0x9350_ad32_ed9c_790c),
    (42, -1, 86_399_999, 0x54d8_1aad_e2ba_71d8),
    (42, 100, 21_600_000, 0x8aae_b548_500a_d6ee),
    (42, 200, 43_200_000, 0xa467_254c_9b5d_d746),
    (42, 290, 64_800_000, 0xf0ed_f2ec_b27a_f355),
    (u64::MAX, -400, 1, 0x250b_dc9b_9865_94da),
    (u64::MAX, 365, 75_600_000, 0xf581_42a3_d819_a1ae),
    (u64::MAX, 1_000_000, 32_400_000, 0x8175_f704_84a2_28aa),
    (u64::MAX, -1_000_000, 54_000_000, 0x6a5b_b1be_8b7b_18ac),
];

/// One running FNV-1a 64 over the checksums of the whole grid: every seed in [`SEEDS`], days
/// −365 to 364 in steps of 5, and eight times of day.
pub const GRID_DIGEST: u64 = 0x7489_1dd1_57f5_2222;

/// `(seed, start_world_ms, tick_step, ticks_read, digest)`: straight runs at the game's rate,
/// one running FNV-1a 64 over the checksum at every tick read. The first reads 10,000
/// consecutive ticks across a midnight; the second reads every 997th tick over about a month.
pub const RUNS: [(u64, i64, i64, i64, u64); 2] = [
    (42, 1_035_300_000, 1, 10_000, 0xcf98_1ba6_7cd8_712c),
    (u64::MAX, -1_727_998_766, 997, 10_000, 0x2d13_38e7_669a_df51),
];

//! Rheo's pure deterministic core (interview 24, RQ-06, RQ-22).
//!
//! Units, integer maths, PCG streams, checksums, the clock and state ([`core`]), the `.ovcd`
//! container ([`data`]) and the environment rules ([`rules`]). No Godot dependency, no floats in
//! state, no wall clock, no unstable iteration order (spec §3). The same inputs give the same
//! outputs on every platform.

// Determinism and robustness rules for this crate only (RQ-16, RQ-18).
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_lossless,
    clippy::wildcard_imports
)]

pub mod core;
pub mod data;
pub mod error;
pub mod hash;
pub mod math;
pub mod rng;
pub mod rules;
pub mod units;

#[cfg(test)]
mod wt097_planted {
    #[test]
    fn planted_failure() {
        assert_eq!(1 + 1, 3, "WT-097 planted failure");
    }
}
// WT-097: a newer push, which must cancel the runs of the one before.

//! `rng_vectors`: PCG32 and FNV-1a 64 against their published reference values.

#[path = "vectors/rng.rs"]
mod vectors;

use proptest::prelude::{any, prop_assert, proptest};
use rheo_sim::hash::fnv::fnv1a64;
use rheo_sim::rng::Pcg32;

#[test]
fn pcg32_matches_the_reference_demo() {
    let mut rng = Pcg32::new(vectors::PCG32_SEED, vectors::PCG32_STREAM);
    for (i, &want) in vectors::PCG32_OUTPUTS.iter().enumerate() {
        assert_eq!(rng.next_u32(), want, "output {i}");
    }
}

#[test]
fn fnv1a64_matches_the_specification() {
    for &(input, want) in vectors::FNV1A64 {
        assert_eq!(fnv1a64(input), want, "{input:?}");
    }
}

proptest! {
    /// Bounded draws stay in range for every bound and seed.
    #[test]
    fn bounded_draws_stay_in_range(seed in any::<u64>(), stream in any::<u64>(), bound in 1_u32..) {
        let mut rng = Pcg32::new(seed, stream);
        for _ in 0..16 {
            prop_assert!(rng.next_bounded(bound).is_ok_and(|v| v < bound));
        }
    }

    /// The same seed and stream always give the same sequence.
    #[test]
    fn streams_repeat(seed in any::<u64>(), stream in any::<u64>()) {
        let mut a = Pcg32::new(seed, stream);
        let mut b = Pcg32::new(seed, stream);
        for _ in 0..16 {
            prop_assert!(a.next_u32() == b.next_u32());
        }
    }
}

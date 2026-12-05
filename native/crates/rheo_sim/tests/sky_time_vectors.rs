//! `sky_time_vectors`: the sky clock gives the same sun, moon, looks and aerosols on every
//! platform (WT-004, WX-14). The golden values in `vectors/sky_time.rs` are committed.

#[path = "vectors/sky_time.rs"]
mod vectors;

use rheo_sim::core::sky_time::sky_time;
use rheo_sim::error::SimError;
use rheo_sim::hash::fnv::Fnv64;
use rheo_sim::units::WorldMs;

fn grid_digest() -> Result<u64, SimError> {
    let mut digest = Fnv64::new();
    for seed in vectors::SEEDS {
        for day in (-365..365).step_by(7) {
            for half_hour in 0..48_i64 {
                let sky = sky_time(seed, day, WorldMs(half_hour * 1_800_000))?;
                digest = digest.u64(sky.checksum());
            }
        }
    }
    Ok(digest.finish())
}

#[test]
fn moments_match_the_golden_checksums() -> Result<(), SimError> {
    let mut found = Vec::new();
    for &(seed, day, ms, _) in vectors::MOMENTS {
        found.push((seed, day, ms, sky_time(seed, day, WorldMs(ms))?.checksum()));
    }
    let expected: Vec<_> = vectors::MOMENTS.to_vec();
    if found != expected {
        for (seed, day, ms, sum) in &found {
            println!("    ({seed}, {day}, {ms}, {sum:#018x}),");
        }
    }
    assert_eq!(
        found, expected,
        "the sky clock changed: see the printed values"
    );
    Ok(())
}

#[test]
fn the_grid_matches_its_golden_digest() -> Result<(), SimError> {
    let digest = grid_digest()?;
    assert_eq!(
        digest,
        vectors::GRID_DIGEST,
        "the sky clock changed: GRID_DIGEST = {digest:#018x}"
    );
    Ok(())
}

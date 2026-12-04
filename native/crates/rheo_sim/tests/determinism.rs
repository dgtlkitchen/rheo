//! `determinism`: the core gives the same weather on every platform (WT-003, RQ-15).
//!
//! The golden values in `vectors/determinism.rs` are committed, so a platform that computes
//! anything else fails here. Every checksum is `Weather::checksum`, the value GDScript reads as
//! `RheoState.checksum()` (RQ-49, RQ-50). Headless: no GPU and no Godot.

#[path = "vectors/determinism.rs"]
mod vectors;

use rheo_sim::core::clock::{GameClock, ticks_to_world_ms};
use rheo_sim::core::presets::PresetSet;
use rheo_sim::core::schedule::Config;
use rheo_sim::core::state_at::{Core, weather_at, weather_at_with};
use rheo_sim::core::timeline::DayTimeline;
use rheo_sim::core::world_time::{Rate, WorldTime};
use rheo_sim::error::SimError;
use rheo_sim::hash::fnv::Fnv64;
use rheo_sim::rng::Pcg32;
use rheo_sim::units::{Q16, Tick, WorldMs};

/// The days of the golden grid: a year around day 0, so every season is read.
fn grid_days() -> impl Iterator<Item = i64> {
    (-365..365).step_by(5)
}

/// The times of day of the golden grid.
const GRID_TIMES: [i64; 8] = [
    0, 10_800_000, 21_599_999, 32_400_000, 43_200_000, 54_000_001, 68_400_000, 86_399_999,
];

/// One digest over the checksums of the whole grid under `config`.
fn grid_digest(config: &Config) -> Result<u64, SimError> {
    let mut digest = Fnv64::new();
    for seed in vectors::SEEDS {
        for day in grid_days() {
            let timeline = DayTimeline::build_with(config, seed, day)?;
            for time in GRID_TIMES {
                digest = digest.u64(timeline.evaluate(WorldMs(time))?.checksum());
            }
        }
    }
    Ok(digest.finish())
}

/// A straight run: a core updated from the game clock at `count` ticks, `step` ticks apart.
/// Returns the world time and the checksum of every read.
fn straight_run(
    seed: u64,
    start: i64,
    step: i64,
    count: i64,
) -> Result<Vec<(WorldMs, u64)>, SimError> {
    let mut core = Core::new(seed);
    let mut clock = GameClock::new(WorldMs(start), Rate::GAME);
    let mut reads = Vec::new();
    for read in 0..count {
        let world = ticks_to_world_ms(WorldMs(start), Tick(read * step), Rate::GAME)?;
        clock.set(world);
        core.update(&clock)?;
        reads.push((world, core.weather().checksum()));
    }
    Ok(reads)
}

fn digest_of(reads: &[(WorldMs, u64)]) -> u64 {
    reads
        .iter()
        .fold(Fnv64::new(), |h, &(_, checksum)| h.u64(checksum))
        .finish()
}

/// The indices `0..len` in an order drawn from a fixed PCG stream (Fisher-Yates), so a failure
/// repeats exactly.
fn shuffled(len: usize, seed: u64) -> Result<Vec<usize>, SimError> {
    let mut order: Vec<usize> = (0..len).collect();
    let mut rng = Pcg32::new(seed, 1_000);
    for last in (1..len).rev() {
        let bound = u32::try_from(last + 1).map_err(|_| SimError::OutOfRange("shuffle"))?;
        let pick = usize::try_from(rng.next_bounded(bound)?)
            .map_err(|_| SimError::OutOfRange("shuffle"))?;
        order.swap(last, pick);
    }
    Ok(order)
}

#[test]
fn golden_moments() -> Result<(), SimError> {
    let mut actual = Vec::new();
    for &(seed, day, time, _) in vectors::MOMENTS {
        actual.push((
            seed,
            day,
            time,
            weather_at(seed, day, WorldMs(time))?.checksum(),
        ));
    }
    let lines: Vec<String> = actual
        .iter()
        .map(|(seed, day, time, sum)| format!("    ({seed}, {day}, {time}, {sum:#018x}),\n"))
        .collect();
    let table = lines.concat();
    assert!(actual == vectors::MOMENTS, "computed moments:\n{table}");
    Ok(())
}

#[test]
fn golden_grid_digest() -> Result<(), SimError> {
    let actual = grid_digest(&Config::BUILTIN)?;
    assert!(
        actual == vectors::GRID_DIGEST,
        "computed grid digest: {actual:#018x}"
    );
    Ok(())
}

#[test]
fn golden_tick_runs() -> Result<(), SimError> {
    let mut actual = Vec::new();
    for (seed, start, step, count, _) in vectors::RUNS {
        let digest = digest_of(&straight_run(seed, start, step, count)?);
        actual.push((seed, start, step, count, digest));
    }
    let lines: Vec<String> = actual
        .iter()
        .map(|(seed, start, step, count, digest)| {
            format!("    ({seed}, {start}, {step}, {count}, {digest:#018x}),\n")
        })
        .collect();
    let table = lines.concat();
    assert!(actual == vectors::RUNS, "computed runs:\n{table}");
    Ok(())
}

/// One core that seeks through a straight run's times in a random order reads, at every stop,
/// what the straight run read there (WI-025).
#[test]
fn seeking_in_random_order_matches_the_straight_run() -> Result<(), SimError> {
    for (seed, start, step, count, _) in vectors::RUNS {
        let straight = straight_run(seed, start, step, count)?;
        let order = shuffled(straight.len(), seed)?;
        assert!(
            order.iter().enumerate().any(|(i, &j)| i != j),
            "the order is not shuffled"
        );
        let mut core = Core::new(seed);
        let mut visited = 0;
        for index in order {
            let Some(&(world, checksum)) = straight.get(index) else {
                continue;
            };
            core.seek(world)?;
            assert_eq!(
                core.weather().checksum(),
                checksum,
                "seed {seed}, read {index}, {:?}",
                WorldTime::from_world_ms(world)?
            );
            visited += 1;
        }
        assert_eq!(visited, straight.len());
    }
    Ok(())
}

/// The built-in configuration, rebuilt from copies of its presets after `change`.
fn rebuilt(change: Option<usize>) -> Result<Config, SimError> {
    let builtin = PresetSet::BUILTIN;
    let mut presets = builtin.presets().to_vec();
    if let Some(index) = change {
        let preset = presets.get_mut(index).ok_or(SimError::UnknownId)?;
        // A step of 10,000 / 65,536 in the fog, larger than a spell's random stray, so it is
        // not clamped away. It goes down where the fog is already thick.
        let fog = preset.state.fog.0;
        let step = if fog > Q16::ONE.0 / 2 {
            -10_000
        } else {
            10_000
        };
        preset.state.fog = Q16(fog + step);
    }
    Ok(Config {
        presets: PresetSet::new(presets, builtin.rules().to_vec(), builtin.max_cloud_jump())?,
        calendar: Config::BUILTIN.calendar,
        season: Config::BUILTIN.season,
    })
}

/// A moment of the golden grid at which the preset at `index` holds at least half the weight.
fn moment_of(index: usize) -> Result<Option<(u64, i64, WorldMs)>, SimError> {
    for seed in vectors::SEEDS {
        for day in grid_days() {
            let timeline = DayTimeline::build(seed, day)?;
            for time in GRID_TIMES.map(WorldMs) {
                if timeline.evaluate(time)?.mix.weight_of(index) >= Q16(Q16::ONE.0 / 2) {
                    return Ok(Some((seed, day, time)));
                }
            }
        }
    }
    Ok(None)
}

/// The golden test can fail: one changed value in any one preset changes the hash.
#[test]
fn changing_one_preset_value_changes_the_hash() -> Result<(), SimError> {
    // The control: rebuilding the set from unchanged copies changes nothing.
    let unchanged = rebuilt(None)?;
    assert_eq!(unchanged.presets.presets(), PresetSet::BUILTIN.presets());
    assert_eq!(grid_digest(&unchanged)?, vectors::GRID_DIGEST);

    let count = PresetSet::BUILTIN.presets().len();
    for index in 0..count {
        let config = rebuilt(Some(index))?;
        assert_ne!(
            config.presets.presets(),
            PresetSet::BUILTIN.presets(),
            "{index}"
        );
        let (seed, day, time) =
            moment_of(index)?.ok_or(SimError::OutOfRange("no grid moment for a preset"))?;
        assert_ne!(
            weather_at_with(&config, seed, day, time)?.checksum(),
            weather_at(seed, day, time)?.checksum(),
            "preset {index} at seed {seed}, day {day}, {time:?}"
        );
        assert_ne!(
            grid_digest(&config)?,
            vectors::GRID_DIGEST,
            "preset {index}"
        );
    }
    Ok(())
}

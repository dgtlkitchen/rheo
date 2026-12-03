//! `forecast_exact`: the forecast for the next hour equals what then happens, to the tick
//! (WT-010 Done-when 2, WI-009).
//!
//! One real hour at the game's rate is 36 game hours and 432,000 simulation ticks. The test
//! takes a forecast, then walks every tick of that hour and compares the weather with it.

use rheo_sim::core::clock::ticks_to_world_ms;
use rheo_sim::core::forecast::{ForecastSpell, forecast};
use rheo_sim::core::state_at::Core;
use rheo_sim::core::timeline::DayTimeline;
use rheo_sim::core::world_time::{Rate, WorldTime};
use rheo_sim::units::{Q16, Tick, WorldMs};

/// One real hour of simulation ticks.
const HOUR_OF_TICKS: i64 = 3_600 * Tick::PER_SECOND;

fn ms(time: WorldTime) -> i64 {
    time.to_world_ms().expect("a time in range").0
}

/// The forecast spell that runs at `world`.
fn spell_at(spells: &[ForecastSpell], world: i64) -> (usize, &ForecastSpell) {
    spells
        .iter()
        .enumerate()
        .find(|(_, s)| ms(s.start) <= world && world < ms(s.end))
        .expect("the forecast covers the hour")
}

/// Walks one real hour from `start` tick by tick and checks every tick against the forecast
/// taken at `start`. Returns how many spell starts and settled moments fell on a tick, and how
/// many midnights a spell ran across (WX-36).
fn walk_hour(seed: u64, start: WorldMs) -> (u32, u32, u32) {
    let now = WorldTime::from_world_ms(start).expect("a start time");
    let spells = forecast(seed, now.day, now.time_of_day, 32).expect("a forecast");
    let mut timeline: Option<DayTimeline> = None;
    let (mut starts, mut settles, mut continued) = (0, 0, 0);
    for tick in 0..=HOUR_OF_TICKS {
        let world = ticks_to_world_ms(start, Tick(tick), Rate::GAME).expect("a tick in range");
        let time = WorldTime::from_world_ms(world).expect("a time");
        // One timeline per day, as `Core` caches it.
        let day = match timeline.take() {
            Some(day) if day.day() == time.day => day,
            _ => {
                let day = DayTimeline::build(seed, time.day).expect("a day");
                continued += u32::from(tick > 0 && day.schedule().continues());
                day
            }
        };
        let weather = day.evaluate(time.time_of_day).expect("the weather");
        timeline = Some(day);
        let (index, spell) = spell_at(&spells, world.0);
        let (from, settled, until) = (ms(spell.start), ms(spell.settled), ms(spell.end));
        let at = |what: &str| format!("seed {seed} tick {tick} ({world:?}): {what}");

        // The running spell is the forecast one, from its first tick to its last.
        assert_eq!(weather.mix.to, spell.preset, "{}", at("the spell"));
        assert!(world.0 < until);
        // The transition runs exactly from the forecast start to the forecast settled time.
        assert_eq!(
            weather.mix.in_transition(),
            world.0 < settled,
            "{}",
            at("the transition")
        );
        // "Current weather" flips to the new preset exactly half-way through the transition.
        let half_way = 2 * (world.0 - from) >= settled - from;
        if let Some(before) = index.checked_sub(1).and_then(|i| spells.get(i)) {
            assert_eq!(
                weather.mix.from,
                before.preset,
                "{}",
                at("the spell before")
            );
            let current = if half_way {
                spell.preset
            } else {
                before.preset
            };
            assert_eq!(
                weather.mix.dominant(),
                current,
                "{}",
                at("the current weather")
            );
        }
        if world.0 == from {
            assert_eq!(
                weather.mix.t,
                Q16::ZERO,
                "{}",
                at("a spell starts at weight 0")
            );
            starts += 1;
        }
        // At the settled moment the weather is the forecast peak, value for value.
        if world.0 == settled {
            assert_eq!(weather.state, spell.peak, "{}", at("the peak state"));
            assert_eq!(
                weather.temperature,
                spell.temperature,
                "{}",
                at("the temperature")
            );
            assert_eq!(
                rheo_sim::core::signals::RainClass::of(weather.state.rain),
                spell.rain,
                "{}",
                at("the rain class")
            );
            settles += 1;
        }
    }
    // A forecast taken half-way through the hour names the same spells at the same times.
    let later = ticks_to_world_ms(start, Tick(HOUR_OF_TICKS / 2), Rate::GAME).expect("a tick");
    let then = WorldTime::from_world_ms(later).expect("a time");
    let again = forecast(seed, then.day, then.time_of_day, 8).expect("a forecast");
    let (first, _) = spell_at(&spells, later.0);
    for (a, b) in again.iter().zip(spells.iter().skip(first)) {
        assert_eq!(a, b, "seed {seed}: the forecast changed");
    }
    (starts, settles, continued)
}

#[test]
fn the_forecast_for_the_next_hour_is_what_happens_to_the_tick() {
    // Starts on tick-aligned times (one tick is 300 game ms): day 0 at midnight, an evening
    // that runs across two midnights, a negative day, and a winter day (day 214 is 1 January).
    let cases: [(u64, i64); 4] = [
        (1, 0),
        (42, 3 * 86_400_000 + 72_000_000),
        (0xDEAD_BEEF, -40 * 86_400_000 + 33_333_300),
        (2027, 214 * 86_400_000 + 5_400_000),
    ];
    let mut crossed = 0;
    for (seed, start) in cases {
        let (starts, settles, continued) = walk_hour(seed, WorldMs(start));
        crossed += continued;
        // 36 game hours hold at least four spells of at most nine hours.
        assert!(starts >= 4, "seed {seed}: {starts} spell starts");
        assert!(settles >= 4, "seed {seed}: {settles} settled moments");
    }
    // The walks cover a midnight that a spell runs across as well as ones where it changes.
    assert!(crossed >= 1, "no walk crossed a continued midnight");
}

#[test]
fn a_running_clock_sees_the_same_as_the_forecast() {
    use rheo_sim::core::clock::{GameClock, WorldClock};
    // The same check through `Core::update` on a running clock, in 16 ms frames.
    let seed = 77;
    let mut clock = GameClock::new(WorldMs(9 * 86_400_000), Rate::GAME);
    let spells = forecast(seed, 9, WorldMs(0), 32).expect("a forecast");
    let mut core = Core::new(seed);
    for _ in 0..(3_600_000 / 16) {
        clock.advance(16).expect("a frame");
        core.update(&clock).expect("an update");
        let (_, spell) = spell_at(&spells, clock.world_ms().0);
        assert_eq!(core.weather().mix.to, spell.preset);
        assert_eq!(
            core.weather().mix.in_transition(),
            clock.world_ms().0 < ms(spell.settled)
        );
    }
}

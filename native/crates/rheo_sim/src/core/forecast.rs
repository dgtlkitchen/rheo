//! The forecast (WI-009): the next spells with their times and strengths.
//!
//! It falls out of the schedule being a pure function of seed and time: the forecast for any
//! moment is exactly what then happens, to the millisecond, however far ahead. A spell that
//! runs across midnight (WX-36) is listed as one spell.

use crate::core::schedule::{Config, Spell};
use crate::core::signals::RainClass;
use crate::core::state::RheoState;
use crate::core::timeline::DayTimeline;
use crate::core::world_time::WorldTime;
use crate::error::SimError;
use crate::units::{CentiC, Q16, WorldMs};

/// The most spells one call returns.
pub const MAX_SPELLS: usize = 64;

/// One spell of a forecast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForecastSpell {
    /// The preset's index in the set.
    pub preset: usize,
    /// When the spell starts: the transition into it begins.
    pub start: WorldTime,
    /// When the transition is over and the spell has settled.
    pub settled: WorldTime,
    /// When the spell ends and the next one starts. A spell that runs across midnight ends on
    /// the next day.
    pub end: WorldTime,
    /// The spell's strength, `0..=1`.
    pub strength: Q16,
    /// The state at the moment the spell has settled, with the rain-to-snow shift.
    pub peak: RheoState,
    /// The air temperature at that moment.
    pub temperature: CentiC,
    /// The rain class at that moment.
    pub rain: RainClass,
}

/// The running spell at `time_of_day` of `day` and the spells after it, `count` in all (at most
/// [`MAX_SPELLS`]), from the built-in presets. A time outside one day rolls into its
/// neighbours.
///
/// # Errors
///
/// As [`forecast_with`].
pub fn forecast(
    seed: u64,
    day: i64,
    time_of_day: WorldMs,
    count: usize,
) -> Result<Vec<ForecastSpell>, SimError> {
    forecast_with(&Config::BUILTIN, seed, day, time_of_day, count)
}

/// [`forecast`] for any configuration.
///
/// # Errors
///
/// [`SimError::Overflow`] or [`SimError::OutOfRange`] for a time the calendar does not handle,
/// or for a preset set that `schedule::check` rejects.
pub fn forecast_with(
    config: &Config,
    seed: u64,
    day: i64,
    time_of_day: WorldMs,
    count: usize,
) -> Result<Vec<ForecastSpell>, SimError> {
    let now = WorldTime::normalised(day, time_of_day)?;
    let count = count.min(MAX_SPELLS);
    let mut out: Vec<ForecastSpell> = Vec::with_capacity(count);
    let mut day = now.day;
    let mut first = true;
    while out.len() < count {
        let timeline = DayTimeline::build_with(config, seed, day)?;
        let skip = if first {
            timeline.schedule().index_at(now.time_of_day)?
        } else {
            0
        };
        first = false;
        for (index, spell) in timeline.schedule().spells().iter().enumerate().skip(skip) {
            if out.len() == count {
                break;
            }
            if index == 0 && timeline.schedule().continues() {
                // The day's first spell continues yesterday's last (WX-36): one spell.
                let end = WorldTime::normalised(day, spell.end)?;
                if let Some(last) = out.last_mut() {
                    last.end = end;
                } else {
                    // The forecast starts inside it: the spell began yesterday.
                    let yesterday = day.checked_sub(1).ok_or(SimError::Overflow("forecast"))?;
                    let before = DayTimeline::build_with(config, seed, yesterday)?;
                    let begun = before
                        .schedule()
                        .spells()
                        .last()
                        .ok_or(SimError::OutOfRange("forecast: an empty day"))?;
                    let mut entry = entry(&before, yesterday, begun)?;
                    entry.end = end;
                    out.push(entry);
                }
                continue;
            }
            out.push(entry(&timeline, day, spell)?);
        }
        day = day.checked_add(1).ok_or(SimError::Overflow("forecast"))?;
    }
    // The last spell listed may run on across midnight.
    if let Some(last) = out.last_mut()
        && last.end.time_of_day == WorldMs(0)
    {
        let next = DayTimeline::build_with(config, seed, last.end.day)?;
        if let Some(spell) = next.schedule().spells().first()
            && next.schedule().continues()
        {
            last.end = WorldTime::normalised(last.end.day, spell.end)?;
        }
    }
    Ok(out)
}

/// The forecast entry of `spell`, a spell of `day` in `timeline`.
fn entry(timeline: &DayTimeline, day: i64, spell: &Spell) -> Result<ForecastSpell, SimError> {
    let peak = timeline.evaluate(spell.settled())?;
    Ok(ForecastSpell {
        preset: spell.preset,
        start: WorldTime::normalised(day, spell.start)?,
        settled: WorldTime::normalised(day, spell.settled())?,
        end: WorldTime::normalised(day, spell.end)?,
        strength: spell.strength,
        peak: peak.state,
        temperature: peak.temperature,
        rain: RainClass::of(peak.state.rain),
    })
}

#[cfg(test)]
mod tests {
    use super::{MAX_SPELLS, forecast};
    use crate::core::state_at::weather_at;
    use crate::units::{Q16, WorldMs};

    #[test]
    fn the_forecast_runs_on_across_days_without_a_gap() {
        let spells = forecast(4, 10, WorldMs(50_000_000), 20).unwrap_or_default();
        assert_eq!(spells.len(), 20);
        let first = spells.first();
        assert!(first.is_some_and(|s| s.start.day == 10 && s.start.time_of_day.0 <= 50_000_000));
        assert!(first.is_some_and(|s| {
            s.end
                .to_world_ms()
                .is_ok_and(|e| e.0 > 10 * 86_400_000 + 50_000_000)
        }));
        for pair in spells.windows(2) {
            assert_eq!(pair.first().map(|s| s.end), pair.last().map(|s| s.start));
        }
        assert!(spells.last().is_some_and(|s| s.start.day > 11));
        assert_eq!(
            forecast(4, 10, WorldMs(0), 1_000).map(|s| s.len()),
            Ok(MAX_SPELLS)
        );
        assert_eq!(forecast(4, 10, WorldMs(0), 0).map(|s| s.len()), Ok(0));
    }

    /// A spell that runs across midnight (WX-36) is one forecast spell, whether the forecast
    /// is taken before midnight, after it, or ends on it.
    #[test]
    fn a_spell_across_midnight_is_one_forecast_spell() {
        use crate::core::schedule::{Config, DaySchedule};
        let mut found = 0;
        for day in 0..120_i64 {
            let Ok(next) = DaySchedule::build(&Config::BUILTIN, 11, day + 1) else {
                continue;
            };
            let Some(anchor) = next.spells().first().filter(|_| next.continues()) else {
                continue;
            };
            found += 1;
            // Taken an hour before midnight: the running spell ends tomorrow.
            let before = forecast(11, day, WorldMs(82_800_000), 2).unwrap_or_default();
            let first = before.first().copied();
            assert_eq!(
                first.map(|s| (s.preset, s.start.day)),
                Some((anchor.preset, day))
            );
            assert_eq!(
                first.map(|s| (s.end.day, s.end.time_of_day)),
                Some((day + 1, anchor.end))
            );
            assert_eq!(before.get(1).map(|s| s.start), first.map(|s| s.end));
            // Taken after midnight: the same spell, begun yesterday.
            let after = forecast(11, day + 1, WorldMs(60_000), 2).unwrap_or_default();
            assert_eq!(after, before);
            // A forecast that ends on this spell still knows it runs on.
            let short = forecast(11, day, WorldMs(82_800_000), 1).unwrap_or_default();
            assert_eq!(short.first(), before.first());
            // Nothing changes at midnight.
            let late = weather_at(11, day, WorldMs(86_399_999));
            let early = weather_at(11, day + 1, WorldMs(0));
            assert_eq!(
                late.map(|w| (w.mix, w.state.cloud)),
                early.map(|w| (w.mix, w.state.cloud))
            );
        }
        assert!(found > 0, "no spell across midnight in the sample");
    }

    #[test]
    fn a_forecast_spell_is_what_then_happens() {
        for spell in forecast(99, -3, WorldMs(0), 12).unwrap_or_default() {
            let at = weather_at(99, spell.settled.day, spell.settled.time_of_day);
            assert_eq!(at.map(|w| w.state), Ok(spell.peak));
            assert_eq!(at.map(|w| w.mix.to), Ok(spell.preset));
            assert_eq!(at.map(|w| w.mix.t), Ok(Q16::ONE));
            assert_eq!(at.map(|w| w.temperature), Ok(spell.temperature));
        }
    }
}

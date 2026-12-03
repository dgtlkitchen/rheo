//! The spell generator: a day's anchor and the chain of spells after it (see `core::schedule`
//! for the scheme).

use crate::core::presets::{Preset, Tags};
use crate::core::schedule::{Config, MINUTE, Spell, TRANSITION_MAX, TRANSITION_MIN, rules};
use crate::core::state::{RheoState, Wind};
use crate::error::SimError;
use crate::hash::fnv::Fnv64;
use crate::math::int::floor_div;
use crate::rng::{Pcg32, streams};
use crate::units::{Dir8, MmPerTick, Q16, WorldMs};

/// How far a spell's cloud and fog stray from the preset: ±8 % (in Q16).
const FRACTION_JITTER: i32 = 5_243;
/// How far a spell's wind speed strays from the preset: ±25 % (in Q16).
const WIND_JITTER: i32 = 16_384;

/// The PCG seed of `day` for `seed`.
fn day_seed(seed: u64, day: i64) -> u64 {
    Fnv64::new().u64(seed).i64(day).finish()
}

/// A length from `lo` to `hi` in whole game minutes.
fn draw_minutes(rng: &mut Pcg32, lo: WorldMs, hi: WorldMs) -> Result<WorldMs, SimError> {
    let steps = floor_div(hi.0.saturating_sub(lo.0).max(0), MINUTE.0)?;
    let bound = u32::try_from(steps.saturating_add(1))
        .map_err(|_| SimError::OutOfRange("schedule: spell lengths"))?;
    let pick = i64::from(rng.next_bounded(bound)?);
    Ok(WorldMs(lo.0.saturating_add(pick.saturating_mul(MINUTE.0))))
}

/// A spell of `preset` (index `index`) with its own strength, wind and small differences. It
/// always takes the same number of draws.
fn vary(rng: &mut Pcg32, index: usize, preset: &Preset) -> Result<Spell, SimError> {
    let transition = draw_minutes(rng, TRANSITION_MIN, TRANSITION_MAX)?;
    let dir = Dir8::try_from(u8::try_from(rng.next_bounded(8)?).unwrap_or(0))?;
    let floor = preset.schedule.strength_min.clamp_unit();
    let above = u32::try_from(Q16::ONE.0 - floor.0).unwrap_or(0);
    let strength = Q16(floor
        .0
        .saturating_add(i32::try_from(rng.next_bounded(above + 1)?).unwrap_or(0)));
    let [cloud, fog, rain, snow, dust, thunder] = preset.state.fractions();
    // Cloud and fog stray a little, and only where the preset has any, so clear stays clear.
    let mut sky = [cloud, fog];
    for f in &mut sky {
        let jitter = rng.next_signed(FRACTION_JITTER)?;
        if f.0 > 0 {
            *f = Q16(f.0.saturating_add(jitter)).clamp_unit();
        }
    }
    let [cloud, fog] = sky;
    let scaled = [rain, snow, dust, thunder].map(|f| f.saturating_mul(strength).clamp_unit());
    let [rain, snow, dust, thunder] = scaled;
    // Wind: the preset speed scaled by 1 ± 25 %. (mm × Q16) >> 16 is still mm per tick.
    let scale = Q16(Q16::ONE.0 + rng.next_signed(WIND_JITTER)?);
    let speed = MmPerTick(Q16(preset.wind_speed.0).saturating_mul(scale).0);
    Ok(Spell {
        preset: index,
        start: WorldMs(0),
        end: WorldMs(0),
        transition,
        strength,
        state: RheoState::from_fractions(
            [cloud, fog, rain, snow, dust, thunder],
            Wind::from_dir8(dir, speed),
        ),
        temperature: preset.schedule.temperature,
    })
}

/// Picks one of `options` (index, weight) by weight.
fn pick(rng: &mut Pcg32, options: &[(usize, u32)]) -> Result<usize, SimError> {
    let total = options
        .iter()
        .try_fold(0_u32, |sum, o| sum.checked_add(o.1))
        .ok_or(SimError::Overflow("schedule: chances"))?;
    if total == 0 {
        return Err(SimError::OutOfRange("schedule: no preset may follow"));
    }
    let mut left = rng.next_bounded(total)?;
    for &(index, weight) in options {
        if left < weight {
            return Ok(index);
        }
        left -= weight;
    }
    Err(SimError::OutOfRange("schedule: pick"))
}

/// The anchor of `day`: its first spell, drawn from (seed, day) alone, with `start` and `end`
/// still 0.
///
/// # Errors
///
/// [`SimError::OutOfRange`] when no preset has a chance in the day's season, or the day lies
/// outside the calendar.
pub fn anchor(config: &Config, seed: u64, day: i64) -> Result<Spell, SimError> {
    let season = config.season_of(day)?;
    let mut rng = Pcg32::new(day_seed(seed, day), streams::ANCHOR);
    let options: Vec<(usize, u32)> = config
        .presets
        .presets()
        .iter()
        .enumerate()
        .map(|(i, p)| (i, p.schedule.chance_in(season)))
        .collect();
    let index = pick(&mut rng, &options)?;
    vary(&mut rng, index, config.presets.get(index)?)
}

/// The spells of `day`, from its anchor to the end of the day. The last one is mild and may
/// come before the next day's anchor, also by the pause after bad weather.
///
/// # Errors
///
/// As [`anchor`]; [`SimError::OutOfRange`] also for a preset set that `check::check` rejects
/// (a dead end, no bridge, or spell lengths that cannot fill a day).
pub fn chain(config: &Config, seed: u64, day: i64) -> Result<Vec<Spell>, SimError> {
    let tomorrow = day
        .checked_add(1)
        .ok_or(SimError::Overflow("schedule::chain"))?;
    let set = &config.presets;
    let season = config.season_of(day)?;
    let tomorrow_anchor = anchor(config, seed, tomorrow)?;
    let next_anchor = tomorrow_anchor.preset;
    let next_is_bad = set.get(next_anchor)?.has(Tags::BAD);
    let reserve = rules::longest_min_len(set);
    // Whether a spell of preset `index`, after a spell that was bad or not, may be the day's
    // last: it is mild and may come before tomorrow's anchor, or is continued by it (WX-36).
    let may_end = |index: usize, after_bad: bool| {
        set.get(index).is_ok_and(|p| !p.has(Tags::BAD))
            && (rules::may_follow(set, index, next_anchor, after_bad)
                || (index == next_anchor && !after_bad))
    };
    // How much of the day must stay free after a spell of preset `index` that is not the last:
    // room for one more spell, or for two when both it and tomorrow's anchor are bad (a mild
    // spell right after it could not come before the anchor).
    let room_after = |index: usize| {
        let two = next_is_bad && set.get(index).is_ok_and(|p| p.has(Tags::BAD));
        reserve.0.saturating_mul(if two { 2 } else { 1 })
    };
    let mut rng = Pcg32::new(day_seed(seed, day), streams::SCHEDULE);
    let mut spells: Vec<Spell> = Vec::new();
    let mut current = anchor(config, seed, day)?;
    let mut recent_bad = false;
    let mut now = WorldMs(0);
    // Every spell lasts at least one minute, so this ends; the bound guards a broken set.
    for _ in 0..=WorldMs::DAY.0 / MINUTE.0 {
        let preset = set.get(current.preset)?;
        let (lo, hi) = (preset.schedule.min_len, preset.schedule.max_len);
        if lo.0 <= 0 || hi.0 < lo.0 || hi.0 > WorldMs::DAY.0 {
            return Err(SimError::OutOfRange("schedule: spell lengths"));
        }
        let left = WorldMs::DAY.0 - now.0;
        let drawn = draw_minutes(&mut rng, lo, hi)?.0;
        // The anchor never ends the day: a day has at least two spells, so a spell that runs
        // across midnight (WX-36) spans two days and no more.
        let can_end = !spells.is_empty() && left <= hi.0 && may_end(current.preset, recent_bad);
        let room = room_after(current.preset);
        let len = if left - drawn >= room {
            drawn
        } else if can_end {
            left
        } else {
            left - room
        };
        if len < lo.0 || len > hi.0 || len <= 0 {
            return Err(SimError::OutOfRange("schedule: spell lengths"));
        }
        current.start = now;
        current.end = WorldMs(now.0 + len);
        now = current.end;
        if now.0 >= WorldMs::DAY.0 && current.preset == next_anchor {
            // Tomorrow's anchor continues this spell: it settles on the anchor's values, so
            // nothing changes at midnight.
            current.state = tomorrow_anchor.state;
            current.strength = tomorrow_anchor.strength;
        }
        spells.push(current);
        if now.0 >= WorldMs::DAY.0 {
            return Ok(spells);
        }
        // The next spell. One that cannot be followed by another before midnight must be able
        // to end the day.
        let left = WorldMs::DAY.0 - now.0;
        let from = current.preset;
        let from_is_bad = preset.has(Tags::BAD);
        let options: Vec<(usize, u32)> = set
            .presets()
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let fits = rules::may_follow(set, from, i, recent_bad)
                    && (left >= p.schedule.min_len.0.saturating_add(room_after(i))
                        || may_end(i, from_is_bad));
                (
                    i,
                    if fits {
                        p.schedule.chance_in(season)
                    } else {
                        0
                    },
                )
            })
            .collect();
        let index = pick(&mut rng, &options)?;
        recent_bad = from_is_bad;
        current = vary(&mut rng, index, set.get(index)?)?;
    }
    Err(SimError::OutOfRange("schedule: spell lengths"))
}

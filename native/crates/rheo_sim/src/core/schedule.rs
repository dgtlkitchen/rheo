//! The weather schedule (WI-006, WI-008, WX-15): the spells of a day, from a seed and a day
//! index alone.
//!
//! A day is cut into spells. A spell is one preset held for 3 to 9 game hours (5 to 15 real
//! minutes at the game's rate), entered through a transition of 36 to 72 game minutes (1 to 2
//! real minutes). The next preset is picked by weight from the season's chances among those the
//! rules allow ([`rules`]).
//!
//! **Pure without history.** Each day starts with an *anchor* spell drawn from (seed, day) alone.
//! The rest of the day is chained forward from it, and the last spell is always a mild one that
//! may come before the next day's anchor. So a day's spells depend on nothing but the seed, the
//! day and the next day's anchor: a seek is free, and days join without a jump. Because every
//! day ends mild, the rules hold across midnight too, the pause after bad weather included.
//!
//! **Across midnight (WX-36).** When the next day's anchor has the preset the day ends on, the
//! last spell takes the anchor's values and the anchor continues it with no transition: one
//! spell across midnight. So the weather does not change at every midnight. Only mild presets
//! continue, and only when the spell before was not bad.
//!
//! The lengths of a day's spells add up to exactly one day. [`check`] proves for a preset set
//! that the generator can never get stuck.

pub mod check;
pub mod generate;
pub mod rules;

pub use generate::{anchor, chain};

use crate::core::calendar::{Calendar, Season};
use crate::core::curves;
use crate::core::presets::PresetSet;
use crate::core::state::RheoState;
use crate::error::SimError;
use crate::math::int::floor_div;
use crate::math::q16::lerp_i32;
use crate::units::{CentiC, Q16, WorldMs};

/// One game minute. Spell and transition lengths are whole game minutes.
pub const MINUTE: WorldMs = WorldMs(60_000);
/// The shortest transition: 36 game minutes, one real minute at the game's rate.
pub const TRANSITION_MIN: WorldMs = WorldMs(36 * MINUTE.0);
/// The longest transition: 72 game minutes, two real minutes at the game's rate.
pub const TRANSITION_MAX: WorldMs = WorldMs(72 * MINUTE.0);

/// What a schedule is generated from: the presets with their rules, the calendar, and a season
/// a host may pin (a spot's authored season, WX-31).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// The presets and follow rules.
    pub presets: PresetSet,
    /// The calendar that gives each day its season.
    pub calendar: Calendar,
    /// A pinned season, or `None` to follow the calendar.
    pub season: Option<Season>,
}

impl Config {
    /// The built-in presets on the default calendar.
    pub const BUILTIN: Self = Self {
        presets: PresetSet::BUILTIN,
        calendar: Calendar::DEFAULT,
        season: None,
    };

    /// The season of `day`: the pinned one, or the calendar's.
    ///
    /// # Errors
    ///
    /// Propagates [`Calendar::season`].
    pub fn season_of(&self, day: i64) -> Result<Season, SimError> {
        // The calendar is asked even when the season is pinned, so the day range is the same.
        let season = self.calendar.season(day)?;
        Ok(self.season.unwrap_or(season))
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::BUILTIN
    }
}

/// The top layer of the weather (WI-007): a weight per preset. At most two presets have a
/// weight at once: `to` has `t`, `from` has the rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mix {
    /// The preset the weather comes from.
    pub from: usize,
    /// The preset of the running spell.
    pub to: usize,
    /// The weight of `to`, `0..=1`; 1 once the transition is over.
    pub t: Q16,
}

impl Mix {
    /// The weight of preset `index`.
    #[must_use]
    pub fn weight_of(&self, index: usize) -> Q16 {
        if index == self.to {
            self.t
        } else if index == self.from {
            Q16(Q16::ONE.0 - self.t.0)
        } else {
            Q16::ZERO
        }
    }

    /// The current weather: the preset with the highest weight. `to` wins a tie.
    #[must_use]
    pub fn dominant(&self) -> usize {
        if self.t.0 >= Q16::ONE.0 / 2 {
            self.to
        } else {
            self.from
        }
    }

    /// Whether a transition is running.
    #[must_use]
    pub fn in_transition(&self) -> bool {
        self.t < Q16::ONE
    }
}

/// One spell: a preset held for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spell {
    /// The preset's index in the set.
    pub preset: usize,
    /// When the spell starts: the transition into it begins. Time of day.
    pub start: WorldMs,
    /// When the spell ends and the next one starts. Time of day, at most one day.
    pub end: WorldMs,
    /// How long the transition into the spell takes.
    pub transition: WorldMs,
    /// The spell's strength, `0..=1`: the scale of its rain, snow, dust and thunder.
    pub strength: Q16,
    /// The state the spell settles on.
    pub state: RheoState,
    /// The spell's shift of the air temperature.
    pub temperature: CentiC,
}

impl Spell {
    /// When the transition is over. Time of day.
    #[must_use]
    pub fn settled(&self) -> WorldMs {
        WorldMs(self.start.0.saturating_add(self.transition.0))
    }
}

/// The sky part of the weather at a moment, before the climate acts on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sky {
    /// The blended state.
    pub state: RheoState,
    /// The preset weights.
    pub mix: Mix,
    /// The blended temperature shift of the presets.
    pub temperature: CentiC,
}

/// The spells of one day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaySchedule {
    day: i64,
    season: Season,
    before: Spell,
    spells: Vec<Spell>,
}

impl DaySchedule {
    /// The spells of `day` for `seed`. Input range: any seed; a day the calendar handles, with
    /// its neighbours.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] or [`SimError::OutOfRange`] for a day outside the calendar, or
    /// for a preset set that [`check::check`] rejects.
    pub fn build(config: &Config, seed: u64, day: i64) -> Result<Self, SimError> {
        let yesterday = day
            .checked_sub(1)
            .ok_or(SimError::Overflow("DaySchedule::build"))?;
        let before = chain(config, seed, yesterday)?;
        Self::from_chains(config, day, &before, chain(config, seed, day)?)
    }

    /// The schedule of `day` from the spells of the day before and its own.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] when either list is empty.
    pub fn from_chains(
        config: &Config,
        day: i64,
        yesterday: &[Spell],
        spells: Vec<Spell>,
    ) -> Result<Self, SimError> {
        let empty = SimError::OutOfRange("schedule: an empty day");
        let mut spells = spells;
        let mut before = *yesterday.last().ok_or(empty)?;
        let first = spells.first_mut().ok_or(empty)?;
        if first.preset == before.preset {
            // The anchor continues yesterday's last spell (WX-36): no transition, and what
            // came before is the spell before that one.
            first.transition = WorldMs(0);
            if let Some(earlier) = yesterday.iter().rev().nth(1) {
                before = *earlier;
            }
        }
        Ok(Self {
            day,
            season: config.season_of(day)?,
            before,
            spells,
        })
    }

    /// The day.
    #[must_use]
    pub fn day(&self) -> i64 {
        self.day
    }

    /// The day's season.
    #[must_use]
    pub fn season(&self) -> Season {
        self.season
    }

    /// The day's spells in time order. The first starts at 0, the last ends at one day. The
    /// first has a transition of zero when it continues yesterday's last spell.
    #[must_use]
    pub fn spells(&self) -> &[Spell] {
        &self.spells
    }

    /// The spell before the day's first: yesterday's last spell, which the first transition
    /// comes from. When the first spell continues yesterday's last ([`DaySchedule::continues`]),
    /// it is the spell before that one.
    #[must_use]
    pub fn before(&self) -> &Spell {
        &self.before
    }

    /// Whether the day's first spell continues yesterday's last across midnight (WX-36): the
    /// same preset and values, with no transition.
    #[must_use]
    pub fn continues(&self) -> bool {
        self.spells
            .first()
            .is_some_and(|s| s.transition == WorldMs(0))
    }

    /// The index of the spell that runs at `time_of_day`. Input range: `0..WorldMs::DAY`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside that range.
    pub fn index_at(&self, time_of_day: WorldMs) -> Result<usize, SimError> {
        self.spells
            .iter()
            .position(|s| s.start <= time_of_day && time_of_day < s.end)
            .ok_or(SimError::OutOfRange("DaySchedule::index_at time_of_day"))
    }

    /// The sky at `time_of_day`. Input range: `0..WorldMs::DAY`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside that range.
    pub fn sky(&self, time_of_day: WorldMs) -> Result<Sky, SimError> {
        let index = self.index_at(time_of_day)?;
        let spell = self
            .spells
            .get(index)
            .ok_or(SimError::OutOfRange("spell"))?;
        let from = index
            .checked_sub(1)
            .and_then(|i| self.spells.get(i))
            .unwrap_or(&self.before);
        let into = time_of_day.0 - spell.start.0;
        if into >= spell.transition.0 {
            return Ok(Sky {
                state: spell.state,
                mix: Mix {
                    from: from.preset,
                    to: spell.preset,
                    t: Q16::ONE,
                },
                temperature: spell.temperature,
            });
        }
        // 0 <= into < transition <= 72 minutes, so `into << 16` fits and the quotient is < 65536.
        let t = Q16(
            i32::try_from(floor_div(into << Q16::SHIFT, spell.transition.0)?)
                .map_err(|_| SimError::Overflow("DaySchedule::sky"))?,
        );
        Ok(Sky {
            state: curves::blend(&from.state, &spell.state, t),
            mix: Mix {
                from: from.preset,
                to: spell.preset,
                t,
            },
            temperature: CentiC(lerp_i32(from.temperature.0, spell.temperature.0, t)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, DaySchedule, MINUTE, Mix, TRANSITION_MAX, TRANSITION_MIN, anchor, chain};
    use crate::core::schedule::rules::may_follow;
    use crate::units::{Q16, WorldMs};

    #[test]
    fn mix_weights_and_dominant() {
        let mix = Mix {
            from: 2,
            to: 5,
            t: Q16(20_000),
        };
        assert_eq!(mix.weight_of(5), Q16(20_000));
        assert_eq!(mix.weight_of(2), Q16(45_536));
        assert_eq!(mix.weight_of(0), Q16::ZERO);
        assert_eq!(mix.dominant(), 2);
        assert_eq!(
            Mix {
                t: Q16(32_768),
                ..mix
            }
            .dominant(),
            5
        );
    }

    #[test]
    fn the_first_spell_is_the_anchor() {
        let cfg = Config::BUILTIN;
        let day = chain(&cfg, 7, 12).unwrap_or_default();
        let first = day.first().map(|s| (s.preset, s.state, s.transition));
        let anchored = anchor(&cfg, 7, 12).map(|s| (s.preset, s.state, s.transition));
        assert_eq!(first.ok_or(()), anchored.map_err(|_| ()));
    }

    /// A preset set the check rejects gives an error or a sound day, never a panic, and never
    /// a day of one spell (which a spell across midnight could chain through).
    #[test]
    fn broken_spell_lengths_never_panic_or_fill_a_day_alone() {
        use crate::core::presets::{PRESETS, PresetSet};
        let with_lengths = |min: i64, max: i64| {
            let mut presets = PRESETS.to_vec();
            if let Some(p) = presets.get_mut(1) {
                p.schedule.min_len = WorldMs(min);
                p.schedule.max_len = WorldMs(max);
            }
            PresetSet::new(presets, PresetSet::BUILTIN.rules().to_vec(), Q16(40_632)).map(
                |presets| Config {
                    presets,
                    ..Config::BUILTIN
                },
            )
        };
        for (min, max) in [
            (i64::MIN, i64::MIN + 120_000),
            (0, 0),
            (i64::MAX - 1, i64::MAX),
        ] {
            let cfg = with_lengths(min, max);
            assert!(cfg.is_ok());
            let Ok(cfg) = cfg else { continue };
            // Every day is tried, so a panic anywhere fails the test.
            let errors = (0..40).filter(|day| chain(&cfg, 3, *day).is_err()).count();
            assert!(errors > 0);
        }
        // Partly cloudy for up to 23 hours: long, but every day still has two spells or more.
        let long = with_lengths(3 * 3_600_000, 23 * 3_600_000);
        let Ok(long) = long else { return };
        for day in 0..200 {
            let spells = chain(&long, 3, day);
            assert!(spells.is_ok_and(|s| s.len() >= 2), "day {day}");
        }
    }

    proptest::proptest! {
        /// A day's spells fill the day exactly, keep their length and transition ranges, follow
        /// the rules, and end on a spell that may come before tomorrow's anchor.
        #[test]
        fn a_day_is_well_formed(seed in proptest::prelude::any::<u64>(), day in -5_000_i64..5_000) {
            let cfg = Config::BUILTIN;
            let spells = chain(&cfg, seed, day);
            proptest::prop_assert!(spells.is_ok());
            let spells = spells.unwrap_or_default();
            let mut now = WorldMs(0);
            // The pause after bad weather holds across midnight: yesterday's last two spells
            // count for today's first two.
            let bad = |s: &super::Spell| {
                cfg.presets.get(s.preset).is_ok_and(|p| p.has(crate::core::presets::Tags::BAD))
            };
            let yesterday = chain(&cfg, seed, day - 1).unwrap_or_default();
            let mut before = yesterday.iter().rev().take(2).rev().copied().collect::<Vec<_>>();
            proptest::prop_assert_eq!(before.len(), 2);
            proptest::prop_assert!(before.last().is_some_and(|s| !bad(s)), "a day ends mild");
            for s in &spells {
                let p = cfg.presets.get(s.preset);
                proptest::prop_assert!(p.is_ok());
                let Ok(p) = p else { continue };
                proptest::prop_assert_eq!(s.start, now);
                let len = s.end.0 - s.start.0;
                proptest::prop_assert!(len >= p.schedule.min_len.0 && len <= p.schedule.max_len.0);
                proptest::prop_assert_eq!(len % MINUTE.0, 0);
                proptest::prop_assert!(s.transition >= TRANSITION_MIN && s.transition <= TRANSITION_MAX);
                proptest::prop_assert!(s.strength >= p.schedule.strength_min && s.strength <= Q16::ONE);
                let (Some(two_back), Some(prev)) = (before.first(), before.last()) else { continue };
                // A day's first spell may also continue yesterday's last (WX-36): the same mild
                // preset with the same values, when the spell before was not bad.
                let continued = s.start == WorldMs(0)
                    && prev.preset == s.preset
                    && prev.state == s.state
                    && !bad(prev)
                    && !bad(two_back);
                proptest::prop_assert!(
                    continued || may_follow(&cfg.presets, prev.preset, s.preset, bad(two_back))
                );
                before = vec![*prev, *s];
                now = s.end;
            }
            proptest::prop_assert_eq!(now, WorldMs::DAY);
            let next = anchor(&cfg, seed, day + 1).map_or(usize::MAX, |s| s.preset);
            let (Some(two_back), Some(last)) = (before.first(), before.last()) else { return Ok(()) };
            proptest::prop_assert!(!bad(last), "a day ends mild");
            proptest::prop_assert!(
                may_follow(&cfg.presets, last.preset, next, bad(two_back))
                    || (last.preset == next && !bad(two_back))
            );
        }

        /// The sky is continuous: across midnight and across every spell start.
        #[test]
        fn days_join(seed in proptest::prelude::any::<u64>(), day in -5_000_i64..5_000) {
            let cfg = Config::BUILTIN;
            let today = DaySchedule::build(&cfg, seed, day);
            let tomorrow = DaySchedule::build(&cfg, seed, day + 1);
            proptest::prop_assert!(today.is_ok() && tomorrow.is_ok());
            let (Ok(today), Ok(tomorrow)) = (today, tomorrow) else { return Ok(()) };
            let end = today.sky(WorldMs(WorldMs::DAY.0 - 1));
            let start = tomorrow.sky(WorldMs(0));
            proptest::prop_assert_eq!(end.map(|s| s.state), start.map(|s| s.state));
            if tomorrow.continues() {
                // One spell across midnight: nothing changes, not even the preset weights.
                proptest::prop_assert_eq!(today.spells().iter().rev().nth(1), Some(tomorrow.before()));
                proptest::prop_assert_eq!(end.map(|s| s.mix), start.map(|s| s.mix));
                proptest::prop_assert_eq!(start.map(|s| s.mix.t), Ok(Q16::ONE));
            } else {
                proptest::prop_assert_eq!(today.spells().last(), Some(tomorrow.before()));
                proptest::prop_assert_eq!(start.map(|s| s.mix.t), Ok(Q16::ZERO));
            }
        }
    }
}

//! The schedule check (WI-008): flags dead ends, presets nothing can reach and spell lengths
//! that cannot fill a day, before a preset set is used. The editor shows its result (WT-008).
//!
//! A set that passes can never stall the generator: every spell has a mild legal successor, and
//! from every preset there is a mild preset that leads to any anchor of the next day. (After a
//! bad spell before a bad anchor the generator needs two mild spells; the first exists because
//! there is no dead end, the second because the first has a bridge.)

use crate::core::calendar::Season;
use crate::core::presets::{PresetSet, Tags};
use crate::core::schedule::rules::{longest_min_len, may_follow};
use crate::core::schedule::{MINUTE, TRANSITION_MAX};
use crate::units::WorldMs;

/// What is wrong with a preset set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The preset's spell lengths cannot fill a day: the shortest must be longer than the
    /// longest transition, and the longest must exceed it by the set's longest minimum and stay
    /// below one day.
    SpellLengths {
        /// The preset's index.
        preset: usize,
    },
    /// The preset has no chance in any season.
    Unreachable {
        /// The preset's index.
        preset: usize,
    },
    /// No preset has a chance in the season.
    EmptySeason,
    /// In the season, nothing may follow the preset.
    DeadEnd {
        /// The preset's index.
        preset: usize,
    },
    /// In the season, no mild preset leads from `from` to an anchor `to` of the next day.
    NoBridge {
        /// The preset the day is on.
        from: usize,
        /// The next day's anchor.
        to: usize,
    },
}

/// One finding: a problem, and the season it shows in (`None` for all seasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issue {
    /// The season, or `None` when the problem does not depend on one.
    pub season: Option<Season>,
    /// The problem.
    pub problem: Problem,
}

impl Issue {
    /// The finding as a sentence, with preset ids from `set`.
    #[must_use]
    pub fn describe(&self, set: &PresetSet) -> String {
        let id = |i: usize| set.get(i).map_or("?", |p| p.id.as_ref()).to_owned();
        let season = self.season.map_or("every season", Season::id);
        match self.problem {
            Problem::SpellLengths { preset } => format!(
                "{}: its spell lengths cannot fill a day (the shortest must be longer than a \
                 transition, the longest must exceed it by the set's longest minimum and stay below a day)",
                id(preset)
            ),
            Problem::Unreachable { preset } => {
                format!(
                    "{}: no chance in any season, so it never appears",
                    id(preset)
                )
            }
            Problem::EmptySeason => format!("{season}: no preset has a chance"),
            Problem::DeadEnd { preset } => {
                format!("{season}: nothing may follow {} (a dead end)", id(preset))
            }
            Problem::NoBridge { from, to } => format!(
                "{season}: no mild preset leads from {} to {} at the end of a day",
                id(from),
                id(to)
            ),
        }
    }
}

/// Every problem of `set`, in a fixed order: lengths and unreachable presets first, then per
/// season. An empty list means the generator cannot stall.
#[must_use]
pub fn check(set: &PresetSet) -> Vec<Issue> {
    let mut issues = Vec::new();
    let reserve = longest_min_len(set);
    for (index, preset) in set.presets().iter().enumerate() {
        let s = &preset.schedule;
        let whole_minutes = s.min_len.0.rem_euclid(MINUTE.0) == 0;
        let fills = s.min_len > TRANSITION_MAX
            && s.max_len < WorldMs::DAY
            && s.max_len.0.saturating_sub(s.min_len.0) >= reserve.0
            && s.min_len.0.saturating_add(reserve.0.saturating_mul(2)) <= WorldMs::DAY.0;
        if !whole_minutes || !fills {
            issues.push(Issue {
                season: None,
                problem: Problem::SpellLengths { preset: index },
            });
        }
        if s.chance.iter().all(|c| *c == 0) {
            issues.push(Issue {
                season: None,
                problem: Problem::Unreachable { preset: index },
            });
        }
    }
    for season in Season::ALL {
        check_season(set, season, &mut issues);
    }
    issues
}

fn check_season(set: &PresetSet, season: Season, issues: &mut Vec<Issue>) {
    let presets = set.presets();
    let live = |i: usize| {
        presets
            .get(i)
            .is_some_and(|p| p.schedule.chance_in(season) > 0)
    };
    let mild = |i: usize| live(i) && presets.get(i).is_some_and(|p| !p.has(Tags::BAD));
    let all = 0..presets.len();
    if !all.clone().any(live) {
        issues.push(Issue {
            season: Some(season),
            problem: Problem::EmptySeason,
        });
        return;
    }
    for from in all.clone().filter(|i| live(*i)) {
        // A mild successor is always allowed, whatever came before.
        if !all
            .clone()
            .any(|n| mild(n) && may_follow(set, from, n, true))
        {
            issues.push(Issue {
                season: Some(season),
                problem: Problem::DeadEnd { preset: from },
            });
        }
        // Tomorrow's anchor may be any preset, also one of the next season.
        for to in all.clone() {
            let bridged = all.clone().any(|b| {
                mild(b) && may_follow(set, from, b, true) && may_follow(set, b, to, false)
            });
            if !bridged {
                issues.push(Issue {
                    season: Some(season),
                    problem: Problem::NoBridge { from, to },
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Problem, check};
    use crate::core::presets::{FollowRule, PRESETS, PresetSet, Tags};
    use crate::units::{Q16, WorldMs};

    #[test]
    fn the_built_in_set_passes() {
        let issues = check(&PresetSet::BUILTIN);
        let text: Vec<String> = issues
            .iter()
            .map(|i| i.describe(&PresetSet::BUILTIN))
            .collect();
        assert!(issues.is_empty(), "{text:#?}");
    }

    #[test]
    fn a_dead_end_is_flagged() {
        // Nothing may follow fog any more.
        let set = PresetSet::BUILTIN.with_rule(FollowRule {
            after: Tags::FOGGY,
            never: Tags(u16::MAX),
        });
        // Tags(MAX) only hits presets that have a tag; forbid the untagged ones by cloud jump.
        let set = PresetSet::new(set.presets().to_vec(), set.rules().to_vec(), Q16(0));
        let issues = set.as_ref().map_or_default(check);
        let fog = PresetSet::BUILTIN.index_of("fog").unwrap_or(usize::MAX);
        assert!(
            issues
                .iter()
                .any(|i| i.problem == Problem::DeadEnd { preset: fog })
        );
        assert!(
            issues
                .iter()
                .any(|i| matches!(i.problem, Problem::NoBridge { .. }))
        );
    }

    #[test]
    fn bad_lengths_and_unreachable_presets_are_flagged() {
        let mut presets = PRESETS.to_vec();
        if let Some(p) = presets.get_mut(0) {
            p.schedule.max_len = WorldMs(p.schedule.min_len.0 + 60_000);
        }
        if let Some(p) = presets.get_mut(1) {
            p.schedule.chance = [0; 4];
        }
        // A spell as long as a day could be a day's only spell.
        if let Some(p) = presets.get_mut(2) {
            p.schedule.max_len = WorldMs::DAY;
        }
        let set = PresetSet::new(presets, PresetSet::BUILTIN.rules().to_vec(), Q16(40_632));
        let issues = set.as_ref().map_or_default(check);
        assert!(issues.contains(&super::Issue {
            season: None,
            problem: Problem::SpellLengths { preset: 0 }
        }));
        assert!(issues.contains(&super::Issue {
            season: None,
            problem: Problem::Unreachable { preset: 1 }
        }));
        assert!(issues.contains(&super::Issue {
            season: None,
            problem: Problem::SpellLengths { preset: 2 }
        }));
        let text = issues
            .first()
            .zip(set.as_ref().ok())
            .map(|(i, s)| i.describe(s));
        assert!(text.is_some_and(|t| t.starts_with("clear:")));
    }
}

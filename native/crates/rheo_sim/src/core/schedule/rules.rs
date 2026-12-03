//! What may follow what (WI-008): follow rules by tag, no repeats, no big jump in cloud cover,
//! and a pause after bad weather (WX-06).

use crate::core::presets::{Preset, PresetSet, Tags};
use crate::units::WorldMs;

/// Whether a spell of preset `to` may follow a spell of preset `from` in `set`.
///
/// `recent_bad` says that the spell before `from` was bad weather: then `to` must not be bad,
/// so bad spells are at least two mild spells apart. Unknown indices are never legal.
#[must_use]
pub fn may_follow(set: &PresetSet, from: usize, to: usize, recent_bad: bool) -> bool {
    let (Ok(a), Ok(b)) = (set.get(from), set.get(to)) else {
        return false;
    };
    if from == to {
        return false;
    }
    if b.has(Tags::BAD) && (recent_bad || a.has(Tags::BAD)) {
        return false;
    }
    if set.rules().iter().any(|r| a.has(r.after) && b.has(r.never)) {
        return false;
    }
    cloud_jump(a, b) <= i64::from(set.max_cloud_jump().0)
}

/// The step in cloud cover between two presets, in Q16.
fn cloud_jump(a: &Preset, b: &Preset) -> i64 {
    (i64::from(a.state.cloud.0) - i64::from(b.state.cloud.0)).abs()
}

/// The longest of the shortest spell lengths in `set`: after any spell, at least this much of
/// the day must be left for the next one.
#[must_use]
pub fn longest_min_len(set: &PresetSet) -> WorldMs {
    set.presets()
        .iter()
        .map(|p| p.schedule.min_len)
        .max()
        .unwrap_or(WorldMs(0))
}

#[cfg(test)]
mod tests {
    use super::may_follow;
    use crate::core::presets::PresetSet;

    fn index(id: &str) -> usize {
        PresetSet::BUILTIN.index_of(id).unwrap_or(usize::MAX)
    }

    #[test]
    fn the_built_in_rules() {
        let set = PresetSet::BUILTIN;
        let ok = |a: &str, b: &str| may_follow(&set, index(a), index(b), false);
        assert!(ok("clear", "partly_cloudy"));
        assert!(!ok("clear", "clear"), "no repeats");
        assert!(!ok("clear", "storm"), "no storm out of a blue sky");
        assert!(!ok("clear", "overcast"), "no big jump in cloud cover");
        assert!(ok("partly_cloudy", "storm"));
        assert!(!ok("rain", "storm"), "never two bad spells in a row");
        assert!(ok("storm", "overcast"));
        assert!(!ok("storm", "clear"));
        assert!(
            !may_follow(&set, index("overcast"), index("rain"), true),
            "a pause after bad"
        );
        assert!(may_follow(&set, index("overcast"), index("fog"), true));
        assert!(!may_follow(&set, 0, 99, false));
    }
}

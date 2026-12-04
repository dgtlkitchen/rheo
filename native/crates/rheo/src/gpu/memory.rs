//! GPU memory counters per label, for `get_memory_usage` and the budget view (spec §5.11).

use std::collections::BTreeMap;
use std::sync::Mutex;

static USAGE: Mutex<BTreeMap<&'static str, u64>> = Mutex::new(BTreeMap::new());

/// Counts `bytes` more under `label`.
pub fn add(label: &'static str, bytes: u64) {
    if let Ok(mut usage) = USAGE.lock() {
        let entry = usage.entry(label).or_insert(0);
        *entry = entry.saturating_add(bytes);
    }
}

/// Counts `bytes` fewer under `label`.
pub fn remove(label: &'static str, bytes: u64) {
    if let Ok(mut usage) = USAGE.lock()
        && let Some(entry) = usage.get_mut(label)
    {
        *entry = entry.saturating_sub(bytes);
        if *entry == 0 {
            usage.remove(label);
        }
    }
}

/// Bytes in use per label, sorted by label.
pub fn usage() -> Vec<(&'static str, u64)> {
    USAGE.lock().map_or_else(
        |_| Vec::new(),
        |usage| {
            usage
                .iter()
                .map(|(label, bytes)| (*label, *bytes))
                .collect()
        },
    )
}

/// Bytes in use over all labels.
pub fn total() -> u64 {
    usage()
        .iter()
        .fold(0, |sum, (_, bytes)| sum.saturating_add(*bytes))
}

#[cfg(test)]
mod tests {
    use super::{add, remove, usage};

    #[test]
    fn counts_and_forgets_a_label() {
        add("test:memory", 100);
        add("test:memory", 28);
        assert!(usage().contains(&("test:memory", 128)));
        remove("test:memory", 128);
        assert!(!usage().iter().any(|(label, _)| *label == "test:memory"));
    }
}

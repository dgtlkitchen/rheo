//! Limits and the stable overflow drop rule (spec §8.1 "Caps").
//!
//! Over a cap, the extra items are dropped by a stable rule and counted:
//! - bodies: the registry keeps the lowest ids, whatever the order they arrived in;
//! - events: a step keeps its first events in run order and drops the rest.

/// The fixed maxima. A game sets them; these are the defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    /// Registered bodies.
    pub bodies: usize,
    /// Events per step.
    pub events: usize,
    /// Custom rules.
    pub custom_rules: usize,
}

impl Default for Caps {
    fn default() -> Self {
        Self {
            bodies: 256,
            events: 1024,
            custom_rules: 16,
        }
    }
}

/// How many events the cap dropped since the counters were made. The registry counts the bodies
/// it drops itself (`Registry::dropped`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    /// Events cut from a step.
    pub dropped_events: u64,
}

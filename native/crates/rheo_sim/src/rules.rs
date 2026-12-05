//! Environment rules (spec §8.1): the [`Rule`] trait and the fixed run order.
//!
//! [`World`](step::World) runs the plugin's rules in [`RuleId::ORDER`] every step. The stand-in
//! `test_box` (RQ-75) runs first; valves change levels before water volumes read them; fire runs
//! last so water from volumes, cones and spills of the same step reaches it. Slots whose task has
//! not landed yet (WT-085 to WT-088) run nothing. Custom rules run after all of them, in the
//! adapter.

pub mod body;
pub mod caps;
pub mod env_state;
pub mod events;
pub mod fire;
pub mod force_cone;
pub mod impulse;
pub mod queries;
pub mod registry;
pub mod spill;
pub mod step;
pub mod test_box;
pub mod valve;
pub mod water_volume;

use crate::error::SimError;
use body::QuantBody;
use step::{StepContext, StepOutput};

/// A plugin rule slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuleId {
    /// The stand-in rule (RQ-75).
    TestBox,
    /// Valves (WT-087).
    Valve,
    /// Water volumes (WT-085).
    WaterVolume,
    /// Force cones (WT-086).
    ForceCone,
    /// Spills (WT-087).
    Spill,
    /// Fire (WT-088).
    Fire,
}

impl RuleId {
    /// The fixed run order of the plugin's rules.
    pub const ORDER: [Self; 6] = [
        Self::TestBox,
        Self::Valve,
        Self::WaterVolume,
        Self::ForceCone,
        Self::Spill,
        Self::Fire,
    ];

    /// The rule's `snake_case` id.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::TestBox => "test_box",
            Self::Valve => "valve",
            Self::WaterVolume => "water_volume",
            Self::ForceCone => "force_cone",
            Self::Spill => "spill",
            Self::Fire => "fire",
        }
    }

    /// Its section id in the packed state (`env_state`); 1 is the core.
    #[must_use]
    pub const fn section(self) -> i64 {
        match self {
            Self::TestBox => 2,
            Self::Valve => 3,
            Self::WaterVolume => 4,
            Self::ForceCone => 5,
            Self::Spill => 6,
            Self::Fire => 7,
        }
    }

    /// The task that builds it.
    #[must_use]
    pub const fn task(self) -> &'static str {
        match self {
            Self::TestBox => "WT-084",
            Self::Valve | Self::Spill => "WT-087",
            Self::WaterVolume => "WT-085",
            Self::ForceCone => "WT-086",
            Self::Fire => "WT-088",
        }
    }
}

/// A plugin rule.
pub trait Rule {
    /// Its slot.
    fn id(&self) -> RuleId;

    /// Runs one step over `bodies` (sorted by id), adding impulses and events to `out`.
    ///
    /// # Errors
    ///
    /// A [`SimError`] stops the step; the adapter reports it and applies nothing.
    fn step(
        &mut self,
        ctx: &StepContext,
        bodies: &[QuantBody],
        out: &mut StepOutput,
    ) -> Result<(), SimError>;

    /// Appends its state section's data.
    fn write_state(&self, out: &mut Vec<i64>);

    /// Replaces its state from a section's data.
    ///
    /// # Errors
    ///
    /// [`SimError::Data`] when the data is not what [`Rule::write_state`] writes.
    fn read_state(&mut self, data: &[i64]) -> Result<(), SimError>;
}

//! The `RheoModule` trait: read state, handle a time jump, set a tier.
//!
//! Every runtime module (sky, clouds, water, gas, floaters, fire, weather) is driven by the rig
//! through this contract. The runtime modules may not reference `rig` (spec §2.1), so the impl for
//! a module's node lives in `rig/`, next to this trait, and calls the module's own API.

use rheo_sim::core::state::RheoState;

use crate::tier::Tier;

/// A jump in time that a module must honour at once (spec §10, `seek`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeJump {
    /// A replay seek from one simulation tick to another. Either direction.
    Seek {
        /// The tick before the jump.
        from_tick: i64,
        /// The tick after the jump.
        to_tick: i64,
    },
    /// A camera or scene cut: history (cloud accumulation, the field) is no longer valid.
    Cut,
}

/// The contract between the rig and each module it owns.
pub trait RheoModule {
    /// Reads the state of this frame. Called once per frame, before the module draws.
    fn read_state(&mut self, state: &RheoState);

    /// Handles a jump in time: the module drops history and rebuilds from the new time.
    fn time_jump(&mut self, jump: TimeJump);

    /// The module's current quality tier.
    fn tier(&self) -> Tier;

    /// Switches the module's quality tier at run time, with no restart.
    fn set_tier(&mut self, tier: Tier);
}

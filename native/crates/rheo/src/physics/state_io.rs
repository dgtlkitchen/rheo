//! `get_state` and `set_state` as packed integers (spec §8.2): the environment state of
//! `rheo_sim::rules::env_state`, never the registered bodies.

use godot::builtin::{GString, PackedInt64Array};
use godot::prelude::godot_api;

use super::RheoPhysics;

#[godot_api(secondary)]
impl RheoPhysics {
    /// The environment state as packed integers: the last tick, the next event id, the wind and
    /// each rule's state (levels, valves, cone phases, fire; now the stand-in `test_box`).
    /// Bodies and custom rules are not part of it: a game registers them again.
    #[func]
    fn get_state(&self) -> PackedInt64Array {
        PackedInt64Array::from(self.world.write_state().as_slice())
    }

    /// Replaces the environment state with one `get_state()` returned. Nothing changes when it
    /// is refused; then it returns false and `last_error()` says why.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn set_state(&mut self, state: PackedInt64Array) -> bool {
        self.last_error = GString::new();
        match self.world.read_state(state.as_slice()) {
            Ok(()) => true,
            Err(e) => {
                self.fail(&format!("set_state: {e}"));
                false
            }
        }
    }
}

//! `RheoItestRunner`: runs every registered test and reports the result to `runner.gd`.

use godot::prelude::{GodotClass, godot_api};

/// Runs the Rust integration tests from `GDScript`: `RheoItestRunner.new().run_all()`.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoItestRunner;

#[godot_api]
impl RheoItestRunner {
    /// Runs every test and returns the number of failures. Tests arrive with their tasks.
    #[func]
    #[expect(clippy::unused_self, reason = "stub until its task fills it in")]
    fn run_all(&self) -> i64 {
        0
    }
}

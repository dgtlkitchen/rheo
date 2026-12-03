//! `RheoItestRunner`: runs every registered test and reports the result to `runner.gd`.

use godot::prelude::{GodotClass, godot_api, godot_error, godot_print};

use crate::rig;

/// One test: its name and the function that runs it.
pub type Test = (&'static str, fn() -> Result<(), String>);

/// Runs the Rust integration tests from `GDScript`: `RheoItestRunner.new().run_all()`.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoItestRunner;

#[godot_api]
impl RheoItestRunner {
    /// Runs every test and returns the number of failures.
    #[func]
    #[expect(
        clippy::unused_self,
        reason = "a method so GDScript can call it on an instance"
    )]
    fn run_all(&self) -> i64 {
        let mut failures = 0_i64;
        for (name, test) in rig::TESTS {
            match test() {
                Ok(()) => godot_print!("rheo_itest: {name} passed"),
                Err(message) => {
                    godot_error!("rheo_itest: {name} FAILED: {message}");
                    failures = failures.saturating_add(1);
                }
            }
        }
        godot_print!("rheo_itest: {failures} failures");
        failures
    }
}

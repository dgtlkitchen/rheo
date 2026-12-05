//! `RheoItestRunner`: runs every registered test and reports the result to `runner.gd`.

use godot::prelude::{GString, GodotClass, PackedStringArray, godot_api, godot_error, godot_print};

use crate::{data_load, physics, rig};

/// One test: its name and the function that runs it.
pub type Test = (&'static str, fn() -> Result<(), String>);

/// The tests that make Rheo log an error on purpose. `runner.gd` fails every other test that
/// logs one, and fails these when they log none (RQ-60).
const EXPECT_ERRORS: [&str; 4] = [
    "data_load_names_file_and_field",
    "data_load_stays_in_its_folder",
    "physics_broken_state_is_refused",
    "physics_load_data_missing_file_is_an_error",
];

/// Every test, in the order it runs.
fn tests() -> impl Iterator<Item = &'static Test> {
    rig::TESTS
        .iter()
        .chain(data_load::TESTS.iter())
        .chain(physics::TESTS.iter())
}

/// Runs the Rust integration tests from `GDScript`, one at a time, so that `runner.gd` can tell
/// which test logged an error.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoItestRunner;

#[godot_api]
#[expect(
    clippy::unused_self,
    clippy::needless_pass_by_value,
    reason = "methods GDScript calls on an instance, with the arguments gdext passes by value"
)]
impl RheoItestRunner {
    /// The names of the tests.
    #[func]
    fn test_names(&self) -> PackedStringArray {
        tests().map(|(name, _)| GString::from(*name)).collect()
    }

    /// Whether the test must log an error.
    #[func]
    fn expects_errors(&self, name: GString) -> bool {
        EXPECT_ERRORS.contains(&name.to_string().as_str())
    }

    /// Runs the test `name` and returns whether it passed. An unknown name fails.
    #[func]
    fn run(&self, name: GString) -> bool {
        let name = name.to_string();
        let result = tests()
            .find(|(n, _)| *n == name)
            .map_or_else(|| Err("no such test".to_owned()), |(_, test)| test());
        match result {
            Ok(()) => {
                godot_print!("rheo_itest: {name} ran");
                true
            }
            Err(message) => {
                godot_error!("rheo_itest: {name} FAILED: {message}");
                false
            }
        }
    }
}

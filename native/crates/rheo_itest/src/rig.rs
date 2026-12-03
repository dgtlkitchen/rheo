//! Integration tests of `RheoRig`.

use godot::classes::{ClassDb, Node, Node3D};
use godot::obj::{NewAlloc, Singleton};
use godot::prelude::{Gd, StringName};

use crate::runner::Test;

/// The tests of this file, by name.
pub const TESTS: [Test; 1] = [("rig_runs_with_zero_modules", rig_runs_with_zero_modules)];

/// A rig with no module children, or only children that are not modules, drives zero modules.
fn rig_runs_with_zero_modules() -> Result<(), String> {
    let rig = ClassDb::singleton()
        .instantiate(&StringName::from("RheoRig"))
        .try_to::<Gd<Node>>()
        .map_err(|e| format!("RheoRig is not a Node: {e}"))?;
    let result = check_module_count(&rig, 0).and_then(|()| {
        let mut rig = rig.clone();
        rig.add_child(&Node3D::new_alloc());
        check_module_count(&rig, 0)
    });
    rig.free();
    result
}

fn check_module_count(rig: &Gd<Node>, expected: i64) -> Result<(), String> {
    let count = rig
        .clone()
        .call("module_count", &[])
        .try_to::<i64>()
        .map_err(|e| format!("module_count is not an int: {e}"))?;
    if count == expected {
        Ok(())
    } else {
        Err(format!("module_count is {count}, expected {expected}"))
    }
}

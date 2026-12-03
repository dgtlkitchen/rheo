//! Discovery of module child nodes.
//!
//! The rig owns its modules as direct children. A child is a module when its class is one of
//! `MODULE_CLASSES`; every other child is left alone. A rig with no module children is valid.

use godot::classes::Node;
use godot::obj::Gd;

/// The classes the rig drives as modules, in the order it drives them.
pub const MODULE_CLASSES: [&str; 7] = [
    "RheoSky",
    "RheoClouds",
    "RheoWeather",
    "RheoWater",
    "RheoGas",
    "RheoFloaters",
    "RheoFire",
];

/// The module children of `rig`, in child order.
#[must_use]
pub fn module_children(rig: &Gd<Node>) -> Vec<Gd<Node>> {
    rig.get_children()
        .iter_shared()
        .filter(|child| MODULE_CLASSES.iter().any(|class| child.is_class(*class)))
        .collect()
}

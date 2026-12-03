//! `RheoDebug`: runtime debug tools, off unless the debug tier or setting is on.

pub mod budget_view;
pub mod counters;
pub mod field_viewer;
pub mod readback;
pub mod wire;

use godot::classes::CanvasLayer;
use godot::prelude::{Base, GodotClass};

/// Runtime debug overlay: budget view, field viewer, wire boxes, counters.
#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct RheoDebug {
    base: Base<CanvasLayer>,
}

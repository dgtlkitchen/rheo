//! Rheo's editor tools (interview 24, RQ-24): the main-screen studio, the bottom panel,
//! inspector shortcuts, gizmos and the bake queue.
//!
//! Linked into the `rheo` library under its `editor` feature. It does not depend on `rheo`; it
//! reaches runtime classes through Godot's object API, and shares data types through `rheo_sim`.

pub mod bake;
pub mod gizmos;
pub mod inspector;
pub mod panel;
pub mod plugin;
pub mod studio;

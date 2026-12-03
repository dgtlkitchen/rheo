//! Rheo's Godot extension (interview 24, RQ-03, RQ-23).
//!
//! Every CPU-side runtime module of Rheo: the GPU frame driver, the shared field, sky, clouds,
//! water, gas, floaters, fire, weather, the physics adapter, the rig, authoring classes and the
//! runtime debug tools. GPU work is GLSL in `addons/rheo/shaders/`. The deterministic side lives
//! in `rheo_sim`; editor tools come from `rheo_editor` under the `editor` feature.

#[cfg(feature = "editor")]
use rheo_editor as _;

pub mod authoring;
pub mod clouds;
pub mod core_api;
pub mod debug;
mod entry;
pub mod error;
pub mod field;
pub mod fire;
pub mod floaters;
pub mod frozen;
pub mod gas;
pub mod globals;
pub mod gpu;
pub mod physics;
pub mod prelude;
pub mod profiling;
pub mod rig;
pub mod settings;
pub mod sky;
pub mod tier;
pub mod water;
pub mod weather;

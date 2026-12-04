//! The GPU frame driver, kernels, format probe and timestamps (spec §5.1, §5.2).
//!
//! The one way any Rheo module runs compute on the GPU:
//! - [`driver`] hooks `RenderingServer.frame_pre_draw` on the main thread and runs each frame's
//!   work through `call_on_render_thread`. Nothing else in the plugin touches the main device.
//! - [`device`] hands out the main device (render thread only) and local devices (bakes, kernel
//!   tests). [`resource`] owns every RID and frees it on drop.
//! - [`kernels`] is the shared kernel library, built at load on either kind of device;
//!   [`dispatch`] runs a kernel over a tile table (a window is a table with one tile).
//! - [`probe`] checks the formats of spec §5.3 at start-up; [`view_slots`] publishes per view;
//!   [`walls`] keeps the cell mask that every kernel reads in step with the walls.
//!
//! Under the "Separate" thread model the render thread is a second thread (RQ-81). What crosses
//! to it is plain data: RIDs, bytes and numbers. Engine objects stay on the thread that made them.

use std::fmt;

pub mod api;
pub mod buffer;
pub mod device;
pub mod dispatch;
pub mod driver;
pub mod kernels;
pub mod local;
pub mod memory;
pub mod pipeline;
pub mod probe;
pub mod resource;
#[cfg(feature = "stand_in")]
pub mod stand_in;
#[cfg(feature = "stand_in")]
pub mod stand_in_api;
pub mod texture;
pub mod timestamps;
pub mod view_slots;
pub mod walls;

/// A GPU failure. At the Godot boundary it becomes a `godot_error!` and the module that hit it
/// turns itself off (spec §13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuError(pub String);

impl GpuError {
    /// An error with this message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GpuError {}

//! The rendering devices (spec §5.1): the main device, used on the render thread only, and local
//! devices for bakes and kernel tests.

use std::sync::Mutex;

use godot::builtin::{Callable, Variant};
use godot::classes::{RenderingDevice, RenderingServer};
use godot::global::godot_error;
use godot::obj::{Gd, InstanceId, Singleton};

/// The device a resource lives on. Plain data, so it can cross to the render thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// The main device: everything that is displayed (E7).
    Main,
    /// A local device, by the instance id of its `RenderingDevice`.
    Local(InstanceId),
}

/// A rendering device in use on the current thread.
pub struct Gpu {
    rd: Gd<RenderingDevice>,
    home: Home,
}

impl Gpu {
    /// The main device. `None`, with an error in the log, off the render thread (E10) and when
    /// the renderer has no device (`--headless`, the Compatibility renderer).
    pub fn main() -> Option<Self> {
        if !on_render_thread() {
            godot_error!("Rheo: the main rendering device was asked for off the render thread");
            return None;
        }
        let rd = RenderingServer::singleton().get_rendering_device()?;
        Some(Self {
            rd,
            home: Home::Main,
        })
    }

    /// A new local device, freed when this value drops. `None` when the renderer has no device.
    /// Drop every resource made on it first.
    pub fn local() -> Option<Self> {
        let rd = RenderingServer::singleton().create_local_rendering_device()?;
        let home = Home::Local(rd.instance_id());
        Some(Self { rd, home })
    }

    /// The device.
    pub fn rd(&mut self) -> &mut Gd<RenderingDevice> {
        &mut self.rd
    }

    /// Where this device's resources live.
    pub fn home(&self) -> Home {
        self.home
    }

    /// Whether this is the main device.
    pub fn is_main(&self) -> bool {
        self.home == Home::Main
    }

    /// On a local device: runs what was recorded and waits for it. The main device runs its work
    /// with the frame, so this does nothing there.
    pub fn flush(&mut self) {
        if !self.is_main() {
            self.rd.submit();
            self.rd.sync();
        }
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        if !self.is_main() {
            self.rd.clone().free();
        }
    }
}

/// Whether the caller is on the render thread. Under the "Safe" thread model that is the main
/// thread; under "Separate" it is a thread of its own.
pub fn on_render_thread() -> bool {
    RenderingServer::singleton().is_on_render_thread()
}

/// Runs `job` on the render thread, in the order of the calls: at once when the caller is on it,
/// otherwise queued before the next draw.
pub fn run_on_render_thread<F>(name: &'static str, job: F)
where
    F: FnOnce() + Send + 'static,
{
    let slot = Mutex::new(Some(job));
    let callable = Callable::from_sync_fn(name, move |_args: &[&Variant]| {
        // A poisoned lock means the job panicked once already; it is not run again.
        if let Ok(mut guard) = slot.lock()
            && let Some(job) = guard.take()
        {
            job();
        }
    });
    RenderingServer::singleton().call_on_render_thread(&callable);
}

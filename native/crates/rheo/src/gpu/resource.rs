//! `OwnedRid`: every `RenderingDevice` RID is owned by one and freed when it drops.
//!
//! Frees follow a fixed order (shutdown, tier change): uniform sets, then pipelines, then
//! shaders, then textures, buffers and samplers. The device frees a uniform set or a pipeline on
//! its own when something it depends on goes, so those two kinds are checked before they are
//! freed, and a struct lists its fields in that order.

use godot::builtin::Rid;
use godot::classes::RenderingDevice;
use godot::obj::Gd;

use super::device::{Gpu, Home, on_render_thread, run_on_render_thread};

/// What a RID is. Decides how its free is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RidKind {
    /// A uniform set.
    UniformSet,
    /// A compute pipeline.
    Pipeline,
    /// A shader.
    Shader,
    /// A texture.
    Texture,
    /// A buffer.
    Buffer,
    /// A sampler.
    Sampler,
}

/// A RID that is freed when this value drops.
///
/// A RID of the main device is freed on the render thread: at once when dropped there, otherwise
/// through `call_on_render_thread`. A RID of a local device is freed on the thread that drops it,
/// which must be the thread that uses the device.
#[derive(Debug)]
pub struct OwnedRid {
    rid: Rid,
    home: Home,
    kind: RidKind,
}

impl OwnedRid {
    /// Takes ownership of a RID made on `gpu`. `None` if the device returned an invalid RID.
    pub fn new(gpu: &Gpu, rid: Rid, kind: RidKind) -> Option<Self> {
        rid.is_valid().then(|| Self {
            rid,
            home: gpu.home(),
            kind,
        })
    }

    /// The RID. It stays valid while this value lives.
    pub fn rid(&self) -> Rid {
        self.rid
    }
}

impl Drop for OwnedRid {
    fn drop(&mut self) {
        let (rid, kind) = (self.rid, self.kind);
        match self.home {
            Home::Main if on_render_thread() => {
                if let Some(mut gpu) = Gpu::main() {
                    free_checked(gpu.rd(), rid, kind);
                }
            }
            Home::Main => run_on_render_thread("rheo_free_rid", move || {
                if let Some(mut gpu) = Gpu::main() {
                    free_checked(gpu.rd(), rid, kind);
                }
            }),
            Home::Local(id) => {
                // The device is gone when its `Gpu` dropped first; it freed everything itself.
                if let Ok(mut rd) = Gd::<RenderingDevice>::try_from_instance_id(id) {
                    free_checked(&mut rd, rid, kind);
                }
            }
        }
    }
}

fn free_checked(rd: &mut Gd<RenderingDevice>, rid: Rid, kind: RidKind) {
    let alive = match kind {
        RidKind::UniformSet => rd.uniform_set_is_valid(rid),
        RidKind::Pipeline => rd.compute_pipeline_is_valid(rid),
        RidKind::Texture => rd.texture_is_valid(rid),
        RidKind::Shader | RidKind::Buffer | RidKind::Sampler => true,
    };
    if alive {
        rd.free_rid(rid);
    }
}

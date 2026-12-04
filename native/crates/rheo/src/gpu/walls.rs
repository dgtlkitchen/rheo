//! The walls of a window or an atlas, and the cell mask made from them.
//!
//! Only `mask.glsl` reads the walls. Every other kernel reads the cell mask, so no two passes can
//! disagree about where the walls are. This owner keeps the two in step: whoever changes the
//! walls or the tiles marks it, and [`Walls::refresh`] runs the mask pass before the step's other
//! passes. In a follow window the obstacles stay fixed in the world, so the walls change on every
//! step that shifts.

use godot::builtin::Rid;
use godot::classes::rendering_device::DataFormat;

use super::GpuError;
use super::device::Gpu;
use super::dispatch::{How, TileTable};
use super::driver::Frame;
use super::kernels::cache::PassCache;
use super::kernels::{Kernel, KernelLibrary};
use super::texture::{Texture, TextureDesc};

/// A walls texture (`R8_UNORM`, above one half is a wall cell) with its cell mask.
#[derive(Debug)]
pub struct Walls {
    texture: Texture,
    mask: Texture,
    stale: bool,
}

impl Walls {
    /// Makes both textures with no wall. `mask_format` is the probe's format for `Layer::Mask`.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses a texture.
    pub fn new(
        gpu: &mut Gpu,
        width: u32,
        height: u32,
        mask_format: DataFormat,
        label: &'static str,
    ) -> Result<Self, GpuError> {
        Ok(Self {
            texture: Texture::new(
                gpu,
                TextureDesc::input(DataFormat::R8_UNORM, width, height),
                label,
            )?,
            mask: Texture::new(gpu, TextureDesc::plain(mask_format, width, height), label)?,
            stale: true,
        })
    }

    /// The cell mask, which every kernel but `mask` binds.
    pub fn mask(&self) -> Rid {
        self.mask.rid()
    }

    /// Replaces the walls: one byte per cell, row by row, 255 for a wall.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the bytes do not fit or the device refuses the update.
    pub fn write(&mut self, gpu: &mut Gpu, bytes: &[u8]) -> Result<(), GpuError> {
        self.stale = true;
        self.texture.write(gpu, 0, bytes)
    }

    /// Says that the tile table changed (a tile's place, size or edge), so the mask is stale.
    pub fn tiles_changed(&mut self) {
        self.stale = true;
    }

    /// Makes the mask again if the walls or the tiles changed since it was made. Call it in a
    /// step before any pass that reads the mask (the Shift group).
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the mask pass cannot be prepared.
    pub fn refresh(
        &mut self,
        frame: &mut Frame<'_>,
        passes: &mut PassCache,
        table: &TileTable,
    ) -> Result<(), GpuError> {
        if self.stale {
            let rids = [self.texture.rid(), self.mask.rid()];
            passes.run(frame, table, Kernel::Mask, "", &rids, &[])?;
            self.stale = false;
        }
        Ok(())
    }

    /// The same outside a frame: on a local device, or while a module makes its resources.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the mask pass cannot be prepared.
    pub fn refresh_now(
        &mut self,
        gpu: &mut Gpu,
        library: &KernelLibrary,
        table: &TileTable,
    ) -> Result<(), GpuError> {
        if self.stale {
            let rids = [self.texture.rid(), self.mask.rid()];
            let prepared = library.prepare(gpu, Kernel::Mask, "", table, &rids)?;
            library.run(gpu, &prepared, &[], table, How::Direct);
            self.stale = false;
        }
        Ok(())
    }
}

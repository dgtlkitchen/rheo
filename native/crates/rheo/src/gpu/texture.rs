//! Device textures: single layers, ping-pong pairs and arrays, and the `Texture2DRD` and
//! `Texture2DArrayRD` wrappers that hand them to materials (E6).

use godot::builtin::{Color, PackedByteArray, Rid, Vector3};
use godot::classes::rendering_device::{DataFormat, TextureType, TextureUsageBits};
use godot::classes::{RdTextureFormat, RdTextureView, Texture2DArrayRd, Texture2Drd};
use godot::global::Error;
use godot::obj::{Gd, NewGd};

use super::GpuError;
use super::device::Gpu;
use super::memory;
use super::resource::{OwnedRid, RidKind};

/// The formats Rheo's layers use (spec §5.3), with the name a kernel version and a test use.
pub const FORMATS: [(&str, DataFormat, u32); 9] = [
    ("r16f", DataFormat::R16_SFLOAT, 2),
    ("rg16f", DataFormat::R16G16_SFLOAT, 4),
    ("rgba16f", DataFormat::R16G16B16A16_SFLOAT, 8),
    ("r32f", DataFormat::R32_SFLOAT, 4),
    ("rg32f", DataFormat::R32G32_SFLOAT, 8),
    ("rgba32f", DataFormat::R32G32B32A32_SFLOAT, 16),
    ("rgba8", DataFormat::R8G8B8A8_UNORM, 4),
    ("r8", DataFormat::R8_UNORM, 1),
    ("r32ui", DataFormat::R32_UINT, 4),
];

/// The format with this name, as in [`FORMATS`].
pub fn format_by_name(name: &str) -> Option<DataFormat> {
    FORMATS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, format, _)| *format)
}

/// The name of a format of [`FORMATS`], or `"?"`.
pub fn format_name(format: DataFormat) -> &'static str {
    FORMATS
        .iter()
        .find(|(_, f, _)| *f == format)
        .map_or("?", |(name, _, _)| *name)
}

/// Bytes per texel of a format of [`FORMATS`], or 0.
pub fn bytes_per_texel(format: DataFormat) -> u32 {
    FORMATS
        .iter()
        .find(|(_, f, _)| *f == format)
        .map_or(0, |(_, _, bytes)| *bytes)
}

/// What a texture is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureDesc {
    /// The texel format.
    pub format: DataFormat,
    /// Texels across.
    pub width: u32,
    /// Texels down.
    pub height: u32,
    /// Layers. 0 makes a plain 2D texture; 1 or more makes an array (a `sampler2DArray`).
    pub layers: u32,
    /// What the texture is for.
    pub role: Role,
}

/// What a texture is for, which decides the usage it asks the device for. A format may be fine
/// to sample on a device that cannot write it from a kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A layer that kernels write as a storage image.
    Layer,
    /// An input that is only sampled, updated from the CPU, or copied into: walls, ground, the
    /// view state, a published array.
    Input,
}

impl Role {
    /// The usage the device is asked for.
    pub fn usage(self) -> TextureUsageBits {
        let shared = TextureUsageBits::SAMPLING_BIT
            | TextureUsageBits::CAN_UPDATE_BIT
            | TextureUsageBits::CAN_COPY_FROM_BIT
            | TextureUsageBits::CAN_COPY_TO_BIT;
        match self {
            Self::Layer => shared | TextureUsageBits::STORAGE_BIT,
            Self::Input => shared,
        }
    }
}

impl TextureDesc {
    /// A plain 2D layer that kernels write.
    pub fn plain(format: DataFormat, width: u32, height: u32) -> Self {
        Self {
            format,
            width,
            height,
            layers: 0,
            role: Role::Layer,
        }
    }

    /// A plain 2D input that kernels and materials only read.
    pub fn input(format: DataFormat, width: u32, height: u32) -> Self {
        Self {
            role: Role::Input,
            ..Self::plain(format, width, height)
        }
    }

    /// Bytes of one layer.
    pub fn layer_bytes(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height) * u64::from(bytes_per_texel(self.format))
    }

    /// Bytes of the whole texture.
    pub fn bytes(&self) -> u64 {
        self.layer_bytes() * u64::from(self.layers.max(1))
    }
}

/// A texture on a device. It can be sampled, updated, copied and read back, and a layer
/// ([`Role::Layer`]) can be written as a storage image. Its memory is counted under its label (`gpu::memory`).
#[derive(Debug)]
pub struct Texture {
    rid: OwnedRid,
    desc: TextureDesc,
    label: &'static str,
}

impl Texture {
    /// Makes a texture, cleared to 0.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn new(gpu: &mut Gpu, desc: TextureDesc, label: &'static str) -> Result<Self, GpuError> {
        let mut format = RdTextureFormat::new_gd();
        format.set_format(desc.format);
        format.set_width(desc.width);
        format.set_height(desc.height);
        if desc.layers > 0 {
            format.set_texture_type(TextureType::TYPE_2D_ARRAY);
            format.set_array_layers(desc.layers);
        }
        format.set_usage_bits(desc.role.usage());
        let rid = gpu.rd().texture_create(&format, &RdTextureView::new_gd());
        let rid = OwnedRid::new(gpu, rid, RidKind::Texture).ok_or_else(|| {
            GpuError::new(format!(
                "cannot create the {label} texture ({}, {}x{}, {} layers)",
                format_name(desc.format),
                desc.width,
                desc.height,
                desc.layers
            ))
        })?;
        let texture = Self { rid, desc, label };
        memory::add(label, desc.bytes());
        texture.clear(gpu);
        Ok(texture)
    }

    /// The device RID.
    pub fn rid(&self) -> Rid {
        self.rid.rid()
    }

    /// What the texture is.
    pub fn desc(&self) -> TextureDesc {
        self.desc
    }

    /// Sets every texel of every layer to 0.
    pub fn clear(&self, gpu: &mut Gpu) {
        let layers = self.desc.layers.max(1);
        gpu.rd().texture_clear(
            self.rid(),
            Color::from_rgba(0.0, 0.0, 0.0, 0.0),
            0,
            1,
            0,
            layers,
        );
    }

    /// Replaces one layer with `bytes` (little-endian texels, row by row).
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn write(&self, gpu: &mut Gpu, layer: u32, bytes: &[u8]) -> Result<(), GpuError> {
        let expected = self.desc.layer_bytes();
        if u64::try_from(bytes.len()).ok() != Some(expected) {
            return Err(GpuError::new(format!(
                "the {} texture takes {expected} bytes per layer, got {}",
                self.label,
                bytes.len()
            )));
        }
        let error = gpu
            .rd()
            .texture_update(self.rid(), layer, &PackedByteArray::from(bytes));
        if error == Error::OK {
            Ok(())
        } else {
            Err(GpuError::new(format!(
                "cannot update the {} texture: {error:?}",
                self.label
            )))
        }
    }

    /// Reads one layer back. This stalls the device: tools and tests only, never a frame (§5.1).
    pub fn read(&self, gpu: &mut Gpu, layer: u32) -> Vec<u8> {
        gpu.flush();
        gpu.rd().texture_get_data(self.rid(), layer).to_vec()
    }

    /// Copies a whole layer of this texture into a layer of `target`, which must have the same
    /// format and size.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn copy_layer_to(
        &self,
        gpu: &mut Gpu,
        layer: u32,
        target: &Texture,
        target_layer: u32,
    ) -> Result<(), GpuError> {
        let size = Vector3::new(float(self.desc.width), float(self.desc.height), 1.0);
        let error = gpu.rd().texture_copy(
            self.rid(),
            target.rid(),
            Vector3::ZERO,
            Vector3::ZERO,
            size,
            0,
            0,
            layer,
            target_layer,
        );
        if error == Error::OK {
            Ok(())
        } else {
            Err(GpuError::new(format!(
                "cannot copy {} into {}: {error:?}",
                self.label, target.label
            )))
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        memory::remove(self.label, self.desc.bytes());
    }
}

/// A texture size as a float. Sizes are below 2^24 (the device limit is 16384), so this is exact.
fn float(value: u32) -> f32 {
    u16::try_from(value).map_or(f32::MAX, f32::from)
}

/// Two textures of one kind that take turns: a pass reads the front and writes the back, then
/// they swap.
#[derive(Debug)]
pub struct PingPong {
    pair: [Texture; 2],
    front: usize,
}

impl PingPong {
    /// Makes both textures, cleared to 0.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn new(gpu: &mut Gpu, desc: TextureDesc, label: &'static str) -> Result<Self, GpuError> {
        Ok(Self {
            pair: [
                Texture::new(gpu, desc, label)?,
                Texture::new(gpu, desc, label)?,
            ],
            front: 0,
        })
    }

    /// The current state.
    pub fn front(&self) -> &Texture {
        &self.pair[self.front]
    }

    /// The texture the next pass writes.
    pub fn back(&self) -> &Texture {
        &self.pair[1 - self.front]
    }

    /// Makes the texture that was just written the current state.
    pub fn swap(&mut self) {
        self.front = 1 - self.front;
    }

    /// Whether the first texture of the pair is the front. A cache of uniform sets keys on it.
    pub fn flipped(&self) -> bool {
        self.front == 1
    }

    /// Clears both textures.
    pub fn clear(&self, gpu: &mut Gpu) {
        self.pair[0].clear(gpu);
        self.pair[1].clear(gpu);
    }
}

/// A `Texture2DRD` that shows a device texture of the main device. Main thread only.
///
/// Two engine quirks under the "Separate" thread model (Godot 4.7.2, WT-078):
/// - The wrapper takes its device texture on the render thread, a moment later. If a material
///   asks for the wrapper's RID in between, the wrapper makes a placeholder that the render
///   thread then replaces before it exists, and the wrapper shows the placeholder for good. So
///   the placeholder is made here first: asking for the RID before setting the device texture
///   queues the two in the right order.
/// - The engine emits the wrapper's `changed` signal on the render thread, so a `Control` that
///   shows it directly logs thread errors. Shader parameters are not affected.
pub fn wrap_2d(rid: Rid) -> Gd<Texture2Drd> {
    let mut wrapper = Texture2Drd::new_gd();
    let _placeholder = wrapper.get_rid();
    wrapper.set_texture_rd_rid(rid);
    wrapper
}

/// A `Texture2DArrayRD` that shows an array texture of the main device. Main thread only. See
/// [`wrap_2d`] for why its RID is asked for first.
pub fn wrap_array(rid: Rid) -> Gd<Texture2DArrayRd> {
    let mut wrapper = Texture2DArrayRd::new_gd();
    let _placeholder = wrapper.get_rid();
    wrapper.set_texture_rd_rid(rid);
    wrapper
}

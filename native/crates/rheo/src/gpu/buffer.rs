//! Storage buffers, filled from `#[repr(C)]` plain-data structs with `buffer_update`.

use godot::builtin::{PackedByteArray, Rid};
use godot::classes::rendering_device::StorageBufferUsage;
use godot::global::Error;

use super::GpuError;
use super::device::Gpu;
use super::memory;
use super::resource::{OwnedRid, RidKind};

/// A storage buffer on a device. Its memory is counted under its label.
#[derive(Debug)]
pub struct Buffer {
    rid: OwnedRid,
    size: u32,
    label: &'static str,
}

impl Buffer {
    /// Makes a storage buffer holding `bytes`. With `indirect`, its first twelve bytes can also
    /// be the arguments of an indirect dispatch.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn storage(
        gpu: &mut Gpu,
        bytes: &[u8],
        indirect: bool,
        label: &'static str,
    ) -> Result<Self, GpuError> {
        let size = u32::try_from(bytes.len())
            .ok()
            .filter(|size| *size > 0)
            .ok_or_else(|| GpuError::new(format!("the {label} buffer has a bad size")))?;
        let data = PackedByteArray::from(bytes);
        let mut create = gpu.rd().storage_buffer_create_ex(size).data(&data);
        if indirect {
            create = create.usage(StorageBufferUsage::DISPATCH_INDIRECT);
        }
        let rid = create.done();
        let rid = OwnedRid::new(gpu, rid, RidKind::Buffer)
            .ok_or_else(|| GpuError::new(format!("cannot create the {label} buffer")))?;
        memory::add(label, u64::from(size));
        Ok(Self { rid, size, label })
    }

    /// The device RID.
    pub fn rid(&self) -> Rid {
        self.rid.rid()
    }

    /// The size in bytes.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// Overwrites the start of the buffer with `bytes`.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn update(&self, gpu: &mut Gpu, bytes: &[u8]) -> Result<(), GpuError> {
        let size = u32::try_from(bytes.len())
            .ok()
            .filter(|size| *size <= self.size)
            .ok_or_else(|| {
                GpuError::new(format!(
                    "{} bytes do not fit the {} buffer of {}",
                    bytes.len(),
                    self.label,
                    self.size
                ))
            })?;
        if size == 0 {
            return Ok(());
        }
        let error = gpu
            .rd()
            .buffer_update(self.rid(), 0, size, &PackedByteArray::from(bytes));
        if error == Error::OK {
            Ok(())
        } else {
            Err(GpuError::new(format!(
                "cannot update the {} buffer: {error:?}",
                self.label
            )))
        }
    }

    /// Reads the buffer back. This stalls the device: tools and tests only.
    pub fn read(&self, gpu: &mut Gpu) -> Vec<u8> {
        gpu.flush();
        gpu.rd().buffer_get_data(self.rid()).to_vec()
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        memory::remove(self.label, u64::from(self.size));
    }
}

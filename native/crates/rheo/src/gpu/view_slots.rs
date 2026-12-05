//! View slots (spec §5.9, TQI-010): what the field and the clouds publish, per view.
//!
//! Global shader parameters are process-wide, but two views can draw in one frame (play and a
//! clip export). So:
//! - a published texture is an array with two layers per slot, the current and the previous
//!   state, so a reader can blend between them (§5.7). A publish writes the older layer and flips
//!   which one is current; nothing else is copied;
//! - arrays that are published together belong to a publish group (the field, the clouds, the
//!   gas). Each group steps at its own rate, so each has its own "which layer is current" flag
//!   and its own blend fraction, in a column of its own;
//! - per-view numbers are rows of the view-state texture, `RGBA32F`, one row per slot;
//! - a reader picks its row and its layers with `instance uniform int rheo_view_slot`
//!   (`addons/rheo/shaders/view_slot.gdshaderinc`).
//!
//! Slot 0 (play) always exists. Slot 1 exists only while it is in use: its layers are made when
//! it is taken and dropped when it is given back, which changes the arrays' RIDs. The wrappers
//! that materials and globals hold stay the same objects; the driver points them at the new RIDs
//! on the main thread, and an old texture is freed only after the main thread has said so.

use godot::builtin::Rid;
use godot::classes::rendering_device::DataFormat;

use super::GpuError;
use super::device::Gpu;
use super::texture::{Texture, TextureDesc};

/// Most view slots: play and clip export (spec §5.9).
pub const MAX_SLOTS: u32 = 2;

/// Texels per row of the view-state texture.
pub const COLUMNS: u32 = 16;

/// Column 0: the follow window. x and y are the world position of the corner of cell (0, 0),
/// z is the cell size in metres, w is the number of cells per side.
pub const COLUMN_WINDOW: u32 = 0;

/// Column 1: the slot. x is 1 while the slot is in use.
pub const COLUMN_SLOT: u32 = 1;

/// Column 2: world time, split so every part is an exact float (no shader reads `TIME`, E15).
/// x is the day, y the whole seconds of the day (0 to 86399), z the milliseconds of that second
/// (0 to 999). Written by whoever holds the clock, through `RheoGpu::set_view_texel`.
pub const COLUMN_TIME: u32 = 2;

/// Column 3: the direction towards the sun, xyz a unit vector, w 2 once written (not 1, which a
/// missing texture reads). `RheoSky` writes it every frame from the exact world time (WX-41).
pub const COLUMN_SUN: u32 = 3;

/// Column 4: the direction towards the moon, as column 3.
pub const COLUMN_MOON: u32 = 4;

/// Columns 5 to 7 are reserved for wind (the weather tasks).
pub const COLUMN_FIRST_FREE: u32 = 5;

/// Columns 8 to 15: one per publish group. x is the share of the group's next step that has
/// passed (§5.7); y is 0 or 1, the layer of the slot's pair that holds the group's current state;
/// z is 1 while the group has a published array (0 after its module was removed or turned off).
pub const GROUP_FIELD: u32 = 8;
/// The clouds' publish group.
pub const GROUP_CLOUDS: u32 = 9;
/// The gas containers' publish group.
pub const GROUP_GAS: u32 = 10;

/// A texture the main thread wraps for materials: its global's name, its RID and its layers
/// (0 for the plain view-state texture).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewTexture {
    /// The global shader parameter that holds it.
    pub name: &'static str,
    /// The device texture.
    pub rid: Rid,
    /// Array layers, or 0 for a plain 2D texture.
    pub layers: u32,
}

/// The name of the view-state global (also `rheo::globals::VIEW_STATE`).
pub const VIEW_STATE_GLOBAL: &str = "rheo_view_state";

#[derive(Debug)]
struct Published {
    name: &'static str,
    group: u32,
    texture: Texture,
}

/// The render-thread half of the view slots: the view-state texture and the published arrays.
#[derive(Debug)]
pub struct ViewSlots {
    arrays: Vec<Option<Published>>,
    /// Replaced textures, each with the generation of the list that no longer names it. It is
    /// freed once the main thread says its wrappers have moved to that list.
    retired: Vec<(Texture, u64)>,
    state: Texture,
    texels: Vec<[f32; 4]>,
    dirty: bool,
    slots: u32,
    /// The generation of the last list handed to the main thread.
    generation: u64,
    changed: bool,
}

impl ViewSlots {
    /// Makes the view-state texture, with slot 0 in use.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the texture.
    pub fn new(gpu: &mut Gpu) -> Result<Self, GpuError> {
        let desc = TextureDesc::input(DataFormat::R32G32B32A32_SFLOAT, COLUMNS, MAX_SLOTS);
        let state = Texture::new(gpu, desc, "views:state")?;
        let mut views = Self {
            arrays: Vec::new(),
            retired: Vec::new(),
            state,
            texels: vec![[0.0; 4]; usize_of(COLUMNS * MAX_SLOTS)],
            dirty: true,
            slots: 1,
            generation: 0,
            changed: true,
        };
        views.write_live();
        Ok(views)
    }

    fn array_desc(&self, format: DataFormat, width: u32, height: u32) -> TextureDesc {
        TextureDesc {
            layers: 2 * self.slots,
            ..TextureDesc::input(format, width, height)
        }
    }

    /// Adds a published array of `width` by `height` texels in `format`, with two layers per
    /// slot in use, and returns its id for [`publish`](Self::publish). `name` is the global
    /// shader parameter readers declare (`global uniform sampler2DArray <name>`); `group` is the
    /// publish group's column ([`GROUP_FIELD`] and so on). Registering a name again with another
    /// size or format makes the array again (a tier change): the id stays, and the wrapper that
    /// materials hold is pointed at the new texture before the old one is freed.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the texture.
    pub fn register(
        &mut self,
        gpu: &mut Gpu,
        name: &'static str,
        group: u32,
        format: DataFormat,
        width: u32,
        height: u32,
    ) -> Result<usize, GpuError> {
        if !Self::is_group(group) {
            return Err(GpuError::new(format!(
                "{group} is not a publish group's column"
            )));
        }
        let desc = self.array_desc(format, width, height);
        let found = self
            .arrays
            .iter()
            .position(|array| array.as_ref().is_some_and(|a| a.name == name));
        if let Some(id) = found
            && let Some(array) = self.arrays[id].as_mut()
        {
            array.group = group;
            if array.texture.desc() != desc {
                let texture = Texture::new(gpu, desc, "views:published")?;
                let old = std::mem::replace(&mut array.texture, texture);
                self.retired.push((old, self.generation + 1));
                self.changed = true;
            }
            return Ok(id);
        }
        let texture = Texture::new(gpu, desc, "views:published")?;
        let published = Published {
            name,
            group,
            texture,
        };
        self.changed = true;
        // A freed id is used again, so ids stay small.
        let id = if let Some(id) = self.arrays.iter().position(Option::is_none) {
            self.arrays[id] = Some(published);
            id
        } else {
            self.arrays.push(Some(published));
            self.arrays.len() - 1
        };
        self.write_live();
        Ok(id)
    }

    /// Removes a published array (its module was removed). The main thread drops the wrapper;
    /// then the texture is freed.
    pub fn unregister(&mut self, name: &str) {
        for slot in &mut self.arrays {
            if slot.as_ref().is_some_and(|array| array.name == name)
                && let Some(array) = slot.take()
            {
                self.retired.push((array.texture, self.generation + 1));
                self.changed = true;
            }
        }
        self.write_live();
    }

    /// Slots in use: 1 or 2.
    pub fn slots(&self) -> u32 {
        self.slots
    }

    /// Takes or gives back slot 1: every published array is made again with two layers per slot,
    /// and what the kept slots published is copied over. Nothing changes if a texture cannot be
    /// made.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses a texture or a copy.
    pub fn set_slots(&mut self, gpu: &mut Gpu, slots: u32) -> Result<(), GpuError> {
        let slots = slots.clamp(1, MAX_SLOTS);
        if slots == self.slots {
            return Ok(());
        }
        // Make every new array first, so a failure leaves the old ones in place.
        let kept_layers = 2 * slots.min(self.slots);
        let mut made = Vec::with_capacity(self.arrays.len());
        for array in &self.arrays {
            let Some(array) = array else {
                made.push(None);
                continue;
            };
            let desc = TextureDesc {
                layers: 2 * slots,
                ..array.texture.desc()
            };
            let texture = Texture::new(gpu, desc, "views:published")?;
            for layer in 0..kept_layers {
                array.texture.copy_layer_to(gpu, layer, &texture, layer)?;
            }
            made.push(Some(texture));
        }
        for (array, texture) in self.arrays.iter_mut().zip(made) {
            if let (Some(array), Some(texture)) = (array.as_mut(), texture) {
                let old = std::mem::replace(&mut array.texture, texture);
                self.retired.push((old, self.generation + 1));
            }
        }
        self.slots = slots;
        self.changed = true;
        self.write_live();
        Ok(())
    }

    /// Sets one texel of a slot's row. Uploaded once per frame by [`flush`](Self::flush).
    pub fn set_texel(&mut self, slot: u32, column: u32, value: [f32; 4]) {
        if slot < MAX_SLOTS && column < COLUMNS {
            let index = usize_of(slot * COLUMNS + column);
            if self.texels[index].map(f32::to_bits) != value.map(f32::to_bits) {
                self.texels[index] = value;
                self.dirty = true;
            }
        }
    }

    fn texel(&self, slot: u32, column: u32) -> [f32; 4] {
        self.texels
            .get(usize_of(slot * COLUMNS + column))
            .copied()
            .unwrap_or_default()
    }

    /// Sets how far a slot's readers of a group blend from the previous to the current state
    /// (§5.7).
    pub fn set_blend(&mut self, group: u32, slot: u32, fraction: f32) {
        if !Self::is_group(group) {
            return;
        }
        let mut texel = self.texel(slot, group);
        texel[0] = fraction.clamp(0.0, 1.0);
        self.set_texel(slot, group, texel);
    }

    fn write_live(&mut self) {
        for slot in 0..MAX_SLOTS {
            let live = if slot < self.slots { 1.0 } else { 0.0 };
            self.set_texel(slot, COLUMN_SLOT, [live, 0.0, 0.0, 0.0]);
            for group in GROUP_FIELD..COLUMNS {
                let has_arrays = self.arrays.iter().flatten().any(|a| a.group == group);
                let mut texel = self.texel(slot, group);
                texel[2] = if has_arrays { 1.0 } else { 0.0 };
                self.set_texel(slot, group, texel);
            }
        }
    }

    /// Whether `group` is a publish group's column.
    fn is_group(group: u32) -> bool {
        (GROUP_FIELD..COLUMNS).contains(&group)
    }

    /// Starts a publish of a group for `slot`: the layer that held the group's previous state
    /// becomes the one the following [`publish`](Self::publish) calls write, and readers take it
    /// as current. Call it once per step and slot, before the group's arrays are published.
    pub fn begin_publish(&mut self, group: u32, slot: u32) {
        if slot < self.slots && Self::is_group(group) {
            let mut texel = self.texel(slot, group);
            texel[1] = 1.0 - texel[1];
            self.set_texel(slot, group, texel);
        }
    }

    /// Copies `source` into a slot's current layer of a published array. `source` must have the
    /// array's format and size. Call [`begin_publish`](Self::begin_publish) for the array's
    /// group first.
    ///
    /// # Errors
    /// Returns a [`GpuError`] for an unknown array, a slot that is not in use, or a refused copy.
    pub fn publish(
        &mut self,
        gpu: &mut Gpu,
        array: usize,
        slot: u32,
        source: &Texture,
    ) -> Result<(), GpuError> {
        if slot >= self.slots {
            return Err(GpuError::new(format!("view slot {slot} is not in use")));
        }
        let target = self
            .arrays
            .get(array)
            .and_then(Option::as_ref)
            .ok_or_else(|| GpuError::new(format!("no published array {array}")))?;
        let current = u32::from(self.texel(slot, target.group)[1] > 0.5);
        source.copy_layer_to(gpu, 0, &target.texture, 2 * slot + current)
    }

    /// Uploads the view-state texture if a texel changed. Once per frame, after the modules
    /// recorded.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the update.
    pub fn flush(&mut self, gpu: &mut Gpu) -> Result<(), GpuError> {
        if !self.dirty {
            return Ok(());
        }
        self.dirty = false;
        let bytes: &[u8] = bytemuck::cast_slice(self.texels.as_slice());
        self.state.write(gpu, 0, bytes)
    }

    /// Frees the replaced textures that the list of `generation` and the lists before it no
    /// longer name. The main thread asks for it after its wrappers have moved to that list, and
    /// the request runs after the wrappers' own switch on the render thread, so no wrapper still
    /// shows a texture when it is freed.
    pub fn acknowledge(&mut self, generation: u64) {
        self.retired.retain(|(_, since)| *since > generation);
    }

    /// The textures the main thread wraps, with the list's generation, if one was made, remade
    /// or removed since the last call. A wrapper whose name is no longer in the list is dropped.
    pub fn take_changed(&mut self) -> Option<(u64, Vec<ViewTexture>)> {
        if !self.changed {
            return None;
        }
        self.changed = false;
        self.generation += 1;
        let mut textures = vec![ViewTexture {
            name: VIEW_STATE_GLOBAL,
            rid: self.state.rid(),
            layers: 0,
        }];
        textures.extend(self.arrays.iter().flatten().map(|array| ViewTexture {
            name: array.name,
            rid: array.texture.rid(),
            layers: array.texture.desc().layers,
        }));
        Some((self.generation, textures))
    }
}

/// A small count as an index.
fn usize_of(value: u32) -> usize {
    usize::try_from(value).unwrap_or(0)
}

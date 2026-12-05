//! The render-thread side of `RheoSkyEffect`: its pipelines, its two half-resolution shaft
//! textures and the passes of one view. Only the render thread touches a [`Device`] (RQ-81).
//!
//! Per view, with the shafts on: the mask writes texture A; three blur passes go A→B, B→A, A→B,
//! covering `1 / taps²`, `1 / taps` and all of the reach, finest first; the composite reads B. With the shafts off
//! only the composite runs (it does not read B then).

use godot::builtin::{PackedByteArray, Rid, StringName, Vector2i};
use godot::classes::RdSamplerState;
use godot::classes::RenderSceneBuffersRd;
use godot::classes::rendering_device::{
    DataFormat, SamplerFilter, SamplerRepeatMode, TextureSamples, TextureUsageBits,
};
use godot::obj::{EngineBitfield, Gd, NewGd};

use crate::gpu::GpuError;
use crate::gpu::buffer::Buffer;
use crate::gpu::device::Gpu;
use crate::gpu::pipeline::{Bind, Pipeline, uniform_set};
use crate::gpu::resource::{OwnedRid, RidKind};

/// The kernel's work group edge (`RHEO_GROUP_SIZE`).
const GROUP: u32 = 8;

/// Bytes of the parameter block: ten `vec4`s (`super::PARAM_FLOATS`).
const PARAM_BYTES: usize = super::PARAM_FLOATS * 4;

/// The render buffers' context the shaft textures live in; Godot frees them with the viewport and
/// remakes nothing on its own: they are made again on the next frame after a resize.
const CONTEXT: &str = "rheo_sky";
const TEXTURE_A: &str = "shafts_a";
const TEXTURE_B: &str = "shafts_b";

/// The blur passes per view.
const BLUR_PASSES: i32 = 3;

/// The SPIR-V of the kernel's three versions, read on the main thread.
pub struct Kernels {
    pub mask: Vec<u8>,
    pub blur: Vec<u8>,
    pub composite: Vec<u8>,
}

/// One view of one frame.
pub struct View {
    /// The resolved colour layer, read and written.
    pub color: Rid,
    /// The resolved depth layer.
    pub depth: Rid,
    /// The colour buffer's size in pixels.
    pub size: [u32; 2],
    /// Taps per blur pass; 0 turns the shafts off.
    pub taps: u8,
}

/// The uniform sets kept between frames, one per use, remade when a texture changes.
#[derive(Clone, Copy)]
enum Slot {
    Mask,
    BlurAb,
    BlurBa,
    Composite,
}

impl Slot {
    const fn index(self) -> usize {
        match self {
            Self::Mask => 0,
            Self::BlurAb => 1,
            Self::BlurBa => 2,
            Self::Composite => 3,
        }
    }
}

/// What the render thread holds. Fields are freed in this order (`gpu::resource`).
pub struct Device {
    sets: [Option<(Vec<Bind>, OwnedRid)>; 4],
    mask: Pipeline,
    blur: Pipeline,
    composite: Pipeline,
    params: Buffer,
    sampler: OwnedRid,
}

impl Device {
    /// Builds the pipelines, the parameter buffer and the sampler. Render thread.
    pub fn build(gpu: &mut Gpu, kernels: &Kernels) -> Result<Self, GpuError> {
        let mask = Pipeline::build(gpu, &kernels.mask, "sky_fog mask")?;
        let blur = Pipeline::build(gpu, &kernels.blur, "sky_fog blur")?;
        let composite = Pipeline::build(gpu, &kernels.composite, "sky_fog composite")?;
        let params = Buffer::storage(gpu, &[0; PARAM_BYTES], false, "sky_fog_params")?;
        let sampler = linear_sampler(gpu)?;
        Ok(Self {
            sets: [None, None, None, None],
            mask,
            blur,
            composite,
            params,
            sampler,
        })
    }

    /// Uploads this frame's parameter block.
    pub fn update_params(&mut self, gpu: &mut Gpu, bytes: &[u8]) -> Result<(), GpuError> {
        self.params.update(gpu, bytes)
    }

    /// Runs the passes of one view.
    pub fn draw(
        &mut self,
        gpu: &mut Gpu,
        buffers: &mut Gd<RenderSceneBuffersRd>,
        view: &View,
    ) -> Result<(), GpuError> {
        let [w, h] = view.size;
        let half = [w.div_ceil(2), h.div_ceil(2)];
        let a = shaft_texture(buffers, TEXTURE_A, half)?;
        let b = shaft_texture(buffers, TEXTURE_B, half)?;
        let params = self.params.rid();
        let sampler = self.sampler.rid();
        let Self {
            sets,
            mask,
            blur,
            composite,
            ..
        } = self;
        if view.taps > 0 {
            let binds = [
                Bind::Image(a),
                Bind::Sampled(view.depth),
                Bind::Storage(params),
            ];
            let set = cached_set(gpu, sets, Slot::Mask, mask, sampler, &binds)?;
            run(gpu, mask, set, None, half);
            let taps = f32::from(view.taps);
            // Finest first: each coarser pass then samples a mask the finer ones have smoothed, so
            // the few taps of the last pass do not alias on thin occluders.
            let mut share = 1.0 / (taps * taps);
            for pass in 0..BLUR_PASSES {
                let (slot, from, to) = if pass % 2 == 0 {
                    (Slot::BlurAb, a, b)
                } else {
                    (Slot::BlurBa, b, a)
                };
                let binds = [Bind::Image(to), Bind::Sampled(from), Bind::Storage(params)];
                let set = cached_set(gpu, sets, slot, blur, sampler, &binds)?;
                run(gpu, blur, set, Some(share), half);
                share *= taps;
            }
        }
        let binds = [
            Bind::Image(view.color),
            Bind::Sampled(view.depth),
            Bind::Storage(params),
            Bind::Sampled(b),
        ];
        let set = cached_set(gpu, sets, Slot::Composite, composite, sampler, &binds)?;
        run(gpu, composite, set, None, view.size);
        Ok(())
    }
}

/// The set for `slot`, remade when any of its textures changed.
fn cached_set(
    gpu: &mut Gpu,
    sets: &mut [Option<(Vec<Bind>, OwnedRid)>; 4],
    slot: Slot,
    pipeline: &Pipeline,
    sampler: Rid,
    binds: &[Bind],
) -> Result<Rid, GpuError> {
    let entry = &mut sets[slot.index()];
    if let Some((key, set)) = entry.as_ref()
        && key.as_slice() == binds
    {
        return Ok(set.rid());
    }
    *entry = None;
    let set = uniform_set(gpu, pipeline, sampler, binds)?;
    let rid = set.rid();
    *entry = Some((binds.to_vec(), set));
    Ok(rid)
}

/// One dispatch over `size` texels, with the blur's share of the reach as its push constant.
fn run(gpu: &mut Gpu, pipeline: &Pipeline, set: Rid, share: Option<f32>, size: [u32; 2]) {
    let rd = gpu.rd();
    let list = rd.compute_list_begin();
    rd.compute_list_bind_compute_pipeline(list, pipeline.rid());
    rd.compute_list_bind_uniform_set(list, set, 0);
    if let Some(share) = share {
        let mut push = Vec::with_capacity(16);
        for x in [share, 0.0, 0.0, 0.0] {
            push.extend_from_slice(&x.to_le_bytes());
        }
        rd.compute_list_set_push_constant(list, &PackedByteArray::from(push.as_slice()), 16);
    }
    rd.compute_list_dispatch(list, size[0].div_ceil(GROUP), size[1].div_ceil(GROUP), 1);
    rd.compute_list_end();
}

/// A half-resolution shaft texture of this viewport, made on first use.
fn shaft_texture(
    buffers: &mut Gd<RenderSceneBuffersRd>,
    name: &str,
    size: [u32; 2],
) -> Result<Rid, GpuError> {
    let context = StringName::from(CONTEXT);
    let name = StringName::from(name);
    if buffers.has_texture(&context, &name) {
        return Ok(buffers.get_texture(&context, &name));
    }
    let (Ok(x), Ok(y)) = (i32::try_from(size[0]), i32::try_from(size[1])) else {
        return Err(GpuError::new("the shaft texture is too large"));
    };
    let usage =
        u32::try_from((TextureUsageBits::STORAGE_BIT | TextureUsageBits::SAMPLING_BIT).ord())
            .map_err(|_| GpuError::new("texture usage bits out of range"))?;
    let rid = buffers.create_texture(
        &context,
        &name,
        DataFormat::R16G16B16A16_SFLOAT,
        usage,
        TextureSamples::SAMPLES_1,
        Vector2i::new(x, y),
        1,
        1,
        true,
        false,
    );
    if rid.is_valid() {
        Ok(rid)
    } else {
        Err(GpuError::new("the device refused a shaft texture"))
    }
}

/// A sampler with linear filtering that clamps at the edges: the blur and the composite read the
/// half-resolution shafts between texels. Depth is read with `texelFetch`, which ignores it.
fn linear_sampler(gpu: &mut Gpu) -> Result<OwnedRid, GpuError> {
    let mut state = RdSamplerState::new_gd();
    state.set_min_filter(SamplerFilter::LINEAR);
    state.set_mag_filter(SamplerFilter::LINEAR);
    state.set_repeat_u(SamplerRepeatMode::CLAMP_TO_EDGE);
    state.set_repeat_v(SamplerRepeatMode::CLAMP_TO_EDGE);
    let rid = gpu.rd().sampler_create(&state);
    OwnedRid::new(gpu, rid, RidKind::Sampler)
        .ok_or_else(|| GpuError::new("cannot create the shaft sampler"))
}

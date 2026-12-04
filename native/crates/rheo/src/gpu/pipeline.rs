//! Compute pipelines, built at load from imported `RDShaderFile` kernels (spec §5.1), and their
//! uniform sets.
//!
//! A kernel's SPIR-V is read from its resource on the main thread and crosses to the render
//! thread as bytes. The pipeline is built there and checked with `compute_pipeline_is_valid`.

use godot::builtin::{Array, PackedByteArray, Rid};
use godot::classes::rendering_device::{SamplerFilter, ShaderStage, UniformType};
use godot::classes::{RdSamplerState, RdShaderFile, RdShaderSpirv, RdUniform};
use godot::obj::{Gd, NewGd};
use godot::tools::try_load;

use super::GpuError;
use super::device::Gpu;
use super::resource::{OwnedRid, RidKind};

/// An imported kernel file. Main thread: it is a loaded resource.
pub struct KernelFile {
    path: String,
    file: Gd<RdShaderFile>,
}

impl KernelFile {
    /// Loads an imported kernel.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the file is missing, was not imported, or does not parse.
    pub fn load(path: &str) -> Result<Self, GpuError> {
        let file = try_load::<RdShaderFile>(path).map_err(|e| {
            GpuError::new(format!(
                "cannot load {path}: {e} (was the project imported?)"
            ))
        })?;
        let base_error = file.get_base_error();
        if !base_error.is_empty() {
            return Err(GpuError::new(format!("{path}: {base_error}")));
        }
        Ok(Self {
            path: path.to_owned(),
            file,
        })
    }

    /// The SPIR-V of one version; `version` is empty for a kernel without versions.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the version does not exist or did not compile.
    pub fn spirv(&self, version: &str) -> Result<Vec<u8>, GpuError> {
        let path = &self.path;
        let spirv = self
            .file
            .get_spirv_ex()
            .version(version)
            .done()
            .ok_or_else(|| GpuError::new(format!("{path} has no version \"{version}\"")))?;
        let error = spirv.get_stage_compile_error(ShaderStage::COMPUTE);
        if !error.is_empty() {
            return Err(GpuError::new(format!(
                "{path} ({version}) does not compile: {error}"
            )));
        }
        let bytecode = spirv.get_stage_bytecode(ShaderStage::COMPUTE);
        if bytecode.is_empty() {
            return Err(GpuError::new(format!(
                "{path} ({version}) has no compute stage"
            )));
        }
        Ok(bytecode.to_vec())
    }
}

/// Reads the SPIR-V of one version of an imported kernel. Main thread: it loads a resource.
/// `version` is empty for a kernel without versions.
///
/// # Errors
/// Returns a [`GpuError`] when the file or the version is missing or does not compile.
pub fn load_spirv(path: &str, version: &str) -> Result<Vec<u8>, GpuError> {
    KernelFile::load(path)?.spirv(version)
}

/// A compute pipeline and its shader.
#[derive(Debug)]
pub struct Pipeline {
    // Freed in this order (gpu::resource).
    pipeline: OwnedRid,
    shader: OwnedRid,
}

impl Pipeline {
    /// Builds a pipeline from SPIR-V bytes. `name` is used in errors only.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn build(gpu: &mut Gpu, bytecode: &[u8], name: &str) -> Result<Self, GpuError> {
        let mut spirv = RdShaderSpirv::new_gd();
        spirv.set_stage_bytecode(ShaderStage::COMPUTE, &PackedByteArray::from(bytecode));
        let shader = gpu.rd().shader_create_from_spirv(&spirv);
        let shader = OwnedRid::new(gpu, shader, RidKind::Shader)
            .ok_or_else(|| GpuError::new(format!("{name}: the device refused the shader")))?;
        let pipeline = gpu.rd().compute_pipeline_create(shader.rid());
        let pipeline = OwnedRid::new(gpu, pipeline, RidKind::Pipeline)
            .filter(|pipeline| gpu.rd().compute_pipeline_is_valid(pipeline.rid()))
            .ok_or_else(|| GpuError::new(format!("{name}: the device built no pipeline")))?;
        Ok(Self { pipeline, shader })
    }

    /// The pipeline's RID.
    pub fn rid(&self) -> Rid {
        self.pipeline.rid()
    }

    /// The shader's RID, which uniform sets are made against.
    pub fn shader(&self) -> Rid {
        self.shader.rid()
    }
}

/// One binding of a uniform set, in binding order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bind {
    /// A texture read with `texelFetch` through a sampler.
    Sampled(Rid),
    /// A texture written (or read and written in place) as a storage image.
    Image(Rid),
    /// A storage buffer.
    Storage(Rid),
}

/// A sampler with nearest filtering. Kernels read with `texelFetch`, which ignores it, but a
/// sampled texture needs one bound.
///
/// # Errors
/// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
pub fn nearest_sampler(gpu: &mut Gpu) -> Result<OwnedRid, GpuError> {
    let mut state = RdSamplerState::new_gd();
    state.set_min_filter(SamplerFilter::NEAREST);
    state.set_mag_filter(SamplerFilter::NEAREST);
    let rid = gpu.rd().sampler_create(&state);
    OwnedRid::new(gpu, rid, RidKind::Sampler)
        .ok_or_else(|| GpuError::new("cannot create the kernel sampler"))
}

/// Makes set 0 of a pipeline: `binds[i]` goes to binding `i`.
///
/// # Errors
/// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
pub fn uniform_set(
    gpu: &mut Gpu,
    pipeline: &Pipeline,
    sampler: Rid,
    binds: &[Bind],
) -> Result<OwnedRid, GpuError> {
    let mut uniforms: Array<Gd<RdUniform>> = Array::new();
    for (binding, bind) in (0_i32..).zip(binds) {
        let mut uniform = RdUniform::new_gd();
        uniform.set_binding(binding);
        match *bind {
            Bind::Sampled(texture) => {
                uniform.set_uniform_type(UniformType::SAMPLER_WITH_TEXTURE);
                uniform.add_id(sampler);
                uniform.add_id(texture);
            }
            Bind::Image(texture) => {
                uniform.set_uniform_type(UniformType::IMAGE);
                uniform.add_id(texture);
            }
            Bind::Storage(buffer) => {
                uniform.set_uniform_type(UniformType::STORAGE_BUFFER);
                uniform.add_id(buffer);
            }
        }
        uniforms.push(&uniform);
    }
    let rid = gpu.rd().uniform_set_create(&uniforms, pipeline.shader(), 0);
    OwnedRid::new(gpu, rid, RidKind::UniformSet)
        .ok_or_else(|| GpuError::new("the device refused a uniform set"))
}

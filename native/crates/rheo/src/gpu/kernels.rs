//! The kernel library (TQI-006): every shared compute kernel, each version built as a pipeline at
//! load, on the main device or a local one.
//!
//! A kernel is a `.glsl` file under `addons/rheo/shaders/compute/`. A kernel that writes a layer
//! with a half-float format has a twin version for the 32-bit format the probe may swap in
//! (`gpu::probe`). Binding 0 of every kernel is the tile table (`gpu::dispatch`); the bindings
//! after it are listed per version in [`SPECS`].

pub mod cache;
pub mod filter_fit;
pub mod params;

use godot::builtin::Rid;
use godot::classes::rendering_device::DataFormat;

use self::params::{
    AdvectParams, FadeParams, FilmParams, FilterParams, FloodParams, KernelParams, RelaxParams,
    RipplesParams, ShiftParams, from_named,
};
use super::GpuError;
use super::device::Gpu;
use super::dispatch::{Bound, Cover, How, TileTable, dispatch};
use super::pipeline::{Bind, KernelFile, Pipeline, nearest_sampler, uniform_set};
use super::resource::OwnedRid;
use crate::frozen::ADDON_FOLDER;

/// A kernel of the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kernel {
    /// Copy with an integer offset.
    Shift,
    /// Gather splat of line segments.
    Inject,
    /// Damped wave step.
    Ripples,
    /// Semi-Lagrangian advection of the velocity or of a scalar layer.
    Advect,
    /// The clamped `MacCormack` correction of the velocity's advection.
    Maccormack,
    /// Divergence of the staggered velocity.
    Divergence,
    /// One half sweep of red-black over-relaxation.
    PressureRb,
    /// The separable filter pressure step, in three passes.
    PressureFilter,
    /// Projection: the velocity minus the pressure gradient.
    Project,
    /// Outflow of a virtual-pipe shallow-water step.
    FloodFlux,
    /// Depth update of a virtual-pipe shallow-water step.
    FloodDepth,
    /// Thin-film spreading.
    Film,
    /// Fade by a factor and a fixed amount.
    Fade,
    /// The cell mask the pressure passes read, made from the walls.
    Mask,
}

impl Kernel {
    /// Every kernel.
    pub const ALL: [Self; 14] = [
        Self::Shift,
        Self::Inject,
        Self::Ripples,
        Self::Advect,
        Self::Maccormack,
        Self::Divergence,
        Self::PressureRb,
        Self::PressureFilter,
        Self::Project,
        Self::FloodFlux,
        Self::FloodDepth,
        Self::Film,
        Self::Fade,
        Self::Mask,
    ];

    /// The kernel's file name without its extension.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shift => "shift",
            Self::Inject => "inject",
            Self::Ripples => "ripples",
            Self::Advect => "advect",
            Self::Maccormack => "maccormack",
            Self::Divergence => "divergence",
            Self::PressureRb => "pressure_rb",
            Self::PressureFilter => "pressure_filter",
            Self::Project => "project",
            Self::FloodFlux => "flood_flux",
            Self::FloodDepth => "flood_depth",
            Self::Film => "film",
            Self::Fade => "fade",
            Self::Mask => "mask",
        }
    }

    /// The kernel with this file name.
    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kernel| kernel.name() == name)
    }

    /// The kernel's resource path.
    pub fn path(self) -> String {
        format!("res://{ADDON_FOLDER}/shaders/compute/{}.glsl", self.name())
    }

    /// The kernel's push constants from named numbers (tests and tools). Empty for a kernel
    /// without parameters.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn push_from_named(self, named: &[(String, f64)]) -> Result<Vec<u8>, GpuError> {
        Ok(match self {
            Self::Shift | Self::Inject => from_named::<ShiftParams>(named)?.bytes().to_vec(),
            Self::Ripples => from_named::<RipplesParams>(named)?.bytes().to_vec(),
            Self::Advect | Self::Maccormack => from_named::<AdvectParams>(named)?.bytes().to_vec(),
            Self::PressureRb => from_named::<RelaxParams>(named)?.bytes().to_vec(),
            Self::PressureFilter => from_named::<FilterParams>(named)?.bytes().to_vec(),
            Self::FloodFlux => from_named::<FloodParams>(named)?.bytes().to_vec(),
            Self::Film => from_named::<FilmParams>(named)?.bytes().to_vec(),
            Self::Fade => from_named::<FadeParams>(named)?.bytes().to_vec(),
            Self::Divergence | Self::Project | Self::FloodDepth | Self::Mask => {
                if let Some((name, _)) = named.first() {
                    return Err(GpuError::new(format!(
                        "{} takes no parameter, got \"{name}\"",
                        self.name()
                    )));
                }
                Vec::new()
            }
        })
    }
}

/// What a binding after the tile table is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// A texture the kernel reads.
    Sampled,
    /// A texture the kernel writes, or reads and writes in place.
    Image,
    /// A storage buffer.
    Storage,
}

/// One version of a kernel: a pipeline of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelSpec {
    /// The kernel.
    pub kernel: Kernel,
    /// The version name in the kernel's `#[versions]` block; empty for a kernel without one.
    pub version: &'static str,
    /// Bindings 1 and up.
    pub slots: &'static [Slot],
    /// Which cells the kernel visits.
    pub cover: Cover,
}

const fn spec(kernel: Kernel, version: &'static str, slots: &'static [Slot]) -> KernelSpec {
    KernelSpec {
        kernel,
        version,
        slots,
        cover: Cover::Full,
    }
}

const S: Slot = Slot::Sampled;
const I: Slot = Slot::Image;
/// The segment buffer of a pass that gathers the step's disturbers.
const G: Slot = Slot::Storage;

/// Every pipeline of the library.
pub const SPECS: [KernelSpec; 36] = [
    spec(Kernel::Shift, "r_half", &[S, I]),
    spec(Kernel::Shift, "r_full", &[S, I]),
    spec(Kernel::Shift, "rg_half", &[S, I]),
    spec(Kernel::Shift, "rg_full", &[S, I]),
    spec(Kernel::Shift, "rgba_half", &[S, I]),
    spec(Kernel::Shift, "rgba_full", &[S, I]),
    spec(Kernel::Shift, "rgba8", &[S, I]),
    spec(Kernel::Inject, "ripples_half", &[G, S, I]),
    spec(Kernel::Inject, "ripples_full", &[G, S, I]),
    spec(Kernel::Inject, "velocity_half", &[G, S, I]),
    spec(Kernel::Inject, "velocity_full", &[G, S, I]),
    spec(Kernel::Inject, "scalar", &[G, S, I]),
    spec(Kernel::Ripples, "half", &[G, S, S, I]),
    spec(Kernel::Ripples, "full", &[G, S, S, I]),
    spec(Kernel::Advect, "velocity_half", &[G, S, S, S, S, I]),
    spec(Kernel::Advect, "velocity_full", &[G, S, S, S, S, I]),
    spec(Kernel::Advect, "scalar_rgba8", &[G, S, S, S, I]),
    spec(Kernel::Advect, "scalar_rg_half", &[G, S, S, S, I]),
    spec(Kernel::Advect, "scalar_rg_full", &[G, S, S, S, I]),
    spec(Kernel::Maccormack, "half", &[G, S, S, S, S, S, I]),
    spec(Kernel::Maccormack, "full", &[G, S, S, S, S, S, I]),
    spec(Kernel::Divergence, "", &[S, S, I]),
    // Red-black: each half sweep visits only its own colour.
    KernelSpec {
        cover: Cover::Checker,
        ..spec(Kernel::PressureRb, "", &[S, S, I])
    },
    spec(Kernel::PressureFilter, "residual", &[S, S, S, I]),
    spec(Kernel::PressureFilter, "filter_x", &[S, S, S, I]),
    spec(Kernel::PressureFilter, "filter_y", &[S, S, S, I]),
    spec(Kernel::Project, "half", &[S, S, S, I]),
    spec(Kernel::Project, "full", &[S, S, S, I]),
    spec(Kernel::FloodFlux, "", &[S, S, S, S, I]),
    spec(Kernel::FloodDepth, "", &[S, S, I]),
    spec(Kernel::Film, "half", &[S, S, S, I]),
    spec(Kernel::Film, "full", &[S, S, S, I]),
    spec(Kernel::Fade, "rgba8", &[S, I]),
    spec(Kernel::Fade, "rg_half", &[S, I]),
    spec(Kernel::Fade, "rg_full", &[S, I]),
    spec(Kernel::Mask, "", &[S, I]),
];

/// `"half"` for a half-float format and `"full"` for anything else: the version of a kernel that
/// writes a layer in `format`.
pub fn precision(format: DataFormat) -> &'static str {
    if format == DataFormat::R16_SFLOAT
        || format == DataFormat::R16G16_SFLOAT
        || format == DataFormat::R16G16B16A16_SFLOAT
    {
        "half"
    } else {
        "full"
    }
}

/// The SPIR-V of every pipeline, in the order of [`SPECS`]. Plain bytes: read on the main thread,
/// used on the render thread.
#[derive(Clone, Debug)]
pub struct KernelSources(Vec<Result<Vec<u8>, GpuError>>);

impl KernelSources {
    /// Reads every kernel's SPIR-V from its imported resource, each file once. Main thread.
    pub fn load() -> Self {
        let files: Vec<(Kernel, Result<KernelFile, GpuError>)> = Kernel::ALL
            .into_iter()
            .map(|kernel| (kernel, KernelFile::load(&kernel.path())))
            .collect();
        Self(
            SPECS
                .iter()
                .map(|spec| {
                    let file = files.iter().find(|(kernel, _)| *kernel == spec.kernel);
                    match file {
                        Some((_, Ok(file))) => file.spirv(spec.version),
                        Some((_, Err(error))) => Err(error.clone()),
                        None => Err(GpuError::new("no such kernel")),
                    }
                })
                .collect(),
        )
    }
}

/// A kernel version bound to its textures and buffers: everything a pass needs but its push
/// constants. Make it once with [`KernelLibrary::prepare`] and keep it; running it looks nothing
/// up. Drop it before the textures it binds and before the library.
#[derive(Debug)]
pub struct Prepared {
    spec: usize,
    set: OwnedRid,
}

impl Prepared {
    /// The pass's place in [`SPECS`].
    pub fn spec(&self) -> usize {
        self.spec
    }

    /// `kernel/version`, for the debug list.
    pub fn label(&self) -> String {
        spec_label(self.spec)
    }
}

/// `kernel/version` of an entry of [`SPECS`].
pub fn spec_label(spec: usize) -> String {
    SPECS.get(spec).map_or_else(String::new, |spec| {
        format!("{}/{}", spec.kernel.name(), spec.version)
    })
}

/// The built pipelines of one device.
#[derive(Debug)]
pub struct KernelLibrary {
    // Freed in this order (gpu::resource). Uniform sets made from the library go first.
    pipelines: Vec<Option<Pipeline>>,
    sampler: OwnedRid,
    failures: Vec<String>,
}

impl KernelLibrary {
    /// Builds every pipeline. A kernel that fails is left out and listed in [`failures`]; the
    /// module that needs it turns off (spec §13).
    ///
    /// [`failures`]: Self::failures
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn build(gpu: &mut Gpu, sources: &KernelSources) -> Result<Self, GpuError> {
        let sampler = nearest_sampler(gpu)?;
        let mut pipelines = Vec::with_capacity(SPECS.len());
        let mut failures = Vec::new();
        for (spec, source) in SPECS.iter().zip(&sources.0) {
            let name = format!("{}/{}", spec.kernel.name(), spec.version);
            let built = source
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|bytes| Pipeline::build(gpu, bytes, &name));
            match built {
                Ok(pipeline) => pipelines.push(Some(pipeline)),
                Err(error) => {
                    failures.push(format!("{name}: {error}"));
                    pipelines.push(None);
                }
            }
        }
        Ok(Self {
            pipelines,
            sampler,
            failures,
        })
    }

    /// The kernels that did not build, each with its reason.
    pub fn failures(&self) -> &[String] {
        &self.failures
    }

    fn find(&self, kernel: Kernel, version: &str) -> Result<(usize, &Pipeline), GpuError> {
        let index = SPECS
            .iter()
            .position(|spec| spec.kernel == kernel && spec.version == version)
            .ok_or_else(|| {
                GpuError::new(format!("{} has no version \"{version}\"", kernel.name()))
            })?;
        let pipeline = self
            .pipelines
            .get(index)
            .and_then(Option::as_ref)
            .ok_or_else(|| GpuError::new(format!("{}/{version} did not build", kernel.name())))?;
        Ok((index, pipeline))
    }

    /// Whether a version built.
    pub fn has(&self, kernel: Kernel, version: &str) -> bool {
        self.find(kernel, version).is_ok()
    }

    /// Binds a kernel version to its textures and buffers: the tile table at binding 0, then
    /// `rids` in the order of the version's slots.
    ///
    /// # Errors
    /// Returns a [`GpuError`] for a version that does not exist or did not build, a wrong number
    /// of bindings, or a uniform set the device refuses.
    pub fn prepare(
        &self,
        gpu: &mut Gpu,
        kernel: Kernel,
        version: &str,
        table: &TileTable,
        rids: &[Rid],
    ) -> Result<Prepared, GpuError> {
        let (index, pipeline) = self.find(kernel, version)?;
        let spec = &SPECS[index];
        if rids.len() != spec.slots.len() {
            return Err(GpuError::new(format!(
                "{}/{version} takes {} bindings after the tile table, got {}",
                kernel.name(),
                spec.slots.len(),
                rids.len()
            )));
        }
        let mut binds = vec![Bind::Storage(table.rid())];
        binds.extend(spec.slots.iter().zip(rids).map(|(slot, rid)| match slot {
            Slot::Sampled => Bind::Sampled(*rid),
            Slot::Image => Bind::Image(*rid),
            Slot::Storage => Bind::Storage(*rid),
        }));
        let set = uniform_set(gpu, pipeline, self.sampler.rid(), &binds)?;
        Ok(Prepared { spec: index, set })
    }

    /// Runs one prepared pass over every tile of `table`, with these push constants.
    pub fn run(
        &self,
        gpu: &mut Gpu,
        prepared: &Prepared,
        push: &[u8],
        table: &TileTable,
        how: How,
    ) {
        // The pipeline is the library's own; a prepared pass names it by its place in `SPECS`.
        let (Some(spec), Some(Some(pipeline))) =
            (SPECS.get(prepared.spec), self.pipelines.get(prepared.spec))
        else {
            return;
        };
        let bound = Bound {
            pipeline: pipeline.rid(),
            set: prepared.set.rid(),
            push,
            cover: spec.cover,
        };
        dispatch(gpu, &bound, table, how);
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, SPECS};

    #[test]
    fn every_kernel_has_a_pipeline_and_names_round_trip() {
        for kernel in Kernel::ALL {
            assert!(SPECS.iter().any(|spec| spec.kernel == kernel));
            assert_eq!(Kernel::by_name(kernel.name()), Some(kernel));
        }
    }

    #[test]
    fn kernels_without_parameters_refuse_one() {
        assert_eq!(Kernel::Divergence.push_from_named(&[]), Ok(Vec::new()));
        assert!(
            Kernel::Divergence
                .push_from_named(&[("x".to_owned(), 1.0)])
                .is_err()
        );
    }
}

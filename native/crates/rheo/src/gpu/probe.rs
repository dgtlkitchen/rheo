//! The format probe (spec §5.3, §13): at start-up every layer's format is checked on the device.
//! A missing half-float format is swapped for its 32-bit twin. A module whose 32-bit format is
//! missing too stays off, and the log says so.

use godot::classes::rendering_device::{DataFormat, SamplerFilter};

use super::device::Gpu;
use super::texture::{Role, format_name};

/// A module that the probe can turn off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Module {
    /// The follow window and the container atlas: ripples, velocity, pressure, dye.
    Field,
    /// Flood patches.
    Flood,
    /// Gas containers.
    Gas,
    /// The thick-liquid pool.
    Film,
    /// View slots: the view-state texture.
    Views,
}

impl Module {
    /// The module's name in logs and reports.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Field => "field",
            Self::Flood => "flood",
            Self::Gas => "gas",
            Self::Film => "film",
            Self::Views => "views",
        }
    }
}

/// A layer of spec §5.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    /// Height and previous height.
    Ripples,
    /// The staggered velocity.
    Velocity,
    /// Pressure, relaxed in place.
    Pressure,
    /// Divergence.
    Divergence,
    /// Foam, dye and blood paint.
    Scalars,
    /// Flood depth, updated in place.
    FloodDepth,
    /// Flood outflow to four neighbours.
    FloodFlux,
    /// Gas density and temperature.
    GasState,
    /// The thick liquid's height.
    Film,
    /// One row of per-view values per slot.
    ViewState,
    /// The cell mask every kernel reads.
    Mask,
    /// The walls the mask is made from; only sampled.
    Walls,
    /// The ground height; only sampled.
    Ground,
}

/// What a layer needs.
#[derive(Clone, Copy, Debug)]
struct Need {
    layer: Layer,
    module: Module,
    format: DataFormat,
    /// Whether readers sample the layer with linear filtering.
    filtered: bool,
    /// Whether kernels write the layer; the view state is only updated from the CPU.
    role: Role,
}

const fn need(layer: Layer, module: Module, format: DataFormat, filtered: bool) -> Need {
    Need {
        layer,
        module,
        format,
        filtered,
        role: Role::Layer,
    }
}

/// The formats of spec §5.3.
const NEEDS: [Need; 13] = [
    need(
        Layer::Ripples,
        Module::Field,
        DataFormat::R16G16_SFLOAT,
        true,
    ),
    need(
        Layer::Velocity,
        Module::Field,
        DataFormat::R16G16_SFLOAT,
        true,
    ),
    need(
        Layer::Pressure,
        Module::Field,
        DataFormat::R32_SFLOAT,
        false,
    ),
    need(
        Layer::Divergence,
        Module::Field,
        DataFormat::R32_SFLOAT,
        false,
    ),
    need(
        Layer::Scalars,
        Module::Field,
        DataFormat::R8G8B8A8_UNORM,
        true,
    ),
    need(
        Layer::FloodDepth,
        Module::Flood,
        DataFormat::R32_SFLOAT,
        true,
    ),
    need(
        Layer::FloodFlux,
        Module::Flood,
        DataFormat::R32G32B32A32_SFLOAT,
        false,
    ),
    need(
        Layer::GasState,
        Module::Gas,
        DataFormat::R16G16_SFLOAT,
        true,
    ),
    need(Layer::Film, Module::Film, DataFormat::R16_SFLOAT, true),
    Need {
        role: Role::Input,
        ..need(
            Layer::ViewState,
            Module::Views,
            DataFormat::R32G32B32A32_SFLOAT,
            false,
        )
    },
    need(Layer::Mask, Module::Field, DataFormat::R32_UINT, false),
    Need {
        role: Role::Input,
        ..need(Layer::Walls, Module::Field, DataFormat::R8_UNORM, false)
    },
    Need {
        role: Role::Input,
        ..need(Layer::Ground, Module::Field, DataFormat::R32_SFLOAT, false)
    },
];

/// The 32-bit twin of a half-float format.
pub fn twin(format: DataFormat) -> Option<DataFormat> {
    if format == DataFormat::R16_SFLOAT {
        Some(DataFormat::R32_SFLOAT)
    } else if format == DataFormat::R16G16_SFLOAT {
        Some(DataFormat::R32G32_SFLOAT)
    } else if format == DataFormat::R16G16B16A16_SFLOAT {
        Some(DataFormat::R32G32B32A32_SFLOAT)
    } else {
        None
    }
}

/// What a device can do with one format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Support {
    /// Usable in the layer's role: as a sampled storage image that can be updated and copied, or
    /// for an input without the storage part.
    pub storage: bool,
    /// Can be sampled with linear filtering.
    pub linear: bool,
}

/// What the probe decided for one layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerFormat {
    /// The layer.
    pub layer: Layer,
    /// The module that owns it.
    pub module: Module,
    /// The format to use, or `None` when neither the planned format nor its twin works.
    pub format: Option<DataFormat>,
    /// Whether the 32-bit twin replaced the planned half-float format.
    pub swapped: bool,
    /// Whether readers can sample it with linear filtering.
    pub linear: bool,
}

/// The probe's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formats {
    /// One entry per layer of spec §5.3.
    pub layers: Vec<LayerFormat>,
}

impl Formats {
    /// Decides every layer's format from what the device supports.
    pub fn decide(support: impl Fn(DataFormat, Role) -> Support) -> Self {
        let layers = NEEDS
            .iter()
            .map(|need| {
                let planned = support(need.format, need.role);
                let other = twin(need.format).map(|format| (format, support(format, need.role)));
                // The planned format wins unless it is missing, or it cannot be filtered for
                // readers and its twin can.
                let (format, swapped, linear) = match other {
                    _ if planned.storage && (planned.linear || !need.filtered) => {
                        (Some(need.format), false, planned.linear)
                    }
                    Some((twin, twin_support))
                        if twin_support.storage && (twin_support.linear || !planned.storage) =>
                    {
                        (Some(twin), true, twin_support.linear)
                    }
                    _ if planned.storage => (Some(need.format), false, false),
                    _ => (None, false, false),
                };
                LayerFormat {
                    layer: need.layer,
                    module: need.module,
                    format,
                    swapped,
                    linear,
                }
            })
            .collect();
        Self { layers }
    }

    /// The format of a layer, or `None` when its module is off.
    pub fn of(&self, layer: Layer) -> Option<DataFormat> {
        self.layers
            .iter()
            .find(|entry| entry.layer == layer)
            .and_then(|entry| entry.format)
    }

    /// Whether every layer of a module has a format.
    pub fn module_on(&self, module: Module) -> bool {
        self.layers
            .iter()
            .filter(|entry| entry.module == module)
            .all(|entry| entry.format.is_some())
    }

    /// One line per layer, and one per module that is off, for the log and the debug panel.
    pub fn report(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .layers
            .iter()
            .map(|entry| {
                let format = entry.format.map_or("missing", format_name);
                let swapped = if entry.swapped { ", 32-bit twin" } else { "" };
                let filter = if entry.linear {
                    "linear"
                } else {
                    "nearest only"
                };
                format!(
                    "{:?} ({}): {format}{swapped}, {filter}",
                    entry.layer,
                    entry.module.name()
                )
            })
            .collect();
        for module in [
            Module::Field,
            Module::Flood,
            Module::Gas,
            Module::Film,
            Module::Views,
        ] {
            if !self.module_on(module) {
                lines.push(format!(
                    "module {} is off: a format it needs is missing on this device",
                    module.name()
                ));
            }
        }
        lines
    }
}

/// What the device supports, with `forced_off` treated as unsupported (a debug hook that shows
/// the fallbacks of spec §13 on a device that supports everything).
pub fn probe(gpu: &mut Gpu, forced_off: &[DataFormat]) -> Formats {
    let rd = gpu.rd();
    Formats::decide(|format, role| {
        if forced_off.contains(&format) {
            return Support {
                storage: false,
                linear: false,
            };
        }
        Support {
            storage: rd.texture_is_format_supported_for_usage(format, role.usage()),
            linear: rd.sampler_is_format_supported_for_filter(format, SamplerFilter::LINEAR),
        }
    })
}

#[cfg(test)]
mod tests {
    use godot::classes::rendering_device::DataFormat;

    use super::{Formats, Layer, Module, Support};

    const ALL: Support = Support {
        storage: true,
        linear: true,
    };
    const NONE: Support = Support {
        storage: false,
        linear: false,
    };

    #[test]
    fn a_device_with_every_format_keeps_the_plan() {
        let formats = Formats::decide(|_, _| ALL);
        assert_eq!(formats.of(Layer::Ripples), Some(DataFormat::R16G16_SFLOAT));
        assert_eq!(formats.of(Layer::Pressure), Some(DataFormat::R32_SFLOAT));
        assert!(formats.layers.iter().all(|l| !l.swapped && l.linear));
        assert!(formats.module_on(Module::Field));
    }

    #[test]
    fn a_missing_half_format_becomes_its_twin() {
        let formats = Formats::decide(|f, _| {
            if f == DataFormat::R16G16_SFLOAT {
                NONE
            } else {
                ALL
            }
        });
        assert_eq!(formats.of(Layer::Ripples), Some(DataFormat::R32G32_SFLOAT));
        assert_eq!(formats.of(Layer::GasState), Some(DataFormat::R32G32_SFLOAT));
        assert_eq!(formats.of(Layer::Film), Some(DataFormat::R16_SFLOAT));
        assert!(formats.module_on(Module::Field) && formats.module_on(Module::Gas));
    }

    #[test]
    fn a_missing_32_bit_format_turns_its_module_off() {
        let formats = Formats::decide(|f, _| {
            if f == DataFormat::R32_SFLOAT {
                NONE
            } else {
                ALL
            }
        });
        assert_eq!(formats.of(Layer::Pressure), None);
        assert!(!formats.module_on(Module::Field));
        assert!(!formats.module_on(Module::Flood));
        assert!(formats.module_on(Module::Gas));
        assert!(
            formats
                .report()
                .iter()
                .any(|l| l.contains("module field is off"))
        );
    }

    #[test]
    fn a_half_format_that_cannot_filter_prefers_a_twin_that_can() {
        let formats = Formats::decide(|f, _| {
            if f == DataFormat::R16G16_SFLOAT {
                Support {
                    storage: true,
                    linear: false,
                }
            } else {
                ALL
            }
        });
        let ripples = formats.layers.iter().find(|l| l.layer == Layer::Ripples);
        assert!(ripples.is_some_and(|l| l.swapped && l.linear));
        // Neither filters: the half format stays, and readers sample with nearest.
        let formats = Formats::decide(|f, _| Support {
            storage: true,
            linear: f != DataFormat::R16G16_SFLOAT && f != DataFormat::R32G32_SFLOAT,
        });
        let ripples = formats.layers.iter().find(|l| l.layer == Layer::Ripples);
        assert!(ripples.is_some_and(|l| !l.swapped && !l.linear && l.format.is_some()));
    }
}

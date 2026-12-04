//! The local-device mode of the kernel library (TQI-005): the same kernels, pipelines and
//! dispatch code as the frame driver, on a device of their own, with readback. Bakes and kernel
//! tests use it. Nothing made here can be drawn (E7).
//!
//! `RheoGpuLocal` is its Godot class. `rheo_itest` reaches Rheo through the class API only, so
//! the kernel tests of WT-079's bench run Rheo's real kernel code through it.

use std::collections::BTreeMap;

use godot::builtin::{
    GString, PackedByteArray, PackedFloat32Array, PackedInt32Array, PackedStringArray, Rid,
    VarDictionary, Variant, VariantType,
};
use godot::obj::Gd;
use godot::prelude::{GodotClass, godot_api};

use super::GpuError;
use super::buffer::Buffer;
use super::device::Gpu;
use super::dispatch::{Edge, How, Tile, TileTable};
use super::kernels::filter_fit;
use super::kernels::{Kernel, KernelLibrary, KernelSources, Prepared, SPECS};
use super::texture::{Texture, TextureDesc, format_by_name};

/// Most tiles a local run can address.
const LOCAL_TILES: usize = 16;

/// Passes recorded before the device is made to run them, so a long run does not pile up.
const FLUSH_EVERY: u32 = 256;

/// Named textures and buffers on a local device, and the kernel library built there.
pub struct LocalRunner {
    // Dropped in this order: sets, then what they bind, then the pipelines, then the device.
    sets: BTreeMap<String, Prepared>,
    textures: BTreeMap<String, Texture>,
    buffers: BTreeMap<String, Buffer>,
    table: TileTable,
    how: How,
    library: KernelLibrary,
    pending: u32,
    gpu: Gpu,
}

impl LocalRunner {
    /// Makes a local device and builds every kernel on it. Main thread.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn new() -> Result<Self, GpuError> {
        let mut gpu = Gpu::local().ok_or_else(|| {
            GpuError::new("no local rendering device (headless, or the Compatibility renderer)")
        })?;
        let library = KernelLibrary::build(&mut gpu, &KernelSources::load())?;
        let table = TileTable::new(&mut gpu, LOCAL_TILES, &[], "local:tiles")?;
        Ok(Self {
            sets: BTreeMap::new(),
            textures: BTreeMap::new(),
            buffers: BTreeMap::new(),
            table,
            how: How::Direct,
            library,
            pending: 0,
            gpu,
        })
    }

    /// The kernels that did not build on this device.
    pub fn failures(&self) -> &[String] {
        self.library.failures()
    }

    /// Makes or replaces the texture `name` and fills it with `data` (empty leaves it at 0).
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn set_texture(
        &mut self,
        name: &str,
        format: &str,
        width: u32,
        height: u32,
        data: &[u8],
    ) -> Result<(), GpuError> {
        let format = format_by_name(format)
            .ok_or_else(|| GpuError::new(format!("unknown texture format \"{format}\"")))?;
        let desc = TextureDesc::plain(format, width, height);
        let reuse = self.textures.get(name).is_some_and(|t| t.desc() == desc);
        if !reuse {
            // Sets that bind the old texture die with it.
            self.sets.clear();
            self.textures.remove(name);
            let texture = Texture::new(&mut self.gpu, desc, "local:texture")?;
            self.textures.insert(name.to_owned(), texture);
        }
        let texture = &self.textures[name];
        if data.is_empty() {
            texture.clear(&mut self.gpu);
            Ok(())
        } else {
            texture.write(&mut self.gpu, 0, data)
        }
    }

    /// Makes or replaces the storage buffer `name`.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn set_buffer(&mut self, name: &str, data: &[u8]) -> Result<(), GpuError> {
        self.sets.clear();
        self.buffers.remove(name);
        let buffer = Buffer::storage(&mut self.gpu, data, false, "local:buffer")?;
        self.buffers.insert(name.to_owned(), buffer);
        Ok(())
    }

    /// Sets the tiles every following pass runs over, and how it is dispatched.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn set_tiles(&mut self, tiles: &[Tile], how: How) -> Result<(), GpuError> {
        self.how = how;
        self.table.set(&mut self.gpu, tiles)
    }

    fn rid_of(&self, name: &str) -> Result<Rid, GpuError> {
        self.textures
            .get(name)
            .map(Texture::rid)
            .or_else(|| self.buffers.get(name).map(Buffer::rid))
            .ok_or_else(|| GpuError::new(format!("no texture or buffer named \"{name}\"")))
    }

    /// Runs one pass. `bindings` names the textures and buffers of bindings 1 and up.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn run(
        &mut self,
        kernel: Kernel,
        version: &str,
        bindings: &[String],
        push: &[u8],
    ) -> Result<(), GpuError> {
        let key = format!("{}/{version}/{}", kernel.name(), bindings.join(","));
        if !self.sets.contains_key(&key) {
            let rids = bindings
                .iter()
                .map(|name| self.rid_of(name))
                .collect::<Result<Vec<_>, _>>()?;
            let prepared =
                self.library
                    .prepare(&mut self.gpu, kernel, version, &self.table, &rids)?;
            self.sets.insert(key.clone(), prepared);
        }
        self.library
            .run(&mut self.gpu, &self.sets[&key], push, &self.table, self.how);
        self.pending += 1;
        if self.pending >= FLUSH_EVERY {
            self.flush();
        }
        Ok(())
    }

    /// Makes the device run what was recorded and waits for it.
    pub fn flush(&mut self) {
        self.gpu.flush();
        self.pending = 0;
    }

    /// Reads the texture `name` back.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn read_texture(&mut self, name: &str) -> Result<Vec<u8>, GpuError> {
        self.pending = 0;
        let texture = self
            .textures
            .get(name)
            .ok_or_else(|| GpuError::new(format!("no texture named \"{name}\"")))?;
        Ok(texture.read(&mut self.gpu, 0))
    }
}

/// The kernel library on a local rendering device: for bakes, tools and the kernel tests.
///
/// ```gdscript
/// var gpu := RheoGpuLocal.create()
/// gpu.set_tiles(PackedInt32Array([0, 0, 64, 64, 0]), false)
/// gpu.set_texture("in", "rg32f", 64, 64, bytes)
/// gpu.set_texture("out", "rg32f", 64, 64, PackedByteArray())
/// gpu.set_texture("walls", "r8", 64, 64, PackedByteArray())
/// gpu.set_texture("mask", "r32ui", 64, 64, PackedByteArray())
/// gpu.run("mask", "", ["walls", "mask"], {})
/// gpu.set_buffer("segments", PackedByteArray([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))
/// if not gpu.run("ripples", "full", ["segments", "in", "mask", "out"],
///         {"shift_x": 0, "shift_y": 0, "courant2": 0.2, "damping": 0.99, "sponge": 0}):
///     push_error(gpu.last_error())
/// var result := gpu.read_texture("out")
/// ```
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct RheoGpuLocal {
    runner: LocalRunner,
    last_error: GString,
}

#[godot_api]
impl RheoGpuLocal {
    /// Makes a local device and builds every kernel on it. Returns `null`, with an error in the
    /// log, when there is no rendering device (a headless run).
    #[func]
    fn create() -> Option<Gd<Self>> {
        match LocalRunner::new() {
            Ok(runner) => Some(Gd::from_object(Self {
                runner,
                last_error: GString::new(),
            })),
            Err(error) => {
                godot::global::godot_error!("Rheo: {error}");
                None
            }
        }
    }

    /// The kernels that did not build on this device, each as `name/version: reason`.
    #[func]
    fn failures(&self) -> PackedStringArray {
        self.runner.failures().iter().map(GString::from).collect()
    }

    /// Every pipeline of the library, as `name/version`.
    #[func]
    fn kernel_names() -> PackedStringArray {
        SPECS
            .iter()
            .map(|spec| GString::from(&format!("{}/{}", spec.kernel.name(), spec.version)))
            .collect()
    }

    /// What the last failed call reported.
    #[func]
    fn last_error(&self) -> GString {
        self.last_error.clone()
    }

    /// Makes or replaces a texture. `format` is one of `r16f`, `rg16f`, `rgba16f`, `r32f`,
    /// `rg32f`, `rgba32f`, `rgba8`, `r8`, `r32ui`. Empty `data` leaves it at 0.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn set_texture(
        &mut self,
        name: GString,
        format: GString,
        width: i32,
        height: i32,
        data: PackedByteArray,
    ) -> bool {
        let size = (u32::try_from(width), u32::try_from(height));
        let (Ok(width), Ok(height)) = size else {
            return self.report(Err(GpuError::new("a texture size is negative")));
        };
        let result = self.runner.set_texture(
            &name.to_string(),
            &format.to_string(),
            width,
            height,
            data.as_slice(),
        );
        self.report(result)
    }

    /// Makes or replaces a storage buffer.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn set_buffer(&mut self, name: GString, data: PackedByteArray) -> bool {
        let result = self.runner.set_buffer(&name.to_string(), data.as_slice());
        self.report(result)
    }

    /// Sets the tiles the following passes run over: five integers per tile (origin x and y, size
    /// x and y, edge: 0 open, 1 closed). With `indirect`, passes read their group counts from
    /// the tile table on the device.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn set_tiles(&mut self, tiles: PackedInt32Array, indirect: bool) -> bool {
        let tiles: Vec<Tile> = tiles
            .as_slice()
            .as_chunks::<5>()
            .0
            .iter()
            .map(|t| {
                let edge = if t[4] == 0 { Edge::Open } else { Edge::Closed };
                Tile::new([t[0], t[1]], [t[2], t[3]], edge)
            })
            .collect();
        let how = if indirect { How::Indirect } else { How::Direct };
        let result = self.runner.set_tiles(&tiles, how);
        self.report(result)
    }

    /// Runs one pass of `kernel` (its file name) in `version`. `bindings` names the textures and
    /// buffers of bindings 1 and up; `params` holds the kernel's parameters by name.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn run(
        &mut self,
        kernel: GString,
        version: GString,
        bindings: PackedStringArray,
        params: VarDictionary,
    ) -> bool {
        let result = self.run_pass(
            &kernel.to_string(),
            &version.to_string(),
            &bindings,
            &params,
        );
        self.report(result)
    }

    /// Reads a texture back, as little-endian texels row by row. Empty on failure.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn read_texture(&mut self, name: GString) -> PackedByteArray {
        match self.runner.read_texture(&name.to_string()) {
            Ok(bytes) => PackedByteArray::from(bytes.as_slice()),
            Err(error) => {
                self.report(Err(error));
                PackedByteArray::new()
            }
        }
    }

    /// Our fit of the pressure filter: eight taps (the centre first) for `radius` taps per side
    /// from `sweeps` relaxation sweeps, then the largest share of a residual one step removes.
    #[func]
    fn fit_filter(radius: i32, sweeps: i32) -> PackedFloat32Array {
        let fitted = filter_fit::fit(
            usize::try_from(radius).unwrap_or(1),
            usize::try_from(sweeps).unwrap_or(1),
        );
        let mut out: Vec<f32> = fitted.taps.to_vec();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a gain of at most 1 is reported as the nearest f32"
        )]
        out.push(fitted.peak_gain as f32);
        PackedFloat32Array::from(out.as_slice())
    }
}

impl RheoGpuLocal {
    fn run_pass(
        &mut self,
        kernel: &str,
        version: &str,
        bindings: &PackedStringArray,
        params: &VarDictionary,
    ) -> Result<(), GpuError> {
        let kernel = Kernel::by_name(kernel)
            .ok_or_else(|| GpuError::new(format!("unknown kernel \"{kernel}\"")))?;
        let mut named = Vec::new();
        for (key, value) in params.iter_shared() {
            let number = number_of(&value)
                .ok_or_else(|| GpuError::new(format!("kernel parameter {key} is not a number")))?;
            named.push((key.to_string(), number));
        }
        let push = kernel.push_from_named(&named)?;
        let bindings: Vec<String> = bindings.as_slice().iter().map(GString::to_string).collect();
        self.runner.run(kernel, version, &bindings, &push)
    }

    fn report(&mut self, result: Result<(), GpuError>) -> bool {
        match result {
            Ok(()) => true,
            Err(error) => {
                self.last_error = GString::from(&error.to_string());
                false
            }
        }
    }
}

/// An `int` or `float` variant as a number.
fn number_of(value: &Variant) -> Option<f64> {
    match value.get_type() {
        VariantType::INT => value.try_to::<i64>().ok().map(|v| {
            #[expect(
                clippy::cast_precision_loss,
                reason = "kernel parameters are small integers, exact in f64"
            )]
            let number = v as f64;
            number
        }),
        VariantType::FLOAT => value.try_to::<f64>().ok(),
        _ => None,
    }
}

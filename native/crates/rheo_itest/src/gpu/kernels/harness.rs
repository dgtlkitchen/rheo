//! How the kernel tests reach Rheo's kernel library: the `RheoGpuLocal` class, through Godot's
//! class API (`rheo_itest` never links `rheo`). Also the texel formats and the comparison.

use std::sync::atomic::{AtomicBool, Ordering};

use godot::builtin::{
    GString, PackedByteArray, PackedInt32Array, PackedStringArray, StringName, VarDictionary,
    Variant,
};
use godot::classes::{ClassDb, RefCounted};
use godot::meta::ToGodot;
use godot::obj::{Gd, Singleton};

use super::grid::{Grid, Tile};
use crate::gpu::report::TestResult;

/// A texel format of the kernel library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// One half float.
    R16f,
    /// Two half floats.
    Rg16f,
    /// Four half floats.
    Rgba16f,
    /// One float.
    R32f,
    /// Two floats.
    Rg32f,
    /// Four floats.
    Rgba32f,
    /// Four bytes, 0 to 1.
    Rgba8,
    /// One byte, 0 to 1.
    R8,
}

impl Format {
    /// The name `RheoGpuLocal.set_texture` takes.
    pub fn name(self) -> &'static str {
        match self {
            Self::R16f => "r16f",
            Self::Rg16f => "rg16f",
            Self::Rgba16f => "rgba16f",
            Self::R32f => "r32f",
            Self::Rg32f => "rg32f",
            Self::Rgba32f => "rgba32f",
            Self::Rgba8 => "rgba8",
            Self::R8 => "r8",
        }
    }

    /// Floats per texel.
    pub fn channels(self) -> usize {
        match self {
            Self::R16f | Self::R32f | Self::R8 => 1,
            Self::Rg16f | Self::Rg32f => 2,
            Self::Rgba16f | Self::Rgba32f | Self::Rgba8 => 4,
        }
    }

    /// What a value becomes when it is stored in this format: a reference applies it wherever
    /// the kernel stores.
    pub fn stored(self, value: f32) -> f32 {
        match self {
            Self::R16f | Self::Rg16f | Self::Rgba16f => {
                half_to_f32(f32_to_half(value, device_truncates()))
            }
            Self::R32f | Self::Rg32f | Self::Rgba32f => value,
            Self::Rgba8 | Self::R8 => f32::from(unorm8(value)) / 255.0,
        }
    }

    fn encode(self, grid: &Grid) -> Vec<u8> {
        let mut bytes = Vec::new();
        for value in &grid.data {
            match self {
                Self::R16f | Self::Rg16f | Self::Rgba16f => {
                    bytes.extend(f32_to_half(*value, false).to_le_bytes());
                }
                Self::R32f | Self::Rg32f | Self::Rgba32f => bytes.extend(value.to_le_bytes()),
                Self::Rgba8 | Self::R8 => bytes.push(unorm8(*value)),
            }
        }
        bytes
    }

    fn decode(self, bytes: &[u8]) -> Vec<f32> {
        match self {
            Self::R16f | Self::Rg16f | Self::Rgba16f => bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| half_to_f32(u16::from_le_bytes(*c)))
                .collect(),
            Self::R32f | Self::Rg32f | Self::Rgba32f => bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect(),
            Self::Rgba8 | Self::R8 => bytes.iter().map(|b| f32::from(*b) / 255.0).collect(),
        }
    }
}

/// A value in 0..1 as a byte, rounded to nearest.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0..=255 before the cast"
)]
fn unorm8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}

/// Whether the device under test drops the bits a half float cannot hold (rounds toward zero)
/// when a kernel stores into a half-float image. The M1 does, on Metal and through `MoltenVK`
/// (WT-078). [`Local::create`] measures it, and [`Format::stored`] rounds the same way, so a
/// reference follows the device over many steps.
static DEVICE_TRUNCATES: AtomicBool = AtomicBool::new(false);

/// Whether the device stores half floats by dropping bits.
pub fn device_truncates() -> bool {
    DEVICE_TRUNCATES.load(Ordering::Relaxed)
}

/// An `f32` as IEEE half-float bits: rounded to nearest, ties to even, or with `truncate` toward
/// zero.
pub fn f32_to_half(value: f32, truncate: bool) -> u16 {
    let bits = value.to_bits();
    let sign = u16::try_from((bits >> 16) & 0x8000).unwrap_or(0);
    let exponent = i32::try_from((bits >> 23) & 0xFF).unwrap_or(0);
    let mantissa = bits & 0x007F_FFFF;
    if exponent == 0xFF {
        // Infinity or NaN.
        return sign | 0x7C00 | u16::from(mantissa != 0) << 9;
    }
    let unbiased = exponent - 127;
    if unbiased > 15 {
        return sign | 0x7C00;
    }
    if unbiased >= -14 {
        // A normal half: keep 10 mantissa bits, round on the 13 that drop.
        let mut half = u32::try_from(unbiased + 15).unwrap_or(0) << 10 | mantissa >> 13;
        let dropped = mantissa & 0x1FFF;
        if !truncate && (dropped > 0x1000 || (dropped == 0x1000 && half & 1 == 1)) {
            half += 1;
        }
        return sign | u16::try_from(half).unwrap_or(0x7C00);
    }
    if unbiased < -25 {
        return sign;
    }
    // A subnormal half.
    let full = mantissa | 0x0080_0000;
    let shift = u32::try_from(-unbiased - 14 + 13).unwrap_or(31);
    let mut half = full >> shift;
    let dropped = full & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    if !truncate && (dropped > halfway || (dropped == halfway && half & 1 == 1)) {
        half += 1;
    }
    sign | u16::try_from(half).unwrap_or(0)
}

/// IEEE half-float bits as an `f32`.
pub fn half_to_f32(half: u16) -> f32 {
    let sign = u32::from(half & 0x8000) << 16;
    let exponent = u32::from(half >> 10) & 0x1F;
    let mantissa = u32::from(half & 0x03FF);
    let bits = match (exponent, mantissa) {
        (0, 0) => sign,
        (0, _) => {
            // A subnormal half is mantissa × 2^-24.
            let value = f32::from(u16::try_from(mantissa).unwrap_or(0)) * (1.0 / 16_777_216.0);
            return if sign == 0 { value } else { -value };
        }
        (0x1F, _) => sign | 0x7F80_0000 | mantissa << 13,
        _ => sign | (exponent + 112) << 23 | mantissa << 13,
    };
    f32::from_bits(bits)
}

/// A `RheoGpuLocal`: Rheo's kernel library on a local device.
pub struct Local {
    object: Gd<RefCounted>,
}

impl Local {
    /// Makes the local device and checks that every kernel built on it.
    pub fn create() -> Result<Self, String> {
        let class = StringName::from("RheoGpuLocal");
        if !ClassDb::singleton().class_exists(&class) {
            return Err("the class RheoGpuLocal does not exist (is librheo built?)".to_owned());
        }
        let object = ClassDb::singleton()
            .class_call_static(&class, "create", &[])
            .try_to::<Gd<RefCounted>>()
            .map_err(|_| "RheoGpuLocal.create returned null (no rendering device)".to_owned())?;
        let mut local = Self { object };
        let failures = local
            .object
            .call("failures", &[])
            .try_to::<PackedStringArray>()
            .map_err(|e| format!("failures: {e}"))?;
        if failures.is_empty() {
            local.measure_half_rounding()?;
            Ok(local)
        } else {
            let list: Vec<String> = failures.as_slice().iter().map(GString::to_string).collect();
            Err(format!("kernels did not build: {}", list.join("; ")))
        }
    }

    /// Stores values between two half floats through a kernel and reads what the device kept.
    fn measure_half_rounding(&mut self) -> Result<(), String> {
        // 1 + k/16 of a half step, for k = 0..16, positive and negative.
        let probe = Grid::from_fn(16, 2, 2, |x, y, _| {
            let value = 1.0 + f32::from(i16::try_from(x).unwrap_or(0)) / 16.0 / 1024.0;
            if y == 0 { value } else { -value }
        });
        self.tiles(&[Tile::whole(16, 2, false)], false)?;
        self.texture("half_probe_in", Format::Rg32f, &probe)?;
        self.blank("half_probe_out", Format::Rg16f, 16, 2)?;
        self.run(
            "shift",
            "rg_half",
            &["half_probe_in", "half_probe_out"],
            &[("shift_x", 0.0), ("shift_y", 0.0)],
        )?;
        let kept = self.read("half_probe_out", Format::Rg16f, 16, 2)?;
        let matches = |truncate: bool| {
            probe
                .data
                .iter()
                .zip(&kept.data)
                .all(|(value, kept)| f32_to_half(*value, truncate) == f32_to_half(*kept, false))
        };
        if matches(false) {
            DEVICE_TRUNCATES.store(false, Ordering::Relaxed);
            Ok(())
        } else if matches(true) {
            DEVICE_TRUNCATES.store(true, Ordering::Relaxed);
            Ok(())
        } else {
            Err("the device stores half floats neither to nearest nor toward zero".to_owned())
        }
    }

    fn check(&mut self, what: &str, result: &Variant) -> Result<(), String> {
        if matches!(result.try_to::<bool>(), Ok(true)) {
            Ok(())
        } else {
            let error = self.object.call("last_error", &[]);
            Err(format!("{what}: {error}"))
        }
    }

    /// Sets the tiles the following passes run over.
    pub fn tiles(&mut self, tiles: &[Tile], indirect: bool) -> Result<(), String> {
        let packed: Vec<i32> = tiles.iter().flat_map(Tile::packed).collect();
        let result = self.object.call(
            "set_tiles",
            &[
                PackedInt32Array::from(packed.as_slice()).to_variant(),
                indirect.to_variant(),
            ],
        );
        self.check("set_tiles", &result)
    }

    /// Makes the texture `name` from a grid.
    pub fn texture(&mut self, name: &str, format: Format, grid: &Grid) -> Result<(), String> {
        if grid.channels != format.channels() {
            return Err(format!("{name}: the grid does not fit {}", format.name()));
        }
        let bytes = format.encode(grid);
        self.set_texture(name, format, grid.width, grid.height, &bytes)
    }

    /// Makes the texture `name`, filled with 0.
    pub fn blank(
        &mut self,
        name: &str,
        format: Format,
        width: i32,
        height: i32,
    ) -> Result<(), String> {
        self.set_texture(name, format, width, height, &[])
    }

    fn set_texture(
        &mut self,
        name: &str,
        format: Format,
        width: i32,
        height: i32,
        bytes: &[u8],
    ) -> Result<(), String> {
        let result = self.object.call(
            "set_texture",
            &[
                name.to_variant(),
                format.name().to_variant(),
                width.to_variant(),
                height.to_variant(),
                PackedByteArray::from(bytes).to_variant(),
            ],
        );
        self.check(name, &result)
    }

    /// Uploads the walls as the texture `walls` and makes the cell mask `mask` from them and the
    /// current tiles. Every kernel but `mask` binds the mask.
    pub fn walls(&mut self, walls: &Grid) -> Result<(), String> {
        self.texture("walls", Format::R8, walls)?;
        self.mask(walls.width, walls.height)
    }

    /// Makes the cell mask `mask` from the texture `walls` and the current tiles (`mask.glsl`).
    /// Run it again after the walls or the tiles change.
    pub fn mask(&mut self, width: i32, height: i32) -> Result<(), String> {
        let result = self.object.call(
            "set_texture",
            &[
                "mask".to_variant(),
                "r32ui".to_variant(),
                width.to_variant(),
                height.to_variant(),
                PackedByteArray::new().to_variant(),
            ],
        );
        self.check("mask", &result)?;
        self.run("mask", "", &["walls", "mask"], &[])
    }

    /// Makes the storage buffer `name`.
    pub fn buffer(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let result = self.object.call(
            "set_buffer",
            &[name.to_variant(), PackedByteArray::from(bytes).to_variant()],
        );
        self.check(name, &result)
    }

    /// Runs one pass.
    pub fn run(
        &mut self,
        kernel: &str,
        version: &str,
        bindings: &[&str],
        params: &[(&str, f64)],
    ) -> Result<(), String> {
        let names: Vec<GString> = bindings.iter().map(|name| GString::from(*name)).collect();
        let mut dictionary = VarDictionary::new();
        for (name, value) in params {
            dictionary.set(*name, *value);
        }
        let result = self.object.call(
            "run",
            &[
                kernel.to_variant(),
                version.to_variant(),
                PackedStringArray::from(names.as_slice()).to_variant(),
                dictionary.to_variant(),
            ],
        );
        self.check(&format!("{kernel}/{version}"), &result)
    }

    /// Reads the texture `name` back as a grid.
    pub fn read(
        &mut self,
        name: &str,
        format: Format,
        width: i32,
        height: i32,
    ) -> Result<Grid, String> {
        let bytes = self
            .object
            .call("read_texture", &[name.to_variant()])
            .try_to::<PackedByteArray>()
            .map_err(|e| format!("read_texture: {e}"))?;
        let mut grid = Grid::new(width, height, format.channels());
        let data = format.decode(bytes.as_slice());
        if data.len() != grid.data.len() {
            let error = self.object.call("last_error", &[]);
            return Err(format!(
                "{name}: read {} values, expected {} ({error})",
                data.len(),
                grid.data.len()
            ));
        }
        grid.data = data;
        Ok(grid)
    }

    /// Our fitted filter: eight taps, then the peak gain.
    pub fn fit_filter(radius: i32, sweeps: i32) -> Result<Vec<f32>, String> {
        ClassDb::singleton()
            .class_call_static(
                "RheoGpuLocal",
                "fit_filter",
                &[radius.to_variant(), sweeps.to_variant()],
            )
            .try_to::<godot::builtin::PackedFloat32Array>()
            .map(|taps| taps.to_vec())
            .map_err(|e| format!("fit_filter: {e}"))
    }
}

/// The largest absolute difference between two grids, or infinity if they do not match in shape
/// or hold a NaN.
pub fn max_error(expected: &Grid, actual: &Grid) -> f32 {
    if expected.data.len() != actual.data.len() {
        return f32::INFINITY;
    }
    expected
        .data
        .iter()
        .zip(&actual.data)
        .map(|(a, b)| (a - b).abs())
        .fold(
            0.0,
            |m, d| if d.is_nan() { f32::INFINITY } else { m.max(d) },
        )
}

/// One comparison of a kernel test: what ran, the error and the tolerance.
pub struct Check {
    /// What was compared, for the detail line.
    pub what: String,
    /// The measured value.
    pub value: f64,
    /// The largest value that passes.
    pub limit: f64,
}

impl Check {
    /// GPU against CPU: the largest absolute error against a tolerance.
    pub fn grids(what: &str, expected: &Grid, actual: &Grid, tolerance: f32) -> Self {
        Self {
            what: what.to_owned(),
            value: f64::from(max_error(expected, actual)),
            limit: f64::from(tolerance),
        }
    }

    /// A measured value against a bound.
    pub fn bound(what: &str, value: f64, limit: f64) -> Self {
        Self {
            what: what.to_owned(),
            value,
            limit,
        }
    }
}

/// Turns a test's checks (or its error) into a result. A test passes when every value is at or
/// below its limit.
pub fn result(name: &str, checks: Result<Vec<Check>, String>) -> TestResult {
    let checks = match checks {
        Ok(checks) => checks,
        Err(message) => return TestResult::fail("kernels", name, message),
    };
    let detail = checks
        .iter()
        .map(|c| format!("{} {:e} (limit {:e})", c.what, c.value, c.limit))
        .collect::<Vec<_>>()
        .join("; ");
    let passed = !checks.is_empty() && checks.iter().all(|c| c.value <= c.limit);
    let mut out = if passed {
        TestResult::pass("kernels", name, detail)
    } else {
        TestResult::fail("kernels", name, detail)
    };
    for check in &checks {
        out.number(&check.what, check.value);
        out.number(&format!("{} limit", check.what), check.limit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{f32_to_half, half_to_f32};

    #[test]
    fn half_floats_round_trip_and_round_to_even() {
        for bits in [
            0_u16, 1, 0x03FF, 0x0400, 0x3C00, 0x3C01, 0x7BFF, 0x8001, 0xBC00, 0xFBFF,
        ] {
            assert_eq!(f32_to_half(half_to_f32(bits), false), bits, "{bits:#x}");
            assert_eq!(f32_to_half(half_to_f32(bits), true), bits, "{bits:#x}");
        }
        assert_eq!(half_to_f32(0x3C00), 1.0);
        assert_eq!(half_to_f32(0xC000), -2.0);
        // Halfway between 1 and the next half rounds to the even one (1.0).
        assert_eq!(f32_to_half(1.0 + 1.0 / 2048.0, false), 0x3C00);
        // Halfway between the next two rounds up to the even one.
        assert_eq!(f32_to_half(1.0 + 3.0 / 2048.0, false), 0x3C02);
        assert_eq!(f32_to_half(1.0e9, false), 0x7C00);
        assert_eq!(f32_to_half(1.0e-10, false), 0);
        // Toward zero: just under the next half stays, for both signs.
        assert_eq!(f32_to_half(1.0 + 1.9 / 2048.0, true), 0x3C00);
        assert_eq!(f32_to_half(-(1.0 + 1.9 / 2048.0), true), 0xBC00);
    }
}

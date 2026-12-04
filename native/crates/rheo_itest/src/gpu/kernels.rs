//! Kernel tests: one kernel on a local device, read back, compared with a CPU reference in Rust.
//!
//! The bench's own kernel (`tests/gpu/kernels/wave_step.glsl`) is tested here. Rheo's kernel
//! library is tested through the `RheoGpuLocal` class in the modules below (WT-078): a CPU
//! reference per kernel that mirrors it term by term, and a stated tolerance per comparison.

pub mod grid;
pub mod harness;
pub mod reference;
pub mod reference_flow;
pub mod tests_atlas;
pub mod tests_basic;
pub mod tests_flow;
pub mod tests_pressure;

use godot::classes::rendering_device::{ShaderStage, UniformType};
use godot::classes::{RdShaderFile, RdUniform, RenderingDevice, RenderingServer};
use godot::obj::{NewGd, Singleton};
use godot::prelude::{Array, Gd, PackedByteArray, Rid};

use crate::gpu::report::TestResult;

/// The test-only kernel of the bench.
pub const WAVE_STEP_PATH: &str = "res://tests/gpu/kernels/wave_step.glsl";

/// The parameters of one wave-step run.
#[derive(Clone, Copy)]
pub struct WaveParams {
    /// Cells per side.
    pub n: u32,
    /// Squared wave speed times the time step over the cell size, squared.
    pub c2: f32,
    /// Damping per step.
    pub damping: f32,
}

impl WaveParams {
    /// The 16-byte push constant the kernel reads.
    pub fn push_constant(self) -> PackedByteArray {
        let mut bytes = Vec::with_capacity(16);
        bytes.extend_from_slice(&self.n.to_le_bytes());
        bytes.extend_from_slice(&self.c2.to_le_bytes());
        bytes.extend_from_slice(&self.damping.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        PackedByteArray::from(bytes.as_slice())
    }

    /// Work groups per side for 8x8 groups.
    ///
    /// The 8 must equal `RHEO_GROUP_SIZE` in
    /// `addons/rheo/shaders/compute/include/common.glslinc`, which sets the kernel's
    /// `local_size_x/y`. If they differ, part of the grid is never written and the kernel test
    /// fails.
    pub fn groups(self) -> u32 {
        self.n.div_ceil(8)
    }
}

/// Tolerance of a 32-bit float layer against its CPU reference, for values of order 1. The CPU
/// mirrors every term, so what is left is how a GPU fuses a multiply and an add or orders a sum:
/// a few units in the last place per operation. Tests that chain passes or work on values of
/// order 3 state a multiple of it.
pub const FLOAT_TOLERANCE: f32 = 1.0e-5;

/// Tolerance of a half-float layer of values up to 1: one step of a half float there (2^-11).
/// The reference rounds a stored value the way the device does (`harness::device_truncates`), but
/// a value that the GPU computes one unit in the last place apart can still land on the other
/// side of a step.
pub const HALF_TOLERANCE: f32 = 1.0 / 2048.0;

/// Tolerance of an 8-bit layer: one step, for a value that lands on the edge between two bytes.
pub const UNORM_TOLERANCE: f32 = 1.0 / 255.0 + 1.0e-6;

/// The kernel tests, run in order.
pub fn run_all() -> Vec<TestResult> {
    let mut results = vec![wave_step_matches_cpu()];
    match harness::Local::create() {
        Err(message) => results.push(TestResult::fail("kernels", "kernel_library", message)),
        Ok(mut local) => {
            let rounding = if harness::device_truncates() {
                "toward zero (the bits a half float cannot hold are dropped)"
            } else {
                "to nearest"
            };
            results.push(TestResult::pass(
                "kernels",
                "kernel_library",
                format!("every kernel built on a local device; it stores half floats {rounding}"),
            ));
            let tests: [fn(&mut harness::Local) -> TestResult; 17] = [
                tests_basic::shift,
                tests_basic::inject,
                tests_basic::ripples,
                tests_basic::fade,
                tests_basic::flood,
                tests_basic::film,
                tests_atlas::tiles,
                tests_flow::advect_velocity,
                tests_flow::advect_scalar,
                tests_flow::maccormack,
                tests_flow::divergence,
                tests_flow::pressure_rb,
                tests_flow::pressure_filter,
                tests_flow::project,
                tests_atlas::pressure,
                tests_pressure::divergence_bounds,
                tests_pressure::closed_wall,
            ];
            results.extend(tests.iter().map(|test| test(&mut local)));
        }
    }
    results
}

/// Absolute tolerance of the wave-step test on every back end. The GPU may fuse multiply-adds
/// where the CPU does not, so 16 steps on values of order 1 may differ by a few ULPs per step.
const WAVE_TOLERANCE: f32 = 1.0e-5;

/// Sixteen damped wave steps on a 64x64 grid, GPU against CPU.
fn wave_step_matches_cpu() -> TestResult {
    let name = "kernel_wave_step";
    let params = WaveParams {
        n: 64,
        c2: 0.2,
        damping: 0.995,
    };
    let steps = 16;
    let (previous, current) = initial_state(params.n);
    let expected = wave_steps_reference(params, &previous, &current, steps);
    match run_wave_on_local_device(params, &previous, &current, steps) {
        Err(message) => TestResult::fail("kernels", name, message),
        Ok(actual) => {
            let max_error = max_abs_difference(&expected, &actual);
            let detail = format!(
                "{steps} steps on {n}x{n}, max abs error {max_error:e}, tolerance {WAVE_TOLERANCE:e}",
                n = params.n
            );
            let mut result = if actual.len() == expected.len() && max_error <= WAVE_TOLERANCE {
                TestResult::pass("kernels", name, detail)
            } else {
                TestResult::fail("kernels", name, detail)
            };
            result.number("max_abs_error", f64::from(max_error));
            result.number("tolerance", f64::from(WAVE_TOLERANCE));
            result
        }
    }
}

/// A deterministic starting grid: a smooth bump plus a fixed integer pattern.
pub fn initial_state(n: u32) -> (Vec<f32>, Vec<f32>) {
    let mut current = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let pattern = (x.wrapping_mul(7).wrapping_add(y.wrapping_mul(13))) % 17;
            let ripple = small_f32(pattern) / 17.0 - 0.5;
            let dx = small_f32(x) - small_f32(n) / 2.0;
            let dy = small_f32(y) - small_f32(n) / 2.0;
            let bump = 1.0 / (1.0 + (dx * dx + dy * dy) / 16.0);
            current.push(bump + 0.1 * ripple);
        }
    }
    let previous = current.iter().map(|v| v * 0.9).collect();
    (previous, current)
}

/// A `u32` below 2^24 as an exact `f32`.
fn small_f32(value: u32) -> f32 {
    u16::try_from(value).map_or(f32::MAX, f32::from)
}

/// The CPU reference of `wave_step.glsl`: `steps` steps from `previous` and `current`.
pub fn wave_steps_reference(
    params: WaveParams,
    previous: &[f32],
    current: &[f32],
    steps: u32,
) -> Vec<f32> {
    let n = usize::try_from(params.n).unwrap_or(0);
    let mut prev = previous.to_vec();
    let mut cur = current.to_vec();
    for _ in 0..steps {
        let mut next = vec![0.0_f32; cur.len()];
        for y in 0..n {
            for x in 0..n {
                let at = |xx: usize, yy: usize| cur.get(yy * n + xx).copied().unwrap_or(0.0);
                let c = at(x, y);
                let sum = at(x.saturating_sub(1), y)
                    + at((x + 1).min(n - 1), y)
                    + at(x, y.saturating_sub(1))
                    + at(x, (y + 1).min(n - 1));
                let p = prev.get(y * n + x).copied().unwrap_or(0.0);
                if let Some(slot) = next.get_mut(y * n + x) {
                    *slot = params.damping * (2.0 * c - p + params.c2 * (sum - 4.0 * c));
                }
            }
        }
        prev = cur;
        cur = next;
    }
    cur
}

/// The largest absolute difference, or infinity if the lengths differ.
fn max_abs_difference(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return f32::INFINITY;
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(
            0.0,
            |m, d| if d.is_nan() { f32::INFINITY } else { m.max(d) },
        )
}

/// Floats to little-endian bytes.
pub fn to_bytes(values: &[f32]) -> PackedByteArray {
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    PackedByteArray::from(bytes.as_slice())
}

/// Little-endian bytes to floats.
fn from_bytes(bytes: &PackedByteArray) -> Vec<f32> {
    bytes
        .as_slice()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

/// Loads a compute kernel by path and creates its shader on `rd`.
pub fn create_kernel_shader(rd: &mut Gd<RenderingDevice>, path: &str) -> Result<Rid, String> {
    let file = godot::tools::try_load::<RdShaderFile>(path)
        .map_err(|e| format!("cannot load {path}: {e} (was the project imported?)"))?;
    let spirv = file
        .get_spirv()
        .ok_or_else(|| format!("{path} has no SPIR-V"))?;
    let error = spirv.get_stage_compile_error(ShaderStage::COMPUTE);
    if !error.is_empty() {
        return Err(format!("{path} does not compile: {error}"));
    }
    let shader = rd.shader_create_from_spirv(&spirv);
    if shader.is_valid() {
        Ok(shader)
    } else {
        Err(format!("{path}: shader_create_from_spirv failed"))
    }
}

/// A uniform set with storage buffers at bindings 0, 1, 2.
pub fn storage_set(rd: &mut Gd<RenderingDevice>, shader: Rid, buffers: [Rid; 3]) -> Rid {
    let mut uniforms: Array<Gd<RdUniform>> = Array::new();
    for (binding, buffer) in (0_i32..).zip(buffers) {
        let mut uniform = RdUniform::new_gd();
        uniform.set_uniform_type(UniformType::STORAGE_BUFFER);
        uniform.set_binding(binding);
        uniform.add_id(buffer);
        uniforms.push(&uniform);
    }
    rd.uniform_set_create(&uniforms, shader, 0)
}

/// Runs `steps` wave steps on a new local device and reads the last grid back.
fn run_wave_on_local_device(
    params: WaveParams,
    previous: &[f32],
    current: &[f32],
    steps: u32,
) -> Result<Vec<f32>, String> {
    let mut rd = RenderingServer::singleton()
        .create_local_rendering_device()
        .ok_or("no local rendering device (headless, or no GPU)")?;
    let result = run_wave_on(&mut rd, params, previous, current, steps);
    rd.free();
    result
}

fn run_wave_on(
    rd: &mut Gd<RenderingDevice>,
    params: WaveParams,
    previous: &[f32],
    current: &[f32],
    steps: u32,
) -> Result<Vec<f32>, String> {
    let shader = create_kernel_shader(rd, WAVE_STEP_PATH)?;
    let pipeline = rd.compute_pipeline_create(shader);
    let size = u32::try_from(current.len() * 4).map_err(|_| "grid too large")?;
    let zeros = vec![0.0_f32; current.len()];
    let buffers = [
        rd.storage_buffer_create_ex(size)
            .data(&to_bytes(previous))
            .done(),
        rd.storage_buffer_create_ex(size)
            .data(&to_bytes(current))
            .done(),
        rd.storage_buffer_create_ex(size)
            .data(&to_bytes(&zeros))
            .done(),
    ];
    // Three rotations of (previous, current, next) over the three buffers.
    let sets = [
        storage_set(rd, shader, [buffers[0], buffers[1], buffers[2]]),
        storage_set(rd, shader, [buffers[1], buffers[2], buffers[0]]),
        storage_set(rd, shader, [buffers[2], buffers[0], buffers[1]]),
    ];
    let push = params.push_constant();
    let list = rd.compute_list_begin();
    for step in 0..steps {
        let set = sets[usize::try_from(step % 3).unwrap_or(0)];
        rd.compute_list_bind_compute_pipeline(list, pipeline);
        rd.compute_list_bind_uniform_set(list, set, 0);
        rd.compute_list_set_push_constant(list, &push, 16);
        rd.compute_list_dispatch(list, params.groups(), params.groups(), 1);
        rd.compute_list_add_barrier(list);
    }
    rd.compute_list_end();
    rd.submit();
    rd.sync();
    // After `steps` steps the newest grid is in the "next" buffer of the last rotation.
    let newest = buffers[usize::try_from((steps + 1) % 3).unwrap_or(0)];
    let data = from_bytes(&rd.buffer_get_data(newest));
    for rid in sets.into_iter().chain([pipeline]).chain(buffers) {
        rd.free_rid(rid);
    }
    rd.free_rid(shader);
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::{WaveParams, initial_state, wave_steps_reference};

    #[test]
    fn reference_is_damped_and_finite() {
        let params = WaveParams {
            n: 16,
            c2: 0.2,
            damping: 0.995,
        };
        let (previous, current) = initial_state(params.n);
        let out = wave_steps_reference(params, &previous, &current, 8);
        assert_eq!(out.len(), 256);
        assert!(out.iter().all(|v| v.is_finite()));
    }
}

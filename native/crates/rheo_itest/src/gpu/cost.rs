//! Cost runs: main-device timestamps per pass group over a fixed number of frames, after a
//! warm-up, repeated; p50 and p95 per pass group (spec §5.11, §12, E11).
//!
//! A pass group is any pair of main-device timestamps named `rheo:<group>:begin` and
//! `rheo:<group>:end` captured in one drawn frame. Without a scene, the run measures the bench's
//! own work: the test wave kernel on a 512x512 grid, as groups `wave_x1` and `wave_x8`, recorded
//! from `RenderingServer.frame_pre_draw` through `call_on_render_thread`. With `--scene`, it
//! opens that scene in the window and measures every group the scene captures.
//!
//! Godot reports a frame's timestamps a few frames later (E5); each reported frame is read once.
//! A covered or minimised window draws no frames, so captures happen only in drawn frames.
//!
//! The state shared with the callables is an `Rc<RefCell<..>>` and the callables are
//! single-threaded (`Callable::from_fn`). That relies on the project's default thread model
//! ("Safe", E10), where the render thread is the main thread. Under "Separate" the callables
//! would run on another thread and this bench would need `Arc<Mutex<..>>` and `from_sync_fn`.

use std::cell::RefCell;
use std::rc::Rc;

use godot::classes::{Node, PackedScene, RenderingDevice, RenderingServer};
use godot::meta::ToGodot;
use godot::obj::Singleton;
use godot::prelude::{Callable, Gd, Rid, StringName};

use crate::gpu::kernels::{
    WAVE_STEP_PATH, WaveParams, create_kernel_shader, initial_state, storage_set, to_bytes,
};
use crate::gpu::report::TestResult;

/// Settings of a cost run.
#[derive(Clone)]
pub struct CostSettings {
    /// Frames measured per repeat.
    pub frames: u32,
    /// Frames run before measuring.
    pub warmup: u32,
    /// How many times the measurement repeats.
    pub repeats: u32,
    /// A scene to measure instead of the bench's own work.
    pub scene: Option<String>,
    /// The quality tier given to every `RheoRig` of the scene.
    pub tier: Option<String>,
    /// What the cost rows call the measured thing (default: the scene's path).
    pub label: Option<String>,
    /// The scene's p50 budget in ms, for the ratio column.
    pub budget_ms: Option<f64>,
}

/// The group holding the time a frame's pass groups cover, when the run has a budget.
const TOTAL: &str = "scene_total";

/// The bench's own pass groups: name and wave steps dispatched.
const OWN_GROUPS: [(&str, u32); 2] = [("wave_x1", 1), ("wave_x8", 8)];

/// The bench's own grid.
const PARAMS: WaveParams = WaveParams {
    n: 512,
    c2: 0.2,
    damping: 0.995,
};

/// GPU resources of the bench's own work on the main device.
struct Resources {
    rd: Gd<RenderingDevice>,
    shader: Rid,
    pipeline: Rid,
    buffers: [Rid; 3],
    sets: [Rid; 3],
}

/// State shared with the render-thread callables.
#[derive(Default)]
struct Shared {
    resources: Option<Resources>,
    error: Option<String>,
    step: u32,
    last_frame_read: u64,
    /// Samples in ms per group for the current repeat, in order of first appearance.
    samples: Vec<(String, Vec<f64>)>,
    /// Reported frames still to skip before measuring.
    warmup_left: u32,
    /// Whether each frame also records the time its groups cover, to compare with a budget.
    total: bool,
}

/// Drives a cost run frame by frame.
pub struct CostRunner {
    settings: CostSettings,
    shared: Rc<RefCell<Shared>>,
    /// The `frame_pre_draw` connection, while connected.
    hook: Option<Callable>,
    /// The measured scene, while open.
    scene: Option<Gd<Node>>,
    started: bool,
    /// Process frames since the current repeat started (a guard against a window never drawn).
    frame: u32,
    repeat: u32,
    /// Per repeat: (group, p50, p95, samples).
    per_repeat: Vec<Vec<(String, f64, f64, usize)>>,
}

impl CostRunner {
    /// A new run; resources are made on the first step.
    pub fn new(settings: CostSettings) -> Self {
        Self {
            settings,
            shared: Rc::new(RefCell::new(Shared::default())),
            hook: None,
            scene: None,
            started: false,
            frame: 0,
            repeat: 0,
            per_repeat: Vec::new(),
        }
    }

    /// Advances by one process frame. Returns the results and the cost-table rows when done.
    pub fn step(&mut self, host: &mut Gd<Node>) -> Option<(Vec<TestResult>, Vec<String>)> {
        if !self.started {
            self.started = true;
            if let Err(error) = self.start(host) {
                self.shared.borrow_mut().error = Some(error);
            }
        }
        let error = self.shared.borrow().error.clone();
        if let Some(error) = error {
            self.stop();
            return Some((
                vec![TestResult::fail("cost", "cost_run", error)],
                Vec::new(),
            ));
        }
        self.frame = self.frame.saturating_add(1);
        let enough = {
            let shared = self.shared.borrow();
            let frames = usize::try_from(self.settings.frames).unwrap_or(usize::MAX);
            !shared.samples.is_empty() && shared.samples.iter().all(|(_, s)| s.len() >= frames)
        };
        // Stop after enough samples, or after a generous limit if frames are not drawn.
        let limit = self
            .settings
            .warmup
            .saturating_add(self.settings.frames)
            .saturating_mul(4)
            .saturating_add(120);
        if enough || self.frame >= limit {
            self.finish_repeat();
            self.repeat += 1;
            self.frame = 0;
            self.shared.borrow_mut().warmup_left = self.settings.warmup;
            if self.repeat >= self.settings.repeats {
                self.stop();
                return Some(self.results());
            }
        }
        None
    }

    /// Opens the scene, or sets up the bench's own work, and connects to `frame_pre_draw`.
    fn start(&mut self, host: &mut Gd<Node>) -> Result<(), String> {
        if let Some(budget) = self.settings.budget_ms {
            if !(budget.is_finite() && budget > 0.0) {
                return Err("--budget-ms is not a positive number".to_owned());
            }
            self.shared.borrow_mut().total = true;
        }
        let own_work = self.settings.scene.is_none();
        if let Some(path) = &self.settings.scene {
            let packed = godot::tools::try_load::<PackedScene>(path)
                .map_err(|e| format!("cannot load {path}: {e}"))?;
            let scene = packed
                .instantiate()
                .ok_or_else(|| format!("cannot instantiate {path}"))?;
            if let Some(tier) = &self.settings.tier {
                set_tier(&scene, tier);
            }
            host.add_child(&scene);
            self.scene = Some(scene);
        } else {
            on_render_thread("rheo_cost_setup", &self.shared, setup);
        }
        self.shared.borrow_mut().warmup_left = self.settings.warmup;
        let shared = Rc::clone(&self.shared);
        let hook = Callable::from_fn("rheo_cost_pre_draw", move |_args| {
            let work: fn(&mut Shared) = if own_work { own_frame } else { read_frame };
            on_render_thread("rheo_cost_frame", &shared, work);
        });
        RenderingServer::singleton().connect("frame_pre_draw", &hook);
        self.hook = Some(hook);
        Ok(())
    }

    /// Disconnects the hook, closes the scene and frees the GPU resources.
    fn stop(&mut self) {
        if let Some(hook) = self.hook.take() {
            RenderingServer::singleton().disconnect("frame_pre_draw", &hook);
        }
        if let Some(mut scene) = self.scene.take() {
            scene.queue_free();
        }
        on_render_thread("rheo_cost_teardown", &self.shared, teardown);
    }

    fn finish_repeat(&mut self) {
        let mut shared = self.shared.borrow_mut();
        let frames = usize::try_from(self.settings.frames).unwrap_or(usize::MAX);
        let row = shared
            .samples
            .iter_mut()
            .map(|(group, s)| {
                s.truncate(frames);
                let stats = (group.clone(), percentile(s, 50), percentile(s, 95), s.len());
                s.clear();
                stats
            })
            .collect();
        self.per_repeat.push(row);
    }

    fn results(&self) -> (Vec<TestResult>, Vec<String>) {
        let groups: Vec<String> = self
            .shared
            .borrow()
            .samples
            .iter()
            .map(|(g, _)| g.clone())
            .collect();
        if groups.is_empty() {
            return (
                vec![TestResult::fail(
                    "cost",
                    "cost_run",
                    "no rheo:<group>:begin/end timestamps arrived (window covered or minimised, \
                     or the scene captures none)"
                        .to_owned(),
                )],
                Vec::new(),
            );
        }
        let tier = self
            .settings
            .label
            .clone()
            .or_else(|| self.settings.scene.clone())
            .unwrap_or_else(|| format!("bench kernel ({n}x{n})", n = PARAMS.n));
        let mut results = Vec::new();
        let mut rows = Vec::new();
        for group in &groups {
            let stats: Vec<(f64, f64, usize)> = self
                .per_repeat
                .iter()
                .filter_map(|r| r.iter().find(|s| &s.0 == group))
                .map(|s| (s.1, s.2, s.3))
                .collect();
            let (result, row) = group_result(group, &tier, &stats, &self.settings);
            results.push(result);
            rows.push(row);
        }
        (results, rows)
    }
}

/// The test result and cost-table row of one group from its per-repeat statistics.
fn group_result(
    group: &str,
    tier: &str,
    stats: &[(f64, f64, usize)],
    settings: &CostSettings,
) -> (TestResult, String) {
    let p50s: Vec<f64> = stats.iter().map(|s| s.0).collect();
    let p95s: Vec<f64> = stats.iter().map(|s| s.1).collect();
    let min = p50s.iter().copied().fold(f64::INFINITY, f64::min);
    let max = p50s.iter().copied().fold(0.0, f64::max);
    let spread = if min > 0.0 {
        (max - min) / min
    } else {
        f64::INFINITY
    };
    // The smallest sample count of any repeat: a row never claims more frames than it measured.
    let measured = stats.iter().map(|s| s.2).min().unwrap_or(0);
    let wanted = usize::try_from(settings.frames).unwrap_or(usize::MAX);
    let complete =
        stats.len() == usize::try_from(settings.repeats).unwrap_or(0) && measured >= wanted;
    let p50 = median(&p50s);
    let p95 = median(&p95s);
    let detail = format!(
        "group {group}: p50 {p50:.4} ms, p95 {p95:.4} ms (median of {} repeats), p50 per repeat {:?} ms, spread {:.1}%{}",
        stats.len(),
        p50s.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>(),
        spread * 100.0,
        if spread < 0.10 {
            ""
        } else {
            " (10% or more: write it down)"
        }
    );
    let name = format!("cost_{group}");
    let mut result = if complete {
        TestResult::pass("cost", &name, detail)
    } else {
        TestResult::fail(
            "cost",
            &name,
            format!(
                "{detail}; a repeat measured only {measured} of {wanted} frames \
                 (window covered or minimised?)"
            ),
        )
    };
    result.number("p50_ms", p50);
    result.number("p95_ms", p95);
    result.number("p50_spread", spread);
    result.number("frames", f64::from(settings.frames));
    result.number("frames_measured", usize_f64(measured));
    result.number("warmup", f64::from(settings.warmup));
    result.number("repeats", f64::from(settings.repeats));
    // A budget is for the whole scene, so only the total is compared with it.
    let ratio = match settings.budget_ms {
        None => "n/a until a §5.11 share applies".to_owned(),
        Some(budget) if group == TOTAL => format!("{:.2}x of {budget} ms", p50 / budget),
        Some(_) => format!("part of {TOTAL}"),
    };
    let row = format!(
        "| {group} | {tier} | {p50:.4} ms | {p95:.4} ms | {measured} | {} | {ratio} |",
        settings.warmup,
    );
    (result, row)
}

/// Gives every `RheoRig` below and including `node` the tier, before it enters the tree.
fn set_tier(node: &Gd<Node>, tier: &str) {
    if node.is_class("RheoRig") {
        node.clone()
            .set("tier", &StringName::from(tier).to_variant());
    }
    for child in node.get_children().iter_shared() {
        set_tier(&child, tier);
    }
}

/// Runs `f` on the render thread through `RenderingServer.call_on_render_thread`.
fn on_render_thread(name: &'static str, shared: &Rc<RefCell<Shared>>, f: fn(&mut Shared)) {
    let shared = Rc::clone(shared);
    let callable = Callable::from_fn(name, move |_args| {
        f(&mut shared.borrow_mut());
    });
    RenderingServer::singleton().call_on_render_thread(&callable);
}

fn setup(shared: &mut Shared) {
    let Some(mut rd) = RenderingServer::singleton().get_rendering_device() else {
        shared.error = Some("no main rendering device (headless?)".to_owned());
        return;
    };
    let shader = match create_kernel_shader(&mut rd, WAVE_STEP_PATH) {
        Ok(s) => s,
        Err(e) => {
            shared.error = Some(e);
            return;
        }
    };
    let pipeline = rd.compute_pipeline_create(shader);
    let (previous, current) = initial_state(PARAMS.n);
    let size = u32::try_from(current.len() * 4).unwrap_or(0);
    let buffers = [
        rd.storage_buffer_create_ex(size)
            .data(&to_bytes(&previous))
            .done(),
        rd.storage_buffer_create_ex(size)
            .data(&to_bytes(&current))
            .done(),
        rd.storage_buffer_create(size),
    ];
    let sets = [
        storage_set(&mut rd, shader, [buffers[0], buffers[1], buffers[2]]),
        storage_set(&mut rd, shader, [buffers[1], buffers[2], buffers[0]]),
        storage_set(&mut rd, shader, [buffers[2], buffers[0], buffers[1]]),
    ];
    shared.resources = Some(Resources {
        rd,
        shader,
        pipeline,
        buffers,
        sets,
    });
}

/// Reads the newest reported frame once, then records the bench's own work.
fn own_frame(shared: &mut Shared) {
    read_frame(shared);
    if shared.error.is_some() {
        return;
    }
    let Some(res) = shared.resources.as_mut() else {
        return;
    };
    let mut rd = res.rd.clone();
    let push = PARAMS.push_constant();
    for (group, dispatches) in OWN_GROUPS {
        rd.capture_timestamp(&format!("rheo:{group}:begin"));
        let list = rd.compute_list_begin();
        for _ in 0..dispatches {
            let set = res.sets[usize::try_from(shared.step % 3).unwrap_or(0)];
            shared.step = shared.step.wrapping_add(1);
            rd.compute_list_bind_compute_pipeline(list, res.pipeline);
            rd.compute_list_bind_uniform_set(list, set, 0);
            rd.compute_list_set_push_constant(list, &push, 16);
            rd.compute_list_dispatch(list, PARAMS.groups(), PARAMS.groups(), 1);
            rd.compute_list_add_barrier(list);
        }
        rd.compute_list_end();
        rd.capture_timestamp(&format!("rheo:{group}:end"));
    }
}

/// Reads the newest reported frame once and adds its group durations to the samples.
fn read_frame(shared: &mut Shared) {
    let Some(rd) = RenderingServer::singleton().get_rendering_device() else {
        shared.error = Some("no main rendering device (headless?)".to_owned());
        return;
    };
    let reported = rd.get_captured_timestamps_frame();
    if reported == shared.last_frame_read {
        return;
    }
    shared.last_frame_read = reported;
    if rd.get_captured_timestamps_count() > 0 && all_timestamps_zero(&rd) {
        shared.error = Some(format!(
            "the {} driver reports every GPU timestamp as 0, so it cannot measure cost; \
             run on another driver (on macOS: --driver vulkan, MoltenVK)",
            RenderingServer::singleton().get_current_rendering_driver_name()
        ));
        return;
    }
    let spans = group_spans(&rd);
    if spans.is_empty() {
        return;
    }
    let mut durations: Vec<(String, f64)> = spans
        .iter()
        .map(|(group, begin, end)| (group.clone(), ns_to_ms(end - begin)))
        .collect();
    if shared.total {
        let covered = covered_ns(spans.iter().map(|s| (s.1, s.2)).collect());
        durations.push((TOTAL.to_owned(), ns_to_ms(covered)));
    }
    if shared.warmup_left > 0 {
        shared.warmup_left -= 1;
        return;
    }
    for (group, ms) in durations {
        match shared.samples.iter_mut().find(|(g, _)| *g == group) {
            Some((_, samples)) => samples.push(ms),
            None => shared.samples.push((group, vec![ms])),
        }
    }
}

/// The time covered by any of the `(begin, end)` spans: nested or overlapping pass groups are
/// counted once.
fn covered_ns(mut spans: Vec<(u64, u64)>) -> u64 {
    spans.sort_unstable();
    let mut covered = 0_u64;
    let mut reached = 0_u64;
    for (begin, end) in spans {
        covered = covered.saturating_add(end.saturating_sub(begin.max(reached)));
        reached = reached.max(end);
    }
    covered
}

/// Whether every captured timestamp reads 0 (Godot 4.7.2's Metal driver does this, [M1]).
fn all_timestamps_zero(rd: &Gd<RenderingDevice>) -> bool {
    (0..rd.get_captured_timestamps_count()).all(|i| rd.get_captured_timestamp_gpu_time(i) == 0)
}

/// Every `rheo:<group>:begin`/`end` pair of the reported frame, as (group, begin, end) in ns,
/// in order.
fn group_spans(rd: &Gd<RenderingDevice>) -> Vec<(String, u64, u64)> {
    let mut begins: Vec<(String, u64)> = Vec::new();
    let mut out = Vec::new();
    for i in 0..rd.get_captured_timestamps_count() {
        let name = rd.get_captured_timestamp_name(i).to_string();
        let time = rd.get_captured_timestamp_gpu_time(i);
        let Some(rest) = name.strip_prefix("rheo:") else {
            continue;
        };
        if let Some(group) = rest.strip_suffix(":begin") {
            begins.push((group.to_owned(), time));
        } else if let Some(group) = rest.strip_suffix(":end")
            && let Some(at) = begins.iter().position(|(g, _)| g == group)
        {
            let (group, begin) = begins.swap_remove(at);
            if time >= begin {
                out.push((group, begin, time));
            }
        }
    }
    out
}

#[expect(
    clippy::cast_precision_loss,
    reason = "sample counts stay far below 2^52"
)]
fn usize_f64(n: usize) -> f64 {
    n as f64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "GPU durations in ns stay far below 2^52"
)]
fn ns_to_ms(ns: u64) -> f64 {
    ns as f64 / 1.0e6
}

fn teardown(shared: &mut Shared) {
    if let Some(mut res) = shared.resources.take() {
        for rid in res
            .sets
            .into_iter()
            .chain([res.pipeline])
            .chain(res.buffers)
        {
            res.rd.free_rid(rid);
        }
        res.rd.free_rid(res.shader);
    }
}

/// Nearest-rank percentile of `values` (sorted in place); infinity when empty.
pub fn percentile(values: &mut [f64], p: usize) -> f64 {
    if values.is_empty() {
        return f64::INFINITY;
    }
    values.sort_by(f64::total_cmp);
    let rank = (p * values.len()).div_ceil(100).max(1);
    values.get(rank - 1).copied().unwrap_or(f64::INFINITY)
}

fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    percentile(&mut v, 50)
}

#[cfg(test)]
mod tests {
    use super::{covered_ns, percentile};

    #[test]
    fn nested_and_overlapping_spans_count_once() {
        assert_eq!(covered_ns(vec![(20, 30), (0, 10)]), 20);
        assert_eq!(covered_ns(vec![(0, 100), (10, 20), (30, 40)]), 100);
        assert_eq!(covered_ns(vec![(5, 15), (10, 25)]), 20);
        assert_eq!(covered_ns(Vec::new()), 0);
    }

    #[test]
    fn nearest_rank() {
        let mut v: Vec<f64> = (1..=100).map(f64::from).collect();
        assert!((percentile(&mut v, 50) - 50.0).abs() < 1e-9);
        assert!((percentile(&mut v, 95) - 95.0).abs() < 1e-9);
        let mut one = [3.0];
        assert!((percentile(&mut one, 95) - 3.0).abs() < 1e-9);
        assert!(percentile(&mut [], 50).is_infinite());
    }
}

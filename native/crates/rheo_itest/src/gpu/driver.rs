//! Driver tests (WT-078): Rheo's frame driver on the main device, through the `RheoGpu`
//! singleton, with the stand-in field as the module that records passes.
//!
//! They show, on the back end and under the thread model of the run:
//! - the kernels build and the format probe runs at start;
//! - a frame with no step records no compute work, and a step records its passes in the order of
//!   spec §5.2, at most four steps per frame;
//! - work queued in `frame_pre_draw` is drawn in the same frame (spec §15.3);
//! - two views drawn at once, in two windows, each show their own field (spec §5.9);
//! - a format forced to "unsupported" is swapped for its twin or turns the module off (§13).
//!
//! Run them under both thread models: `cargo xtask gpu-test --suite driver` and the same with
//! `--render-thread separate`.

use godot::builtin::{GString, PackedStringArray, Variant};
use godot::classes::{Engine, Image, Node, Object, PackedScene, RenderingServer, Texture2D};
use godot::meta::ToGodot;
use godot::obj::{Gd, Singleton};
use godot::tools::try_load;

mod fallbacks;
mod passes;

use self::passes::{PassLine, groups_of, in_order, parse};
use crate::gpu::report::TestResult;

const SCENE: &str = "res://tests/gpu/driver/driver_views.tscn";
const DYE: &str = "rheo_stand_in_dye";

/// Frames a stage waits for the render thread before it gives up.
const PATIENCE: u32 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Start,
    WaitReady,
    WaitStandIn,
    Idle,
    OneStep,
    MovedStep,
    Carry,
    Stamp,
    TwoViews,
    GiveBack,
    Resize,
    Timestamps,
    Stopped,
    Swapped,
    SwappedStep,
    ModuleOff,
    ModuleOffStep,
    End,
}

/// Runs the driver tests, one step per frame.
pub struct DriverRunner {
    gpu: Option<Gd<Object>>,
    scene: Option<Gd<Node>>,
    stage: Stage,
    waited: u32,
    mark: i64,
    stamp_gaps: Vec<i64>,
    /// The dye array's wrapper (instance, width) before and after a resize in place.
    resized: [(i64, i64); 2],
    carried: Vec<usize>,
    results: Vec<TestResult>,
}

impl Default for DriverRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl DriverRunner {
    /// A runner at its first stage.
    pub fn new() -> Self {
        Self {
            gpu: Engine::singleton().get_singleton("RheoGpu"),
            scene: None,
            stage: Stage::Start,
            waited: 0,
            mark: 0,
            stamp_gaps: Vec::new(),
            resized: [(0, 0); 2],
            carried: Vec::new(),
            results: Vec::new(),
        }
    }

    fn call(&mut self, method: &str, args: &[Variant]) -> Variant {
        self.gpu
            .as_mut()
            .map_or_else(Variant::nil, |gpu| gpu.call(method, args))
    }

    fn flag(&mut self, method: &str) -> bool {
        self.call(method, &[]).try_to::<bool>().unwrap_or(false)
    }

    fn number(&mut self, method: &str, args: &[Variant]) -> i64 {
        self.call(method, args).try_to::<i64>().unwrap_or(0)
    }

    fn lines(&mut self, method: &str) -> Vec<String> {
        self.call(method, &[])
            .try_to::<PackedStringArray>()
            .map_or_else(
                |_| Vec::new(),
                |lines| lines.as_slice().iter().map(GString::to_string).collect(),
            )
    }

    fn passes(&mut self) -> Vec<PassLine> {
        self.call("get_last_frame_passes", &[])
            .try_to::<PackedStringArray>()
            .map_or_else(|_| Vec::new(), |lines| parse(&lines))
    }

    fn pass(&mut self, name: &str, passed: bool, detail: &str) {
        let detail = format!("{detail} [{}]", thread_model());
        self.results.push(if passed {
            TestResult::pass("driver", name, detail)
        } else {
            TestResult::fail("driver", name, detail)
        });
    }

    fn go(&mut self, stage: Stage) {
        self.stage = stage;
        self.waited = 0;
    }

    /// Stops everything after a failure that the later stages cannot recover from.
    fn abort(&mut self, name: &str, detail: &str) {
        self.pass(name, false, detail);
        self.go(Stage::End);
    }

    fn scene_call(&mut self, method: &str, args: &[Variant]) -> Variant {
        self.scene
            .as_mut()
            .map_or_else(Variant::nil, |scene| scene.call(method, args))
    }

    /// Advances by one frame. Returns the results once every stage has run.
    pub fn step(&mut self, host: &mut Gd<Node>) -> Option<Vec<TestResult>> {
        // Under the "Separate" thread model the render thread may still be busy with the last
        // frame's job. Waiting for it here makes what the tests read the last frame's, always.
        RenderingServer::singleton().force_sync();
        self.waited += 1;
        match self.stage {
            Stage::Start => self.start(),
            Stage::WaitReady => self.wait_ready(),
            Stage::WaitStandIn => self.wait_stand_in(host),
            Stage::Idle => self.idle(),
            Stage::OneStep => self.one_step(),
            Stage::MovedStep => self.moved_step(),
            Stage::Carry => self.carry(),
            Stage::Stamp => self.stamp(),
            Stage::TwoViews => self.two_views(),
            Stage::GiveBack => self.give_back(),
            Stage::Resize => self.resize(),
            Stage::Timestamps => self.timestamps(),
            Stage::Stopped => self.stopped(),
            Stage::Swapped => self.swapped(),
            Stage::SwappedStep => self.swapped_step(),
            Stage::ModuleOff => self.module_off(),
            Stage::ModuleOffStep => self.module_off_step(),
            Stage::End => {
                if let Some(mut scene) = self.scene.take() {
                    scene.queue_free();
                }
                self.call("stop", &[]);
                self.call("clear_forced_formats", &[]);
                return Some(std::mem::take(&mut self.results));
            }
        }
        None
    }

    fn start(&mut self) {
        if self.gpu.is_none() {
            return self.abort("driver_start", "the RheoGpu singleton does not exist");
        }
        if self.flag("start") {
            self.go(Stage::WaitReady);
        } else {
            self.abort("driver_start", "RheoGpu.start returned false");
        }
    }

    fn wait_ready(&mut self) {
        if !self.flag("is_ready") {
            if self.waited > PATIENCE {
                let failures = self.lines("get_failures").join("; ");
                self.abort(
                    "driver_start",
                    &format!("not ready after {PATIENCE} frames: {failures}"),
                );
            }
            return;
        }
        let failures = self.lines("get_failures");
        let formats = self.lines("get_format_report");
        let frames = self.waited;
        self.pass(
            "driver_start",
            failures.is_empty() && formats.len() >= 10,
            &format!(
                "ready {frames} frame(s) after start; failures: [{}]; formats: {}",
                failures.join("; "),
                formats.join(" | ")
            ),
        );
        if self.flag("stand_in_start") {
            self.go(Stage::WaitStandIn);
        } else {
            self.abort("driver_stand_in", "RheoGpu.stand_in_start returned false");
        }
    }

    fn wait_stand_in(&mut self, host: &mut Gd<Node>) {
        // The scene's shader needs the stand-in's global, which exists once the main thread has
        // wrapped the published array.
        if self.number("get_published_layers", &[DYE.to_variant()]) < 2 {
            if self.waited > PATIENCE {
                let failures = self.lines("get_failures").join("; ");
                self.abort(
                    "driver_stand_in",
                    &format!("no published array: {failures}"),
                );
            }
            return;
        }
        match try_load::<PackedScene>(SCENE).map(|packed| packed.instantiate()) {
            Ok(Some(scene)) => {
                host.add_child(&scene);
                self.scene = Some(scene);
                self.mark = self.number("get_last_recorded_frame", &[]);
                self.go(Stage::Idle);
            }
            _ => self.abort("driver_stand_in", &format!("cannot load {SCENE}")),
        }
    }

    fn idle(&mut self) {
        if self.waited < 4 {
            return;
        }
        let passes = self.passes();
        let recorded = self.number("get_last_recorded_frame", &[]);
        self.pass(
            "driver_idle_frame",
            passes.is_empty() && recorded > self.mark,
            &format!(
                "{} pass(es) recorded in frame {recorded} with no step asked (the render thread ran {} frame(s) meanwhile)",
                passes.len(),
                recorded - self.mark
            ),
        );
        self.call("stand_in_step", &[1.to_variant()]);
        self.go(Stage::OneStep);
    }

    fn one_step(&mut self) {
        let passes = self.passes();
        let groups = groups_of(&passes, 0, 0);
        // Inject is folded into each layer's own pass, so it has no entry of its own. The first
        // step makes the cell mask, in the shift group.
        let expected = [
            "upload", "shift", "ripples", "velocity", "scalars", "publish",
        ];
        let mask = passes
            .iter()
            .any(|p| p.group == "shift" && p.label == "mask/");
        let last = passes.last().map_or("", |p| p.group.as_str()) == "timestamps";
        let kernels = passes.iter().filter(|p| p.label.contains('/')).count();
        self.pass(
            "driver_pass_order",
            in_order(&passes) && groups == expected && last && mask,
            &format!(
                "one step recorded {} entries: groups {} then {}; {kernels} kernel passes and copies",
                passes.len(),
                groups.join(" > "),
                if last { "the timestamp pair" } else { "no timestamp pair" },
            ),
        );
        self.call(
            "stand_in_move",
            &[0.to_variant(), 2.to_variant(), (-1).to_variant()],
        );
        self.call("stand_in_step", &[1.to_variant()]);
        self.go(Stage::MovedStep);
    }

    fn moved_step(&mut self) {
        let passes = self.passes();
        let groups = groups_of(&passes, 0, 0);
        let shift = passes
            .iter()
            .any(|p| p.group == "shift" && p.label == "shift/r_full")
            && passes
                .iter()
                .any(|p| p.group == "shift" && p.label == "mask/")
            && passes
                .iter()
                .filter(|p| p.label.starts_with("shift/"))
                .count()
                == 1;
        self.pass(
            "driver_shift_pass",
            in_order(&passes) && shift && groups.get(1).map(String::as_str) == Some("shift"),
            &format!(
                "a window that moved 2 cells: groups {}; the cell mask is made again and the only copy is pressure ({})",
                groups.join(" > "),
                if shift { "shift/r_full" } else { "missing" },
            ),
        );
        self.call("stand_in_step", &[6.to_variant()]);
        self.go(Stage::Carry);
    }

    fn carry(&mut self) {
        let passes = self.passes();
        let steps = (0..8)
            .filter(|s| !groups_of(&passes, 0, *s).is_empty())
            .count();
        self.carried.push(steps);
        if self.carried.len() < 3 {
            return;
        }
        let carried = std::mem::take(&mut self.carried);
        self.pass(
            "driver_step_cap",
            carried == [4, 2, 0],
            &format!("6 steps asked: {carried:?} steps in the next three frames (at most 4 per frame, the rest carried)"),
        );
        let stamp = self.call("stand_in_stamp", &[true.to_variant()]);
        if stamp.try_to::<Gd<Texture2D>>().is_ok() {
            self.scene_call("show_stamp", &[stamp]);
            self.go(Stage::Stamp);
        } else {
            self.abort("driver_same_frame", "no stamp texture");
        }
    }

    fn stamp(&mut self) {
        // The first frames settle; then every frame compares what was drawn with what was queued.
        if self.waited <= 6 {
            return;
        }
        let queued = self.number("get_frame", &[]);
        let colour = self
            .scene_call("read_stamp", &[])
            .try_to::<godot::builtin::Color>()
            .unwrap_or_default();
        let byte =
            |value: f32| i64::from(godot::builtin::Color::from_rgba(value, 0.0, 0.0, 1.0).r8());
        let drawn = byte(colour.r) + 256 * byte(colour.g);
        // The serial is stamped modulo 65536.
        self.stamp_gaps.push((queued - drawn).rem_euclid(65536));
        if self.stamp_gaps.len() < 60 {
            return;
        }
        let gaps = std::mem::take(&mut self.stamp_gaps);
        let (least, most) = (
            gaps.iter().copied().min().unwrap_or(-1),
            gaps.iter().copied().max().unwrap_or(-1),
        );
        self.pass(
            "driver_same_frame",
            least == 0 && most == 0,
            &format!(
                "60 frames: the frame drawn shows the compute pass queued {least} to {most} frame(s) earlier (0 = the same frame)"
            ),
        );
        self.call("stand_in_stamp", &[false.to_variant()]);
        self.scene_call("hide_stamp", &[]);
        self.call("set_second_view_slot", &[true.to_variant()]);
        self.call("stand_in_step", &[48.to_variant()]);
        self.go(Stage::TwoViews);
    }

    fn two_views(&mut self) {
        // 48 steps at 4 per frame, then a few frames for the windows to draw.
        if self.waited < 18 {
            return;
        }
        let layers = self.number("get_published_layers", &[DYE.to_variant()]);
        let slots = self.number("get_view_slots", &[]);
        let play = self.capture(0);
        let export = self.capture(1);
        let places = self.scene_call("window_positions", &[]).to_string();
        let ok = slots == 2
            && layers == 4
            && play.0 > 0.2
            && play.1 < 0.02
            && export.1 > 0.2
            && export.0 < 0.02;
        self.pass(
            "driver_two_views",
            ok,
            &format!(
                "{slots} slots, {layers} layers; play view (slot 0): most red {:.3}, most blue {:.3}; \
                 export view (slot 1): most red {:.3}, most blue {:.3}; windows at {places}",
                play.0, play.1, export.0, export.1
            ),
        );
        self.call("set_second_view_slot", &[false.to_variant()]);
        self.go(Stage::GiveBack);
    }

    /// The largest red and the largest blue of a view's last frame.
    fn capture(&mut self, slot: i32) -> (f32, f32) {
        let Ok(image) = self
            .scene_call("capture", &[slot.to_variant()])
            .try_to::<Gd<Image>>()
        else {
            return (-1.0, -1.0);
        };
        let (mut red, mut blue) = (0.0_f32, 0.0_f32);
        for y in 0..image.get_height() {
            for x in 0..image.get_width() {
                let colour = image.get_pixel(x, y);
                red = red.max(colour.r);
                blue = blue.max(colour.b);
            }
        }
        (red, blue)
    }

    fn give_back(&mut self) {
        if self.waited < 4 {
            return;
        }
        let layers = self.number("get_published_layers", &[DYE.to_variant()]);
        let slots = self.number("get_view_slots", &[]);
        let export = self.capture(1);
        self.pass(
            "driver_second_slot_released",
            slots == 1 && layers == 2 && export.1 < 0.02,
            &format!(
                "after giving slot 1 back: {slots} slot, {layers} layers, the export view's most blue {:.3}",
                export.1
            ),
        );
        self.go(Stage::Resize);
    }

    /// The wrapper of the dye array, as the global holds it: its instance and its width.
    fn dye_wrapper(&mut self) -> (i64, i64) {
        self.call("get_published_texture", &[DYE.to_variant()])
            .try_to::<Gd<Object>>()
            .map_or((0, 0), |mut texture| {
                let width = texture.call("get_width", &[]).try_to::<i64>().unwrap_or(0);
                (texture.instance_id().to_i64(), width)
            })
    }

    fn resize(&mut self) {
        match self.waited {
            1 => {
                // A tier change in place: the same module at another size, in one step.
                self.resized = [self.dye_wrapper(), (0, 0)];
                self.call("stand_in_resize", &[96.to_variant()]);
                self.call("stand_in_step", &[8.to_variant()]);
            }
            8 => {
                self.resized[1] = self.dye_wrapper();
                let play = self.capture(0);
                self.mark = i64::from(play.0 > 0.2);
                // Then the field goes altogether.
                self.call("stand_in_stop", &[]);
            }
            12 => {
                let [before, after] = self.resized;
                let layers = self.number("get_published_layers", &[DYE.to_variant()]);
                let failures = self.lines("get_failures");
                let usage = self.call("get_memory_usage", &[]).to_string();
                let same = before.0 != 0 && before.0 == after.0;
                let gone = layers == 0 && !usage.contains("stand_in");
                self.pass(
                    "driver_tier_change",
                    same && (before.1, after.1) == (64, 96)
                        && self.mark == 1
                        && gone
                        && failures.is_empty(),
                    &format!(
                        "resized in place from {}² to {}²: the same wrapper object: {same}, the \
                         play view still shows the field: {}; after the stand-in was stopped its \
                         arrays and memory are gone: {gone}; failures [{}]",
                        before.1,
                        after.1,
                        self.mark == 1,
                        failures.join("; ")
                    ),
                );
                self.flag("stand_in_start");
                // Enough steps that every frame up to the timestamps' read still steps.
                self.call("stand_in_step", &[48.to_variant()]);
                self.go(Stage::Timestamps);
            }
            _ => {}
        }
    }

    fn timestamps(&mut self) {
        // The render thread reads timestamps only while someone asks, and they arrive a few
        // frames late.
        self.call("get_timestamps", &[]);
        if self.waited < 8 {
            return;
        }
        let times = self.call("get_timestamps", &[]).to_string();
        let cpu = self.call("get_cpu_times", &[]).to_string();
        let recorded = self.passes().len();
        let memory = self
            .call("get_memory_usage", &[])
            .try_to::<godot::builtin::VarDictionary>()
            .ok()
            .and_then(|usage| usage.get("total"))
            .and_then(|total| total.try_to::<i64>().ok())
            .unwrap_or(0);
        self.pass(
            "driver_timestamps_and_memory",
            // Godot 4.7.2's Metal driver reports no timestamps at all (E23).
            (times.contains("stand_in") || crate::gpu::report::backend() == "metal") && memory > 0,
            &format!(
                "timestamps (ms; 0 on Metal, E23): {times}; CPU time to record the last frame's {recorded} entries (ms): {cpu}; GPU memory held: {memory} bytes"
            ),
        );
        self.call("stop", &[]);
        self.go(Stage::Stopped);
    }
}

/// The thread model of this run, for every result's detail.
fn thread_model() -> &'static str {
    if RenderingServer::singleton().is_on_render_thread() {
        "thread model Safe"
    } else {
        "thread model Separate"
    }
}

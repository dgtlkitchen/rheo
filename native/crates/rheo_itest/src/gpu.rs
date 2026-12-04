//! Windowed GPU tests (WT-079): kernel tests, image tests and cost runs, started by
//! `tests/gpu/runner.tscn` through `cargo xtask gpu-test` and `cargo xtask bench`.
//!
//! These need a window and a GPU: headless Godot has no rendering device (spec E13).
//! The arguments come after `--` on Godot's command line:
//! `--suite=kernels,driver,images,cost --out=<file.json> --bless --commit=<sha> --command=<text>
//!  --frames=<n> --warmup=<n> --repeats=<n> --scene=<res://...> --tier=<id> --label=<text>
//!  --budget-ms=<n>`.

pub mod cost;
pub mod driver;
pub mod images;
pub mod kernels;
pub mod report;

use godot::classes::{INode, Node, Os, RenderingServer};
use godot::obj::{Base, Singleton, WithBaseField};
use godot::prelude::{GString, GodotClass, godot_api, godot_error, godot_print};

use cost::{CostRunner, CostSettings};
use driver::DriverRunner;
use images::ImageRunner;
use report::{Report, TestResult};

/// The parsed command line.
struct Args {
    suites: Vec<String>,
    out: String,
    bless: bool,
    commit: String,
    command: String,
    /// The driver asked for; Godot may fall back to another one silently.
    expect_driver: Option<String>,
    cost: CostSettings,
}

impl Args {
    fn parse(args: &[String]) -> Self {
        let mut parsed = Self {
            suites: vec!["kernels".to_owned(), "images".to_owned()],
            out: String::new(),
            bless: false,
            commit: "unknown".to_owned(),
            command: "unknown".to_owned(),
            expect_driver: None,
            cost: CostSettings {
                frames: 300,
                warmup: 60,
                repeats: 3,
                scene: None,
                tier: None,
                label: None,
                budget_ms: None,
            },
        };
        for arg in args {
            let (key, value) = arg.split_once('=').unwrap_or((arg.as_str(), ""));
            match key {
                "--suite" => parsed.suites = value.split(',').map(str::to_owned).collect(),
                "--out" => value.clone_into(&mut parsed.out),
                "--bless" => parsed.bless = true,
                "--commit" => value.clone_into(&mut parsed.commit),
                "--command" => value.clone_into(&mut parsed.command),
                "--frames" => parsed.cost.frames = value.parse().unwrap_or(parsed.cost.frames),
                "--warmup" => parsed.cost.warmup = value.parse().unwrap_or(parsed.cost.warmup),
                "--expect-driver" => parsed.expect_driver = Some(value.to_owned()),
                "--scene" => parsed.cost.scene = Some(value.to_owned()),
                "--tier" => parsed.cost.tier = Some(value.to_owned()),
                "--label" => parsed.cost.label = Some(value.to_owned()),
                // An unreadable budget fails the run instead of dropping the ratio.
                "--budget-ms" => parsed.cost.budget_ms = Some(value.parse().unwrap_or(f64::NAN)),
                "--repeats" => parsed.cost.repeats = value.parse().unwrap_or(parsed.cost.repeats),
                _ => godot_error!("rheo_gpu: unknown argument {arg}"),
            }
        }
        parsed
    }

    fn wants(&self, suite: &str) -> bool {
        self.suites.iter().any(|s| s == suite)
    }
}

/// Where the run is.
enum Phase {
    Driver(DriverRunner),
    Images(ImageRunner),
    Cost(CostRunner),
    Done,
}

/// Runs the GPU suites named on the command line, writes the JSON report and quits with the
/// number of failures as the exit code.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct RheoGpuBench {
    base: Base<Node>,
    args: Option<Args>,
    report: Option<Report>,
    phase: Option<Phase>,
}

#[godot_api]
impl INode for RheoGpuBench {
    fn ready(&mut self) {
        let user_args: Vec<String> = Os::singleton()
            .get_cmdline_user_args()
            .as_slice()
            .iter()
            .map(GString::to_string)
            .collect();
        let args = Args::parse(&user_args);
        let mut report = Report {
            record: report::machine_record(&args.commit, &args.command),
            tests: Vec::new(),
            cost_rows: Vec::new(),
        };
        for (key, value) in &report.record {
            godot_print!("rheo_gpu: {key}: {value}");
        }
        if let Some(expected) = &args.expect_driver {
            let actual = RenderingServer::singleton()
                .get_current_rendering_driver_name()
                .to_string();
            if &actual != expected {
                let result = TestResult::fail(
                    "setup",
                    "driver",
                    format!(
                        "asked for {expected}, but Godot runs {actual} (fallback): nothing else runs"
                    ),
                );
                print_result(&result);
                report.tests.push(result);
                self.phase = Some(Phase::Done);
                self.report = Some(report);
                self.args = Some(args);
                return;
            }
        }
        if args.wants("kernels") {
            for result in kernels::run_all() {
                print_result(&result);
                report.tests.push(result);
            }
        }
        self.phase = Some(next_phase(&args, None));
        self.report = Some(report);
        self.args = Some(args);
    }

    fn process(&mut self, _delta: f64) {
        let mut host = self.base().clone().upcast::<Node>();
        let phase = self.phase.take();
        let next = match phase {
            Some(Phase::Images(mut runner)) => match runner.step(&mut host) {
                Some(results) => {
                    self.record(results, Vec::new());
                    self.after("images")
                }
                None => Phase::Images(runner),
            },
            Some(Phase::Driver(mut runner)) => match runner.step(&mut host) {
                Some(results) => {
                    self.record(results, Vec::new());
                    self.after("driver")
                }
                None => Phase::Driver(runner),
            },
            Some(Phase::Cost(mut runner)) => match runner.step(&mut host) {
                Some((results, rows)) => {
                    self.record(results, rows);
                    self.after("cost")
                }
                None => Phase::Cost(runner),
            },
            Some(Phase::Done) | None => {
                self.finish();
                Phase::Done
            }
        };
        self.phase = Some(next);
    }
}

impl RheoGpuBench {
    fn after(&self, finished: &str) -> Phase {
        self.args
            .as_ref()
            .map_or(Phase::Done, |args| next_phase(args, Some(finished)))
    }
}

/// The phase after `finished` (or the first one).
fn next_phase(args: &Args, finished: Option<&str>) -> Phase {
    let order = ["driver", "images", "cost"];
    let start = finished
        .and_then(|f| order.iter().position(|s| *s == f))
        .map_or(0, |i| i + 1);
    for suite in order.iter().skip(start) {
        if !args.wants(suite) {
            continue;
        }
        return match *suite {
            "driver" => Phase::Driver(DriverRunner::new()),
            "images" => Phase::Images(ImageRunner::new(
                report::backend(),
                args.bless,
                out_dir(&args.out),
            )),
            _ => Phase::Cost(CostRunner::new(args.cost.clone())),
        };
    }
    Phase::Done
}

impl RheoGpuBench {
    fn record(&mut self, results: Vec<TestResult>, rows: Vec<String>) {
        if let Some(report) = self.report.as_mut() {
            for result in results {
                print_result(&result);
                report.tests.push(result);
            }
            for row in rows {
                godot_print!("rheo_gpu: cost row {row}");
                report.cost_rows.push(row);
            }
        }
    }

    fn finish(&mut self) {
        let Some(report) = self.report.take() else {
            return;
        };
        let out = self
            .args
            .as_ref()
            .map_or_else(String::new, |a| a.out.clone());
        if !out.is_empty() {
            match std::fs::write(&out, report.to_json()) {
                Ok(()) => godot_print!("rheo_gpu: report {out}"),
                Err(e) => godot_error!("rheo_gpu: cannot write {out}: {e}"),
            }
        }
        let failures = report.failures();
        godot_print!(
            "rheo_gpu: {} tests, {failures} failures",
            report.tests.len()
        );
        self.base()
            .get_tree()
            .quit_ex()
            .exit_code(exit_code(failures))
            .done();
    }
}

/// The process exit code for `failures`: 0, or the count clamped to 1..=255 (exit codes are
/// one byte on Unix; 256 failures must not read as success).
fn exit_code(failures: usize) -> i32 {
    if failures == 0 {
        0
    } else {
        i32::try_from(failures.min(255)).unwrap_or(255)
    }
}

/// The folder of the report file, for failed captures.
fn out_dir(out: &str) -> String {
    std::path::Path::new(out)
        .parent()
        .map_or_else(|| ".".to_owned(), |p| p.display().to_string())
}

fn print_result(result: &TestResult) {
    let verdict = match (result.passed, result.blessed) {
        (_, true) => "BLESSED",
        (true, false) => "PASS",
        (false, false) => "FAIL",
    };
    godot_print!(
        "rheo_gpu: {verdict} {}/{}: {}",
        result.suite,
        result.name,
        result.detail
    );
}

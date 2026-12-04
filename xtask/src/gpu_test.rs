//! Windowed kernel and image tests (WT-079): `cargo xtask gpu-test`.
//!
//! Run it under the `gpu` lock: `cargo xtask locked gpu -- cargo xtask gpu-test`. It takes the
//! `godot` lock itself around the steps that share `.godot/` and `tests/itest/bin/`, so the lock
//! order is always `gpu`, then `godot`.
//!
//! Steps:
//! 1. check the Debug Draw 3D telemetry opt-out (no window opens without it);
//! 2. build `rheo_itest` and check that `librheo` is built (`cargo xtask build`);
//! 3. under the `godot` lock: copy the `rheo_itest` library, import the project headless (so new
//!    kernels are imported), and run `tests/gpu/runner.tscn` with a window;
//! 4. print the path of the JSON report and pass the failure count on as the exit code.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{build, godot, locked};

/// A rendering driver for `--rendering-driver`.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Driver {
    /// Metal (macOS arm64).
    Metal,
    /// Vulkan: `MoltenVK` on macOS, the system driver (or lavapipe) on Linux.
    Vulkan,
    /// Direct3D 12 (Windows).
    D3d12,
}

impl Driver {
    fn name(self) -> &'static str {
        match self {
            Self::Metal => "metal",
            Self::Vulkan => "vulkan",
            Self::D3d12 => "d3d12",
        }
    }

    /// The default driver of this OS.
    pub fn default_for_host() -> Self {
        if cfg!(target_os = "macos") {
            Self::Metal
        } else if cfg!(target_os = "windows") {
            Self::D3d12
        } else {
            Self::Vulkan
        }
    }
}

/// Godot's `--render-thread` mode.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum RenderThread {
    /// The render thread is the main thread (the project's default).
    Safe,
    /// The render thread is a thread of its own.
    Separate,
}

/// What one Godot run of the GPU runner does.
#[derive(Clone)]
pub struct Options {
    /// Suites, comma-separated: `kernels`, `images`, `cost`.
    pub suites: String,
    /// The driver; `None` means the host default.
    pub driver: Option<Driver>,
    /// Write the reference images instead of comparing (one file per test and back end).
    pub bless: bool,
    /// The JSON report path; `None` means `$TMPDIR/rheo-gpu/<time>-<suites>.json`.
    pub out: Option<PathBuf>,
    /// Godot's render thread mode (`safe` or `separate`); `None` means the project's setting.
    /// The driver suite runs under both (WT-078).
    pub render_thread: Option<RenderThread>,
    /// Extra arguments for the runner (cost-run settings).
    pub extra: Vec<String>,
    /// The command line as the user typed it, for the evidence row.
    pub command: String,
}

/// `cargo xtask gpu-test`.
pub fn run(root: &Path, options: &Options) -> Result<(), String> {
    let failures = run_suites(root, options)?;
    if failures == 0 {
        println!("xtask gpu-test: all tests passed");
        Ok(())
    } else {
        Err(format!("{failures} GPU test(s) failed"))
    }
}

/// Runs the GPU runner and returns its exit code (the failure count).
pub fn run_suites(root: &Path, options: &Options) -> Result<i32, String> {
    if !locked::is_held("gpu") {
        return Err(
            "GPU runs need the gpu lock: `cargo xtask locked gpu -- cargo xtask gpu-test` \
             (or `... -- cargo xtask bench`)"
                .to_owned(),
        );
    }
    godot::check_telemetry_opt_out()?;
    let godot_bin = godot::binary()?;
    check_rheo_built(root)?;
    let itest = build_itest(root)?;
    let out = match &options.out {
        Some(p) => p.clone(),
        None => default_out(&options.suites)?,
    };
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let driver = options.driver.unwrap_or_else(Driver::default_for_host);
    let mut args: Vec<String> = vec![
        "--rendering-driver".into(),
        driver.name().into(),
        "--resolution".into(),
        "640x360".into(),
        // A covered window draws no frames on macOS, which stalls image tests and cost runs.
        "--always-on-top".into(),
        "res://tests/gpu/runner.tscn".into(),
        "--".into(),
        format!("--suite={}", options.suites),
        format!("--out={}", out.display()),
        format!("--commit={}", commit(root)),
        format!("--command={}", options.command),
        format!("--expect-driver={}", driver.name()),
    ];
    if options.bless {
        args.push("--bless".into());
    }
    // Pin scene time for image tests: every frame advances exactly 1/60 s, so a capture after a
    // fixed frame count is at the same scene time everywhere. Never for cost runs, which must
    // run at the display's real pace.
    let suites: Vec<&str> = options.suites.split(',').collect();
    if suites.contains(&"images") && !suites.contains(&"cost") {
        args.splice(0..0, ["--fixed-fps".to_owned(), "60".to_owned()]);
    }
    match options.render_thread {
        Some(RenderThread::Safe) => {
            args.splice(0..0, ["--render-thread".to_owned(), "safe".to_owned()]);
        }
        Some(RenderThread::Separate) => {
            args.splice(0..0, ["--render-thread".to_owned(), "separate".to_owned()]);
        }
        None => {}
    }
    args.extend(options.extra.iter().cloned());

    let lock = locked::acquire(root, "godot")?;
    install_itest(root, &itest)?;
    let import = godot::run(&godot_bin, root, &["--headless".into(), "--import".into()])?;
    if import != 0 {
        return Err(format!("headless import failed with exit code {import}"));
    }
    println!("xtask gpu-test: {} {}", godot_bin.display(), args.join(" "));
    let code = godot::run(&godot_bin, root, &args)?;
    drop(lock);
    println!("xtask gpu-test: report {}", out.display());
    if !out.exists() {
        return Err(format!(
            "Godot exited with {code} and wrote no report (crash, or no rendering device?)"
        ));
    }
    Ok(code)
}

/// `$TMPDIR/rheo-gpu/<unix time>-<suites>.json`, outside the repository.
fn default_out(suites: &str) -> Result<PathBuf, String> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    Ok(std::env::temp_dir()
        .join("rheo-gpu")
        .join(format!("{secs}-{}.json", suites.replace(',', "-"))))
}

/// The short commit, with "+ uncommitted" when the working copy has changes (read-only git).
fn commit(root: &Path) -> String {
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    };
    let head = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".into());
    match git(&["status", "--porcelain"]) {
        Some(s) if s.is_empty() => head,
        Some(_) => format!("{head} + uncommitted"),
        None => format!("{head} (working-copy state unknown: git status failed)"),
    }
}

/// The platform's file name of a cdylib.
pub fn library_file(name: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{name}.dll")
    } else if cfg!(target_os = "macos") {
        format!("lib{name}.dylib")
    } else {
        format!("lib{name}.so")
    }
}

/// `librheo` must be built: Godot loads it with the project.
fn check_rheo_built(root: &Path) -> Result<(), String> {
    let lib = root
        .join("addons/rheo/bin/debug")
        .join(library_file("rheo"));
    if lib.exists() {
        Ok(())
    } else {
        Err(format!(
            "{} is missing; run `cargo xtask locked build -- cargo xtask build` first",
            lib.display()
        ))
    }
}

/// Builds `rheo_itest` (debug) and returns the built library's path.
fn build_itest(root: &Path) -> Result<PathBuf, String> {
    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()))
        .current_dir(root)
        .args(["build", "--package", "rheo_itest"])
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !status.success() {
        return Err("cargo build -p rheo_itest failed".to_owned());
    }
    Ok(build::target_dir(root)?
        .join("debug")
        .join(library_file("rheo_itest")))
}

/// Copies the `rheo_itest` library to `tests/itest/bin/`, replacing the file (see `build.rs`).
pub fn install_itest(root: &Path, from: &Path) -> Result<(), String> {
    let dir = root.join("tests/itest/bin");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let to = dir.join(library_file("rheo_itest"));
    if to.exists() {
        std::fs::remove_file(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    std::fs::copy(from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
    Ok(())
}

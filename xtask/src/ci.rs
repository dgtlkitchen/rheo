//! `cargo xtask ci …`: the steps CI runs, so that they also run on a developer's machine, and
//! the tools around them (WT-097, RQ-72). The workflows in `.github/workflows/` call one step at
//! a time, which keeps their timings apart; without a step, a job runs all of its steps.
//!
//! The Godot steps take the `build`, `godot` and `gpu` locks themselves, unless the caller holds
//! them already (AGENTS.md).

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::{Subcommand, ValueEnum};

use crate::{build, check, godot, gpu_test, locked};

mod audit;
#[cfg(test)]
mod skip_rules;

/// What `cargo xtask ci` does.
#[derive(Subcommand)]
pub enum Job {
    /// The steps of rust.yml.
    Rust {
        /// One step (default: all, in order).
        step: Option<RustStep>,
    },
    /// The steps of godot.yml, in headless Godot (`$GODOT`, or `godot` on the PATH).
    Godot {
        /// One step (default: all, in order).
        step: Option<GodotStep>,
    },
    /// cargo-deny's advisory check, run weekly by deny.yml.
    Advisories,
    /// Load a packaged library in headless Godot, as release.yml does after `xtask package`.
    /// Replaces the files in addons/rheo/bin/debug/.
    ReleaseLoad {
        /// Which of the two packaged libraries.
        variant: Variant,
    },
    /// Show where recent CI runs spent their time (needs `gh`).
    Audit {
        /// How many successful runs to read (at most 100).
        #[arg(long, default_value_t = 50)]
        runs: u32,
    },
    /// Start the manual runs of rust.yml and godot.yml (needs `gh`).
    Dispatch {
        /// The operating systems.
        #[arg(long, value_enum, default_value = "linux")]
        os: Os,
        /// Also run the GPU kernel and image tests on lavapipe.
        #[arg(long)]
        gpu: bool,
        /// The branch or tag to run.
        #[arg(long = "ref", default_value = "main")]
        git_ref: String,
    },
}

/// The steps of rust.yml.
#[derive(Clone, Copy, ValueEnum)]
pub enum RustStep {
    /// rustfmt.
    Fmt,
    /// clippy, the default build and the release variant without editor code.
    Clippy,
    /// nextest, ci profile.
    Tests,
    /// Doctests.
    Doctests,
    /// `cargo xtask check`.
    Check,
    /// cargo-deny: bans, licences and sources.
    Deny,
}

/// The steps of godot.yml.
#[derive(Clone, Copy, ValueEnum)]
pub enum GodotStep {
    /// librheo into addons/rheo/bin/debug/ and `rheo_itest` into tests/itest/bin/.
    Build,
    /// The headless import: no errors, and project.godot unchanged.
    Import,
    /// `rheo_itest` on the default physics engine.
    Test,
    /// The physics tests again on Jolt Physics.
    Jolt,
}

/// The operating systems of a manual run.
#[derive(Clone, Copy, ValueEnum)]
pub enum Os {
    Linux,
    Windows,
    Macos,
    All,
}

/// The two libraries a release packages.
#[derive(Clone, Copy, ValueEnum)]
pub enum Variant {
    /// The optimised library with the editor classes.
    Debug,
    /// The release library, without editor code.
    Release,
}

/// Runs `cargo xtask ci …`.
pub fn run(root: &Path, job: Job) -> Result<(), String> {
    match job {
        Job::Rust { step } => each(step, |s| rust(root, s)),
        Job::Godot { step } => each(step, |s| godot_step(root, s)),
        Job::Advisories => cargo(root, &["deny", "check", "advisories"]),
        Job::ReleaseLoad { variant } => release_load(root, variant),
        Job::Audit { runs } => audit::run(root, runs),
        Job::Dispatch { os, gpu, git_ref } => dispatch(root, os, gpu, &git_ref),
    }
}

/// Runs `one`, or every step in order, stopping at the first failure.
fn each<S: ValueEnum + Copy>(
    one: Option<S>,
    run: impl Fn(S) -> Result<(), String>,
) -> Result<(), String> {
    match one {
        Some(step) => run(step),
        None => S::value_variants().iter().try_for_each(|&s| run(s)),
    }
}

fn rust(root: &Path, step: RustStep) -> Result<(), String> {
    match step {
        RustStep::Fmt => cargo(root, &["fmt", "--all", "--check"]),
        RustStep::Clippy => clippy(root, &["--locked"]),
        RustStep::Tests => cargo(
            root,
            &[
                "nextest",
                "run",
                "--workspace",
                "--locked",
                "--profile",
                "ci",
                "--no-tests=pass",
            ],
        ),
        RustStep::Doctests => cargo(root, &["test", "--workspace", "--doc", "--locked"]),
        RustStep::Check => check::run(root, None),
        RustStep::Deny => cargo(root, &["deny", "check", "bans", "licenses", "sources"]),
    }
}

/// Both clippy runs: the default build, and the release variant without editor code.
pub fn clippy(root: &Path, extra: &[&str]) -> Result<(), String> {
    for what in [
        &["--workspace", "--all-targets"][..],
        &["-p", "rheo", "--no-default-features"][..],
    ] {
        let mut args = vec!["clippy"];
        args.extend_from_slice(what);
        args.extend_from_slice(extra);
        args.extend_from_slice(&["--", "-D", "warnings"]);
        cargo(root, &args)?;
    }
    Ok(())
}

fn godot_step(root: &Path, step: GodotStep) -> Result<(), String> {
    match step {
        GodotStep::Build => {
            {
                let _build = lock(root, "build")?;
                build::run(false, false)?;
            }
            build_itest(root)
        }
        GodotStep::Import => {
            let godot = headless_godot()?;
            let _godot = lock(root, "godot")?;
            import(root, &godot)
        }
        GodotStep::Test => {
            let godot = headless_godot()?;
            let _godot = lock(root, "godot")?;
            itest(root, &godot, &[])
        }
        GodotStep::Jolt => {
            let godot = headless_godot()?;
            // GPU runs read the same engine choice, so both locks, in the order gpu, godot.
            let _gpu = lock(root, "gpu")?;
            let _godot = lock(root, "godot")?;
            jolt(root, &godot)
        }
    }
}

/// Builds `rheo_itest` and puts its library where `tests/itest/` loads it from.
fn build_itest(root: &Path) -> Result<(), String> {
    cargo(root, &["build", "--package", "rheo_itest", "--locked"])?;
    let built = build::target_dir(root)?
        .join("debug")
        .join(gpu_test::library_file("rheo_itest"));
    let _godot = lock(root, "godot")?;
    gpu_test::install_itest(root, &built)
}

/// The pinned Godot, once the Debug Draw 3D telemetry opt-out is set (addons/README.md).
fn headless_godot() -> Result<PathBuf, String> {
    godot::check_telemetry_opt_out()?;
    godot::binary()
}

/// Imports the project. Fails on any engine or script error, whatever the exit code, and if the
/// import changed project.godot.
fn import(root: &Path, godot: &Path) -> Result<(), String> {
    let project = root.join("project.godot");
    let before = std::fs::read(&project).map_err(|e| format!("project.godot: {e}"))?;
    let output = Command::new(godot)
        .arg("--path")
        .arg(root)
        .args(["--headless", "--import"])
        .output()
        .map_err(|e| format!("cannot run {}: {e}", godot.display()))?;
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    print!("{log}");
    if !output.status.success() {
        return Err(format!("headless import failed: {}", output.status));
    }
    let errors = error_lines(&log);
    if errors > 0 {
        return Err(format!("headless import printed {errors} error line(s)"));
    }
    if std::fs::read(&project).map_err(|e| format!("project.godot: {e}"))? != before {
        return Err("the import changed project.godot".to_owned());
    }
    Ok(())
}

/// The lines of an import log that report an engine or script error.
fn error_lines(log: &str) -> usize {
    log.lines()
        .filter(|line| line.starts_with("ERROR:") || line.contains("SCRIPT ERROR"))
        .count()
}

/// Runs `tests/itest/runner.tscn`; its exit code counts the failures.
fn itest(root: &Path, godot: &Path, user_args: &[&str]) -> Result<(), String> {
    let mut args = vec!["--headless", "res://tests/itest/runner.tscn"];
    if !user_args.is_empty() {
        args.push("--");
        args.extend_from_slice(user_args);
    }
    headless(root, godot, &args)
}

/// The adapter tests once more on Jolt Physics (spec §8.2, RQ-60). The default engine is
/// restored whatever happens.
fn jolt(root: &Path, godot: &Path) -> Result<(), String> {
    const SELECT: [&str; 3] = ["--headless", "-s", "res://tests/itest/physics_engine.gd"];
    let mut select = SELECT.to_vec();
    select.extend_from_slice(&["--", "Jolt Physics"]);
    let tests = headless(root, godot, &select).and_then(|()| {
        itest(
            root,
            godot,
            &[
                "--physics-engine=Jolt Physics",
                "--only=test_physics,test_examples",
            ],
        )
    });
    let restored = headless(root, godot, &SELECT);
    tests.and(restored)
}

fn headless(root: &Path, godot: &Path, args: &[&str]) -> Result<(), String> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    match godot::run(godot, root, &args)? {
        0 => Ok(()),
        code => Err(format!("godot {} exited with {code}", args.join(" "))),
    }
}

/// The headless runs of a release (RQ-41): the editor-enabled library with every test, then the
/// release library. The editor binary only loads the `.debug` entries, so each library is put in
/// that place; the release library has no editor classes, so only the runtime tests run on it.
fn release_load(root: &Path, variant: Variant) -> Result<(), String> {
    let godot = headless_godot()?;
    let folder = match variant {
        Variant::Debug => "debug",
        Variant::Release => "release",
    };
    {
        let _build = lock(root, "build")?;
        build::hide_target(root)?;
        replace_libraries(
            &root.join("target/package/libs").join(folder),
            &root.join("addons/rheo/bin/debug"),
        )?;
    }
    build_itest(root)?;
    let _gpu = lock(root, "gpu")?;
    let _godot = lock(root, "godot")?;
    match variant {
        Variant::Debug => {
            import(root, &godot)?;
            itest(root, &godot, &[])?;
            jolt(root, &godot)
        }
        Variant::Release => itest(root, &godot, &["--only=test_physics"]),
    }
}

/// Removes the libraries in `to` and copies those of `from` there.
fn replace_libraries(from: &Path, to: &Path) -> Result<(), String> {
    let files = |dir: &Path| -> Result<Vec<PathBuf>, String> {
        let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| !n.to_string_lossy().starts_with('.'))
            })
            .collect())
    };
    let new = files(from)?;
    if new.is_empty() {
        return Err(format!(
            "{} is empty; run `cargo xtask package` first",
            from.display()
        ));
    }
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for old in files(to)? {
        std::fs::remove_file(&old).map_err(|e| format!("{}: {e}", old.display()))?;
    }
    for file in new {
        let name = file.file_name().ok_or("a library without a name")?;
        std::fs::copy(&file, to.join(name)).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

/// Starts `workflow_dispatch` runs of rust.yml and godot.yml.
fn dispatch(root: &Path, os: Os, gpu: bool, git_ref: &str) -> Result<(), String> {
    let os = os
        .to_possible_value()
        .ok_or("an OS without a name")?
        .get_name()
        .to_owned();
    let os = format!("os={os}");
    let gpu = format!("gpu={gpu}");
    for (workflow, inputs) in [("rust.yml", vec![&os]), ("godot.yml", vec![&os, &gpu])] {
        let mut args = vec!["workflow", "run", workflow, "--ref", git_ref];
        for input in inputs {
            args.extend_from_slice(&["-f", input]);
        }
        tool(root, "gh", &args)?;
    }
    Ok(())
}

/// Takes the lock `name`, unless a caller holds it already.
fn lock(root: &Path, name: &str) -> Result<Option<File>, String> {
    if locked::is_held(name) {
        Ok(None)
    } else {
        locked::acquire(root, name).map(Some)
    }
}

/// `cargo <args>`.
pub fn cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    tool(root, &cargo, args)
}

/// Runs a program from the repository root, echoing the command.
pub fn tool(root: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    let shown = Path::new(program)
        .file_name()
        .map_or_else(|| program.into(), |n| n.to_string_lossy());
    println!("xtask: {shown} {}", args.join(" "));
    let status = Command::new(program)
        .current_dir(root)
        .args(args)
        .status()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{shown} {} failed: {status}", args.join(" ")))
    }
}

#[cfg(test)]
mod tests {
    use super::error_lines;

    #[test]
    fn import_errors_are_found_in_a_log() {
        let log = "WARNING: x\nERROR: broken\n  at: ERROR: inside a line\nfoo SCRIPT ERROR: y\n";
        assert_eq!(error_lines(log), 2);
    }
}

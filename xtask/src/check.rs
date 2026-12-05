//! `cargo xtask check`: Rheo's own checks (modules, frozen names, `references/`, file size, crates,
//! the examples catalogue, the kernels' include stamps, paths that leave the repository).
//!
//! `cargo xtask check` runs all eight; `cargo xtask check <name>` runs one. `cargo xtask check all`
//! runs them and then the external tools: rustfmt, clippy (with and without the editor feature),
//! cargo-deny, gdlint and gdformat.

mod crates;
mod examples;
mod file_size;
mod kernels;
mod modules;
mod names;
mod paths;
mod references;
mod rust_text;

use std::path::{Path, PathBuf};
use std::process::Command;

/// Which check to run.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Which {
    /// The module dependency table of spec §2.1.
    Modules,
    /// `frozen_names.toml` against the code.
    Names,
    /// Nothing under `references/` is tracked, and it holds a `.gdignore`.
    References,
    /// No `.rs` file over 600 lines.
    Size,
    /// Dependencies come from the crate allow-list.
    Crates,
    /// The examples catalogue against the scenes and docs pages.
    Examples,
    /// Every compute kernel's include stamp is up to date.
    Kernels,
    /// Rewrites the kernels' include stamps (after an edit to a `.glslinc`).
    StampKernels,
    /// No home-folder path, and no link that leaves the repository.
    Paths,
    /// The checks above, then fmt, clippy, cargo-deny, gdlint and gdformat.
    All,
}

/// One of Rheo's own checks: it runs from the repository root.
type Check = fn(&Path) -> Violations;

/// A list of problems, one line each.
#[derive(Default)]
pub struct Violations(Vec<String>);

impl Violations {
    /// Adds one problem.
    pub fn push(&mut self, message: String) {
        self.0.push(message);
    }
}

/// Runs the checks named by `which` (all of Rheo's own checks if `None`).
pub fn run(root: &Path, which: Option<Which>) -> Result<(), String> {
    let own: [(&str, Check); 8] = [
        ("modules", modules::run),
        ("names", names::run),
        ("references", references::run),
        ("size", file_size::run),
        ("crates", crates::run),
        ("examples", examples::run),
        ("kernels", kernels::run),
        ("paths", paths::run),
    ];
    let selected: Vec<_> = match which {
        None | Some(Which::All) => own.to_vec(),
        Some(Which::Modules) => vec![own[0]],
        Some(Which::Names) => vec![own[1]],
        Some(Which::References) => vec![own[2]],
        Some(Which::Size) => vec![own[3]],
        Some(Which::Crates) => vec![own[4]],
        Some(Which::Examples) => vec![own[5]],
        Some(Which::Kernels) => vec![own[6]],
        Some(Which::Paths) => vec![own[7]],
        Some(Which::StampKernels) => vec![("stamp-kernels", kernels::stamp as Check)],
    };
    let mut failed = Vec::new();
    for (name, check) in selected {
        let violations = check(root);
        if violations.0.is_empty() {
            println!("check {name}: ok");
        } else {
            for line in &violations.0 {
                eprintln!("{line}");
            }
            eprintln!("check {name}: {} problem(s)", violations.0.len());
            failed.push(name);
        }
    }
    if matches!(which, Some(Which::All)) {
        failed.extend(run_tools(root));
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("failed: {}", failed.join(", ")))
    }
}

/// Runs the external tools of `check all`. Returns the names of those that failed.
fn run_tools(root: &Path) -> Vec<&'static str> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let gd_files = gd_files(root);
    let mut tools: Vec<(&'static str, String, Vec<String>)> = vec![
        ("fmt", cargo.clone(), args(&["fmt", "--all", "--check"])),
        (
            "clippy",
            cargo.clone(),
            args(&[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ]),
        ),
        (
            "clippy (release)",
            cargo.clone(),
            args(&[
                "clippy",
                "-p",
                "rheo",
                "--no-default-features",
                "--",
                "-D",
                "warnings",
            ]),
        ),
        ("deny", cargo, args(&["deny", "check"])),
    ];
    let mut gdlint = vec![];
    gdlint.extend(gd_files.iter().cloned());
    tools.push(("gdlint", "gdlint".to_owned(), gdlint));
    let mut gdformat = vec!["--check".to_owned()];
    gdformat.extend(gd_files);
    tools.push(("gdformat", "gdformat".to_owned(), gdformat));

    let mut failed = Vec::new();
    for (name, program, arguments) in tools {
        println!("check {name}: {program} {}", arguments.join(" "));
        let ok = Command::new(&program)
            .current_dir(root)
            .args(&arguments)
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            eprintln!("check {name}: failed");
            failed.push(name);
        }
    }
    failed
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// Our GDScript files (tracked or new, not ignored), without the dev addons.
fn gd_files(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "-co",
            "--exclude-standard",
            "--",
            "*.gd",
            ":!addons/debug_draw_3d",
            ":!addons/godot_mcp",
        ])
        .output();
    output.map_or_else(
        |_| Vec::new(),
        |o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(str::to_owned)
                .collect()
        },
    )
}

/// Every `.rs` file under `dir`, sorted. A folder that cannot be read is a violation.
pub fn rs_files(dir: &Path, out: &mut Violations) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk(dir, &mut files, out);
    files.retain(|p| p.extension().is_some_and(|e| e == "rs"));
    files.sort();
    files
}

/// Every file under `dir`, unsorted.
pub fn walk(dir: &Path, files: &mut Vec<PathBuf>, out: &mut Violations) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            out.push(format!("{}: {e}", dir.display()));
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, files, out);
        } else {
            files.push(path);
        }
    }
}

/// The 1-based line of byte `offset` in `text`.
pub fn line_of(text: &str, offset: usize) -> usize {
    text.get(..offset)
        .map_or(0, |before| before.bytes().filter(|b| *b == b'\n').count())
        + 1
}

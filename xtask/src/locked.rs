//! `cargo xtask locked <name> -- <command...>`: run a command while holding a named lock.
//!
//! Agents share one working copy (AGENTS.md). Headless Godot shares the `.godot/` import cache,
//! windowed GPU tests share the GPU, and `xtask build` replaces the library Godot loads, so each
//! runs under its lock. The lock is an OS file lock on `.agent_locks/<name>.lock`; the OS drops it
//! when this process exits, so it cannot go stale. The command's exit code is passed through.

use std::fs::{File, OpenOptions};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// The lock names. Add one here and in AGENTS.md together.
pub const NAMES: [&str; 3] = ["godot", "gpu", "build"];

/// Runs `command` while holding the lock `name`. Returns the command's exit code.
pub fn run(root: &Path, name: &str, command: &[String]) -> Result<i32, String> {
    if !NAMES.contains(&name) {
        return Err(format!(
            "unknown lock '{name}' (use one of: {})",
            NAMES.join(", ")
        ));
    }
    let (program, args) = command.split_first().ok_or("no command given after `--`")?;
    let file = open_lock(root, name)?;
    if file.try_lock().is_err() {
        eprintln!("xtask locked: waiting for lock '{name}' (another agent holds it)...");
        let start = Instant::now();
        file.lock()
            .map_err(|e| format!("cannot lock '{name}': {e}"))?;
        eprintln!(
            "xtask locked: got lock '{name}' after {:.1}s",
            start.elapsed().as_secs_f32()
        );
    }
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    drop(file);
    Ok(status.code().unwrap_or(1))
}

/// Opens (creating if needed) `.agent_locks/<name>.lock` under the repository root.
fn open_lock(root: &Path, name: &str) -> Result<File, String> {
    let dir = root.join(".agent_locks");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(format!("{name}.lock"));
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))
}

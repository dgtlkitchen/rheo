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

/// The environment variable that names the locks held by this process and its ancestors,
/// comma-separated. `run` sets it for the command it starts, so a nested `xtask` knows what
/// its callers hold.
pub const HELD_VAR: &str = "RHEO_HELD_LOCKS";

/// The locks held by the calling process tree.
pub fn held() -> Vec<String> {
    std::env::var(HELD_VAR)
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether the calling process tree holds `name`.
pub fn is_held(name: &str) -> bool {
    held().iter().any(|h| h == name)
}

/// Runs `command` while holding the lock `name`. Returns the command's exit code.
pub fn run(root: &Path, name: &str, command: &[String]) -> Result<i32, String> {
    let (program, args) = command.split_first().ok_or("no command given after `--`")?;
    let file = acquire(root, name)?;
    let mut now_held = held();
    now_held.push(name.to_owned());
    let status = Command::new(program)
        .args(args)
        .env(HELD_VAR, now_held.join(","))
        .status()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    drop(file);
    Ok(status.code().unwrap_or(1))
}

/// Takes the lock `name`, waiting if another process holds it. The lock is held until the
/// returned file is dropped. Never take a lock the calling process already holds (it would wait
/// for itself): `gpu-test` takes `godot` and expects its caller to hold `gpu`.
pub fn acquire(root: &Path, name: &str) -> Result<File, String> {
    if !NAMES.contains(&name) {
        return Err(format!(
            "unknown lock '{name}' (use one of: {})",
            NAMES.join(", ")
        ));
    }
    if is_held(name) {
        return Err(format!(
            "lock '{name}' is already held by a caller ({HELD_VAR}={}); taking it again would \
             wait forever. The order is gpu, then godot: run GPU tests as \
             `cargo xtask locked gpu -- cargo xtask gpu-test`, never inside `locked godot`",
            held().join(",")
        ));
    }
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
    Ok(file)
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

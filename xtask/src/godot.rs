//! Find and launch the pinned Godot 4.7.2.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The pinned Godot version (setup-godot, the Dockerfile and this file agree).
pub const PINNED: &str = "4.7.2";

/// The Godot binary: `$GODOT` if set, else `godot` on the `PATH`. Its version must be the pin.
pub fn binary() -> Result<PathBuf, String> {
    let godot = std::env::var_os("GODOT").map_or_else(|| PathBuf::from("godot"), PathBuf::from);
    let output = Command::new(&godot)
        .arg("--version")
        .output()
        .map_err(|e| format!("cannot run {} (set GODOT): {e}", godot.display()))?;
    let version = String::from_utf8_lossy(&output.stdout);
    if !version.starts_with(&format!("{PINNED}.stable")) {
        return Err(format!(
            "{} is Godot {}, not the pinned {PINNED}",
            godot.display(),
            version.trim()
        ));
    }
    Ok(godot)
}

/// The editor settings file Godot reads on this OS.
fn editor_settings() -> Option<PathBuf> {
    let minor = PINNED.rsplit_once('.').map_or(PINNED, |(head, _)| head);
    let file = format!("editor_settings-{minor}.tres");
    let dir = if cfg!(target_os = "macos") {
        PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/Godot")
    } else if cfg!(target_os = "windows") {
        PathBuf::from(std::env::var_os("APPDATA")?).join("Godot")
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map_or_else(
            || std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/godot")),
            |x| Some(PathBuf::from(x).join("godot")),
        )?
    };
    Some(dir.join(file))
}

/// Fails unless the Debug Draw 3D telemetry opt-out is set (addons/README.md). Only reads it:
/// a windowed run must never be the first to open the project with the addon's telemetry on.
pub fn check_telemetry_opt_out() -> Result<(), String> {
    let path = editor_settings().ok_or("cannot find the editor settings folder")?;
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let set = text.lines().any(|line| {
        line.split_once('=').is_some_and(|(k, v)| {
            k.trim() == "debug_draw_3d/settings/telemetry_state" && v.trim() == "2"
        })
    });
    if set {
        Ok(())
    } else {
        Err(format!(
            "{} does not set debug_draw_3d/settings/telemetry_state = 2; \
             set it first (addons/README.md) before any windowed run",
            path.display()
        ))
    }
}

/// Runs Godot with `args` in the project at `root` and returns its exit code.
pub fn run(godot: &Path, root: &Path, args: &[String]) -> Result<i32, String> {
    let status = Command::new(godot)
        .arg("--path")
        .arg(root)
        .args(args)
        .status()
        .map_err(|e| format!("cannot run {}: {e}", godot.display()))?;
    Ok(status.code().unwrap_or(1))
}

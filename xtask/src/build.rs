//! Build the host library into addons/rheo/bin/.

use std::path::PathBuf;
use std::process::Command;

/// Builds `rheo` for the host and copies the library to `addons/rheo/bin/<profile>/`.
pub fn run(release: bool) -> Result<(), String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask has no parent folder")?
        .to_path_buf();
    let mut cargo = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()));
    cargo
        .current_dir(&root)
        .args(["build", "--package", "rheo"]);
    if release {
        // Release libraries are what games vendor (RQ-05): no editor crate in them.
        // The editor loads the debug library, which keeps the `editor` feature.
        cargo.args(["--release", "--no-default-features"]);
    }
    let status = cargo
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !status.success() {
        return Err("cargo build failed".to_owned());
    }
    let profile = if release { "release" } else { "debug" };
    let (prefix, ext) = if cfg!(target_os = "windows") {
        ("", "dll")
    } else if cfg!(target_os = "macos") {
        ("lib", "dylib")
    } else {
        ("lib", "so")
    };
    let file = format!("{prefix}rheo.{ext}");
    let from = target_dir(&root)?.join(profile).join(&file);
    let to_dir = root.join("addons/rheo/bin").join(profile);
    std::fs::create_dir_all(&to_dir).map_err(|e| format!("{}: {e}", to_dir.display()))?;
    let to = to_dir.join(&file);
    // Replace the file instead of writing into it: macOS caches a library's code signature per
    // inode, and a library rewritten in place makes the next Godot run die with SIGKILL.
    // Between the remove and the copy the library is briefly missing; the `build` and `godot`
    // locks are separate, so a Godot run started in that window fails to load it and must retry.
    if to.exists() {
        std::fs::remove_file(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    std::fs::copy(&from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
    println!("xtask: {} -> {}", from.display(), to.display());
    Ok(())
}

/// The Cargo target directory, which a user's global config may move (`build.target-dir`).
pub fn target_dir(root: &std::path::Path) -> Result<PathBuf, String> {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()))
        .current_dir(root)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let key = "\"target_directory\":\"";
    let start = text
        .find(key)
        .ok_or("cargo metadata has no target_directory")?
        + key.len();
    let end = text[start..]
        .find('"')
        .ok_or("cargo metadata output is cut off")?
        + start;
    Ok(PathBuf::from(text[start..end].replace("\\\\", "\\")))
}

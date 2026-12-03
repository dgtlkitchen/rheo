//! Build the host library into addons/rheo/bin/.

use std::path::PathBuf;
use std::process::Command;

/// The two halves of a universal macOS library.
const MACOS_TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];

/// Builds `rheo` and puts the library in `addons/rheo/bin/<profile>/`: for the host, or with
/// `universal` for both macOS architectures in one file.
pub fn run(release: bool, universal: bool) -> Result<(), String> {
    if universal && !cfg!(target_os = "macos") {
        return Err("--universal needs macOS (it joins the two slices with lipo)".to_owned());
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask has no parent folder")?
        .to_path_buf();
    let profile = if release { "release" } else { "debug" };
    let to_dir = root.join("addons/rheo/bin").join(profile);
    // Release libraries are what games export with (RQ-05): no editor crate in them. The editor
    // loads the debug library, which keeps the `editor` feature.
    let library = Library {
        release,
        editor: !release,
        universal,
        target_dir: None,
    };
    let to = compile(&root, &library, &to_dir)?;
    println!("xtask: {profile} library -> {}", to.display());
    Ok(())
}

/// Which library to compile.
pub struct Library {
    /// Use the release profile.
    pub release: bool,
    /// Include the editor classes (the `editor` feature).
    pub editor: bool,
    /// Both macOS architectures in one file.
    pub universal: bool,
    /// A Cargo target directory of its own, so that two feature sets do not overwrite each other.
    pub target_dir: Option<PathBuf>,
}

/// The file name of the library on this platform.
pub fn library_file() -> &'static str {
    if cfg!(target_os = "windows") {
        "rheo.dll"
    } else if cfg!(target_os = "macos") {
        "librheo.dylib"
    } else {
        "librheo.so"
    }
}

/// Compiles `library` and writes it into `to_dir`. Returns the written file.
pub fn compile(
    root: &std::path::Path,
    library: &Library,
    to_dir: &std::path::Path,
) -> Result<PathBuf, String> {
    let targets: &[Option<&str>] = if library.universal {
        &[Some(MACOS_TARGETS[0]), Some(MACOS_TARGETS[1])]
    } else {
        &[None]
    };
    hide_target(root)?;
    let profile = if library.release { "release" } else { "debug" };
    let mut built = Vec::new();
    for target in targets {
        cargo_build(root, library, *target)?;
        let mut from = match &library.target_dir {
            Some(dir) => dir.clone(),
            None => target_dir(root)?,
        };
        if let Some(target) = target {
            from.push(target);
        }
        built.push(from.join(profile).join(library_file()));
    }
    std::fs::create_dir_all(to_dir).map_err(|e| format!("{}: {e}", to_dir.display()))?;
    let to = to_dir.join(library_file());
    // Replace the file instead of writing into it: macOS caches a library's code signature per
    // inode, and a library rewritten in place makes the next Godot run die with SIGKILL.
    // Between the remove and the copy the library is briefly missing; the `build` and `godot`
    // locks are separate, so a Godot run started in that window fails to load it and must retry.
    if to.exists() {
        std::fs::remove_file(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    match built.as_slice() {
        [one] => {
            std::fs::copy(one, &to).map_err(|e| format!("{}: {e}", one.display()))?;
        }
        slices => lipo(slices, &to)?,
    }
    Ok(to)
}

/// Marks `target/` so that Godot never scans it. The folder is inside the project (always in CI):
/// a `.gdextension` that Godot found there, such as a staged copy of the addon, would load Rheo a
/// second time, which aborts every run.
pub fn hide_target(root: &std::path::Path) -> Result<(), String> {
    let target = root.join("target");
    std::fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
    let marker = target.join(".gdignore");
    std::fs::write(&marker, b"").map_err(|e| format!("{}: {e}", marker.display()))
}

/// `cargo build` of the `rheo` package, for `target` or for the host.
fn cargo_build(
    root: &std::path::Path,
    library: &Library,
    target: Option<&str>,
) -> Result<(), String> {
    let mut cargo = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()));
    cargo.current_dir(root).args(["build", "--package", "rheo"]);
    if library.release {
        cargo.arg("--release");
    }
    if !library.editor {
        cargo.arg("--no-default-features");
    }
    if let Some(dir) = &library.target_dir {
        cargo.arg("--target-dir").arg(dir);
    }
    if let Some(target) = target {
        cargo.args(["--target", target]);
    }
    let status = cargo
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("cargo build failed".to_owned())
    }
}

/// Joins single-architecture libraries into one universal library at `to`.
fn lipo(slices: &[PathBuf], to: &std::path::Path) -> Result<(), String> {
    let status = Command::new("lipo")
        .arg("-create")
        .args(slices)
        .arg("-output")
        .arg(to)
        .status()
        .map_err(|e| format!("cannot run lipo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("lipo failed".to_owned())
    }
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

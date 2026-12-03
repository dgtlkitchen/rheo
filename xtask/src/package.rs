//! `cargo xtask package`: the release zip for three platforms (spec §2.5, RQ-02, RQ-05).
//!
//! Two steps, because each platform builds its own libraries:
//!
//! 1. `cargo xtask package`, on every platform, writes that platform's two libraries into
//!    `target/package/libs/`: `release/`, without editor code, which a game exports with; and
//!    `debug/`, the same release profile with the editor classes, which a game's editor loads
//!    (the `.debug` keys of `rheo.gdextension`). macOS builds both architectures.
//! 2. `cargo xtask package --from <folder>`, once, with every platform's files in one folder:
//!    it refuses an `addons/rheo/` that differs from HEAD, stages its tracked files and the
//!    libraries under `target/package/stage/`, writes the staged `VERSION` (its tree hash covers
//!    `bin/release/`, never `bin/debug/`) and `addons/rheo/SHA256SUMS` (every other file, both
//!    library folders, paths from the project root), and zips them with the system `zip`. A copy
//!    of the list goes beside the zip. The repository's own `VERSION` is not touched.
//!
//! The zip unpacks into a project root. The same staged files give the same zip bytes: the files
//! are added in sorted order, with a fixed time and without the extra attributes (`zip -X`).

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use crate::{build, hash};

/// The library of every platform a release holds (Windows x64, macOS universal, Linux x64).
const LIBRARIES: [&str; 3] = ["rheo.dll", "librheo.dylib", "librheo.so"];
/// The two library folders of `addons/rheo/bin/`.
const VARIANTS: [&str; 2] = ["release", "debug"];
const ADDON: &str = "addons/rheo";
/// The name of the sums list, which the package puts in `addons/rheo/` (RQ-47).
const SUMS: &str = "SHA256SUMS";
/// The time stamped on every packed file: 2000-01-01 00:00 UTC.
const PACKED_AT: Duration = Duration::from_hours(262_968);

/// Builds this platform's libraries, or with `from` writes the release zip.
pub fn run(root: &Path, from: Option<&Path>) -> Result<(), String> {
    match from {
        None => build_libraries(root),
        Some(from) => assemble(root, from),
    }
}

/// Step 1: this platform's `release/` and `debug/` libraries into `target/package/libs/`.
fn build_libraries(root: &Path) -> Result<(), String> {
    let libs = output_dir(root)?.join("libs");
    remove_dir(&libs)?;
    let universal = cfg!(target_os = "macos");
    for variant in VARIANTS {
        let editor = variant == "debug";
        // A target directory of its own for the editor build: both use the release profile and
        // would otherwise overwrite each other.
        let target_dir = if editor {
            Some(build::target_dir(root)?.join("package-editor"))
        } else {
            None
        };
        let library = build::Library {
            release: true,
            editor,
            universal,
            target_dir,
        };
        let written = build::compile(root, &library, &libs.join(variant))?;
        println!("xtask package: {}", written.display());
    }
    Ok(())
}

/// Step 2: stages the addon with the libraries in `from` and zips it.
fn assemble(root: &Path, from: &Path) -> Result<(), String> {
    let missing = missing_libraries(from);
    if !missing.is_empty() {
        return Err(format!(
            "{}: missing {}",
            from.display(),
            missing.join(", ")
        ));
    }
    require_clean_addon(root)?;
    for name in ["LICENSE", "NOTICE"] {
        if read(&root.join(name))? != read(&root.join(ADDON).join(name))? {
            return Err(format!("{ADDON}/{name} differs from {name}"));
        }
    }
    let version = hash::release_version(root)?;
    let out = output_dir(root)?;
    let stage = out.join("stage");
    remove_dir(&stage)?;

    let mut files = Vec::new();
    for file in tracked_files(root)? {
        if file != format!("{ADDON}/VERSION") {
            copy(&root.join(&file), &stage.join(&file))?;
            files.push(file);
        }
    }
    for variant in VARIANTS {
        for library in LIBRARIES {
            let file = format!("{ADDON}/bin/{variant}/{library}");
            copy(&from.join(variant).join(library), &stage.join(&file))?;
            files.push(file);
        }
    }
    let addon = stage.join(ADDON);
    let tree_hash = hash::tree_hash(&addon)?;
    let version_file = format!("{ADDON}/VERSION");
    write(
        &stage.join(&version_file),
        hash::version_text(root, &version, &tree_hash).as_bytes(),
    )?;
    files.push(version_file);
    files.sort();

    let mut sums = String::new();
    for file in &files {
        sums.push_str(&sum_line(&read(&stage.join(file))?, file));
    }
    let sums_file = format!("{ADDON}/{SUMS}");
    write(&stage.join(&sums_file), sums.as_bytes())?;
    files.push(sums_file);
    files.sort();

    let name = format!("rheo-{version}.zip");
    let zip = out.join(&name);
    pack(&stage, &files, &zip)?;
    write(
        &out.join(format!("{name}.sha256")),
        sum_line(&read(&zip)?, &name).as_bytes(),
    )?;
    write(&out.join(SUMS), sums.as_bytes())?;
    println!(
        "xtask package: {} ({} files, tree {tree_hash})",
        zip.display(),
        files.len()
    );
    Ok(())
}

/// `target/package/`, inside the hidden `target/` (see [`build::hide_target`]).
fn output_dir(root: &Path) -> Result<PathBuf, String> {
    build::hide_target(root)?;
    let out = root.join("target/package");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(out)
}

/// Fails if `addons/rheo/` differs from HEAD. The files are packed from the working copy while
/// `VERSION` names the commit, so the two must agree.
fn require_clean_addon(root: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            ADDON,
        ])
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        return Err("git status failed".to_owned());
    }
    let changes = String::from_utf8_lossy(&output.stdout);
    if changes.trim().is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{ADDON} differs from the commit that VERSION would name; commit or remove:\n{}",
            changes.trim_end()
        ))
    }
}

/// The `variant/library` files that `from` does not hold.
fn missing_libraries(from: &Path) -> Vec<String> {
    VARIANTS
        .iter()
        .flat_map(|variant| LIBRARIES.iter().map(move |lib| format!("{variant}/{lib}")))
        .filter(|file| !from.join(file).is_file())
        .collect()
}

/// One line of a `sha256sum -c` list.
fn sum_line(bytes: &[u8], path: &str) -> String {
    format!("{}  {path}\n", hash::hex(&Sha256::digest(bytes)))
}

/// The files git tracks under `addons/rheo/`, so no editor temp file or local build is packed.
fn tracked_files(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--", ADDON])
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() || output.stdout.is_empty() {
        return Err(format!("git lists no files under {ADDON}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .split_terminator('\0')
        .map(str::to_owned)
        .collect())
}

/// Zips `files` (relative to `stage`) into `zip`, reproducibly.
fn pack(stage: &Path, files: &[String], zip: &Path) -> Result<(), String> {
    for file in files {
        let path = stage.join(file);
        std::fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|f| f.set_modified(SystemTime::UNIX_EPOCH + PACKED_AT))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    if zip.exists() {
        std::fs::remove_file(zip).map_err(|e| format!("{}: {e}", zip.display()))?;
    }
    let mut child = Command::new("zip")
        .current_dir(stage)
        // Zip stores local time.
        .env("TZ", "UTC")
        .args(["-X", "-q"])
        .arg(zip)
        .arg("-@")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run zip: {e}"))?;
    let list = files.join("\n");
    child
        .stdin
        .take()
        .ok_or("zip has no standard input")?
        .write_all(list.as_bytes())
        .map_err(|e| format!("cannot write the file list to zip: {e}"))?;
    let status = child.wait().map_err(|e| format!("zip: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("zip failed".to_owned())
    }
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", from.display()))
}

fn remove_dir(dir: &PathBuf) -> Result<(), String> {
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{missing_libraries, sum_line};

    #[test]
    fn an_empty_folder_misses_all_six_libraries() {
        let nowhere = std::path::Path::new("/nonexistent-rheo-package");
        assert_eq!(missing_libraries(nowhere).len(), 6);
    }

    #[test]
    fn sum_lines_are_sha256sum_format() {
        assert_eq!(
            sum_line(b"abc", "a/b"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a/b\n"
        );
    }
}

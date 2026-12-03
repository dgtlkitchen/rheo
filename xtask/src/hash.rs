//! The VERSION tree hash (spec §2.4, RQ-05).
//!
//! `cargo xtask hash` writes `addons/rheo/VERSION`; `cargo xtask hash --check` recomputes it and
//! fails on a mismatch, which is what a game runs over its vendored copy.
//!
//! The file holds three lines: `version = "<semver>"`, `commit = "<git HEAD when written>"` and
//! `tree_hash = "<hex>"`. The tree hash is computed so another tool can reproduce it:
//!
//! 1. Take every file under `addons/rheo/` except `VERSION` itself, `SHA256SUMS` (the list a
//!    release package writes there, which names `VERSION`), anything under `bin/debug/` (the
//!    library with editor code) and files named `.DS_Store`. Release libraries under
//!    `bin/release/` are included.
//! 2. Write each path relative to `addons/rheo/` with `/` separators, and sort the paths by their
//!    UTF-8 bytes.
//! 3. For each file, in that order, feed `<path>\0<lowercase hex SHA-256 of its bytes>\n` into one
//!    SHA-256. The tree hash is that digest in lowercase hex.
//!
//! File bytes are hashed as they are on disk, not as git tracks them: an untracked or ignored file
//! under `addons/rheo/` (a local `bin/release/`, an editor temp file) changes the hash, so write
//! and check it from a clean tree. `.gitattributes` keeps text files at LF on every platform, so a
//! checkout on any OS gives the same hash; a game that vendors the addon needs the same `eol=lf`
//! rule for its copy. `/addons/rheo/bin/*` is git-ignored here, so the VERSION committed in this
//! repository covers no release libraries: packaging must rewrite it after placing them.
//!
//! `commit` is the git HEAD when the file was written, so in a commit that contains VERSION it
//! names that commit's parent: a file cannot hold the id of the commit it is part of.

use std::path::Path;
use std::process::Command;

use sha2::{Digest, Sha256};

use crate::check::{Violations, walk};

const ADDON: &str = "addons/rheo";
const VERSION_FILE: &str = "addons/rheo/VERSION";

/// Writes `VERSION`, or with `check` compares it with a fresh computation.
pub fn run(root: &Path, check: bool) -> Result<(), String> {
    let version = release_version(root)?;
    let tree_hash = tree_hash(&root.join(ADDON))?;
    if check {
        let current = std::fs::read_to_string(root.join(VERSION_FILE))
            .map_err(|e| format!("{VERSION_FILE}: {e}"))?;
        let expect_version = format!("version = \"{version}\"");
        let expect_hash = format!("tree_hash = \"{tree_hash}\"");
        if !current.lines().any(|l| l == expect_version) {
            return Err(format!("{VERSION_FILE}: version is not {version}"));
        }
        if !current.lines().any(|l| l == expect_hash) {
            return Err(format!(
                "{VERSION_FILE}: tree hash differs; the tree is now {tree_hash}. Run `cargo xtask hash`."
            ));
        }
        println!("xtask hash: {VERSION_FILE} matches ({tree_hash})");
        return Ok(());
    }
    let text = version_text(root, &version, &tree_hash);
    std::fs::write(root.join(VERSION_FILE), &text).map_err(|e| format!("{VERSION_FILE}: {e}"))?;
    println!("xtask hash: {VERSION_FILE}: {version}, {tree_hash}");
    Ok(())
}

/// The workspace version, which `plugin.cfg` must repeat.
pub fn release_version(root: &Path) -> Result<String, String> {
    let version = workspace_version(root)?;
    let plugin_cfg = std::fs::read_to_string(root.join(ADDON).join("plugin.cfg"))
        .map_err(|e| format!("{ADDON}/plugin.cfg: {e}"))?;
    if plugin_cfg
        .lines()
        .any(|l| l.trim() == format!("version=\"{version}\""))
    {
        Ok(version)
    } else {
        Err(format!(
            "{ADDON}/plugin.cfg: version differs from Cargo.toml ({version})"
        ))
    }
}

/// The contents of a VERSION file for a tree with `tree_hash`, written at the current commit.
pub fn version_text(root: &Path, version: &str, tree_hash: &str) -> String {
    let commit = head_commit(root);
    format!("version = \"{version}\"\ncommit = \"{commit}\"\ntree_hash = \"{tree_hash}\"\n")
}

/// The tree hash of `addon` (see the module docs).
pub fn tree_hash(addon: &Path) -> Result<String, String> {
    let mut files = Vec::new();
    let mut problems = Violations::default();
    walk(addon, &mut files, &mut problems);
    let mut entries: Vec<(String, std::path::PathBuf)> = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(addon)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        let parts: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        let path = parts.join("/");
        let skip = path == "VERSION"
            || path == "SHA256SUMS"
            || path.starts_with("bin/debug/")
            || parts.last().is_some_and(|name| name == ".DS_Store");
        if !skip {
            entries.push((path, file));
        }
    }
    entries.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut tree = Sha256::new();
    for (path, file) in &entries {
        let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        tree.update(path.as_bytes());
        tree.update(b"\0");
        tree.update(hex(&Sha256::digest(&bytes)).as_bytes());
        tree.update(b"\n");
    }
    Ok(hex(&tree.finalize()))
}

/// `bytes` as lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

/// `[workspace.package] version` of the root `Cargo.toml`.
fn workspace_version(root: &Path) -> Result<String, String> {
    let text =
        std::fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("Cargo.toml: {e}"))?;
    let mut in_package = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[workspace.package]";
        } else if in_package
            && let Some(value) = line.strip_prefix("version")
            && let Some(value) = value.trim_start().strip_prefix('=')
        {
            return Ok(value.trim().trim_matches('"').to_owned());
        }
    }
    Err("Cargo.toml: no [workspace.package] version".to_owned())
}

/// The commit checked out now, or `none` outside a git checkout.
fn head_commit(root: &Path) -> String {
    Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(
            || "none".to_owned(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_owned(),
        )
}

#[cfg(test)]
mod tests {
    use super::tree_hash;

    #[test]
    fn hash_follows_the_documented_algorithm() {
        let dir = std::env::temp_dir().join(format!("rheo_tree_hash_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin/debug")).ok();
        std::fs::create_dir_all(dir.join("sub")).ok();
        std::fs::write(dir.join("b.txt"), "b").ok();
        std::fs::write(dir.join("sub/a.txt"), "a").ok();
        std::fs::write(dir.join("VERSION"), "ignored").ok();
        std::fs::write(dir.join("SHA256SUMS"), "ignored").ok();
        std::fs::write(dir.join("bin/debug/lib.dylib"), "ignored").ok();
        let got = tree_hash(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        // printf 'b.txt\0<sha256 b>\nsub/a.txt\0<sha256 a>\n' | shasum -a 256
        assert_eq!(
            got.as_deref(),
            Ok("d001beaa1618be0bc90db19aa524e1debcf0f42302d094bc7a636e2ef1bc1cd5")
        );
    }
}

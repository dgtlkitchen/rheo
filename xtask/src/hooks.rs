//! `cargo xtask hooks`: installs the versioned pre-push hook; `cargo xtask hooks pre-push` is
//! what that hook runs (WT-097, RQ-73).
//!
//! The installed `.git/hooks/pre-push` only calls the versioned `.githooks/pre-push`, which runs
//! the checks here and then `git lfs pre-push`, the job of the hook it replaces. The other Git
//! LFS hooks stay as they are. The checks read the working tree, not the pushed commits.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use clap::Subcommand;

use crate::{check, ci};

/// Marks a `pre-push` this command wrote.
const MARKER: &str = "installed by `cargo xtask hooks`";

/// The installed hook. A checkout without the versioned script still uploads its LFS files.
const SHIM: &str = r#"#!/bin/sh
# installed by `cargo xtask hooks`
hook="$(git rev-parse --show-toplevel)/.githooks/pre-push"
if [ -f "$hook" ]; then
  exec sh "$hook" "$@"
fi
exec git lfs pre-push "$@"
"#;

/// A hook to run; without one, `cargo xtask hooks` installs them.
#[derive(Clone, Copy, Subcommand)]
pub enum Action {
    /// The checks of the pre-push hook. Reads git's ref lines from standard input.
    PrePush,
}

/// Runs `cargo xtask hooks`.
pub fn run(root: &Path, action: Option<Action>) -> Result<(), String> {
    match action {
        None => install(root),
        Some(Action::PrePush) => {
            let mut refs = String::new();
            std::io::stdin()
                .read_to_string(&mut refs)
                .map_err(|e| format!("cannot read standard input: {e}"))?;
            pre_push(root, &refs)
        }
    }
}

/// Writes `pre-push` into git's hooks folder. A hook someone else wrote is never overwritten.
fn install(root: &Path) -> Result<(), String> {
    let folder = git(root, &["rev-parse", "--git-path", "hooks"])?;
    let folder = root.join(folder.trim());
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let path = folder.join("pre-push");
    if let Ok(old) = std::fs::read_to_string(&path)
        && !replaceable(&old)
    {
        return Err(format!(
            "{} is neither Git LFS's hook nor ours; merge it by hand",
            path.display()
        ));
    }
    std::fs::write(&path, SHIM).map_err(|e| format!("{}: {e}", path.display()))?;
    make_executable(&path)?;
    println!("xtask hooks: {} -> .githooks/pre-push", path.display());
    Ok(())
}

/// Whether an existing hook may be replaced: ours, or exactly what `git lfs install` writes.
fn replaceable(hook: &str) -> bool {
    let commands: Vec<&str> = hook
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    hook.contains(MARKER)
        || matches!(
            commands.as_slice(),
            [guard, "git lfs pre-push \"$@\""] if guard.starts_with("command -v git-lfs ")
        )
}

#[cfg(unix)]
fn make_executable(path: &PathBuf) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "the unix twin can fail")]
fn make_executable(_: &PathBuf) -> Result<(), String> {
    Ok(())
}

/// rustfmt, clippy, `xtask check`, and gdlint and gdformat on the pushed `.gd` files.
fn pre_push(root: &Path, refs: &str) -> Result<(), String> {
    let pushed = pushed_refs(refs);
    if pushed.is_empty() {
        println!("pre-push: nothing to check");
        return Ok(());
    }
    let start = Instant::now();
    println!("pre-push: checking the working tree (skip with `git push --no-verify`)");
    ci::cargo(root, &["fmt", "--all", "--check"])?;
    ci::clippy(root, &[])?;
    check::run(root, None)?;
    let mut scripts = Vec::new();
    for (local, remote) in pushed {
        scripts.extend(changed_scripts(root, local, remote)?);
    }
    scripts.sort();
    scripts.dedup();
    scripts.retain(|f| root.join(f).is_file());
    if !scripts.is_empty() {
        let files: Vec<&str> = scripts.iter().map(String::as_str).collect();
        ci::tool(root, "gdlint", &files)?;
        let mut args = vec!["--check"];
        args.extend(files);
        ci::tool(root, "gdformat", &args)?;
    }
    println!("pre-push: passed in {:.1} s", start.elapsed().as_secs_f32());
    Ok(())
}

/// The `(local, remote)` commits of the refs being pushed, without deletions. Git gives one line
/// per ref: `<local ref> <local commit> <remote ref> <remote commit>`.
fn pushed_refs(refs: &str) -> Vec<(&str, &str)> {
    refs.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            match fields.as_slice() {
                &[_, local, _, remote] if !is_zero(local) => Some((local, remote)),
                _ => None,
            }
        })
        .collect()
}

/// Git writes a commit that does not exist as all zeros.
fn is_zero(commit: &str) -> bool {
    commit.bytes().all(|b| b == b'0')
}

/// Our `.gd` files that `local` changes against `remote`, or against `origin/main` for a new
/// branch or a remote commit this clone does not have.
fn changed_scripts(root: &Path, local: &str, remote: &str) -> Result<Vec<String>, String> {
    let known = !is_zero(remote) && git(root, &["cat-file", "-e", remote]).is_ok();
    let base = if known {
        remote.to_owned()
    } else {
        git(root, &["merge-base", local, "origin/main"])?
            .trim()
            .to_owned()
    };
    let list = git(
        root,
        &[
            "diff",
            "--name-only",
            "--diff-filter=d",
            &base,
            local,
            "--",
            "*.gd",
            ":!addons/debug_draw_3d",
            ":!addons/godot_mcp",
        ],
    )?;
    Ok(list.lines().map(str::to_owned).collect())
}

/// `git <args>`, read-only.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{SHIM, pushed_refs, replaceable};

    #[test]
    fn deletions_are_not_checked() {
        let zero = "0".repeat(40);
        let refs = format!(
            "(delete) {zero} refs/heads/x abc\nrefs/heads/main def refs/heads/main {zero}\n"
        );
        assert_eq!(pushed_refs(&refs), [("def", zero.as_str())]);
    }

    #[test]
    fn only_our_hook_and_the_lfs_hook_are_replaced() {
        let lfs = "#!/bin/sh\ncommand -v git-lfs >/dev/null 2>&1 || { echo no; exit 2; }\ngit lfs pre-push \"$@\"\n";
        assert!(replaceable(lfs));
        assert!(replaceable(SHIM));
        assert!(!replaceable(
            "#!/bin/sh\n./my-check\ngit lfs pre-push \"$@\"\n"
        ));
    }
}

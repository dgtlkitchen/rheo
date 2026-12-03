//! Nothing tracked under references/ (TQ-20).
//!
//! `references/` holds third-party material that is never committed or shipped. It must be
//! git-ignored, hold a `.gdignore` so Godot never imports it, and have no tracked file.

use std::path::Path;
use std::process::Command;

use super::Violations;

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut violations = Violations::default();

    match Command::new("git")
        .current_dir(root)
        .args(["ls-files", "--", "references"])
        .output()
    {
        Ok(output) if output.status.success() => {
            for file in String::from_utf8_lossy(&output.stdout).lines() {
                violations.push(format!(
                    "{file}: tracked, but references/ is never committed"
                ));
            }
        }
        Ok(output) => violations.push(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
        Err(e) => violations.push(format!("cannot run git: {e}")),
    }

    let ignored = std::fs::read_to_string(root.join(".gitignore"))
        .is_ok_and(|text| text.lines().any(|line| line.trim() == "/references/"));
    if !ignored {
        violations.push(".gitignore: `/references/` is missing".to_owned());
    }

    let folder = root.join("references");
    if folder.is_dir() && !folder.join(".gdignore").is_file() {
        violations
            .push("references/.gdignore is missing: Godot would import the folder".to_owned());
    }
    violations
}

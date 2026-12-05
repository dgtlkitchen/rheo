//! Nothing points outside the repository (RQ-85).
//!
//! Other people clone Rheo, and projects that use it stay unnamed. So no file holds a path into
//! someone's home folder, and no Markdown link leaves the repository. Home paths of tools, such
//! as Cargo's, are the same for everyone and stay allowed.

use std::path::Path;
use std::process::Command;

use super::Violations;

/// Vendored addons keep their upstream text.
const SKIPPED: [&str; 2] = ["addons/debug_draw_3d/", "addons/godot_mcp/"];

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut violations = Violations::default();
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-co", "--exclude-standard", "-z"])
        .output();
    let Ok(output) = output else {
        violations.push("cannot run git".to_owned());
        return violations;
    };
    for file in String::from_utf8_lossy(&output.stdout).split_terminator('\0') {
        if SKIPPED.iter().any(|s| file.starts_with(s)) {
            continue;
        }
        // Binary and deleted files do not read as text.
        let Ok(text) = std::fs::read_to_string(root.join(file)) else {
            continue;
        };
        let markdown = Path::new(file).extension().is_some_and(|e| e == "md");
        for (number, line) in (1_usize..).zip(text.lines()) {
            if names_a_home(line) {
                violations.push(format!("{file}:{number}: a path into a home folder"));
            }
            if markdown && link_targets(line).any(|t| leaves_the_repository(file, t)) {
                violations.push(format!(
                    "{file}:{number}: a link that leaves the repository"
                ));
            }
        }
    }
    violations
}

/// Whether `line` holds a path below someone's home folder. Hidden folders and macOS's
/// `Library`, where tools keep their files, are allowed after a tilde.
fn names_a_home(line: &str) -> bool {
    // Joined here, so that this file does not report itself.
    let tilde = ["~", ""].join("/");
    line.match_indices(&tilde).any(|(at, _)| {
        let starts = line[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let rest = &line[at + tilde.len()..];
        starts
            && rest.starts_with(|c: char| c.is_ascii_alphanumeric())
            && !rest.starts_with("Library/")
    }) || ["Users", "home"].iter().any(|top| {
        let prefix = format!("/{top}/");
        line.match_indices(&prefix).any(|(at, _)| {
            // A path starts here: `res://home/` and `a/home/` do not count.
            let starts = line[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric() && !"/._-".contains(c));
            let rest = &line[at + prefix.len()..];
            starts && rest.starts_with(|c: char| c.is_ascii_alphanumeric())
        })
    })
}

/// The targets of the Markdown links on `line`.
fn link_targets(line: &str) -> impl Iterator<Item = &str> {
    line.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
}

/// Whether `target`, a link in `file`, is a relative path that climbs above the root.
fn leaves_the_repository(file: &str, target: &str) -> bool {
    if target.contains("://") || target.starts_with('#') || target.contains(char::is_whitespace) {
        return false;
    }
    if target.starts_with('~') || target.starts_with("file:") {
        return true;
    }
    if target.starts_with('/') {
        return false;
    }
    let mut depth = file.matches('/').count();
    for part in target
        .split(['#', '?'])
        .next()
        .unwrap_or_default()
        .split('/')
    {
        match part {
            ".." => match depth.checked_sub(1) {
                Some(less) => depth = less,
                None => return true,
            },
            "" | "." => {}
            _ => depth += 1,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{leaves_the_repository, names_a_home};

    #[test]
    fn home_paths_are_found() {
        let checkout = ["~", "Repos", "x"].join("/");
        let absolute = ["", "Users", "someone", "x"].join("/");
        assert!(names_a_home(&checkout));
        assert!(names_a_home(&["see (~", "notes.md)"].join("/")));
        assert!(!names_a_home("~/Library/Application Support/Godot"));
        assert!(!names_a_home("Documentation~/water.md"));
        assert!(names_a_home(&format!("see `{absolute}`")));
        assert!(!names_a_home("~/.cargo/registry"));
        assert!(!names_a_home("res://home/menu.tscn"));
    }

    #[test]
    fn links_may_not_climb_out() {
        assert!(!leaves_the_repository(
            "docs/plans/README.md",
            "../../README.md"
        ));
        assert!(leaves_the_repository(
            "docs/plans/README.md",
            "../../../other/a.md"
        ));
        assert!(leaves_the_repository("README.md", "../a.md"));
        assert!(!leaves_the_repository(
            "README.md",
            "https://example.org/../a"
        ));
    }
}

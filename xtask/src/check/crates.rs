//! The crate allow-list (RQ-07, RQ-20, RQ-21, RQ-32, RQ-43).
//!
//! The list is the "Allow-listed crates" table of `docs/plans/repository_layout.md`. The check asks
//! Cargo for the direct dependencies it resolved (`cargo tree --depth 1`, every feature, target and
//! dependency kind), so the way a manifest spells a dependency does not matter:
//!
//! - a crate from a registry must have a row in the table, under its own name, whatever it is
//!   renamed to;
//! - a path (or git) package must be one of Rheo's own crates, in its folder. This also holds for
//!   the members Cargo reports, because any path dependency inside the repository becomes one.

use std::path::Path;
use std::process::Command;

use super::Violations;

const LAYOUT: &str = "docs/plans/repository_layout.md";
const TABLE_HEADING: &str = "## Allow-listed crates";

/// Rheo's own crates and their folders. A new one is added here with its layout entry.
const MEMBERS: [(&str, &str); 5] = [
    ("rheo", "native/crates/rheo"),
    ("rheo_editor", "native/crates/rheo_editor"),
    ("rheo_itest", "native/crates/rheo_itest"),
    ("rheo_sim", "native/crates/rheo_sim"),
    ("xtask", "xtask"),
];

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut out = Violations::default();
    let layout = std::fs::read_to_string(root.join(LAYOUT)).unwrap_or_else(|e| {
        out.push(format!("{LAYOUT}: {e}"));
        String::new()
    });
    let allowed = allowed_crates(&layout);
    if allowed.is_empty() {
        out.push(format!("{LAYOUT}: no crates under `{TABLE_HEADING}`"));
        return out;
    }
    match direct_dependencies(root, &["--target", "all", "--locked"]) {
        Ok(tree) => inspect(root, &tree, &allowed, &MEMBERS, &mut out),
        Err(e) => out.push(e),
    }
    out
}

/// `cargo tree` of every member and its direct dependencies, one `<depth><package>` line each.
fn direct_dependencies(root: &Path, extra: &[&str]) -> Result<String, String> {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()))
        .current_dir(root)
        .args(["tree", "--workspace", "--all-features", "--no-dedupe"])
        .args(["--edges", "normal,build,dev", "--depth", "1"])
        .args(["--prefix", "depth", "--format", "{p}", "--color", "never"])
        .args(extra)
        .output()
        .map_err(|e| format!("cannot run cargo tree: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "cargo tree failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Reports every package of `tree` that is neither an allow-listed registry crate nor a member.
fn inspect(
    root: &Path,
    tree: &str,
    allowed: &[String],
    members: &[(&str, &str)],
    out: &mut Violations,
) {
    let mut member = "";
    let mut seen_member = false;
    let mut reported = Vec::new();
    for line in tree.lines() {
        let Some((depth, package)) = line.split_at_checked(1) else {
            continue;
        };
        if !matches!(depth, "0" | "1") {
            continue;
        }
        let name = package.split(' ').next().unwrap_or("");
        if depth == "0" {
            member = name;
            seen_member = true;
        }
        let problem = if let Some(source) = source(package) {
            (!is_member(root, name, &source, members)).then(|| {
                format!("`{name}` from {source} is not one of Rheo's crates in its folder")
            })
        } else {
            (depth == "1" && !allowed.iter().any(|a| a == name)).then(|| {
                format!("`{name}` is not in the allow-list of {LAYOUT}; adding a crate is a logged decision")
            })
        };
        if let Some(problem) = problem {
            let line = format!("{member}: {problem}");
            if !reported.contains(&line) {
                reported.push(line);
            }
        }
    }
    if !seen_member {
        out.push("cargo tree listed no workspace member".to_owned());
    }
    for line in reported {
        out.push(line);
    }
}

/// Where a package line says it comes from: nothing for the default registry, else the text in
/// parentheses (a path, a git URL or another registry).
fn source(package: &str) -> Option<String> {
    let package = package.replace(" (proc-macro)", "").replace(" (*)", "");
    let (_, rest) = package.trim_end().split_once(" (")?;
    Some(rest.strip_suffix(')').unwrap_or(rest).to_owned())
}

/// Whether the package `name` at `source` is one of `members`, in its folder under `root`.
fn is_member(root: &Path, name: &str, source: &str, members: &[(&str, &str)]) -> bool {
    members.iter().any(|(member, folder)| {
        *member == name
            && matches!(
                (Path::new(source).canonicalize(), root.join(folder).canonicalize()),
                (Ok(a), Ok(b)) if a == b
            )
    })
}

/// The crate names in the first column of the allow-list table.
fn allowed_crates(layout: &str) -> Vec<String> {
    layout
        .lines()
        .skip_while(|line| line.trim() != TABLE_HEADING)
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|rest| rest.split_once('`'))
        .map(|(name, _)| name.to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{Violations, allowed_crates, direct_dependencies, inspect, source};

    #[test]
    fn reads_the_table_and_the_package_lines() {
        let layout = "## Allow-listed crates\n\n| Crate | V |\n|---|---|\n| `sha2` | 1 |\n\n## Next\n| `no` | 1 |\n";
        assert_eq!(allowed_crates(layout), ["sha2"]);
        assert_eq!(source("sha2 v0.11.3"), None);
        assert_eq!(source("thiserror-impl v2.0.0 (proc-macro) (*)"), None);
        assert_eq!(
            source("a v0.1.0 (/x (1)/a) (*)").as_deref(),
            Some("/x (1)/a")
        );
    }

    /// A scratch workspace with the one member `m`, resolved offline from this workspace's lock.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str, workspace: &str, member: &str) -> Self {
            let top =
                std::env::temp_dir().join(format!("rheo_crates_{name}_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&top);
            let this = Self(top);
            let manifest = format!("[workspace]\nmembers = [\"m\"]\nresolver = \"2\"\n{workspace}");
            this.write("ws/Cargo.toml", &manifest);
            this.package("ws/m", "m", member);
            this.package("ws/references/inside", "inside", "");
            this.package("outside", "outside", "");
            let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.lock");
            std::fs::copy(lock, this.0.join("ws/Cargo.lock")).ok();
            this
        }

        fn package(&self, folder: &str, name: &str, rest: &str) {
            let manifest = format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{rest}"
            );
            self.write(&format!("{folder}/Cargo.toml"), &manifest);
            self.write(&format!("{folder}/src/lib.rs"), "");
        }

        fn write(&self, file: &str, text: &str) {
            let path = self.0.join(file);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).ok();
            }
            std::fs::write(path, text).ok();
        }

        /// The violations when only `allowed` is on the list.
        fn check(&self, allowed: &str) -> Vec<String> {
            let root = self.0.join("ws");
            let mut out = Violations::default();
            match direct_dependencies(&root, &["--offline"]) {
                Ok(tree) => inspect(&root, &tree, &[allowed.to_owned()], &[("m", "m")], &mut out),
                Err(e) => out.push(e),
            }
            out.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Exactly one problem, naming `wanted`.
    fn flags(found: &[String], wanted: &str) {
        assert!(
            found.len() == 1 && found[0].starts_with("m: ") && found[0].contains(wanted),
            "{found:?}"
        );
    }

    #[test]
    fn accepts_a_listed_crate_and_refuses_it_unlisted() {
        let ws = Scratch::new("plain", "", "[dependencies]\nsha2 = \"0.11\"\n");
        assert!(ws.check("sha2").is_empty(), "{:?}", ws.check("sha2"));
        flags(&ws.check("clap"), "`sha2` is not in the allow-list");
    }

    #[test]
    fn sees_a_dotted_workspace_dependency_table() {
        let ws = Scratch::new(
            "dotted",
            "[workspace.dependencies.sha2]\nversion = \"0.11\"\n",
            "[dependencies]\nsha2.workspace = true\n",
        );
        flags(&ws.check("clap"), "`sha2` is not in the allow-list");
    }

    #[test]
    fn sees_through_a_rename() {
        let ws = Scratch::new(
            "rename",
            "",
            "[dependencies]\nsmallvec = { package = \"sha2\", version = \"0.11\" }\n",
        );
        flags(&ws.check("smallvec"), "`sha2` is not in the allow-list");
    }

    #[test]
    fn sees_tables_with_comments_after_the_header() {
        let ws = Scratch::new(
            "comment",
            "[workspace.dependencies] # note\nsha2 = \"0.11\"\n",
            "[dev-dependencies] # x\nsha2.workspace = true\n",
        );
        flags(&ws.check("clap"), "`sha2` is not in the allow-list");
    }

    #[test]
    fn refuses_path_packages_that_are_not_members() {
        for (name, path) in [
            ("inside", "../references/inside"),
            ("outside", "../../outside"),
        ] {
            let ws = Scratch::new(
                name,
                "",
                &format!("[dependencies]\n{name} = {{ path = \"{path}\" }}\n"),
            );
            let found = ws.check(name);
            let wanted = format!("`{name}` from ");
            assert!(
                found
                    .iter()
                    .any(|l| l.starts_with("m: ") && l.contains(&wanted)),
                "{found:?}"
            );
        }
    }
}

//! Tests of the rules that let a push skip the build workflows (WT-097, RQ-68): the
//! `paths-ignore` lists of lint, rust and godot may only name documents that nothing builds,
//! tests or checks. These tests read the workflow files and the repository's own file list.

use std::path::Path;
use std::process::Command;

use crate::catalogue;

/// The workflows a push starts. Their lists must be the same.
const WORKFLOWS: [&str; 3] = ["lint", "rust", "godot"];

/// Documents that `cargo xtask check` reads: `check examples` and `check crates`.
const CHECKED: [&str; 4] = [
    catalogue::CATALOGUE,
    "docs/plans/repository_layout.md",
    "docs/examples/",
    "docs/plans/tasks/",
];

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every `paths-ignore` list of a workflow, one per trigger.
fn ignore_lists(workflow: &str) -> Vec<Vec<String>> {
    let path = root().join(format!(".github/workflows/{workflow}.yml"));
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    parse(&text)
}

fn parse(text: &str) -> Vec<Vec<String>> {
    let mut lists = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim() != "paths-ignore:" {
            continue;
        }
        let mut list = Vec::new();
        while let Some(item) = lines.peek().and_then(|l| l.trim().strip_prefix("- ")) {
            list.push(item.trim_matches(['"', '\'']).to_owned());
            lines.next();
        }
        lists.push(list);
    }
    lists
}

/// GitHub's path filters, for the part of their syntax the lists may use: `**` is any run of
/// characters, `*` any run without a `/`, and everything else is itself.
fn matches(pattern: &str, path: &str) -> bool {
    if let Some(rest) = pattern.strip_prefix("**") {
        return (0..=path.len())
            .filter(|&i| path.is_char_boundary(i))
            .any(|i| matches(rest, &path[i..]));
    }
    if let Some(rest) = pattern.strip_prefix('*') {
        let end = path.find('/').unwrap_or(path.len());
        return (0..=end)
            .filter(|&i| path.is_char_boundary(i))
            .any(|i| matches(rest, &path[i..]));
    }
    let mut wanted = pattern.chars();
    let mut found = path.chars();
    match wanted.next() {
        None => path.is_empty(),
        Some(c) => found.next() == Some(c) && matches(wanted.as_str(), found.as_str()),
    }
}

fn ignored(list: &[String], path: &str) -> bool {
    list.iter().any(|pattern| matches(pattern, path))
}

/// The one list all workflows share.
fn the_list() -> Vec<String> {
    ignore_lists("rust").into_iter().next().unwrap_or_default()
}

#[test]
fn the_matcher_follows_the_filter_syntax() {
    assert!(matches("docs/interviews/**", "docs/interviews/a/b.md"));
    assert!(matches("*.md", "README.md"));
    assert!(!matches("*.md", "docs/README.md"));
    assert!(matches(".claude/**/*.md", ".claude/skills/x/SKILL.md"));
    assert!(!matches("docs/gpu_tests.md", "docs/gpu_testsXmd"));
}

#[test]
fn every_push_workflow_has_the_same_lists() {
    let first = the_list();
    assert_ne!(first, Vec::<String>::new());
    for workflow in WORKFLOWS {
        // One list under `push` and one under `pull_request`.
        assert_eq!(
            ignore_lists(workflow),
            [first.clone(), first.clone()],
            "{workflow}.yml"
        );
    }
    for pattern in &first {
        assert!(
            !pattern.contains(['!', '?', '[', '+']),
            "`{pattern}` uses filter syntax that these tests do not model"
        );
    }
}

#[test]
fn code_and_everything_ci_reads_is_never_skipped() {
    let list = the_list();
    for path in [
        "Cargo.lock",
        "Cargo.toml",
        "rust-toolchain.toml",
        "deny.toml",
        "frozen_names.toml",
        "project.godot",
        ".cargo/config.toml",
        ".config/nextest.toml",
        ".github/workflows/rust.yml",
        ".github/actions/rust-cache/action.yml",
        ".githooks/pre-push",
        "docker/linux.Dockerfile",
        "native/crates/rheo_sim/src/lib.rs",
        "xtask/src/main.rs",
        "addons/rheo/plugin.gd",
        "addons/rheo/README.md",
        "addons/rheo/shaders/compute/new.glsl",
        "examples/100_sky/ex_101_day_in_one_minute.tscn",
        "tests/itest/runner.gd",
        "docs/plans/examples.md",
        "docs/plans/repository_layout.md",
        "docs/plans/tasks/WT-004-time-of-day-and-sky.md",
        "docs/plans/tasks/done/WT-097-ci-overhaul.md",
        "docs/examples/EX-101.md",
    ] {
        assert!(!ignored(&list, path), "{path} would be skipped");
    }
    assert!(ignored(&list, "docs/interviews/24_stack_and_layout.md"));
    assert!(ignored(&list, "README.md"));
}

/// Over the files the repository really holds: only documents outside the checked ones.
#[test]
fn only_unchecked_documents_are_skipped() {
    let output = Command::new("git")
        .current_dir(root())
        .args(["ls-files", "-co", "--exclude-standard", "-z"])
        .output();
    let files = output.map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    let files = files.unwrap_or_default();
    assert!(files.contains("Cargo.lock"), "git lists the repository");
    let list = the_list();
    for path in files.split_terminator('\0').filter(|p| ignored(&list, p)) {
        let document = Path::new(path).extension().is_some_and(|e| e == "md")
            && (!path.contains('/') || path.starts_with("docs/") || path.starts_with(".claude/"));
        let checked = CHECKED.iter().any(|c| path.starts_with(c));
        assert!(document && !checked, "{path} would be skipped");
    }
}

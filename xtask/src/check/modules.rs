//! The module dependency table (spec §2.1).
//!
//! Reads every `.rs` file of `rheo` and `rheo_sim`, strips comments and string literals, and
//! resolves each `crate::`, `super::` and `self::` path to the top-level module it names. A path
//! into a module that the table does not allow is a violation. `rheo_editor::` may appear in
//! `rheo` only at the crate root (`lib.rs`, `entry.rs`), and `rheo::physics` may name no engine
//! server but `PhysicsServer3D`. `rheo_sim` may not name `f32` or `f64`, nor anything ending in
//! `_f32` or `_f64`: a suffixed literal (`1.5_f32`) or a method that returns an inferred float
//! (`as_secs_f64`) gets past clippy's type ban (spec §3).

use std::path::{Path, PathBuf};

use super::rust_text::{find_word, split_word, strip, words};
use super::{Violations, line_of, rs_files};

/// One crate's table.
struct Table {
    /// The crate's source folder, relative to the repository root.
    src: &'static str,
    /// Modules every module of the crate may use.
    base: &'static [&'static str],
    /// The other modules: each with the non-base modules it may use besides itself.
    rows: &'static [(&'static str, &'static [&'static str])],
}

const RUNTIME: &[&str] = &[
    "field", "sky", "clouds", "water", "gas", "floaters", "fire", "weather",
];

const RHEO: Table = Table {
    src: "native/crates/rheo/src",
    // Crate-level plumbing: errors, re-exports, frozen names, tiers, profiling. `settings` and
    // `globals` touch `ProjectSettings` and `RenderingServer`, so they are rows of their own that
    // only `rig`, `debug`, `authoring` and the root files may use.
    base: &["error", "prelude", "frozen", "tier", "profiling"],
    rows: &[
        ("settings", &[]),
        ("globals", &[]),
        ("gpu", &[]),
        ("field", &["gpu"]),
        ("sky", &["gpu", "field"]),
        ("clouds", &["gpu", "field"]),
        ("water", &["gpu", "field"]),
        ("gas", &["gpu", "field"]),
        ("floaters", &["gpu", "field"]),
        ("fire", &["gpu", "field"]),
        ("weather", &["gpu", "field"]),
        ("physics", &[]),
        ("core_api", &[]),
        // "rheo_sim and the module it configures": any runtime module or the physics adapter.
        (
            "authoring",
            &[
                "field", "sky", "clouds", "water", "gas", "floaters", "fire", "weather", "physics",
                "settings", "globals",
            ],
        ),
        (
            "rig",
            &[
                "gpu", "field", "sky", "clouds", "water", "gas", "floaters", "fire", "weather",
                "physics", "core_api", "settings", "globals",
            ],
        ),
        (
            "debug",
            &[
                "gpu", "field", "sky", "clouds", "water", "gas", "floaters", "fire", "weather",
                "physics", "core_api", "rig", "settings", "globals",
            ],
        ),
    ],
};

const RHEO_SIM: Table = Table {
    src: "native/crates/rheo_sim/src",
    base: &["units", "math", "rng", "hash", "error"],
    rows: &[
        ("core", &[]),
        ("data", &["core"]),
        ("rules", &["core", "data"]),
    ],
};

/// Files at the crate root that may use every module.
const ROOT_FILES: [&str; 3] = ["lib.rs", "entry.rs", "main.rs"];

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut violations = Violations::default();
    debug_assert!(
        RUNTIME
            .iter()
            .all(|m| RHEO.rows.iter().any(|(r, _)| r == m))
    );
    for table in [&RHEO, &RHEO_SIM] {
        let src = root.join(table.src);
        for file in rs_files(&src, &mut violations) {
            check_file(root, &src, &file, table, &mut violations);
        }
    }
    violations
}

fn check_file(root: &Path, src: &Path, file: &Path, table: &Table, out: &mut Violations) {
    let Ok(text) = std::fs::read_to_string(file) else {
        out.push(format!("{}: cannot read", file.display()));
        return;
    };
    let code = strip(&text);
    let module_path = module_path(src, file);
    let shown = file
        .strip_prefix(root)
        .unwrap_or(file)
        .display()
        .to_string();
    let own = module_path.first().map(String::as_str);
    let is_root_file = module_path.is_empty();

    for (offset, target) in referenced_top_modules(&code, &module_path) {
        if is_root_file || Some(target.as_str()) == own || target == "self" {
            continue;
        }
        let line = line_of(&code, offset);
        if let Some(reason) = forbidden(table, own, &target) {
            out.push(format!("{shown}:{line}: {reason}"));
        }
    }

    // A path alias (`use crate as c;`, `extern crate self as x;`) or `#[macro_use]` would hide
    // later references from the scan above, so neither is allowed below the crate root, and
    // `#[macro_use]` and `extern crate` not at all: macros are named by path.
    for (offset, what) in hidden_references(&code) {
        if is_root_file && !matches!(what, "#[macro_use]" | "extern crate") {
            continue;
        }
        let line = line_of(&code, offset);
        out.push(format!(
            "{shown}:{line}: `{what}` hides module paths from the check (spec §2.1)"
        ));
    }

    if table.src == RHEO_SIM.src {
        for (offset, word) in words(&code).into_iter().filter(|(_, w)| is_float(w)) {
            let line = line_of(&code, offset);
            out.push(format!(
                "{shown}:{line}: no floats in `rheo_sim` (found `{word}`, spec §3)"
            ));
        }
    }

    if table.src == RHEO.src {
        if !is_root_file {
            for offset in find_word(&code, "rheo_editor") {
                let line = line_of(&code, offset);
                out.push(format!(
                    "{shown}:{line}: `rheo_editor` may be named only in lib.rs and entry.rs"
                ));
            }
        }
        if own == Some("physics") {
            for (offset, word) in words(&code) {
                let server = word.contains("Server") && !word.starts_with("PhysicsServer3D");
                if server || word.starts_with("RenderingDevice") {
                    let line = line_of(&code, offset);
                    out.push(format!(
                        "{shown}:{line}: `physics` may use no engine server but PhysicsServer3D (found `{word}`)"
                    ));
                }
            }
        }
    }
}

/// Whether `word` names a float type, ends in `_f32` or `_f64` (`as_secs_f64`, `5_f32`) or is a
/// literal with a float suffix (`1f64`).
fn is_float(word: &str) -> bool {
    let suffixed = word.starts_with(|c: char| c.is_ascii_digit()) && !word.starts_with("0x");
    ["f32", "f64"].iter().any(|t| {
        word.strip_suffix(t)
            .is_some_and(|head| head.is_empty() || head.ends_with('_') || suffixed)
    })
}

/// Why `own` may not use `target`, or `None` if it may.
fn forbidden(table: &Table, own: Option<&str>, target: &str) -> Option<String> {
    let known = table.base.contains(&target) || table.rows.iter().any(|(m, _)| *m == target);
    if !known {
        return Some(format!(
            "`crate::{target}` is not a module of the table (spec §2.1)"
        ));
    }
    if table.base.contains(&target) {
        return None;
    }
    let own = own?;
    if table.base.contains(&own) {
        return Some(format!(
            "base module `{own}` may use only base modules, not `{target}` (spec §2.1)"
        ));
    }
    let Some((_, allowed)) = table.rows.iter().find(|(m, _)| *m == own) else {
        return Some(format!("module `{own}` is not in the table (spec §2.1)"));
    };
    if allowed.contains(&target) {
        None
    } else {
        Some(format!("module `{own}` may not use `{target}` (spec §2.1)"))
    }
}

/// The module path of `file` below `src`: `gpu/device.rs` is `["gpu", "device"]`, `lib.rs` is `[]`.
fn module_path(src: &Path, file: &Path) -> Vec<String> {
    let rel: PathBuf = file.strip_prefix(src).unwrap_or(file).with_extension("");
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    match parts.as_slice() {
        [single] if ROOT_FILES.contains(&format!("{single}.rs").as_str()) => Vec::new(),
        _ => parts,
    }
}

/// Every top-level module a path in `code` reaches, with the byte offset of the path.
fn referenced_top_modules(code: &str, module_path: &[String]) -> Vec<(usize, String)> {
    let bytes = code.as_bytes();
    let inline = inline_modules(code);
    let mut found = Vec::new();
    for (start, word) in words(code) {
        if !matches!(word, "crate" | "super" | "self") {
            continue;
        }
        if start > 0 && matches!(bytes.get(start - 1), Some(b'$' | b':')) {
            continue;
        }
        let mut rest = &code[start..];
        let mut supers = 0_usize;
        let anchor = loop {
            let (word, after) = split_word(rest);
            match word {
                "super" if after.starts_with("::") => {
                    supers += 1;
                    rest = &after[2..];
                }
                "crate" | "self" if supers == 0 && after.starts_with("::") => {
                    break Some((word, &after[2..]));
                }
                _ if supers > 0 => break Some(("super", rest)),
                _ => break None,
            }
        };
        let Some((kind, after)) = anchor else {
            continue;
        };
        // The path of the module the reference sits in, inline `mod x { ... }` blocks included.
        let mut here = module_path.to_vec();
        here.extend(
            inline
                .iter()
                .filter(|(open, close, _)| *open < start && start < *close)
                .map(|(_, _, name)| name.clone()),
        );
        let base: &[String] = match kind {
            "crate" => &[],
            "self" => &here,
            _ => &here[..here.len().saturating_sub(supers)],
        };
        if let Some(first) = base.first() {
            found.push((start, first.clone()));
            continue;
        }
        for target in first_segments(after) {
            found.push((start, target));
        }
    }
    found
}

/// Every construct that renames a path root or imports macros without a path, with its offset:
/// `crate as`, `self as`, `super as`, `extern crate` and `#[macro_use]`.
fn hidden_references(code: &str) -> Vec<(usize, &'static str)> {
    let all = words(code);
    let mut found = Vec::new();
    for pair in all.windows(2) {
        let [(at, first), (_, second)] = pair else {
            continue;
        };
        let what = match (*first, *second) {
            ("crate", "as") => "crate as",
            ("self", "as") => "self as",
            ("super", "as") => "super as",
            ("extern", "crate") => "extern crate",
            ("macro_use", _) => "#[macro_use]",
            _ => continue,
        };
        found.push((*at, what));
    }
    if let Some((at, "macro_use")) = all.last().copied() {
        found.push((at, "#[macro_use]"));
    }
    found
}

/// Every inline `mod name { ... }` block: the offsets of its braces and its name, outermost first.
fn inline_modules(code: &str) -> Vec<(usize, usize, String)> {
    let all = words(code);
    let mut found = Vec::new();
    for pair in all.windows(2) {
        let [(_, keyword), (at, name)] = pair else {
            continue;
        };
        if *keyword != "mod" {
            continue;
        }
        let after = &code[at + name.len()..];
        if !after.trim_start().starts_with('{') {
            continue;
        }
        let open = at + name.len() + (after.len() - after.trim_start().len());
        let mut depth = 0_usize;
        for (i, c) in code[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        found.push((open, open + i, (*name).to_owned()));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    found
}

/// The first segment of a path, or of each item of a `{...}` group.
fn first_segments(after: &str) -> Vec<String> {
    let after = after.trim_start();
    if let Some(group) = after.strip_prefix('{') {
        let mut depth = 0_i32;
        let mut items = Vec::new();
        let mut current = String::new();
        for c in group.chars() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => break,
                '}' => depth -= 1,
                ',' if depth == 0 => items.push(std::mem::take(&mut current)),
                _ if depth == 0 => current.push(c),
                _ => {}
            }
        }
        items.push(current);
        items
            .iter()
            .map(|item| split_word(item.trim_start()).0.to_owned())
            .filter(|w| !w.is_empty())
            .collect()
    } else {
        let (word, _) = split_word(after);
        if word.is_empty() {
            Vec::new()
        } else {
            vec![word.to_owned()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RHEO, Table, forbidden, hidden_references, referenced_top_modules, strip};

    #[test]
    fn finds_float_types_and_suffixes() {
        for float in [
            "f32",
            "f64",
            "5_f32",
            "1f64",
            "as_secs_f64",
            "from_secs_f32",
        ] {
            assert!(super::is_float(float), "{float}");
        }
        for other in ["i32", "0xf32", "buf32", "f320"] {
            assert!(!super::is_float(other), "{other}");
        }
    }

    #[test]
    fn reports_aliases_and_macro_imports() {
        let found = |code: &str| -> Vec<&'static str> {
            hidden_references(&strip(code))
                .into_iter()
                .map(|(_, w)| w)
                .collect()
        };
        assert_eq!(found("use crate as c; c::rig::X;"), ["crate as"]);
        assert_eq!(found("use super as up;"), ["super as"]);
        assert_eq!(
            found("extern crate self as rheo;"),
            ["extern crate", "self as"]
        );
        assert_eq!(found("#[macro_use]\nmod rig;"), ["#[macro_use]"]);
        assert_eq!(
            found("use crate::rig as r; let s = \"crate as\";"),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn blanks_raw_strings() {
        let code =
            strip("let a = r#\"crate::rig \"quoted\"\"#; let b = br\"crate::gpu\"; crate::sky::X");
        assert_eq!(modules_of(&code, &["fire"]), ["sky"]);
    }

    fn modules_of(stripped: &str, path: &[&str]) -> Vec<String> {
        let path: Vec<String> = path.iter().map(|s| (*s).to_owned()).collect();
        referenced_top_modules(stripped, &path)
            .into_iter()
            .map(|(_, m)| m)
            .collect()
    }

    fn modules(code: &str, path: &[&str]) -> Vec<String> {
        let path: Vec<String> = path.iter().map(|s| (*s).to_owned()).collect();
        referenced_top_modules(&strip(code), &path)
            .into_iter()
            .map(|(_, m)| m)
            .collect()
    }

    #[test]
    fn resolves_crate_super_self_and_groups() {
        assert_eq!(
            modules("use crate::rig::RheoRig;", &["gpu", "device"]),
            ["rig"]
        );
        assert_eq!(
            modules("use crate::{field::X, tier::Tier};", &["sky"]),
            ["field", "tier"]
        );
        assert_eq!(modules("use super::buffer;", &["gpu", "device"]), ["gpu"]);
        assert_eq!(modules("use super::rig::X;", &["gpu"]), ["rig"]);
        assert_eq!(
            modules("mod tests { use super::Tier; }", &["tier"]),
            ["tier"]
        );
        assert_eq!(
            modules("use super::super::rig;", &["gpu", "a", "b"]),
            ["gpu"]
        );
        assert_eq!(
            modules("fn f() { crate::water::go() }", &["fire"]),
            ["water"]
        );
        assert_eq!(
            modules("// use crate::rig;\nlet s = \"crate::rig\";", &["gpu"]),
            Vec::<String>::new()
        );
        assert_eq!(
            modules("macro! { $crate::rig }", &["gpu"]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn applies_the_table() {
        let table: &Table = &RHEO;
        assert!(forbidden(table, Some("gpu"), "rig").is_some());
        assert!(forbidden(table, Some("gpu"), "error").is_none());
        assert!(forbidden(table, Some("sky"), "field").is_none());
        assert!(forbidden(table, Some("sky"), "water").is_some());
        assert!(forbidden(table, Some("physics"), "gpu").is_some());
        assert!(forbidden(table, Some("rig"), "sky").is_none());
        assert!(forbidden(table, Some("tier"), "rig").is_some());
        assert!(forbidden(table, Some("physics"), "globals").is_some());
        assert!(forbidden(table, Some("gpu"), "settings").is_some());
        assert!(forbidden(table, Some("rig"), "settings").is_none());
        assert!(forbidden(table, Some("debug"), "globals").is_none());
    }
}

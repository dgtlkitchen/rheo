//! `frozen_names.toml` against the code (spec §2.4, RQ-12).
//!
//! Checks both `[frozen]` and `[provisional]` names:
//! - folders, the extension file, its entry symbol and library name exist as listed;
//! - `rheo::frozen` mirrors the file;
//! - every listed Godot class exists, and every `Rheo*` class in `rheo` and `rheo_editor` is
//!   listed;
//! - every global shader parameter and project setting in the code is listed with the right
//!   prefix, and every listed one is in the code;
//! - include paths, data kinds and the rig's state properties exist.
//!
//! The file is read with a small parser for the subset it uses: `[a.b]` tables, `key = "text"`
//! and `key = ["text", ...]` over one or more lines, and `#` comments.

use std::collections::BTreeMap;
use std::path::Path;

use super::Violations;
use super::rust_text::strip;

/// A value in the file.
#[derive(Debug, PartialEq, Eq)]
enum Value {
    Text(String),
    List(Vec<String>),
}

type Names = BTreeMap<String, Value>;

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut out = Violations::default();
    let names = match std::fs::read_to_string(root.join("frozen_names.toml")) {
        Ok(text) => match parse(&text) {
            Ok(names) => names,
            Err(e) => {
                out.push(format!("frozen_names.toml: {e}"));
                return out;
            }
        },
        Err(e) => {
            out.push(format!("frozen_names.toml: {e}"));
            return out;
        }
    };

    check_folders(root, &names, &mut out);
    check_library(root, &names, &mut out);
    check_frozen_rs(root, &names, &mut out);
    check_classes(root, &names, &mut out);
    check_shaders(root, &names, &mut out);
    check_settings(root, &names, &mut out);
    check_kinds_and_rig(root, &names, &mut out);
    out
}

fn check_folders(root: &Path, names: &Names, out: &mut Violations) {
    // Folders.
    for (key, value) in names.range("frozen.folders.".to_owned()..) {
        if !key.starts_with("frozen.folders.") {
            break;
        }
        if let Value::Text(folder) = value
            && !root.join(folder).is_dir()
        {
            out.push(format!("{key} = {folder}: no such folder"));
        }
    }
}

fn check_library(root: &Path, names: &Names, out: &mut Violations) {
    // The library.
    let gdextension = text(names, "frozen.library.gdextension", out);
    let library = text(names, "frozen.library.name", out);
    let entry_symbol = text(names, "provisional.library.entry_symbol", out);
    let ext = read(root, &gdextension, out);
    if !ext.contains(&format!("entry_symbol = \"{entry_symbol}\"")) {
        out.push(format!(
            "{gdextension}: entry_symbol is not \"{entry_symbol}\""
        ));
    }
    for line in ext.lines().filter(|l| l.contains("res://addons/rheo/bin/")) {
        let windows = format!("/{library}.dll\"");
        let unix = format!("/lib{library}.");
        if !line.contains(&windows) && !line.contains(&unix) {
            out.push(format!(
                "{gdextension}: `{line}` does not load lib{library}"
            ));
        }
    }
    let entry = read(root, "native/crates/rheo/src/entry.rs", out);
    if !entry.contains(&format!("entry_symbol = {entry_symbol})")) {
        out.push(format!(
            "native/crates/rheo/src/entry.rs: entry symbol is not {entry_symbol}"
        ));
    }
}

fn check_frozen_rs(root: &Path, names: &Names, out: &mut Violations) {
    // rheo::frozen mirrors the file.
    let frozen_rs = read(root, "native/crates/rheo/src/frozen.rs", out);
    for (constant, key) in [
        ("ADDON_FOLDER", "frozen.folders.addon"),
        ("GDEXTENSION", "frozen.library.gdextension"),
        ("LIBRARY_NAME", "frozen.library.name"),
        ("GLOBAL_PREFIX", "frozen.shader.global_prefix"),
        ("SETTINGS_PREFIX", "frozen.settings.prefix"),
    ] {
        let expected = text(names, key, out);
        if !frozen_rs.contains(&format!("pub const {constant}: &str = \"{expected}\";")) {
            out.push(format!(
                "native/crates/rheo/src/frozen.rs: {constant} does not equal {key} = \"{expected}\""
            ));
        }
    }
}

fn check_shaders(root: &Path, names: &Names, out: &mut Violations) {
    let prefix = text(names, "frozen.shader.global_prefix", out);
    // Global shader parameters: globals.rs, globals.gdshaderinc and the file agree.
    let globals = list(names, "provisional.shader.globals", out);
    let globals_rs = read(root, "native/crates/rheo/src/globals.rs", out);
    let globals_inc = read(root, "addons/rheo/shaders/globals.gdshaderinc", out);
    for name in &globals {
        if !name.starts_with(&prefix) {
            out.push(format!("global `{name}` does not start with `{prefix}`"));
        }
        if !globals_rs.contains(&format!("\"{name}\"")) {
            out.push(format!("global `{name}` is listed but not in globals.rs"));
        }
        if !globals_inc.contains(&format!(" {name};")) {
            out.push(format!(
                "global `{name}` is not declared in globals.gdshaderinc"
            ));
        }
    }
    for literal in string_literals(&globals_rs) {
        if literal.starts_with(&prefix) && !globals.contains(&literal) {
            out.push(format!(
                "globals.rs: `{literal}` is not listed in frozen_names.toml"
            ));
        }
    }
    let view_slot_inc = read(root, "addons/rheo/shaders/view_slot.gdshaderinc", out);
    for name in list(names, "provisional.shader.instance_uniforms", out) {
        if !name.starts_with(&prefix) || !view_slot_inc.contains(&name) {
            out.push(format!(
                "instance uniform `{name}`: missing from view_slot.gdshaderinc or not `{prefix}`"
            ));
        }
    }
    for include in list(names, "frozen.shader.includes", out) {
        let path = include.trim_start_matches("res://");
        if !root.join(path).is_file() {
            out.push(format!("include `{include}`: no such file"));
        }
    }
}

fn check_settings(root: &Path, names: &Names, out: &mut Violations) {
    let settings_prefix = text(names, "frozen.settings.prefix", out);
    // Project settings.
    let settings = list(names, "frozen.settings.names", out);
    let settings_rs = read(root, "native/crates/rheo/src/settings.rs", out);
    for name in &settings {
        if !name.starts_with(&settings_prefix) {
            out.push(format!(
                "setting `{name}` does not start with `{settings_prefix}`"
            ));
        }
        if !settings_rs.contains(&format!("\"{name}\"")) {
            out.push(format!("setting `{name}` is listed but not in settings.rs"));
        }
    }
    for literal in string_literals(&settings_rs) {
        if literal.starts_with(&settings_prefix) && !settings.contains(&literal) {
            out.push(format!(
                "settings.rs: `{literal}` is not listed in frozen_names.toml"
            ));
        }
    }
}

fn check_kinds_and_rig(root: &Path, names: &Names, out: &mut Violations) {
    // Data kinds and the rig's state properties.
    for kind in list(names, "frozen.data_kinds.names", out) {
        let file = format!(
            "native/crates/rheo_sim/src/data/kinds/{}.rs",
            kind.to_lowercase()
        );
        if !root.join(&file).is_file() {
            out.push(format!("data kind `{kind}`: {file} is missing"));
        }
    }
    let rig = strip(&read(root, "native/crates/rheo/src/rig/node.rs", out));
    for property in list(names, "provisional.state.rig_properties", out) {
        if !rig.contains(&format!(" {property}: ")) {
            out.push(format!(
                "rig property `{property}` is not a field of RheoRig"
            ));
        }
    }
}

/// The text of `rel` below the root; a missing file is a violation and reads as empty.
fn read(root: &Path, rel: &str, out: &mut Violations) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| {
        out.push(format!("{rel}: {e}"));
        String::new()
    })
}

/// Every listed class exists; every `Rheo*` class in `rheo` and `rheo_editor` is listed.
fn check_classes(root: &Path, names: &Names, out: &mut Violations) {
    let mut listed = list(names, "frozen.classes.names", out);
    listed.extend(list(names, "provisional.classes.names", out));
    let mut found = Vec::new();
    for src in ["native/crates/rheo/src", "native/crates/rheo_editor/src"] {
        for file in super::rs_files(&root.join(src), out) {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let code = strip(&text);
            let mut rest = code.as_str();
            while let Some(at) = rest.find("derive(GodotClass)") {
                rest = &rest[at..];
                if let Some(s) = rest.find("struct ") {
                    let name: String = rest[s + 7..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    found.push(name);
                    rest = &rest[s..];
                } else {
                    break;
                }
            }
        }
    }
    for name in &listed {
        if !found.contains(name) {
            out.push(format!(
                "class `{name}` is listed but no `#[derive(GodotClass)] struct {name}` exists"
            ));
        }
    }
    for name in found {
        if name.starts_with("Rheo") && !listed.contains(&name) {
            out.push(format!(
                "class `{name}` is not in frozen_names.toml (add it under [provisional.classes])"
            ));
        }
    }
}

fn text(names: &Names, key: &str, out: &mut Violations) -> String {
    if let Some(Value::Text(s)) = names.get(key) {
        s.clone()
    } else {
        out.push(format!("frozen_names.toml: `{key}` is missing or not text"));
        String::new()
    }
}

fn list(names: &Names, key: &str, out: &mut Violations) -> Vec<String> {
    if let Some(Value::List(items)) = names.get(key) {
        items.clone()
    } else {
        out.push(format!(
            "frozen_names.toml: `{key}` is missing or not a list"
        ));
        Vec::new()
    }
}

/// The contents of every plain string literal in Rust source.
fn string_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let code = line.split("//").next().unwrap_or("");
        let mut parts = code.split('"');
        parts.next();
        while let (Some(inside), _) = (parts.next(), parts.next()) {
            out.push(inside.to_owned());
        }
    }
    out
}

/// Parses the subset of TOML the file uses into `table.key` entries.
fn parse(text: &str) -> Result<Names, String> {
    let mut names = Names::new();
    let mut table = String::new();
    let mut pending: Option<(String, String)> = None;
    for (number, raw) in text.lines().enumerate() {
        let line = without_comment(raw).trim().to_owned();
        if let Some((key, mut buffer)) = pending.take() {
            buffer.push_str(&line);
            if line.contains(']') {
                names.insert(key, Value::List(parse_list(&buffer, number)?));
            } else {
                pending = Some((key, buffer));
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix('[') {
            header
                .strip_suffix(']')
                .ok_or(format!("line {}: bad table header", number + 1))?
                .clone_into(&mut table);
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or(format!("line {}: expected `key = value`", number + 1))?;
        let key = format!("{table}.{}", key.trim());
        let value = value.trim();
        if value.starts_with('[') {
            if value.contains(']') {
                names.insert(key, Value::List(parse_list(value, number)?));
            } else {
                pending = Some((key, value.to_owned()));
            }
        } else {
            let unquoted = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .ok_or(format!("line {}: expected a quoted string", number + 1))?;
            names.insert(key, Value::Text(unquoted.to_owned()));
        }
    }
    if pending.is_some() {
        return Err("an array is not closed".to_owned());
    }
    Ok(names)
}

/// `line` without a `#` comment outside a string.
fn without_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

fn parse_list(text: &str, number: usize) -> Result<Vec<String>, String> {
    let inner = text
        .trim()
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or(format!("line {}: bad array", number + 1))?;
    inner
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.strip_prefix('"')
                .and_then(|i| i.strip_suffix('"'))
                .map(str::to_owned)
                .ok_or(format!(
                    "line {}: `{item}` is not a quoted string",
                    number + 1
                ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Value, parse};

    #[test]
    fn parses_the_subset() {
        let names = parse(
            "# c\n[a.b]\nx = \"y\" # note\nl = [ # open\n  \"p\",\n  \"q\", # q\n]\n[c]\nm = [\"r\"]\n",
        )
        .unwrap_or_default();
        assert_eq!(names.get("a.b.x"), Some(&Value::Text("y".to_owned())));
        assert_eq!(
            names.get("a.b.l"),
            Some(&Value::List(vec!["p".to_owned(), "q".to_owned()]))
        );
        assert_eq!(names.get("c.m"), Some(&Value::List(vec!["r".to_owned()])));
    }
}

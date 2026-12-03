//! The examples catalogue against the scenes, docs pages and reference images (WT-092,
//! TQ-22, TQ-28):
//! - no id twice, in the catalogue or among the scenes;
//! - every scene is named `ex_nnn_<slug>.tscn`, sits in its family folder, carries its own id,
//!   and has a catalogue row and a docs page; no page or reference image is left without one;
//! - every example whose building tasks are all `done` exists;
//! - a built **cost** example's page has a "Cost budgets" table.

use std::collections::BTreeMap;
use std::path::Path;

use super::Violations;
use crate::catalogue::{self, Entry};

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut out = Violations::default();
    if let Err(e) = check(root, &mut out) {
        out.push(e);
    }
    out
}

fn check(root: &Path, out: &mut Violations) -> Result<(), String> {
    let mut rows: BTreeMap<u32, Entry> = BTreeMap::new();
    for entry in catalogue::read(root)? {
        let number = entry.number;
        if rows.insert(number, entry).is_some() {
            out.push(format!(
                "EX-{number}: listed twice in {}",
                catalogue::CATALOGUE
            ));
        }
    }
    if rows.is_empty() {
        return Err(format!("{}: no example rows", catalogue::CATALOGUE));
    }
    let scenes = check_scenes(root, &rows, out)?;
    check_leftovers(root, &scenes, out)?;
    for (number, entry) in &rows {
        let built = scenes.contains(number);
        let page = std::fs::read_to_string(root.join(catalogue::page(*number))).ok();
        if built && page.is_none() {
            out.push(format!("EX-{number}: the scene has no docs page"));
        }
        let done = !entry.tasks.is_empty()
            && entry
                .tasks
                .iter()
                .all(|t| catalogue::task_status(root, t).as_deref() == Some("done"));
        if done && !built {
            out.push(format!(
                "EX-{number}: {} done, but there is no scene",
                entry.tasks.join(", ")
            ));
        }
        if built && entry.cost && page.is_some_and(|p| !p.contains("## Cost budgets")) {
            out.push(format!(
                "EX-{number}: a cost example whose page has no \"## Cost budgets\" table"
            ));
        }
    }
    Ok(())
}

/// Checks every scene and returns the numbers that have one.
fn check_scenes(
    root: &Path,
    rows: &BTreeMap<u32, Entry>,
    out: &mut Violations,
) -> Result<Vec<u32>, String> {
    let mut found = Vec::new();
    for scene in catalogue::scenes(root)? {
        let scene = match scene {
            Ok(s) => s,
            Err(path) => {
                out.push(format!("{}: not named ex_nnn_<slug>.tscn", path.display()));
                continue;
            }
        };
        let number = scene.number;
        let shown = scene.path.display();
        if found.contains(&number) {
            out.push(format!("{shown}: EX-{number} has a second scene"));
        }
        found.push(number);
        if !rows.contains_key(&number) {
            out.push(format!("{shown}: EX-{number} is not in the catalogue"));
        }
        let family = catalogue::family_of(number);
        if !scene.family.starts_with(&format!("{family}_")) {
            out.push(format!(
                "{shown}: EX-{number} belongs in the {family} family"
            ));
        }
        let text =
            std::fs::read_to_string(root.join(&scene.path)).map_err(|e| format!("{shown}: {e}"))?;
        if !text.contains(&format!("example_id = \"EX-{number}\"")) {
            out.push(format!("{shown}: its root's example_id is not EX-{number}"));
        }
    }
    Ok(found)
}

/// A removed example leaves nothing behind (TQ-28).
fn check_leftovers(root: &Path, scenes: &[u32], out: &mut Violations) -> Result<(), String> {
    let kinds = [
        ("docs/examples", "EX-", "docs page"),
        ("tests/gpu/reference", "img_ex_", "reference image"),
    ];
    for (folder, prefix, what) in kinds {
        for (file, _) in catalogue::entries(&root.join(folder))? {
            let number = file
                .strip_prefix(prefix)
                .and_then(|rest| rest.split('.').next())
                .and_then(|n| n.parse::<u32>().ok());
            if let Some(number) = number
                && !scenes.contains(&number)
            {
                out.push(format!("{folder}/{file}: a {what} without a scene"));
            }
        }
    }
    Ok(())
}

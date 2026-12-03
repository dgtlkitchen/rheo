//! Scaffold an EX-nnn scene and its docs page from the templates (RQ-27):
//! `cargo xtask new-example EX-102`. The id, name, family and building task come from the
//! catalogue; nothing existing is overwritten.

use std::path::Path;

use crate::catalogue::{self, Entry};

const SCENE_TEMPLATE: &str = "examples/_template/ex_template.tscn";
const PAGE_TEMPLATE: &str = "docs/examples/_template.md";

/// `cargo xtask new-example`.
pub fn run(root: &Path, id: &str, slug: Option<&str>) -> Result<(), String> {
    let number = catalogue::parse_id(id)?;
    let entry = catalogue::read(root)?
        .into_iter()
        .find(|e| e.number == number)
        .ok_or_else(|| format!("EX-{number} is not in {}", catalogue::CATALOGUE))?;
    if let Ok(scene) = catalogue::find_scene(root, number) {
        return Err(format!("EX-{number} already has {}", scene.path.display()));
    }
    let page = catalogue::page(number);
    if root.join(&page).exists() {
        return Err(format!("{} already exists", page.display()));
    }
    let family = catalogue::family_of(number);
    let (_, folder) = catalogue::families(root)?
        .into_iter()
        .find(|(n, _)| *n == family)
        .ok_or_else(|| format!("examples/ has no folder for the {family} family"))?;
    let slug = slug.map_or_else(|| slug_of(&entry.name), slug_of);
    if slug.is_empty() {
        return Err("the slug is empty".to_owned());
    }
    let scene = format!("examples/{folder}/ex_{number}_{slug}.tscn");

    let read =
        |path: &str| std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let scene_text = scene_from(&read(SCENE_TEMPLATE)?, &entry, &slug)?;
    let page_text = page_from(&read(PAGE_TEMPLATE)?, &entry, &folder, &scene);
    std::fs::write(root.join(&scene), scene_text).map_err(|e| format!("{scene}: {e}"))?;
    std::fs::write(root.join(&page), page_text).map_err(|e| format!("{}: {e}", page.display()))?;
    println!("new-example: wrote {scene} and {}", page.display());
    println!("new-example: add both to docs/plans/repository_layout.md (RQ-61)");
    Ok(())
}

/// "A day in one minute" -> `a_day_in_one_minute`.
fn slug_of(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

/// `ex_102_night_sky` -> `Ex102NightSky`.
fn node_name(number: u32, slug: &str) -> String {
    let words: String = slug
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect();
    format!("Ex{number}{words}")
}

/// The template scene renamed, with its id and title.
fn scene_from(template: &str, entry: &Entry, slug: &str) -> Result<String, String> {
    let number = entry.number;
    let title = entry.name.replace('\\', "\\\\").replace('"', "\\\"");
    let root_node = "[node name=\"ExTemplate\" type=\"Node3D\"]\nscript = ExtResource(\"1\")\n";
    let card = "text = \"EX-000 · Example\"";
    if !template.contains(root_node) || !template.contains(card) {
        return Err(format!(
            "{SCENE_TEMPLATE} changed shape: its root node or title card is not as expected"
        ));
    }
    // A scene uid in the header would be shared with the template.
    let (header, body) = template
        .split_once('\n')
        .ok_or_else(|| format!("{SCENE_TEMPLATE} has no header line"))?;
    let header = without_uid(header);
    let named = format!(
        "[node name=\"{}\" type=\"Node3D\"]\nscript = ExtResource(\"1\")\n\
         example_id = \"EX-{number}\"\ntitle = \"{title}\"\n",
        node_name(number, slug)
    );
    Ok(format!("{header}\n{body}")
        .replace(root_node, &named)
        .replace(card, &format!("text = \"EX-{number} · {title}\"")))
}

/// `[gd_scene load_steps=2 format=3 uid="uid://x"]` without its `uid`.
fn without_uid(header: &str) -> String {
    match header.split_once(" uid=\"") {
        Some((before, after)) => {
            let rest = after.split_once('"').map_or("]", |(_, rest)| rest);
            format!("{before}{rest}")
        }
        None => header.to_owned(),
    }
}

/// The docs page template with the example's own heading lines.
fn page_from(template: &str, entry: &Entry, folder: &str, scene: &str) -> String {
    let number = entry.number;
    let mut page = template
        .replace("EX-nnn · Title", &format!("EX-{number} · {}", entry.name))
        .replace("nnn · Family name", &family_title(folder))
        .replace("examples/<family>/ex_nnn_<slug>.tscn", scene)
        .replace("WT-nnn", &entry.tasks.join(", "))
        .replace("examples/<family>/", &format!("examples/{folder}/"));
    if !entry.cost
        && let Some(start) = page.find("## Cost budgets")
        && let Some(length) = page
            .get(start..)
            .and_then(|rest| rest.find("## How to copy it"))
    {
        page.replace_range(start..start.saturating_add(length), "");
    }
    page
}

/// `800_steam_smoke_dust` -> `800 · Steam smoke dust`.
fn family_title(folder: &str) -> String {
    let (number, words) = folder.split_once('_').unwrap_or((folder, ""));
    let words = words.replace('_', " ");
    let mut chars = words.chars();
    let title: String = chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    });
    format!("{number} · {title}")
}

#[cfg(test)]
mod tests {
    use super::{node_name, page_from, scene_from, slug_of, without_uid};
    use crate::catalogue::Entry;

    fn entry(cost: bool) -> Entry {
        Entry {
            number: 102,
            name: "Night sky".to_owned(),
            cost,
            tasks: vec!["WT-004".to_owned()],
        }
    }

    #[test]
    fn names() {
        assert_eq!(slug_of("A day, in ONE minute!"), "a_day_in_one_minute");
        assert_eq!(node_name(102, "night_sky"), "Ex102NightSky");
    }

    #[test]
    fn the_scene_uid_is_dropped() {
        let header = "[gd_scene load_steps=2 format=3 uid=\"uid://x\"]";
        assert_eq!(without_uid(header), "[gd_scene load_steps=2 format=3]");
        assert_eq!(without_uid("[gd_scene format=3]"), "[gd_scene format=3]");
    }

    #[test]
    fn the_committed_templates_scaffold() {
        let scene = include_str!("../../examples/_template/ex_template.tscn");
        let made = scene_from(scene, &entry(false), "night_sky").unwrap_or_default();
        assert!(made.starts_with("[gd_scene load_steps="));
        assert!(!made.lines().next().unwrap_or_default().contains("uid="));
        assert!(made.contains("[node name=\"Ex102NightSky\" type=\"Node3D\"]"));
        assert!(made.contains("example_id = \"EX-102\""));
        assert!(made.contains("text = \"EX-102 · Night sky\""));
    }

    #[test]
    fn only_cost_pages_keep_the_budget_table() {
        let template = include_str!("../../docs/examples/_template.md");
        let plain = page_from(template, &entry(false), "100_sky", "s.tscn");
        let cost = page_from(template, &entry(true), "100_sky", "s.tscn");
        assert!(plain.contains("# EX-102 · Night sky") && plain.contains("100 · Sky"));
        assert!(!plain.contains("## Cost budgets") && plain.contains("## How to copy it"));
        assert!(cost.contains("## Cost budgets"));
        assert!(!cost.contains("nnn"));
    }
}

//! The examples catalogue and the files that belong to it (TQ-22, RQ-11): the rows of
//! `docs/plans/examples.md`, the scenes `examples/<family>/ex_nnn_<slug>.tscn`, the pages
//! `docs/examples/EX-nnn.md` and the status of the tasks that build them.

use std::path::{Path, PathBuf};

/// The catalogue file, from the repository root.
pub const CATALOGUE: &str = "docs/plans/examples.md";

/// One catalogue row.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// The number of `EX-nnn`.
    pub number: u32,
    /// The example's name.
    pub name: String,
    /// Whether the row is marked **cost**.
    pub cost: bool,
    /// The tasks of the "Built in" cell.
    pub tasks: Vec<String>,
}

/// One example scene on disk.
#[derive(Debug)]
pub struct Scene {
    /// The number in its file name.
    pub number: u32,
    /// Its family folder, for example `100_sky`.
    pub family: String,
    /// Its path from the repository root.
    pub path: PathBuf,
}

/// The rows of the catalogue text: `| EX-nnn | name | shows | built in |`.
pub fn parse(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| {
            let mut cells = line.strip_prefix('|')?.split('|').map(str::trim);
            let number = cells.next()?.strip_prefix("EX-")?.parse().ok()?;
            let name = cells.next()?.trim_end_matches('†').trim().to_owned();
            let shows = cells.next()?;
            let tasks = cells
                .next()?
                .split(',')
                .map(|t| t.trim().to_owned())
                .filter(|t| t.starts_with("WT-"))
                .collect();
            Some(Entry {
                number,
                name,
                cost: shows.contains("**cost**"),
                tasks,
            })
        })
        .collect()
}

/// Reads and parses the catalogue below `root`.
pub fn read(root: &Path) -> Result<Vec<Entry>, String> {
    let path = root.join(CATALOGUE);
    std::fs::read_to_string(&path)
        .map(|text| parse(&text))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The family number of an example number: 304 belongs to 300, 1001 to 1000.
pub fn family_of(number: u32) -> u32 {
    number / 100 * 100
}

/// The number in a scene file name `ex_nnn_<slug>.tscn`.
pub fn scene_number(file: &str) -> Option<u32> {
    let rest = file.strip_prefix("ex_")?.strip_suffix(".tscn")?;
    let (number, slug) = rest.split_once('_')?;
    if slug.is_empty() {
        return None;
    }
    number.parse().ok()
}

/// The family folders of `examples/`: those named `<number>_<name>`.
pub fn families(root: &Path) -> Result<Vec<(u32, String)>, String> {
    let mut found: Vec<(u32, String)> = entries(&root.join("examples"))?
        .into_iter()
        .filter(|(_, is_dir)| *is_dir)
        .filter_map(|(name, _)| {
            let number = name.split_once('_')?.0.parse().ok()?;
            Some((number, name))
        })
        .collect();
    found.sort_unstable();
    Ok(found)
}

/// Every `.tscn` file in the family folders, with its number; `Err` names a badly named one.
pub fn scenes(root: &Path) -> Result<Vec<Result<Scene, PathBuf>>, String> {
    let mut found = Vec::new();
    for (_, family) in families(root)? {
        let folder = Path::new("examples").join(&family);
        for (file, is_dir) in entries(&root.join(&folder))? {
            if is_dir || Path::new(&file).extension().is_none_or(|e| e != "tscn") {
                continue;
            }
            let path = folder.join(&file);
            found.push(match scene_number(&file) {
                Some(number) => Ok(Scene {
                    number,
                    family: family.clone(),
                    path,
                }),
                None => Err(path),
            });
        }
    }
    Ok(found)
}

/// The scene of example `number`.
pub fn find_scene(root: &Path, number: u32) -> Result<Scene, String> {
    scenes(root)?
        .into_iter()
        .filter_map(Result::ok)
        .find(|s| s.number == number)
        .ok_or_else(|| format!("EX-{number} has no scene"))
}

/// The docs page of example `number`, from the repository root.
pub fn page(number: u32) -> PathBuf {
    PathBuf::from(format!("docs/examples/EX-{number}.md"))
}

/// The number of `EX-nnn` (or `nnn`).
pub fn parse_id(id: &str) -> Result<u32, String> {
    id.strip_prefix("EX-")
        .unwrap_or(id)
        .parse()
        .map_err(|_| format!("`{id}` is not an example id like EX-101"))
}

/// The budget of `tier` in the "Cost budgets" table of a docs page, in milliseconds.
pub fn budget_ms(page_text: &str, tier: &str) -> Option<f64> {
    page_text
        .lines()
        .skip_while(|l| !l.starts_with("## Cost budgets"))
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .find_map(|line| {
            let mut cells = line.strip_prefix('|')?.split('|').map(str::trim);
            if cells.next()?.trim_matches('`') != tier {
                return None;
            }
            cells
                .next()?
                .trim_end_matches("ms")
                .trim()
                .parse()
                .ok()
                .filter(|ms: &f64| ms.is_finite() && *ms > 0.0)
        })
}

/// The `status:` of task `id` (`WT-nnn`), from its file's front matter.
pub fn task_status(root: &Path, id: &str) -> Option<String> {
    let tasks = root.join("docs/plans/tasks");
    let prefix = format!("{id}-");
    let path = [tasks.clone(), tasks.join("done")]
        .into_iter()
        .find_map(|folder| {
            let (file, _) = entries(&folder)
                .ok()?
                .into_iter()
                .find(|(name, _)| name.starts_with(&prefix))?;
            Some(folder.join(file))
        })?;
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("status:").map(|s| s.trim().to_owned()))
}

/// The names in `folder`, sorted, each with whether it is a folder.
pub fn entries(folder: &Path) -> Result<Vec<(String, bool)>, String> {
    let fail = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(fail)? {
        let entry = entry.map_err(fail)?;
        let is_dir = entry.file_type().map_err(fail)?.is_dir();
        found.push((entry.file_name().to_string_lossy().into_owned(), is_dir));
    }
    found.sort_unstable();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::{Entry, budget_ms, family_of, parse, parse_id, scene_number};

    #[test]
    fn rows_are_read() {
        let text = "| Id | Example | Shows | Built in |\n|---|---|---|---|\n\
                    | EX-105 | Loops | Loops (**cost**) | WT-065 |\n\
                    | EX-202 | Rain † | Rain | WT-012, WT-015 |\n\
                    | Clouds | EX-103 |\n";
        assert_eq!(
            parse(text),
            [
                Entry {
                    number: 105,
                    name: "Loops".to_owned(),
                    cost: true,
                    tasks: vec!["WT-065".to_owned()],
                },
                Entry {
                    number: 202,
                    name: "Rain".to_owned(),
                    cost: false,
                    tasks: vec!["WT-012".to_owned(), "WT-015".to_owned()],
                },
            ]
        );
    }

    #[test]
    fn names_and_numbers() {
        assert_eq!(scene_number("ex_1001_draw.tscn"), Some(1001));
        assert_eq!(scene_number("ex_101.tscn"), None);
        assert_eq!(scene_number("helper.tscn"), None);
        assert_eq!(family_of(1001), 1000);
        assert_eq!(family_of(304), 300);
        assert_eq!(parse_id("EX-101"), Ok(101));
        assert!(parse_id("EX-one").is_err());
    }

    #[test]
    fn budgets_come_from_their_table() {
        let page = "## Cost budgets\n\n| Tier | Budget |\n|---|---|\n| `low` | 1.8 ms |\n\
                    | high | 3 |\n\n## How to copy it\n| medium | 9 ms |\n";
        assert_eq!(budget_ms(page, "low"), Some(1.8));
        assert_eq!(budget_ms(page, "high"), Some(3.0));
        assert_eq!(budget_ms(page, "medium"), None);
    }
}

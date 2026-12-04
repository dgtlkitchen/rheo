//! The include stamp of every compute kernel (WT-078).
//!
//! Godot re-imports a kernel only when the kernel's own text changes. An edit to a `.glslinc`
//! alone would leave every kernel that includes it on its old SPIR-V, with no message: on this
//! machine, on every other one, and in a game that vendors the plugin. So each kernel carries a
//! line `// rheo-includes: <hash>` with a hash of the includes it uses. `cargo xtask check
//! kernels` fails when a stamp is out of date; `cargo xtask check stamp-kernels` rewrites the
//! stamps, which changes the kernels' text and so forces the re-import.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::Violations;

/// The kernels' folder, relative to the repository root.
const COMPUTE: &str = "addons/rheo/shaders/compute";

/// The start of a stamp line.
const STAMP: &str = "// rheo-includes: ";

/// The paths a kernel or an include names with `#include "..."`, relative to the kernels' folder.
fn includes_of(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("#include"))
        .filter_map(|rest| rest.trim().strip_prefix('"')?.strip_suffix('"'))
        .map(str::to_owned)
        .collect()
}

/// Every include a kernel uses, also through another include, sorted.
fn all_includes(compute: &Path, text: &str) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    let mut queue = includes_of(text);
    while let Some(name) = queue.pop() {
        if found.insert(name.clone()) {
            let path = compute.join(&name);
            let inner =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            queue.extend(includes_of(&inner));
        }
    }
    Ok(found)
}

/// The stamp a kernel should carry, or `None` for a kernel without includes.
fn stamp_for(compute: &Path, text: &str) -> Result<Option<String>, String> {
    let includes = all_includes(compute, text)?;
    if includes.is_empty() {
        return Ok(None);
    }
    let mut hash = Sha256::new();
    for name in &includes {
        let bytes = std::fs::read(compute.join(name)).map_err(|e| format!("{name}: {e}"))?;
        hash.update(name.as_bytes());
        hash.update([0]);
        hash.update(&bytes);
        hash.update([0]);
    }
    let digest = hash.finalize();
    let mut stamp = STAMP.to_owned();
    for byte in digest.iter().take(8) {
        // Infallible: writing to a String cannot fail.
        let _ = write!(stamp, "{byte:02x}");
    }
    Ok(Some(stamp))
}

/// The kernels: every `.glsl` file of the folder, sorted.
fn kernels(root: &Path) -> Result<Vec<PathBuf>, String> {
    let compute = root.join(COMPUTE);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&compute)
        .map_err(|e| format!("{}: {e}", compute.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "glsl"))
        .collect();
    files.sort();
    Ok(files)
}

/// Checks every kernel's stamp.
pub fn run(root: &Path) -> Violations {
    let mut out = Violations::default();
    let compute = root.join(COMPUTE);
    let files = match kernels(root) {
        Ok(files) => files,
        Err(e) => {
            out.push(e);
            return out;
        }
    };
    for file in files {
        let name = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .display()
            .to_string();
        let checked = std::fs::read_to_string(&file)
            .map_err(|e| e.to_string())
            .and_then(|text| Ok((stamp_for(&compute, &text)?, text)));
        match checked {
            Err(e) => out.push(format!("{name}: {e}")),
            Ok((None, _)) => {}
            Ok((Some(stamp), text)) => {
                if !text.lines().any(|line| line.trim() == stamp) {
                    out.push(format!(
                        "{name}: its include stamp is missing or out of date (an include changed); \
                         run `cargo xtask check stamp-kernels`, then import the project"
                    ));
                }
            }
        }
    }
    out
}

/// Rewrites every kernel's stamp. A kernel whose stamp is right is left alone.
pub fn stamp(root: &Path) -> Violations {
    let mut out = Violations::default();
    let compute = root.join(COMPUTE);
    let files = match kernels(root) {
        Ok(files) => files,
        Err(e) => {
            out.push(e);
            return out;
        }
    };
    for file in files {
        let result = std::fs::read_to_string(&file)
            .map_err(|e| e.to_string())
            .and_then(|text| match stamp_for(&compute, &text)? {
                None => Ok(()),
                Some(stamp) => {
                    let stamped = with_stamp(&text, &stamp);
                    if stamped == text {
                        Ok(())
                    } else {
                        println!("stamped {}", file.display());
                        std::fs::write(&file, stamped).map_err(|e| e.to_string())
                    }
                }
            });
        if let Err(e) = result {
            out.push(format!("{}: {e}", file.display()));
        }
    }
    out
}

/// The kernel's text with its stamp line replaced, or added before its first `#include`.
fn with_stamp(text: &str, stamp: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    if let Some(index) = lines
        .iter()
        .position(|line| line.trim_start().starts_with(STAMP))
    {
        lines[index] = stamp;
    } else if let Some(index) = lines
        .iter()
        .position(|line| line.trim_start().starts_with("#include"))
    {
        lines.insert(index, stamp);
    }
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{includes_of, with_stamp};

    #[test]
    fn includes_are_found() {
        let text = "#version 450\n#include \"include/a.glslinc\"\n  #include \"include/b.glslinc\"\nvoid main() {}\n";
        assert_eq!(
            includes_of(text),
            ["include/a.glslinc", "include/b.glslinc"]
        );
    }

    #[test]
    fn a_stamp_is_added_once_and_then_replaced() {
        let text = "#version 450\n#include \"include/a.glslinc\"\nvoid main() {}\n";
        let first = with_stamp(text, "// rheo-includes: 1111");
        assert_eq!(
            first,
            "#version 450\n// rheo-includes: 1111\n#include \"include/a.glslinc\"\nvoid main() {}\n"
        );
        let second = with_stamp(&first, "// rheo-includes: 2222");
        assert_eq!(second.matches("rheo-includes").count(), 1);
        assert!(second.contains("// rheo-includes: 2222"));
        assert_eq!(with_stamp(&second, "// rheo-includes: 2222"), second);
    }
}

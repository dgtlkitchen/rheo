//! The 600-line cap per .rs file (RQ-19).

use std::path::Path;

use super::{Violations, rs_files};

/// The most lines a `.rs` file may have.
pub const MAX_LINES: usize = 600;

/// The folders whose `.rs` files are capped.
const FOLDERS: [&str; 2] = ["native", "xtask"];

/// Runs the check from the repository root.
pub fn run(root: &Path) -> Violations {
    let mut violations = Violations::default();
    for folder in FOLDERS {
        for file in rs_files(&root.join(folder), &mut violations) {
            match std::fs::read_to_string(&file) {
                Ok(text) => {
                    let lines = text.lines().count();
                    if lines > MAX_LINES {
                        let shown = file.strip_prefix(root).unwrap_or(&file).display();
                        violations.push(format!(
                            "{shown}: {lines} lines, the cap is {MAX_LINES}; split the module"
                        ));
                    }
                }
                Err(e) => violations.push(format!("{}: {e}", file.display())),
            }
        }
    }
    violations
}

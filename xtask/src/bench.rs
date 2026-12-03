//! divan and criterion runs, and GPU cost runs (WT-079): `cargo xtask bench`.
//!
//! The GPU cost run needs a window and runs under the `gpu` lock, like `gpu-test`:
//! `cargo xtask locked gpu -- cargo xtask bench`. It measures main-device timestamps per pass
//! group (spec E11), never wall clock, and prints cost-table rows in the WT-007 format.
//! `--cpu` runs the CPU benches (`cargo bench`) instead.

use std::path::Path;
use std::process::Command;

use crate::catalogue;
use crate::gpu_test::{self, Options};

/// The runner arguments that pick what is measured: `--scene`, or an example's scene with its
/// tier and, for a **cost** example, the tier's budget. Empty for the bench's own kernel.
pub fn target(
    root: &Path,
    scene: Option<String>,
    example: Option<&str>,
    tier: Option<&str>,
) -> Result<Vec<String>, String> {
    let tier = tier.unwrap_or("medium");
    let Some(id) = example else {
        return Ok(scene.map(|s| format!("--scene={s}")).into_iter().collect());
    };
    let number = catalogue::parse_id(id)?;
    let entry = catalogue::read(root)?
        .into_iter()
        .find(|e| e.number == number)
        .ok_or_else(|| format!("EX-{number} is not in {}", catalogue::CATALOGUE))?;
    let path = catalogue::find_scene(root, number)?.path;
    let mut args = vec![
        format!(
            "--scene=res://{}",
            path.display().to_string().replace('\\', "/")
        ),
        format!("--tier={tier}"),
        format!("--label=EX-{number}, {tier}"),
    ];
    if entry.cost {
        let page = catalogue::page(number);
        let text = std::fs::read_to_string(root.join(&page))
            .map_err(|e| format!("{}: {e}", page.display()))?;
        let budget = catalogue::budget_ms(&text, tier).ok_or_else(|| {
            format!(
                "{}: no budget for `{tier}` under \"## Cost budgets\"",
                page.display()
            )
        })?;
        args.push(format!("--budget-ms={budget}"));
    }
    Ok(args)
}

/// `cargo xtask bench`.
pub fn run(root: &Path, cpu: bool, options: &Options) -> Result<(), String> {
    if cpu {
        let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()))
            .current_dir(root)
            .args(["bench", "--workspace"])
            .status()
            .map_err(|e| format!("cannot run cargo bench: {e}"))?;
        return if status.success() {
            Ok(())
        } else {
            Err("cargo bench failed".to_owned())
        };
    }
    // TEMPORARY until Godot 4.8 (the user, 2026-12-03): on macOS, cost runs default to Vulkan
    // through MoltenVK, because Godot 4.7.2's Metal driver does not implement GPU timestamps
    // (they read 0). `--driver metal` still runs Metal. Remove this default with the 4.8 upgrade.
    let mut options = options.clone();
    if options.driver.is_none() && cfg!(target_os = "macos") {
        options.driver = Some(gpu_test::Driver::Vulkan);
    }
    let failures = gpu_test::run_suites(root, &options)?;
    if failures == 0 {
        Ok(())
    } else {
        Err(format!("{failures} cost run(s) failed (no timestamps?)"))
    }
}

//! divan and criterion runs, and GPU cost runs (WT-079): `cargo xtask bench`.
//!
//! The GPU cost run needs a window and runs under the `gpu` lock, like `gpu-test`:
//! `cargo xtask locked gpu -- cargo xtask bench`. It measures main-device timestamps per pass
//! group (spec E11), never wall clock, and prints cost-table rows in the WT-007 format.
//! `--cpu` runs the CPU benches (`cargo bench`) instead.

use std::path::Path;
use std::process::Command;

use crate::gpu_test::{self, Options};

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

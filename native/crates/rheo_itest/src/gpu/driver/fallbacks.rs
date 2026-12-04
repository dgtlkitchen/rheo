//! The stages of the driver tests that stop and restart the driver: what stop frees, and the
//! format fallbacks of spec §13.

use godot::meta::ToGodot;

use super::{DriverRunner, PATIENCE, Stage};

impl DriverRunner {
    pub(super) fn stopped(&mut self) {
        if self.waited < 4 {
            return;
        }
        let usage = self.call("get_memory_usage", &[]).to_string();
        let memory = self
            .call("get_memory_usage", &[])
            .try_to::<godot::builtin::VarDictionary>()
            .ok()
            .and_then(|usage| usage.get("total"))
            .and_then(|total| total.try_to::<i64>().ok())
            .unwrap_or(-1);
        self.pass(
            "driver_stop_frees",
            memory == 0,
            &format!("after stop: {usage}"),
        );
        self.call("force_format_unsupported", &["rg16f".to_variant()]);
        self.flag("start");
        self.go(Stage::Swapped);
    }

    pub(super) fn swapped(&mut self) {
        if !self.flag("is_ready") {
            if self.waited > PATIENCE {
                self.abort("driver_format_swap", "not ready after a restart");
            }
            return;
        }
        self.flag("stand_in_start");
        self.call("stand_in_step", &[1.to_variant()]);
        self.go(Stage::SwappedStep);
    }

    pub(super) fn swapped_step(&mut self) {
        let passes = self.passes();
        if passes.is_empty() && self.waited < 30 {
            return;
        }
        let formats = self.lines("get_format_report");
        let failures = self.lines("get_failures");
        let twin = formats
            .iter()
            .any(|l| l.starts_with("Ripples") && l.contains("rg32f, 32-bit twin"));
        let full = passes.iter().any(|p| p.label == "ripples/full")
            && passes.iter().any(|p| p.label == "advect/velocity_full")
            && !passes.iter().any(|p| p.label.ends_with("half"));
        self.pass(
            "driver_format_swap",
            twin && full && failures.is_empty(),
            &format!(
                "rg16f forced to unsupported: {}; the step ran the 32-bit kernel versions: {full} ({}); failures: [{}]",
                formats
                    .iter()
                    .filter(|l| l.contains("twin"))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" | "),
                {
                    let mut labels: Vec<&str> = passes.iter().map(|p| p.label.as_str()).collect();
                    labels.dedup();
                    labels.join(", ")
                },
                failures.join("; ")
            ),
        );
        self.call("stop", &[]);
        self.call("clear_forced_formats", &[]);
        self.call("force_format_unsupported", &["r32f".to_variant()]);
        self.flag("start");
        self.go(Stage::ModuleOff);
    }

    pub(super) fn module_off(&mut self) {
        if !self.flag("is_ready") {
            if self.waited > PATIENCE {
                self.abort("driver_format_module_off", "not ready after a restart");
            }
            return;
        }
        self.flag("stand_in_start");
        self.call("stand_in_step", &[1.to_variant()]);
        self.go(Stage::ModuleOffStep);
    }

    pub(super) fn module_off_step(&mut self) {
        if self.waited < 4 {
            return;
        }
        let formats = self.lines("get_format_report");
        let failures = self.lines("get_failures");
        let passes = self.passes();
        let off = formats
            .iter()
            .any(|l| l == "module field is off: a format it needs is missing on this device");
        let refused = failures.iter().any(|l| l.starts_with("stand_in:"));
        self.pass(
            "driver_format_module_off",
            off && refused && passes.is_empty(),
            &format!(
                "r32f forced to unsupported: {}; failures: [{}]; {} pass(es) recorded",
                formats
                    .iter()
                    .filter(|l| l.starts_with("module"))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" | "),
                failures.join("; "),
                passes.len()
            ),
        );
        self.go(Stage::End);
    }
}

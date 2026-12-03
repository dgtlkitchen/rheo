//! Test results, the machine record and the JSON report of a GPU bench run (WT-079).
//!
//! The JSON is written by hand: the crate allow-list has no JSON crate, and the shape is flat.

use godot::classes::{Engine, Os, RenderingServer};
use std::fmt::Write as _;

use godot::obj::Singleton;

/// One test's outcome.
pub struct TestResult {
    /// `kernels`, `images` or `cost`.
    pub suite: &'static str,
    /// The test name, unique in its suite.
    pub name: String,
    /// Whether it passed.
    pub passed: bool,
    /// Whether it wrote a reference image (`--bless`) instead of comparing.
    pub blessed: bool,
    /// A one-line explanation with the measured values.
    pub detail: String,
    /// Named numbers for the JSON report.
    pub numbers: Vec<(String, f64)>,
}

impl TestResult {
    /// A passed test.
    pub fn pass(suite: &'static str, name: &str, detail: String) -> Self {
        Self {
            suite,
            name: name.to_owned(),
            passed: true,
            blessed: false,
            detail,
            numbers: Vec::new(),
        }
    }

    /// A failed test.
    pub fn fail(suite: &'static str, name: &str, detail: String) -> Self {
        Self {
            passed: false,
            ..Self::pass(suite, name, detail)
        }
    }

    /// A test that wrote its reference image (`--bless`) instead of comparing; not a pass.
    pub fn blessed(suite: &'static str, name: &str, detail: String) -> Self {
        Self {
            blessed: true,
            ..Self::pass(suite, name, detail)
        }
    }

    /// Adds a named number.
    pub fn number(&mut self, key: &str, value: f64) {
        self.numbers.push((key.to_owned(), value));
    }
}

/// The back end name used in reference image file names and evidence rows:
/// `metal`, `moltenvk`, `vulkan`, `lavapipe`, `d3d12` (or the driver name Godot reports).
pub fn backend() -> String {
    let rs = RenderingServer::singleton();
    let driver = rs.get_current_rendering_driver_name().to_string();
    let adapter = rs.get_video_adapter_name().to_string().to_lowercase();
    if adapter.contains("llvmpipe") || adapter.contains("lavapipe") {
        "lavapipe".to_owned()
    } else if driver == "vulkan" && Os::singleton().get_name() == "macOS" {
        "moltenvk".to_owned()
    } else {
        driver
    }
}

/// The machine and run record: machine, OS, GPU, driver, Godot version, commit and command.
pub fn machine_record(commit: &str, command: &str) -> Vec<(String, String)> {
    let os = Os::singleton();
    let rs = RenderingServer::singleton();
    let godot = Engine::singleton()
        .get_version_info()
        .get("string")
        .map_or_else(String::new, |v| v.to_string());
    vec![
        ("machine".to_owned(), os.get_model_name().to_string()),
        ("cpu".to_owned(), os.get_processor_name().to_string()),
        (
            "os".to_owned(),
            format!("{} {}", os.get_name(), os.get_version()),
        ),
        ("gpu".to_owned(), rs.get_video_adapter_name().to_string()),
        (
            "gpu_vendor".to_owned(),
            rs.get_video_adapter_vendor().to_string(),
        ),
        (
            "driver".to_owned(),
            rs.get_current_rendering_driver_name().to_string(),
        ),
        (
            "api_version".to_owned(),
            rs.get_video_adapter_api_version().to_string(),
        ),
        ("backend".to_owned(), backend()),
        ("godot".to_owned(), godot),
        ("commit".to_owned(), commit.to_owned()),
        ("command".to_owned(), command.to_owned()),
    ]
}

/// The whole report of one run.
pub struct Report {
    /// The machine and run record.
    pub record: Vec<(String, String)>,
    /// Every test, in run order.
    pub tests: Vec<TestResult>,
    /// Cost-table rows in markdown (the WT-007 format), one per pass group.
    pub cost_rows: Vec<String>,
}

impl Report {
    /// The number of failed tests.
    pub fn failures(&self) -> usize {
        self.tests.iter().filter(|t| !t.passed).count()
    }

    /// The report as JSON.
    pub fn to_json(&self) -> String {
        let record: Vec<String> = self
            .record
            .iter()
            .map(|(k, v)| format!("    {}: {}", json_string(k), json_string(v)))
            .collect();
        let tests: Vec<String> = self.tests.iter().map(test_json).collect();
        let rows: Vec<String> = self
            .cost_rows
            .iter()
            .map(|r| format!("    {}", json_string(r)))
            .collect();
        format!(
            "{{\n  \"record\": {{\n{}\n  }},\n  \"failures\": {},\n  \"tests\": [\n{}\n  ],\n  \"cost_rows\": [\n{}\n  ]\n}}\n",
            record.join(",\n"),
            self.failures(),
            tests.join(",\n"),
            rows.join(",\n"),
        )
    }
}

fn test_json(t: &TestResult) -> String {
    let numbers: Vec<String> = t
        .numbers
        .iter()
        .map(|(k, v)| format!("{}: {}", json_string(k), json_number(*v)))
        .collect();
    format!(
        "    {{\"suite\": {}, \"name\": {}, \"passed\": {}, \"blessed\": {}, \"detail\": {}, \"numbers\": {{{}}}}}",
        json_string(t.suite),
        json_string(&t.name),
        t.passed,
        t.blessed,
        json_string(&t.detail),
        numbers.join(", "),
    )
}

/// A JSON number; non-finite values become `null`.
fn json_number(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".to_owned()
    }
}

/// A JSON string literal.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::{json_number, json_string};

    #[test]
    fn strings_are_escaped() {
        assert_eq!(json_string("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    }

    #[test]
    fn non_finite_numbers_are_null() {
        assert_eq!(json_number(f64::NAN), "null");
        assert_eq!(json_number(1.5), "1.5");
    }
}

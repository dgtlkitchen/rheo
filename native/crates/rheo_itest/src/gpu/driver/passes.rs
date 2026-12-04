//! The debug list of a frame's passes, as the driver tests read it.

use godot::builtin::PackedStringArray;

/// The order of spec §5.2, as the debug list names the groups.
const ORDER: [&str; 11] = [
    "upload",
    "shift",
    "inject",
    "ripples",
    "velocity",
    "scalars",
    "flood",
    "floaters",
    "containers",
    "publish",
    "timestamps",
];

/// One pass of the debug list.
pub struct PassLine {
    /// The module's domain.
    pub domain: u32,
    /// The step within the frame.
    pub step: u32,
    /// The pass group, as spec §5.2 orders them.
    pub group: String,
    /// What ran.
    pub label: String,
}

/// Reads `RheoGpu.get_last_frame_passes()`.
pub fn parse(lines: &PackedStringArray) -> Vec<PassLine> {
    lines
        .as_slice()
        .iter()
        .filter_map(|line| {
            let line = line.to_string();
            let mut parts = line.splitn(5, '/');
            let _module = parts.next()?;
            Some(PassLine {
                domain: parts.next()?.parse().ok()?,
                step: parts.next()?.parse().ok()?,
                group: parts.next()?.to_owned(),
                label: parts.next()?.to_owned(),
            })
        })
        .collect()
}

/// Whether the groups of every (domain, step) run appear in the order of spec §5.2. The
/// module's closing timestamp entry belongs to no step and comes last.
pub fn in_order(passes: &[PassLine]) -> bool {
    let place = |group: &str| ORDER.iter().position(|g| *g == group);
    let mut last: Option<(u32, u32, usize)> = None;
    for pass in passes {
        let Some(index) = place(&pass.group) else {
            return false;
        };
        if pass.group == "timestamps" {
            continue;
        }
        if let Some((domain, step, before)) = last
            && domain == pass.domain
            && step == pass.step
            && index < before
        {
            return false;
        }
        last = Some((pass.domain, pass.step, index));
    }
    true
}

/// The groups of one (domain, step) run, without repeats.
pub fn groups_of(passes: &[PassLine], domain: u32, step: u32) -> Vec<String> {
    let mut groups: Vec<String> = Vec::new();
    for pass in passes
        .iter()
        .filter(|p| p.domain == domain && p.step == step && p.group != "timestamps")
    {
        if groups.last() != Some(&pass.group) {
            groups.push(pass.group.clone());
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::{PassLine, groups_of, in_order};

    fn line(domain: u32, step: u32, group: &str) -> PassLine {
        PassLine {
            domain,
            step,
            group: group.to_owned(),
            label: String::new(),
        }
    }

    #[test]
    fn order_is_checked_per_domain_and_step() {
        let good = [
            line(0, 0, "upload"),
            line(0, 0, "inject"),
            line(0, 0, "publish"),
            line(1, 0, "upload"),
            line(1, 0, "velocity"),
            line(0, 1, "upload"),
            line(0, 0, "timestamps"),
        ];
        assert!(in_order(&good));
        assert_eq!(groups_of(&good, 0, 0), ["upload", "inject", "publish"]);
        assert_eq!(groups_of(&good, 1, 0), ["upload", "velocity"]);
        let bad = [line(0, 0, "velocity"), line(0, 0, "inject")];
        assert!(!in_order(&bad));
        assert!(!in_order(&[line(0, 0, "nonsense")]));
    }
}

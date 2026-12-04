//! The passes of a field step in the order of spec §5.2, and the debug list a frame keeps.

use crate::gpu::kernels::spec_label;

/// The passes of one field step, in the order of spec §5.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PassGroup {
    /// 1: disturbers, events and parameters to buffers.
    Upload,
    /// 2: the window's content moves by whole cells.
    Shift,
    /// 3: events and disturbers gathered into the layers.
    Inject,
    /// 4: the wave step.
    Ripples,
    /// 5: advection, forces, divergence, pressure, projection.
    Velocity,
    /// 6: foam, dye, gas density and temperature.
    Scalars,
    /// 7: shallow-water substeps.
    Flood,
    /// 8: floaters.
    Floaters,
    /// 9: the container atlas.
    Containers,
    /// 10: the published textures and the view-state texture.
    Publish,
    /// 11: timestamps.
    Timestamps,
}

impl PassGroup {
    /// The group's name in the debug list.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Upload => "upload",
            Self::Shift => "shift",
            Self::Inject => "inject",
            Self::Ripples => "ripples",
            Self::Velocity => "velocity",
            Self::Scalars => "scalars",
            Self::Flood => "flood",
            Self::Floaters => "floaters",
            Self::Containers => "containers",
            Self::Publish => "publish",
            Self::Timestamps => "timestamps",
        }
    }
}

/// One recorded pass of a frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassRecord {
    /// The module that recorded it.
    pub module: &'static str,
    /// The module's domain: a view slot's window, or a container.
    pub domain: u32,
    /// The step within the frame, from 0.
    pub step: u32,
    /// Its place in the order of spec §5.2.
    pub group: PassGroup,
    /// What ran.
    pub label: Label,
}

/// What a recorded pass ran. Kept as plain data, so recording a pass allocates nothing; the text
/// is made when the debug list is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// A kernel pass: its place in `gpu::kernels::SPECS`.
    Kernel(usize),
    /// Other device work: an upload, a copy, the timestamp pair.
    Note(&'static str),
}

impl PassRecord {
    /// `module/domain/step/group/label`, the debug list's line.
    pub fn line(&self) -> String {
        let label = match self.label {
            Label::Kernel(spec) => spec_label(spec),
            Label::Note(note) => note.to_owned(),
        };
        format!(
            "{}/{}/{}/{}/{label}",
            self.module,
            self.domain,
            self.step,
            self.group.name(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Label, PassGroup, PassRecord};

    #[test]
    fn groups_are_in_the_order_of_the_spec() {
        let order = [
            PassGroup::Upload,
            PassGroup::Shift,
            PassGroup::Inject,
            PassGroup::Ripples,
            PassGroup::Velocity,
            PassGroup::Scalars,
            PassGroup::Flood,
            PassGroup::Floaters,
            PassGroup::Containers,
            PassGroup::Publish,
            PassGroup::Timestamps,
        ];
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_record_prints_as_one_line() {
        let record = PassRecord {
            module: "field",
            domain: 1,
            step: 2,
            group: PassGroup::Velocity,
            label: Label::Note("texture_copy/dye"),
        };
        assert_eq!(record.line(), "field/1/2/velocity/texture_copy/dye");
    }
}

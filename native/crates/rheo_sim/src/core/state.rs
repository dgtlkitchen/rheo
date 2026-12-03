//! `RheoState`: sun and moon angles, cover, fog, wind (`Dir8` + strength), weather id.

/// The state every module reads (spec §2.3).
///
/// A placeholder from WT-001 so the module contract (`rheo::rig::module`) has a type to name.
/// WT-002 fills in the quantised fields; until then it carries no data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RheoState {}

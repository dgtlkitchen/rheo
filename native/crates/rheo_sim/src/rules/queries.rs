//! Integer queries: depth, current and level at a point; burning nodes and cells; a body's
//! exposure (spec §8.2).
//!
//! The answers come from the rules that own them: water volumes (WT-085), spills (WT-087) and
//! fire (WT-088). Until those land, every query answers "nothing here".

use crate::rules::step::World;
use crate::units::{BodyId, Mm, MmPerTick, Q16};

impl World {
    /// Water depth below the surface at `point`; 0 when dry.
    #[must_use]
    pub fn depth_at(&self, point: [Mm; 3]) -> Mm {
        let _ = point;
        Mm(0)
    }

    /// Water current at `point`; zero when dry or still.
    #[must_use]
    pub fn current_at(&self, point: [Mm; 3]) -> [MmPerTick; 3] {
        let _ = point;
        [MmPerTick(0); 3]
    }

    /// The water level (surface height) above `point`, if any water is there.
    #[must_use]
    pub fn level_at(&self, point: [Mm; 3]) -> Option<Mm> {
        let _ = point;
        None
    }

    /// Whether the fire node `node` burns.
    #[must_use]
    pub fn node_burning(&self, node: u32) -> bool {
        let _ = node;
        false
    }

    /// Whether the ground cell at (`x`, `z`) burns.
    #[must_use]
    pub fn cell_burning(&self, x: i64, z: i64) -> bool {
        let _ = (x, z);
        false
    }

    /// The body's burn exposure in the last step, 0 to 1.
    #[must_use]
    pub fn exposure(&self, body: BodyId) -> Q16 {
        let _ = body;
        Q16::ZERO
    }
}

//! Integer queries for GDScript: depth, current and level at a point; burning nodes and cells; a
//! body's exposure (spec §8.2). The answers come from `rheo_sim::rules::queries`, which answers
//! "nothing here" until WT-085, WT-087 and WT-088 fill it.

use godot::builtin::Vector3i;
use godot::prelude::godot_api;
use rheo_sim::units::{BodyId, Mm};

use super::RheoPhysics;

/// A point in mm from GDScript.
fn point(p: Vector3i) -> [Mm; 3] {
    [Mm(i64::from(p.x)), Mm(i64::from(p.y)), Mm(i64::from(p.z))]
}

#[godot_api(secondary)]
impl RheoPhysics {
    /// Water depth in mm below the surface at `point_mm` (world mm); 0 when dry.
    #[func]
    fn depth_at(&self, point_mm: Vector3i) -> i64 {
        self.world.depth_at(point(point_mm)).0
    }

    /// Water current in mm per tick at `point_mm`.
    #[func]
    fn current_at(&self, point_mm: Vector3i) -> Vector3i {
        let [x, y, z] = self.world.current_at(point(point_mm));
        Vector3i::new(x.0, y.0, z.0)
    }

    /// Whether any water level lies above `point_mm`.
    #[func]
    fn has_level_at(&self, point_mm: Vector3i) -> bool {
        self.world.level_at(point(point_mm)).is_some()
    }

    /// The water level (surface height, world mm) above `point_mm`; 0 when `has_level_at` is
    /// false.
    #[func]
    fn level_at(&self, point_mm: Vector3i) -> i64 {
        self.world.level_at(point(point_mm)).map_or(0, |l| l.0)
    }

    /// Whether the fire node `node_id` burns.
    #[func]
    fn is_node_burning(&self, node_id: i64) -> bool {
        u32::try_from(node_id).is_ok_and(|n| self.world.node_burning(n))
    }

    /// Whether the ground cell (`x`, `z`) burns.
    #[func]
    fn is_cell_burning(&self, x: i64, z: i64) -> bool {
        self.world.cell_burning(x, z)
    }

    /// The body's burn exposure in the last step, in Q16 (65536 = full).
    #[func]
    fn exposure_q16(&self, body_id: i64) -> i64 {
        u32::try_from(body_id).map_or(0, |b| i64::from(self.world.exposure(BodyId(b)).0))
    }
}

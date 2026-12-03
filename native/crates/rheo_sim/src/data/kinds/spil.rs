//! SPIL: a baked spill (spec §4.2, RQ-58; WT-034 settles grid and keyframe rate, WT-087 reads it).
//!
//! Simulation data only: water depth and velocity. Foam and other looks stay in the bake's
//! picture textures.
//!
//! Header after provenance and units: patch id `u32`, trigger id `u32`, grid width and height
//! `u16` cells, cell size `i32` mm, origin `3 × i32` mm (the grid's corner at cell 0, 0),
//! keyframe interval `u32` ticks, keyframe count `u32`, the rectangle record size `u16` (8 in
//! 1.0), then one active rectangle per keyframe:
//! x, y, width, height, each `u16` cells. Payload, per keyframe in order: the rectangle's depth
//! (`u16` mm per cell), then its velocity (`2 × i16` x, z in 1/64 mm per tick per cell), both row
//! by row.

use crate::data::kind::{Kind, KindCodec, Unit, Version, Visit, add, bytes_of};
use crate::data::provenance::Provenance;
use crate::data::reader::Reader;
use crate::data::writer::Writer;
use crate::error::{DataProblem, SimError};
use crate::units::{Mm, Tick};

use super::{
    check_cell, check_grid, get_mm, get_mm3, get_stride, get_tick, put_mm, put_mm3, put_stride,
    put_tick, read_common, visit_ints, visit_mm3, write_common,
};

/// The size of one rectangle record in this version.
const RECORD: usize = 8;

/// The units of the header and payload fields, in order.
pub const UNITS: [Unit; 12] = [
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Mm,
    Unit::Tick,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Vel64,
];

/// A baked spill.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spil {
    /// Where the file came from.
    pub provenance: Provenance,
    /// The flood patch the bake ran (WT-040).
    pub patch_id: u32,
    /// The trigger that starts playback (WT-040).
    pub trigger_id: u32,
    /// Cells along x.
    pub width: u16,
    /// Cells along z.
    pub height: u16,
    /// The size of one square cell.
    pub cell: Mm,
    /// The world position of the grid's corner.
    pub origin: [Mm; 3],
    /// Ticks between keyframes.
    pub interval: Tick,
    /// The keyframes in time order.
    pub keyframes: Vec<Keyframe>,
}

/// One keyframe: the active rectangle and its cells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keyframe {
    /// The rectangle `[x, y, width, height]` in cells, inside the grid.
    pub rect: [u16; 4],
    /// Water depth per cell in mm, row by row.
    pub depth: Vec<u16>,
    /// Velocity (x, z) per cell in 1/64 mm per tick, row by row.
    pub velocity: Vec<[i16; 2]>,
}

impl Keyframe {
    /// The number of cells in the rectangle.
    #[must_use]
    pub fn cells(&self) -> usize {
        let [_, _, w, h] = self.rect;
        super::grid_cells(w, h)
    }
}

/// Checks that `rect` lies inside a `width × height` grid.
fn check_rect(rect: [u16; 4], width: u16, height: u16) -> Result<(), SimError> {
    let [x, y, w, h] = rect.map(u32::from);
    // Sums of two u16 values in u32 cannot overflow; saturating says so in code.
    if x.saturating_add(w) <= u32::from(width) && y.saturating_add(h) <= u32::from(height) {
        Ok(())
    } else {
        Err(SimError::data("SPIL rectangle", DataProblem::Invalid))
    }
}

impl KindCodec for Spil {
    const KIND: Kind = Kind::Spil;
    type Header = Self;

    fn write_header(&self, w: &mut Writer) -> Result<(), SimError> {
        if self.interval.0 <= 0 {
            return Err(SimError::data("SPIL interval", DataProblem::Invalid));
        }
        write_common(w, &self.provenance, &UNITS)?;
        w.u32(self.patch_id);
        w.u32(self.trigger_id);
        w.u16(self.width);
        w.u16(self.height);
        check_cell(self.cell, self.width, self.height, "SPIL cell")?;
        put_mm(w, self.cell, "SPIL cell")?;
        put_mm3(w, self.origin, "SPIL origin")?;
        put_tick(w, self.interval, "SPIL interval")?;
        w.count(self.keyframes.len(), "SPIL keyframe count")?;
        put_stride(w, RECORD, "SPIL record size")?;
        for k in &self.keyframes {
            check_rect(k.rect, self.width, self.height)?;
            let [rx, ry, rw, rh] = k.rect;
            check_grid(rw, rh, k.depth.len(), "SPIL depth")?;
            check_grid(rw, rh, k.velocity.len(), "SPIL velocity")?;
            for v in [rx, ry, rw, rh] {
                w.u16(v);
            }
        }
        Ok(())
    }

    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError> {
        for k in &self.keyframes {
            for d in &k.depth {
                w.u16(*d);
            }
            for [x, z] in &k.velocity {
                w.i16(*x);
                w.i16(*z);
            }
        }
        Ok(())
    }

    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self, SimError> {
        let newer = Self::KIND.is_newer(version);
        let provenance = read_common(r, &UNITS, newer)?;
        let patch_id = r.u32("SPIL patch id")?;
        let trigger_id = r.u32("SPIL trigger id")?;
        let width = r.u16("SPIL width")?;
        let height = r.u16("SPIL height")?;
        let cell = get_mm(r, "SPIL cell")?;
        check_cell(cell, width, height, "SPIL cell")?;
        let origin = get_mm3(r, "SPIL origin")?;
        let interval = get_tick(r, "SPIL interval")?;
        if interval.0 == 0 {
            return Err(SimError::data("SPIL interval", DataProblem::Invalid));
        }
        let n = r.count("SPIL keyframe count")?;
        let stride = get_stride(r, "SPIL record size")?;
        let keyframes = r.records(n, stride, RECORD, newer, "SPIL keyframes", |r| {
            let rect = [
                r.u16("SPIL rectangle")?,
                r.u16("SPIL rectangle")?,
                r.u16("SPIL rectangle")?,
                r.u16("SPIL rectangle")?,
            ];
            check_rect(rect, width, height)?;
            Ok(Keyframe {
                rect,
                ..Keyframe::default()
            })
        })?;
        Ok(Self {
            provenance,
            patch_id,
            trigger_id,
            width,
            height,
            cell,
            origin,
            interval,
            keyframes,
        })
    }

    fn payload_len(header: &Self) -> Result<usize, SimError> {
        header.keyframes.iter().try_fold(0, |sum, k| {
            add(sum, bytes_of(k.cells(), 6, "SPIL payload")?, "SPIL payload")
        })
    }

    fn read_payload(mut spil: Self, r: &mut Reader<'_>) -> Result<Self, SimError> {
        for k in &mut spil.keyframes {
            let n = k.cells();
            k.depth = r.many(n, 2, "SPIL depth", |r| r.u16("SPIL depth"))?;
            k.velocity = r.many(n, 4, "SPIL velocity", |r| {
                Ok([r.i16("SPIL velocity")?, r.i16("SPIL velocity")?])
            })?;
        }
        Ok(spil)
    }

    fn visit(&self, v: &mut dyn Visit) {
        self.provenance.visit(v);
        v.int("patch_id", Unit::Count, i64::from(self.patch_id));
        v.int("trigger_id", Unit::Count, i64::from(self.trigger_id));
        v.int("width", Unit::Count, i64::from(self.width));
        v.int("height", Unit::Count, i64::from(self.height));
        v.int("cell", Unit::Mm, self.cell.0);
        visit_mm3(v, "origin", self.origin);
        v.int("interval", Unit::Tick, self.interval.0);
        v.open_list("keyframes");
        for k in &self.keyframes {
            v.open("");
            visit_ints(v, "rect", Unit::Count, &k.rect);
            visit_ints(v, "depth", Unit::Mm, &k.depth);
            v.ints(
                "velocity",
                Unit::Vel64,
                &mut k.velocity.iter().flatten().map(|&c| i64::from(c)),
            );
            v.close();
        }
        v.close();
    }
}

#[cfg(test)]
mod tests {
    use super::check_rect;

    #[test]
    fn rectangles_stay_inside_the_grid() {
        assert!(check_rect([0, 0, 4, 4], 4, 4).is_ok());
        assert!(check_rect([1, 0, 4, 4], 4, 4).is_err());
        assert!(check_rect([u16::MAX, 0, u16::MAX, 1], u16::MAX, 1).is_err());
    }
}

//! WVOL: water volumes (spec §4.2, WT-085).
//!
//! Header after provenance and units: a volume count, the record size `u16` (50 in 1.0), then
//! one record per volume:
//! id `u32`, centre `3 × i32` mm, half extents `3 × i32` mm, yaw `u16` turn16, water level `i32`
//! mm, depth class `u8`, drag table length `u16`, current mode `u8` (0 vector, 1 grid), current
//! vector `2 × i16` (x, z) in 1/64 mm per tick, grid width and height `u16`, grid cell size `i32`
//! mm. Payload, per volume in order: the drag table (`i32` Q16 each), then for a grid current
//! `width × height` cells of `2 × i16` (x, z) in 1/64 mm per tick, row by row.

use crate::data::kind::{Kind, KindCodec, Unit, Version, Visit, add, bytes_of};
use crate::data::provenance::Provenance;
use crate::data::reader::Reader;
use crate::data::writer::Writer;
use crate::error::{DataProblem, SimError};
use crate::units::{Mm, Q16, Turn16};

use super::{
    check_cell, check_grid, get_mm, get_mm3, get_stride, put_mm, put_mm3, put_stride, read_common,
    visit_mm3, write_common,
};

/// The size of one volume record in this version.
const RECORD: usize = 50;

/// The units of the header and payload fields, in order.
pub const UNITS: [Unit; 16] = [
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Mm,
    Unit::Turn16,
    Unit::Mm,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Vel64,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Q16,
    Unit::Vel64,
];

/// A file of water volumes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wvol {
    /// Where the file came from.
    pub provenance: Provenance,
    /// The volumes, by stable id order as authored.
    pub volumes: Vec<WaterVolume>,
}

/// One water volume: an oriented box with a water level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaterVolume {
    /// Stable id.
    pub id: u32,
    /// Centre of the box.
    pub center: [Mm; 3],
    /// Half the box size on each axis.
    pub half_extents: [Mm; 3],
    /// Rotation about the vertical axis.
    pub yaw: Turn16,
    /// Height of the water surface.
    pub level: Mm,
    /// Depth class (WT-085).
    pub depth_class: u8,
    /// Drag by table index (WT-085 defines the index).
    pub drag: Vec<Q16>,
    /// The current.
    pub current: Current,
}

/// A volume's current: one vector, or a flow grid over the box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Current {
    /// One velocity (x, z) in 1/64 mm per tick.
    Vector([i16; 2]),
    /// A flow grid of velocities (x, z) in 1/64 mm per tick, row by row.
    Grid {
        /// Cells along x.
        width: u16,
        /// Cells along z.
        height: u16,
        /// The size of one square cell.
        cell: Mm,
        /// `width × height` velocities.
        cells: Vec<[i16; 2]>,
    },
}

impl Default for Current {
    fn default() -> Self {
        Self::Vector([0, 0])
    }
}

/// A volume record with its payload lengths.
#[derive(Debug)]
pub struct Head {
    volume: WaterVolume,
    drag_len: usize,
    cells: usize,
}

impl KindCodec for Wvol {
    const KIND: Kind = Kind::Wvol;
    type Header = (Provenance, Vec<Head>);

    fn write_header(&self, w: &mut Writer) -> Result<(), SimError> {
        write_common(w, &self.provenance, &UNITS)?;
        w.count(self.volumes.len(), "WVOL volume count")?;
        put_stride(w, RECORD, "WVOL record size")?;
        for v in &self.volumes {
            w.u32(v.id);
            put_mm3(w, v.center, "WVOL centre")?;
            if v.half_extents.iter().any(|h| h.0 < 0) {
                return Err(SimError::data("WVOL half extents", DataProblem::Invalid));
            }
            put_mm3(w, v.half_extents, "WVOL half extents")?;
            w.u16(v.yaw.0);
            put_mm(w, v.level, "WVOL level")?;
            w.u8(v.depth_class);
            let drag = u16::try_from(v.drag.len())
                .map_err(|_| SimError::data("WVOL drag table", DataProblem::WrongSize))?;
            w.u16(drag);
            match &v.current {
                Current::Vector([x, z]) => {
                    w.u8(0);
                    w.i16(*x);
                    w.i16(*z);
                    w.u16(0);
                    w.u16(0);
                    w.i32(0);
                }
                Current::Grid {
                    width,
                    height,
                    cell,
                    cells,
                } => {
                    check_grid(*width, *height, cells.len(), "WVOL flow grid")?;
                    check_cell(*cell, *width, *height, "WVOL grid cell")?;
                    w.u8(1);
                    w.i16(0);
                    w.i16(0);
                    w.u16(*width);
                    w.u16(*height);
                    put_mm(w, *cell, "WVOL grid cell")?;
                }
            }
        }
        Ok(())
    }

    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError> {
        for v in &self.volumes {
            for d in &v.drag {
                w.i32(d.0);
            }
            if let Current::Grid { cells, .. } = &v.current {
                for [x, z] in cells {
                    w.i16(*x);
                    w.i16(*z);
                }
            }
        }
        Ok(())
    }

    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self::Header, SimError> {
        let newer = Self::KIND.is_newer(version);
        let provenance = read_common(r, &UNITS, newer)?;
        let n = r.count("WVOL volume count")?;
        let stride = get_stride(r, "WVOL record size")?;
        let heads = r.records(n, stride, RECORD, newer, "WVOL volumes", |r| {
            let id = r.u32("WVOL id")?;
            let center = get_mm3(r, "WVOL centre")?;
            let half_extents = get_mm3(r, "WVOL half extents")?;
            if half_extents.iter().any(|h| h.0 < 0) {
                return Err(SimError::data("WVOL half extents", DataProblem::Invalid));
            }
            let yaw = Turn16(r.u16("WVOL yaw")?);
            let level = get_mm(r, "WVOL level")?;
            let depth_class = r.u8("WVOL depth class")?;
            let drag_len = usize::from(r.u16("WVOL drag table")?);
            let mode = r.u8("WVOL current mode")?;
            let vector = [r.i16("WVOL current")?, r.i16("WVOL current")?];
            let width = r.u16("WVOL grid width")?;
            let height = r.u16("WVOL grid height")?;
            let cell = get_mm(r, "WVOL grid cell")?;
            if mode == 1 {
                check_cell(cell, width, height, "WVOL grid cell")?;
            }
            // Fields the mode does not use must be zero in this version, so one value has one
            // encoding and one content hash; a newer minor may use them.
            let padding_ok = |unused_zero: bool| newer || unused_zero;
            let (current, cells) = match mode {
                0 if padding_ok(width == 0 && height == 0 && cell.0 == 0) => {
                    (Current::Vector(vector), 0)
                }
                1 if padding_ok(vector == [0, 0]) => (
                    Current::Grid {
                        width,
                        height,
                        cell,
                        cells: Vec::new(),
                    },
                    bytes_of(usize::from(width), usize::from(height), "WVOL flow grid")?,
                ),
                _ => return Err(SimError::data("WVOL current mode", DataProblem::Invalid)),
            };
            let volume = WaterVolume {
                id,
                center,
                half_extents,
                yaw,
                level,
                depth_class,
                drag: Vec::new(),
                current,
            };
            Ok(Head {
                volume,
                drag_len,
                cells,
            })
        })?;
        Ok((provenance, heads))
    }

    fn payload_len((_, heads): &Self::Header) -> Result<usize, SimError> {
        heads.iter().try_fold(0, |sum, h| {
            let drag = bytes_of(h.drag_len, 4, "WVOL drag table")?;
            let grid = bytes_of(h.cells, 4, "WVOL flow grid")?;
            add(sum, add(drag, grid, "WVOL payload")?, "WVOL payload")
        })
    }

    fn read_payload(
        (provenance, heads): Self::Header,
        r: &mut Reader<'_>,
    ) -> Result<Self, SimError> {
        let mut volumes = Vec::with_capacity(heads.len());
        for h in heads {
            let mut v = h.volume;
            v.drag = r.many(h.drag_len, 4, "WVOL drag table", |r| {
                r.i32("WVOL drag").map(Q16)
            })?;
            if let Current::Grid { cells, .. } = &mut v.current {
                *cells = r.many(h.cells, 4, "WVOL flow grid", |r| {
                    Ok([r.i16("WVOL flow")?, r.i16("WVOL flow")?])
                })?;
            }
            volumes.push(v);
        }
        Ok(Self {
            provenance,
            volumes,
        })
    }

    fn visit(&self, v: &mut dyn Visit) {
        self.provenance.visit(v);
        v.open_list("volumes");
        for x in &self.volumes {
            v.open("");
            v.int("id", Unit::Count, i64::from(x.id));
            visit_mm3(v, "center", x.center);
            visit_mm3(v, "half_extents", x.half_extents);
            v.int("yaw", Unit::Turn16, i64::from(x.yaw.0));
            v.int("level", Unit::Mm, x.level.0);
            v.int("depth_class", Unit::Count, i64::from(x.depth_class));
            v.ints(
                "drag",
                Unit::Q16,
                &mut x.drag.iter().map(|d| i64::from(d.0)),
            );
            match &x.current {
                Current::Vector(c) => {
                    v.int("current_mode", Unit::Count, 0);
                    super::visit_ints(v, "current", Unit::Vel64, c);
                }
                Current::Grid {
                    width,
                    height,
                    cell,
                    cells,
                } => {
                    v.int("current_mode", Unit::Count, 1);
                    v.int("grid_width", Unit::Count, i64::from(*width));
                    v.int("grid_height", Unit::Count, i64::from(*height));
                    v.int("grid_cell", Unit::Mm, cell.0);
                    v.ints(
                        "grid_flow",
                        Unit::Vel64,
                        &mut cells.iter().flatten().map(|&c| i64::from(c)),
                    );
                }
            }
            v.close();
        }
        v.close();
    }
}

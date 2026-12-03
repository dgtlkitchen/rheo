//! GRND: ground height and obstacle bits per chunk (spec §4.2, WT-038).
//!
//! Header after provenance and units: chunk x and z `i32` (chunk indices), chunk base height
//! `i32` mm, cell size `i32` mm, width and height `u16` cells. Payload: ground height above the
//! chunk base (`u16` mm per cell), then obstacle bits (`u8` per cell, meanings set by WT-038),
//! both row by row. The cover height of stage 2 (WT-012) comes as a minor version.

use crate::data::kind::{Kind, KindCodec, Unit, Version, Visit, bytes_of};
use crate::data::provenance::Provenance;
use crate::data::reader::Reader;
use crate::data::writer::Writer;
use crate::error::SimError;
use crate::units::Mm;

use super::{check_cell, check_grid, get_mm, put_mm, read_common, visit_ints, write_common};

/// The units of the header and payload fields, in order.
pub const UNITS: [Unit; 8] = [
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Mm,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Bits,
];

/// One ground chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grnd {
    /// Where the file came from.
    pub provenance: Provenance,
    /// The chunk's index along x.
    pub chunk_x: i32,
    /// The chunk's index along z.
    pub chunk_z: i32,
    /// The height that cell heights are measured from.
    pub base: Mm,
    /// The size of one square cell.
    pub cell: Mm,
    /// Cells along x.
    pub width: u16,
    /// Cells along z.
    pub height: u16,
    /// Ground height above `base` per cell, in mm, row by row.
    pub heights: Vec<u16>,
    /// Obstacle bits per cell, row by row.
    pub obstacles: Vec<u8>,
}

impl Grnd {
    fn cells(&self) -> usize {
        super::grid_cells(self.width, self.height)
    }
}

impl KindCodec for Grnd {
    const KIND: Kind = Kind::Grnd;
    type Header = Self;

    fn write_header(&self, w: &mut Writer) -> Result<(), SimError> {
        check_grid(self.width, self.height, self.heights.len(), "GRND heights")?;
        check_grid(
            self.width,
            self.height,
            self.obstacles.len(),
            "GRND obstacles",
        )?;
        write_common(w, &self.provenance, &UNITS)?;
        w.i32(self.chunk_x);
        w.i32(self.chunk_z);
        put_mm(w, self.base, "GRND base")?;
        check_cell(self.cell, self.width, self.height, "GRND cell")?;
        put_mm(w, self.cell, "GRND cell")?;
        w.u16(self.width);
        w.u16(self.height);
        Ok(())
    }

    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError> {
        for h in &self.heights {
            w.u16(*h);
        }
        w.bytes(&self.obstacles);
        Ok(())
    }

    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self, SimError> {
        let newer = Self::KIND.is_newer(version);
        let g = Self {
            provenance: read_common(r, &UNITS, newer)?,
            chunk_x: r.i32("GRND chunk x")?,
            chunk_z: r.i32("GRND chunk z")?,
            base: get_mm(r, "GRND base")?,
            cell: get_mm(r, "GRND cell")?,
            width: r.u16("GRND width")?,
            height: r.u16("GRND height")?,
            ..Self::default()
        };
        check_cell(g.cell, g.width, g.height, "GRND cell")?;
        Ok(g)
    }

    fn payload_len(header: &Self) -> Result<usize, SimError> {
        bytes_of(header.cells(), 3, "GRND payload")
    }

    fn read_payload(mut g: Self, r: &mut Reader<'_>) -> Result<Self, SimError> {
        let n = g.cells();
        g.heights = r.many(n, 2, "GRND heights", |r| r.u16("GRND height"))?;
        g.obstacles = r.take(n, "GRND obstacles")?.to_vec();
        Ok(g)
    }

    fn visit(&self, v: &mut dyn Visit) {
        self.provenance.visit(v);
        v.int("chunk_x", Unit::Count, i64::from(self.chunk_x));
        v.int("chunk_z", Unit::Count, i64::from(self.chunk_z));
        v.int("base", Unit::Mm, self.base.0);
        v.int("cell", Unit::Mm, self.cell.0);
        v.int("width", Unit::Count, i64::from(self.width));
        v.int("height", Unit::Count, i64::from(self.height));
        visit_ints(v, "heights", Unit::Mm, &self.heights);
        visit_ints(v, "obstacles", Unit::Bits, &self.obstacles);
    }
}

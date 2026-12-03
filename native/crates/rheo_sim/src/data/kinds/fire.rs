//! FIRE: flammable nodes, neighbour lists, ground fuel grid (spec §4.2, WT-088).
//!
//! Header after provenance and units: node count `u32`, neighbour total `u32`, node record size
//! `u16` (30 in 1.0), fuel grid width and height `u16` cells, cell size `i32` mm, origin
//! `3 × i32` mm. Payload: one record per node (id `u32`, position `3 × i32` mm, fuel `u32`,
//! ignition threshold `u32`, burn time `u32` ticks, neighbour count `u16`); then every node's
//! neighbours in node order, each a node index `u32` and a distance `i32` mm, nearest first;
//! then the ground fuel grid, `u8` per cell, row by row. The neighbour list and the fuel grid
//! carry no record size: their layout changes only with a major version (interview 24 R5). The
//! cell size is positive when the grid has cells.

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

/// The size of one node record in this version.
const RECORD: usize = 30;

/// The decoded header: the area without its lists, the node count, the neighbour total, the node
/// record size and whether the file is a newer minor.
pub type Header = (Fire, usize, usize, usize, bool);

/// The units of the header and payload fields, in order.
pub const UNITS: [Unit; 16] = [
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Mm,
    Unit::Count,
    Unit::Mm,
    Unit::Count,
    Unit::Count,
    Unit::Tick,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Count,
];

/// Flammable nodes and ground fuel of one area.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fire {
    /// Where the file came from.
    pub provenance: Provenance,
    /// The nodes, in index order.
    pub nodes: Vec<FireNode>,
    /// Fuel grid cells along x.
    pub width: u16,
    /// Fuel grid cells along z.
    pub height: u16,
    /// The size of one square cell.
    pub cell: Mm,
    /// The world position of the grid's corner.
    pub origin: [Mm; 3],
    /// Ground fuel per cell, row by row.
    pub ground_fuel: Vec<u8>,
}

/// One flammable node.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FireNode {
    /// Stable id.
    pub id: u32,
    /// Position.
    pub position: [Mm; 3],
    /// Fuel, in the heat units of WT-088.
    pub fuel: u32,
    /// The heat at which the node ignites, in the same units.
    pub ignition: u32,
    /// How long the node burns.
    pub burn: Tick,
    /// Neighbours: node index and distance, nearest first.
    pub neighbours: Vec<(u32, Mm)>,
}

impl Fire {
    /// Checks the rules the types do not: neighbour indices, order and the grid size.
    fn check(&self) -> Result<(), SimError> {
        check_grid(
            self.width,
            self.height,
            self.ground_fuel.len(),
            "FIRE fuel grid",
        )?;
        let count = self.nodes.len();
        for n in &self.nodes {
            let in_range = n
                .neighbours
                .iter()
                .all(|&(i, d)| usize::try_from(i).is_ok_and(|i| i < count) && d.0 >= 0);
            if !in_range {
                return Err(SimError::data("FIRE neighbour", DataProblem::Invalid));
            }
            if !n.neighbours.is_sorted_by_key(|&(_, d)| d) {
                return Err(SimError::data("FIRE neighbour order", DataProblem::Invalid));
            }
        }
        Ok(())
    }
}

impl KindCodec for Fire {
    const KIND: Kind = Kind::Fire;
    type Header = Header;

    fn write_header(&self, w: &mut Writer) -> Result<(), SimError> {
        self.check()?;
        write_common(w, &self.provenance, &UNITS)?;
        w.count(self.nodes.len(), "FIRE node count")?;
        let total = self
            .nodes
            .iter()
            .try_fold(0_usize, |sum, n| sum.checked_add(n.neighbours.len()))
            .ok_or(SimError::data(
                "FIRE neighbour total",
                DataProblem::WrongSize,
            ))?;
        w.count(total, "FIRE neighbour total")?;
        put_stride(w, RECORD, "FIRE record size")?;
        w.u16(self.width);
        w.u16(self.height);
        check_cell(self.cell, self.width, self.height, "FIRE cell")?;
        put_mm(w, self.cell, "FIRE cell")?;
        put_mm3(w, self.origin, "FIRE origin")
    }

    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError> {
        for n in &self.nodes {
            w.u32(n.id);
            put_mm3(w, n.position, "FIRE position")?;
            w.u32(n.fuel);
            w.u32(n.ignition);
            put_tick(w, n.burn, "FIRE burn time")?;
            let count = u16::try_from(n.neighbours.len())
                .map_err(|_| SimError::data("FIRE neighbour count", DataProblem::WrongSize))?;
            w.u16(count);
        }
        for n in &self.nodes {
            for &(i, d) in &n.neighbours {
                w.u32(i);
                put_mm(w, d, "FIRE neighbour distance")?;
            }
        }
        w.bytes(&self.ground_fuel);
        Ok(())
    }

    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self::Header, SimError> {
        let newer = Self::KIND.is_newer(version);
        let provenance = read_common(r, &UNITS, newer)?;
        let nodes = r.count("FIRE node count")?;
        let total = r.count("FIRE neighbour total")?;
        let stride = get_stride(r, "FIRE record size")?;
        let fire = Self {
            provenance,
            width: r.u16("FIRE width")?,
            height: r.u16("FIRE height")?,
            cell: get_mm(r, "FIRE cell")?,
            origin: get_mm3(r, "FIRE origin")?,
            ..Self::default()
        };
        check_cell(fire.cell, fire.width, fire.height, "FIRE cell")?;
        Ok((fire, nodes, total, stride, newer))
    }

    fn payload_len((fire, nodes, total, stride, _): &Self::Header) -> Result<usize, SimError> {
        let grid = bytes_of(
            usize::from(fire.width),
            usize::from(fire.height),
            "FIRE fuel grid",
        )?;
        let nodes = bytes_of(*nodes, *stride, "FIRE nodes")?;
        let links = bytes_of(*total, 8, "FIRE neighbours")?;
        add(add(nodes, links, "FIRE payload")?, grid, "FIRE payload")
    }

    fn read_payload(
        (mut fire, nodes, total, stride, newer): Self::Header,
        r: &mut Reader<'_>,
    ) -> Result<Self, SimError> {
        // No reservation: `nodes` comes from the file and is checked against the bytes present
        // by `records` first.
        let mut counts = Vec::new();
        fire.nodes = r.records(nodes, stride, RECORD, newer, "FIRE nodes", |r| {
            let node = FireNode {
                id: r.u32("FIRE id")?,
                position: get_mm3(r, "FIRE position")?,
                fuel: r.u32("FIRE fuel")?,
                ignition: r.u32("FIRE ignition")?,
                burn: get_tick(r, "FIRE burn time")?,
                neighbours: Vec::new(),
            };
            counts.push(usize::from(r.u16("FIRE neighbour count")?));
            Ok(node)
        })?;
        let sum = counts
            .iter()
            .try_fold(0_usize, |sum, &n| sum.checked_add(n));
        if sum != Some(total) {
            return Err(SimError::data(
                "FIRE neighbour total",
                DataProblem::WrongSize,
            ));
        }
        for (node, n) in fire.nodes.iter_mut().zip(counts) {
            node.neighbours = r.many(n, 8, "FIRE neighbours", |r| {
                Ok((
                    r.u32("FIRE neighbour")?,
                    get_mm(r, "FIRE neighbour distance")?,
                ))
            })?;
        }
        let cells = super::grid_cells(fire.width, fire.height);
        fire.ground_fuel = r.take(cells, "FIRE fuel grid")?.to_vec();
        fire.check()?;
        Ok(fire)
    }

    fn visit(&self, v: &mut dyn Visit) {
        self.provenance.visit(v);
        v.int("width", Unit::Count, i64::from(self.width));
        v.int("height", Unit::Count, i64::from(self.height));
        v.int("cell", Unit::Mm, self.cell.0);
        visit_mm3(v, "origin", self.origin);
        v.open_list("nodes");
        for n in &self.nodes {
            v.open("");
            v.int("id", Unit::Count, i64::from(n.id));
            visit_mm3(v, "position", n.position);
            v.int("fuel", Unit::Count, i64::from(n.fuel));
            v.int("ignition", Unit::Count, i64::from(n.ignition));
            v.int("burn", Unit::Tick, n.burn.0);
            v.wide_ints(
                "neighbours",
                Unit::Count,
                &mut n.neighbours.iter().map(|&(i, _)| i64::from(i)),
            );
            v.ints(
                "neighbour_distance",
                Unit::Mm,
                &mut n.neighbours.iter().map(|&(_, d)| d.0),
            );
            v.close();
        }
        v.close();
        visit_ints(v, "ground_fuel", Unit::Count, &self.ground_fuel);
    }
}

#[cfg(test)]
mod tests {
    use super::{Fire, FireNode};
    use crate::units::Mm;

    #[test]
    fn neighbours_must_exist_and_be_nearest_first() {
        let node = |neighbours| FireNode {
            neighbours,
            ..FireNode::default()
        };
        let fire = |nodes| Fire {
            nodes,
            ..Fire::default()
        };
        assert!(
            fire(vec![node(vec![(1, Mm(5))]), node(vec![])])
                .check()
                .is_ok()
        );
        assert!(
            fire(vec![node(vec![(2, Mm(5))]), node(vec![])])
                .check()
                .is_err()
        );
        let unsorted = vec![(1, Mm(9)), (0, Mm(5))];
        assert!(fire(vec![node(unsorted), node(vec![])]).check().is_err());
    }
}

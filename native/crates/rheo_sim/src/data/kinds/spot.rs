//! SPOT: a spot's fixed environment (spec §4.2, host-task, was WT-080).
//!
//! Header after provenance and units: spot id `u32`, time of day `u32` world ms, wind direction
//! `u8` dir8, wind speed `i32` mm per tick (zero or more), then five `u32` counts: water levels,
//! valves, cycles, burning nodes, burning cells; then three `u16` record sizes (8 each in 1.0)
//! for the water level, valve and cycle records. Payload, in that order: water level records
//! (volume id `u32`, level `i32` mm), valve records (valve id `u32`, opening `i32` Q16), cycle
//! records (jet or vent id `u32`, phase `u32` ticks), burning node indices `u32`, burning
//! fuel-cell indices `u32`. The index lists change only with a major version. Every list is
//! sorted by id or index and holds no duplicates.

use crate::data::kind::{Kind, KindCodec, Unit, Version, Visit, add, bytes_of};
use crate::data::provenance::Provenance;
use crate::data::reader::Reader;
use crate::data::writer::Writer;
use crate::error::{DataProblem, SimError};
use crate::units::{Dir8, Mm, MmPerTick, Q16, Tick, WorldMs};

use super::{
    get_mm, get_stride, get_tick, put_mm, put_stride, put_tick, read_common, write_common,
};

/// The size of one water level, valve or cycle record in this version.
const RECORD: usize = 8;

/// The decoded header: the spot without its lists, the five counts, the three record sizes and
/// whether the file is a newer minor.
pub type Header = (Spot, [usize; 5], [usize; 3], bool);

/// The units of the header and payload fields, in order.
pub const UNITS: [Unit; 20] = [
    Unit::Count,
    Unit::WorldMs,
    Unit::Dir8,
    Unit::MmPerTick,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Count,
    Unit::Q16,
    Unit::Count,
    Unit::Tick,
    Unit::Count,
    Unit::Count,
];

/// A spot's environment at the start of a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spot {
    /// Where the file came from.
    pub provenance: Provenance,
    /// Stable id of the spot.
    pub spot_id: u32,
    /// Time of day, `0..WorldMs::DAY`.
    pub time_of_day: WorldMs,
    /// Wind direction.
    pub wind_dir: Dir8,
    /// Wind speed, zero or more; the direction is `wind_dir`.
    pub wind: MmPerTick,
    /// Water level per volume id.
    pub water_levels: Vec<(u32, Mm)>,
    /// Opening per valve id, `0..=1.0`.
    pub valves: Vec<(u32, Q16)>,
    /// Phase per jet or vent id.
    pub cycles: Vec<(u32, Tick)>,
    /// Nodes burning at the start (indices into the area's FIRE file).
    pub burning_nodes: Vec<u32>,
    /// Fuel cells burning at the start.
    pub burning_cells: Vec<u32>,
}

/// True when the keys rise strictly: sorted, no duplicates.
fn strictly_rising<T, K: Ord>(xs: &[T], key: impl Fn(&T) -> K) -> bool {
    xs.windows(2).all(|w| match w {
        [a, b] => key(a) < key(b),
        _ => true,
    })
}

impl Spot {
    /// Checks the rules the types do not.
    fn check(&self) -> Result<(), SimError> {
        if !(0..WorldMs::DAY.0).contains(&self.time_of_day.0) {
            return Err(SimError::data("SPOT time of day", DataProblem::Invalid));
        }
        if self.wind.0 < 0 {
            return Err(SimError::data("SPOT wind", DataProblem::Invalid));
        }
        if !self
            .valves
            .iter()
            .all(|(_, q)| (0..=Q16::ONE.0).contains(&q.0))
        {
            return Err(SimError::data("SPOT valve", DataProblem::Invalid));
        }
        let sorted = strictly_rising(&self.water_levels, |x| x.0)
            && strictly_rising(&self.valves, |x| x.0)
            && strictly_rising(&self.cycles, |x| x.0)
            && strictly_rising(&self.burning_nodes, |&x| x)
            && strictly_rising(&self.burning_cells, |&x| x);
        if sorted {
            Ok(())
        } else {
            Err(SimError::data("SPOT list order", DataProblem::Invalid))
        }
    }
}

impl KindCodec for Spot {
    const KIND: Kind = Kind::Spot;
    type Header = Header;

    fn write_header(&self, w: &mut Writer) -> Result<(), SimError> {
        self.check()?;
        write_common(w, &self.provenance, &UNITS)?;
        w.u32(self.spot_id);
        let tod = u32::try_from(self.time_of_day.0)
            .map_err(|_| SimError::data("SPOT time of day", DataProblem::Invalid))?;
        w.u32(tod);
        w.u8(self.wind_dir.get());
        w.i32(self.wind.0);
        w.count(self.water_levels.len(), "SPOT water levels")?;
        w.count(self.valves.len(), "SPOT valves")?;
        w.count(self.cycles.len(), "SPOT cycles")?;
        w.count(self.burning_nodes.len(), "SPOT burning nodes")?;
        w.count(self.burning_cells.len(), "SPOT burning cells")?;
        for field in [
            "SPOT level record",
            "SPOT valve record",
            "SPOT cycle record",
        ] {
            put_stride(w, RECORD, field)?;
        }
        Ok(())
    }

    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError> {
        for &(id, level) in &self.water_levels {
            w.u32(id);
            put_mm(w, level, "SPOT water level")?;
        }
        for &(id, q) in &self.valves {
            w.u32(id);
            w.i32(q.0);
        }
        for &(id, phase) in &self.cycles {
            w.u32(id);
            put_tick(w, phase, "SPOT cycle phase")?;
        }
        for &i in self.burning_nodes.iter().chain(&self.burning_cells) {
            w.u32(i);
        }
        Ok(())
    }

    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self::Header, SimError> {
        let newer = Self::KIND.is_newer(version);
        let provenance = read_common(r, &UNITS, newer)?;
        let spot_id = r.u32("SPOT id")?;
        let time_of_day = WorldMs(i64::from(r.u32("SPOT time of day")?));
        let wind_dir = Dir8::try_from(r.u8("SPOT wind direction")?)
            .map_err(|_| SimError::data("SPOT wind direction", DataProblem::Invalid))?;
        let wind = MmPerTick(r.i32("SPOT wind")?);
        let counts = [
            r.count("SPOT water levels")?,
            r.count("SPOT valves")?,
            r.count("SPOT cycles")?,
            r.count("SPOT burning nodes")?,
            r.count("SPOT burning cells")?,
        ];
        let strides = [
            get_stride(r, "SPOT level record")?,
            get_stride(r, "SPOT valve record")?,
            get_stride(r, "SPOT cycle record")?,
        ];
        let spot = Self {
            provenance,
            spot_id,
            time_of_day,
            wind_dir,
            wind,
            ..Self::default()
        };
        Ok((spot, counts, strides, newer))
    }

    fn payload_len((_, counts, strides, _): &Self::Header) -> Result<usize, SimError> {
        let [levels, valves, cycles, nodes, cells] = *counts;
        let records = [levels, valves, cycles]
            .into_iter()
            .zip(*strides)
            .try_fold(0, |sum, (n, stride)| {
                add(sum, bytes_of(n, stride, "SPOT payload")?, "SPOT payload")
            })?;
        let ids = bytes_of(add(nodes, cells, "SPOT payload")?, 4, "SPOT payload")?;
        add(records, ids, "SPOT payload")
    }

    fn read_payload(
        (mut spot, counts, strides, newer): Self::Header,
        r: &mut Reader<'_>,
    ) -> Result<Self, SimError> {
        let [levels, valves, cycles, nodes, cells] = counts;
        let [level_stride, valve_stride, cycle_stride] = strides;
        spot.water_levels = r.records(
            levels,
            level_stride,
            RECORD,
            newer,
            "SPOT water levels",
            |r| Ok((r.u32("SPOT volume id")?, get_mm(r, "SPOT water level")?)),
        )?;
        spot.valves = r.records(valves, valve_stride, RECORD, newer, "SPOT valves", |r| {
            Ok((r.u32("SPOT valve id")?, Q16(r.i32("SPOT valve")?)))
        })?;
        spot.cycles = r.records(cycles, cycle_stride, RECORD, newer, "SPOT cycles", |r| {
            Ok((r.u32("SPOT cycle id")?, get_tick(r, "SPOT cycle phase")?))
        })?;
        spot.burning_nodes = r.many(nodes, 4, "SPOT burning nodes", |r| {
            r.u32("SPOT burning node")
        })?;
        spot.burning_cells = r.many(cells, 4, "SPOT burning cells", |r| {
            r.u32("SPOT burning cell")
        })?;
        spot.check()?;
        Ok(spot)
    }

    fn visit(&self, v: &mut dyn Visit) {
        self.provenance.visit(v);
        v.int("spot_id", Unit::Count, i64::from(self.spot_id));
        v.int("time_of_day", Unit::WorldMs, self.time_of_day.0);
        v.int("wind_dir", Unit::Dir8, i64::from(self.wind_dir.get()));
        v.int("wind", Unit::MmPerTick, i64::from(self.wind.0));
        v.wide_ints(
            "water_level_ids",
            Unit::Count,
            &mut self.water_levels.iter().map(|x| i64::from(x.0)),
        );
        v.ints(
            "water_levels",
            Unit::Mm,
            &mut self.water_levels.iter().map(|x| x.1.0),
        );
        v.wide_ints(
            "valve_ids",
            Unit::Count,
            &mut self.valves.iter().map(|x| i64::from(x.0)),
        );
        v.ints(
            "valves",
            Unit::Q16,
            &mut self.valves.iter().map(|x| i64::from(x.1.0)),
        );
        v.wide_ints(
            "cycle_ids",
            Unit::Count,
            &mut self.cycles.iter().map(|x| i64::from(x.0)),
        );
        v.wide_ints(
            "cycle_phases",
            Unit::Tick,
            &mut self.cycles.iter().map(|x| x.1.0),
        );
        v.wide_ints(
            "burning_nodes",
            Unit::Count,
            &mut self.burning_nodes.iter().map(|&x| i64::from(x)),
        );
        v.wide_ints(
            "burning_cells",
            Unit::Count,
            &mut self.burning_cells.iter().map(|&x| i64::from(x)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::Spot;
    use crate::units::{MmPerTick, Q16, WorldMs};

    #[test]
    fn ranges_and_order() {
        assert!(Spot::default().check().is_ok());
        let late = Spot {
            time_of_day: WorldMs::DAY,
            ..Spot::default()
        };
        assert!(late.check().is_err());
        let wide_valve = Spot {
            valves: vec![(1, Q16(Q16::ONE.0 + 1))],
            ..Spot::default()
        };
        assert!(wide_valve.check().is_err());
        let backwards = Spot {
            wind: MmPerTick(-1),
            ..Spot::default()
        };
        assert!(backwards.check().is_err());
        let twice = Spot {
            burning_nodes: vec![3, 3],
            ..Spot::default()
        };
        assert!(twice.check().is_err());
    }
}

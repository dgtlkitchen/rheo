//! FCON: force cones for jets and vents (spec §4.2, WT-086).
//!
//! Header after provenance and units: a cone count, the cone record size `u16` (44 in 1.0), the
//! strength record size `u16` (8 in 1.0), then one record per cone: id `u32`, apex `3 × i32` mm,
//! axis `3 × i16` Q14 (a unit vector), length `i32` mm, half-angle tangent `i32` Q16, cycle
//! period `u32` ticks, on time `u32` ticks, phase `u32` ticks, strength table length `u16`.
//! Payload, per cone in order: the strength table, one record per entry (distance `i32` mm,
//! strength `i32` Q16), by rising distance.

use crate::data::kind::{Kind, KindCodec, Unit, Version, Visit, add, bytes_of};
use crate::data::provenance::Provenance;
use crate::data::reader::Reader;
use crate::data::writer::Writer;
use crate::error::{DataProblem, SimError};
use crate::units::{Mm, Q14, Q16, Tick};

use super::{
    get_mm, get_mm3, get_stride, get_tick, put_mm, put_mm3, put_stride, put_tick, read_common,
    visit_mm3, write_common,
};

/// The size of one cone record in this version.
const RECORD: usize = 44;
/// The size of one strength table record in this version.
const STRENGTH: usize = 8;

/// The decoded header: provenance, each cone with its table length, the strength record size
/// and whether the file is a newer minor.
pub type Header = (Provenance, Vec<(ForceCone, usize)>, usize, bool);

/// The units of the header and payload fields, in order.
pub const UNITS: [Unit; 14] = [
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Count,
    Unit::Mm,
    Unit::Q14,
    Unit::Mm,
    Unit::Q16,
    Unit::Tick,
    Unit::Tick,
    Unit::Tick,
    Unit::Count,
    Unit::Mm,
    Unit::Q16,
];

/// How far the squared length of an axis may stray from 1.0 (Q14 squared), about 0.4 %: the
/// rounding of three Q14 components stays well inside it.
const AXIS_SLACK: u64 = 16_384 * 64;

/// A file of force cones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fcon {
    /// Where the file came from.
    pub provenance: Provenance,
    /// The cones.
    pub cones: Vec<ForceCone>,
}

/// One force cone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForceCone {
    /// Stable id.
    pub id: u32,
    /// The tip of the cone.
    pub apex: [Mm; 3],
    /// The direction the cone opens in, a unit vector.
    pub axis: [Q14; 3],
    /// How far the cone reaches.
    pub length: Mm,
    /// The tangent of the half-angle.
    pub half_angle_tan: Q16,
    /// The length of one on-off cycle; zero for always on.
    pub period: Tick,
    /// How long the cone is on in each cycle.
    pub on: Tick,
    /// Where in the cycle tick zero falls.
    pub phase: Tick,
    /// Strength by distance from the apex: (distance, strength), by rising distance.
    pub strength: Vec<(Mm, Q16)>,
}

impl Default for ForceCone {
    fn default() -> Self {
        Self {
            id: 0,
            apex: [Mm(0); 3],
            axis: [Q14::ZERO, Q14::ONE, Q14::ZERO],
            length: Mm(0),
            half_angle_tan: Q16::ZERO,
            period: Tick(0),
            on: Tick(0),
            phase: Tick(0),
            strength: Vec::new(),
        }
    }
}

/// True when `axis` has length 1.0 within the slack of Q14 rounding.
///
/// Each squared component is at most 2^30 and their sum at most 3 × 2^30, so the `i64`
/// arithmetic cannot overflow; it is written saturating all the same.
#[must_use]
pub fn is_unit(axis: [Q14; 3]) -> bool {
    let sq = axis
        .iter()
        .map(|c| i64::from(c.0).saturating_mul(i64::from(c.0)))
        .fold(0_i64, i64::saturating_add);
    let one = i64::from(Q14::ONE.0).saturating_mul(i64::from(Q14::ONE.0));
    sq.abs_diff(one) <= AXIS_SLACK
}

/// Checks the rules of one cone that the types do not.
fn check(c: &ForceCone) -> Result<(), SimError> {
    if !is_unit(c.axis) {
        return Err(SimError::data("FCON axis", DataProblem::Invalid));
    }
    if c.length.0 < 0 || c.half_angle_tan.0 < 0 {
        return Err(SimError::data("FCON shape", DataProblem::Invalid));
    }
    if c.on.0 > c.period.0 || (c.period.0 > 0 && c.phase.0 >= c.period.0) {
        return Err(SimError::data("FCON cycle", DataProblem::Invalid));
    }
    if !c.strength.is_sorted_by(|a, b| a.0 < b.0) {
        return Err(SimError::data("FCON strength table", DataProblem::Invalid));
    }
    Ok(())
}

impl KindCodec for Fcon {
    const KIND: Kind = Kind::Fcon;
    type Header = Header;

    fn write_header(&self, w: &mut Writer) -> Result<(), SimError> {
        write_common(w, &self.provenance, &UNITS)?;
        w.count(self.cones.len(), "FCON cone count")?;
        put_stride(w, RECORD, "FCON record size")?;
        put_stride(w, STRENGTH, "FCON strength record size")?;
        for c in &self.cones {
            check(c)?;
            w.u32(c.id);
            put_mm3(w, c.apex, "FCON apex")?;
            for a in c.axis {
                w.i16(a.0);
            }
            put_mm(w, c.length, "FCON length")?;
            w.i32(c.half_angle_tan.0);
            put_tick(w, c.period, "FCON period")?;
            put_tick(w, c.on, "FCON on time")?;
            put_tick(w, c.phase, "FCON phase")?;
            let n = u16::try_from(c.strength.len())
                .map_err(|_| SimError::data("FCON strength table", DataProblem::WrongSize))?;
            w.u16(n);
        }
        Ok(())
    }

    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError> {
        for c in &self.cones {
            for (d, s) in &c.strength {
                put_mm(w, *d, "FCON strength distance")?;
                w.i32(s.0);
            }
        }
        Ok(())
    }

    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self::Header, SimError> {
        let newer = Self::KIND.is_newer(version);
        let provenance = read_common(r, &UNITS, newer)?;
        let n = r.count("FCON cone count")?;
        let stride = get_stride(r, "FCON record size")?;
        let strength = get_stride(r, "FCON strength record size")?;
        if strength < STRENGTH || (!newer && strength != STRENGTH) {
            return Err(SimError::data(
                "FCON strength record size",
                DataProblem::WrongSize,
            ));
        }
        let cones = r.records(n, stride, RECORD, newer, "FCON cones", |r| {
            let cone = ForceCone {
                id: r.u32("FCON id")?,
                apex: get_mm3(r, "FCON apex")?,
                axis: [
                    Q14(r.i16("FCON axis")?),
                    Q14(r.i16("FCON axis")?),
                    Q14(r.i16("FCON axis")?),
                ],
                length: get_mm(r, "FCON length")?,
                half_angle_tan: Q16(r.i32("FCON half-angle")?),
                period: get_tick(r, "FCON period")?,
                on: get_tick(r, "FCON on time")?,
                phase: get_tick(r, "FCON phase")?,
                strength: Vec::new(),
            };
            let len = usize::from(r.u16("FCON strength table")?);
            Ok((cone, len))
        })?;
        Ok((provenance, cones, strength, newer))
    }

    fn payload_len((_, cones, strength, _): &Self::Header) -> Result<usize, SimError> {
        cones.iter().try_fold(0, |sum, (_, len)| {
            add(
                sum,
                bytes_of(*len, *strength, "FCON payload")?,
                "FCON payload",
            )
        })
    }

    fn read_payload(
        (provenance, heads, strength, newer): Self::Header,
        r: &mut Reader<'_>,
    ) -> Result<Self, SimError> {
        let mut cones = Vec::with_capacity(heads.len());
        for (mut c, len) in heads {
            c.strength = r.records(len, strength, STRENGTH, newer, "FCON strength table", |r| {
                Ok((
                    get_mm(r, "FCON strength distance")?,
                    Q16(r.i32("FCON strength")?),
                ))
            })?;
            check(&c)?;
            cones.push(c);
        }
        Ok(Self { provenance, cones })
    }

    fn visit(&self, v: &mut dyn Visit) {
        self.provenance.visit(v);
        v.open_list("cones");
        for c in &self.cones {
            v.open("");
            v.int("id", Unit::Count, i64::from(c.id));
            visit_mm3(v, "apex", c.apex);
            v.ints(
                "axis",
                Unit::Q14,
                &mut c.axis.iter().map(|a| i64::from(a.0)),
            );
            v.int("length", Unit::Mm, c.length.0);
            v.int("half_angle_tan", Unit::Q16, i64::from(c.half_angle_tan.0));
            v.int("period", Unit::Tick, c.period.0);
            v.int("on", Unit::Tick, c.on.0);
            v.int("phase", Unit::Tick, c.phase.0);
            v.ints(
                "strength_distance",
                Unit::Mm,
                &mut c.strength.iter().map(|s| s.0.0),
            );
            v.ints(
                "strength",
                Unit::Q16,
                &mut c.strength.iter().map(|s| i64::from(s.1.0)),
            );
            v.close();
        }
        v.close();
    }
}

#[cfg(test)]
mod tests {
    use super::{ForceCone, check, is_unit};
    use crate::units::{Mm, Q14, Q16, Tick};

    #[test]
    fn axis_must_be_a_unit_vector() {
        assert!(is_unit([Q14(0), Q14(16_384), Q14(0)]));
        // (1, 1, 0) / sqrt 2, rounded.
        assert!(is_unit([Q14(11_585), Q14(11_585), Q14(0)]));
        assert!(!is_unit([Q14(0), Q14(0), Q14(0)]));
        assert!(!is_unit([Q14(16_384), Q14(16_384), Q14(0)]));
    }

    #[test]
    fn cycle_and_table_rules() {
        let ok = ForceCone {
            period: Tick(120),
            on: Tick(60),
            phase: Tick(10),
            strength: vec![(Mm(0), Q16::ONE), (Mm(500), Q16::ZERO)],
            ..ForceCone::default()
        };
        assert!(check(&ok).is_ok());
        let long_on = ForceCone {
            on: Tick(121),
            ..ok.clone()
        };
        assert!(check(&long_on).is_err());
        let unsorted = ForceCone {
            strength: vec![(Mm(500), Q16::ONE), (Mm(0), Q16::ZERO)],
            ..ok
        };
        assert!(check(&unsorted).is_err());
    }
}

//! The kinds of spec §4.2, the helpers they share, and [`AnyKind`] for readers that take any
//! kind (`ovcd-dump`, `RheoData`).
//!
//! Every kind header starts the same way: the provenance block, then the unit table of the kind:
//! one unit code per field of the header and of the payload, in file order (a field that repeats
//! per record is listed once). The table is append-only: a reader rejects a file whose table
//! differs from its own, except that a newer minor may add codes at the end.
//! Lengths are stored as `i32` millimetres and durations as `u32` ticks; a value outside that
//! range is refused by the writer, never wrapped.

pub mod fcon;
pub mod fire;
pub mod grnd;
pub mod spil;
pub mod spot;
pub mod wvol;

use crate::error::{DataProblem, SimError};
use crate::units::{Mm, Tick};

use super::container::{self, Parts};
use super::kind::{Kind, KindCodec, Unit, Visit, read_units, write_units};
use super::provenance::Provenance;
use super::reader::Reader;
use super::writer::Writer;

/// Writes the provenance block and the unit table.
pub(crate) fn write_common(
    w: &mut Writer,
    provenance: &Provenance,
    units: &[Unit],
) -> Result<(), SimError> {
    provenance.write(w)?;
    write_units(w, units)
}

/// Reads the provenance block and checks the unit table (`newer`: see [`Kind::is_newer`]).
pub(crate) fn read_common(
    r: &mut Reader<'_>,
    units: &[Unit],
    newer: bool,
) -> Result<Provenance, SimError> {
    let provenance = Provenance::read(r)?;
    read_units(r, units, newer)?;
    Ok(provenance)
}

/// Reads a record size stored as a `u16` before a list of fixed-size records.
pub(crate) fn get_stride(r: &mut Reader<'_>, field: &'static str) -> Result<usize, SimError> {
    r.u16(field).map(usize::from)
}

/// Writes a record size as a `u16`.
pub(crate) fn put_stride(w: &mut Writer, size: usize, field: &'static str) -> Result<(), SimError> {
    let size = u16::try_from(size).map_err(|_| SimError::data(field, DataProblem::WrongSize))?;
    w.u16(size);
    Ok(())
}

/// Writes a length as an `i32` of millimetres.
pub(crate) fn put_mm(w: &mut Writer, v: Mm, field: &'static str) -> Result<(), SimError> {
    let v = i32::try_from(v.0).map_err(|_| SimError::data(field, DataProblem::Invalid))?;
    w.i32(v);
    Ok(())
}

/// Reads a length stored as an `i32` of millimetres.
pub(crate) fn get_mm(r: &mut Reader<'_>, field: &'static str) -> Result<Mm, SimError> {
    r.i32(field).map(|v| Mm(i64::from(v)))
}

/// Writes a position or extent of three lengths.
pub(crate) fn put_mm3(w: &mut Writer, v: [Mm; 3], field: &'static str) -> Result<(), SimError> {
    v.into_iter().try_for_each(|x| put_mm(w, x, field))
}

/// Reads three lengths.
pub(crate) fn get_mm3(r: &mut Reader<'_>, field: &'static str) -> Result<[Mm; 3], SimError> {
    Ok([get_mm(r, field)?, get_mm(r, field)?, get_mm(r, field)?])
}

/// Writes a duration or tick count as a `u32`.
pub(crate) fn put_tick(w: &mut Writer, v: Tick, field: &'static str) -> Result<(), SimError> {
    let v = u32::try_from(v.0).map_err(|_| SimError::data(field, DataProblem::Invalid))?;
    w.u32(v);
    Ok(())
}

/// Reads a duration or tick count stored as a `u32`.
pub(crate) fn get_tick(r: &mut Reader<'_>, field: &'static str) -> Result<Tick, SimError> {
    r.u32(field).map(|v| Tick(i64::from(v)))
}

/// Visits three lengths.
pub(crate) fn visit_mm3(v: &mut dyn Visit, name: &'static str, x: [Mm; 3]) {
    v.ints(name, Unit::Mm, &mut x.iter().map(|m| m.0));
}

/// Visits a run of integers that convert to `i64`.
pub(crate) fn visit_ints<T: Copy + Into<i64>>(
    v: &mut dyn Visit,
    name: &'static str,
    unit: Unit,
    xs: &[T],
) {
    v.ints(name, unit, &mut xs.iter().map(|&x| x.into()));
}

/// The cells of a `width × height` grid: at most 65535² = 4 294 836 225, which fits `usize` on
/// every 64-bit target Rheo builds for; on a smaller `usize` it saturates instead of wrapping.
#[must_use]
pub fn grid_cells(width: u16, height: u16) -> usize {
    usize::from(width).saturating_mul(usize::from(height))
}

/// A grid's cell size must be positive when the grid has cells, so a reader gets a load error
/// naming the field instead of a division by zero later.
pub(crate) fn check_cell(
    cell: Mm,
    width: u16,
    height: u16,
    field: &'static str,
) -> Result<(), SimError> {
    if grid_cells(width, height) > 0 && cell.0 <= 0 {
        Err(SimError::data(field, DataProblem::Invalid))
    } else {
        Ok(())
    }
}

/// `cells` must equal `width * height`.
pub(crate) fn check_grid(
    width: u16,
    height: u16,
    cells: usize,
    field: &'static str,
) -> Result<(), SimError> {
    if usize::from(width).checked_mul(usize::from(height)) == Some(cells) {
        Ok(())
    } else {
        Err(SimError::data(field, DataProblem::WrongSize))
    }
}

/// A file of any kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnyKind {
    /// Water volumes.
    Wvol(wvol::Wvol),
    /// Force cones.
    Fcon(fcon::Fcon),
    /// A baked spill.
    Spil(spil::Spil),
    /// Fire nodes and fuel.
    Fire(fire::Fire),
    /// A spot's environment.
    Spot(spot::Spot),
    /// A ground chunk.
    Grnd(grnd::Grnd),
}

impl AnyKind {
    /// Reads a file of any kind, after the container and hash checks of [`container::split`].
    ///
    /// # Errors
    /// Any container or kind error, naming the field.
    pub fn read(bytes: &[u8]) -> Result<(Parts<'_>, Self), SimError> {
        let parts = container::split(bytes)?;
        let value = match parts.kind {
            Kind::Wvol => Self::Wvol(container::read_parts(&parts)?),
            Kind::Fcon => Self::Fcon(container::read_parts(&parts)?),
            Kind::Spil => Self::Spil(container::read_parts(&parts)?),
            Kind::Fire => Self::Fire(container::read_parts(&parts)?),
            Kind::Spot => Self::Spot(container::read_parts(&parts)?),
            Kind::Grnd => Self::Grnd(container::read_parts(&parts)?),
        };
        Ok((parts, value))
    }

    /// The kind.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        match self {
            Self::Wvol(_) => Kind::Wvol,
            Self::Fcon(_) => Kind::Fcon,
            Self::Spil(_) => Kind::Spil,
            Self::Fire(_) => Kind::Fire,
            Self::Spot(_) => Kind::Spot,
            Self::Grnd(_) => Kind::Grnd,
        }
    }

    /// Visits every field in file order.
    pub fn visit(&self, v: &mut dyn Visit) {
        match self {
            Self::Wvol(x) => x.visit(v),
            Self::Fcon(x) => x.visit(v),
            Self::Spil(x) => x.visit(v),
            Self::Fire(x) => x.visit(v),
            Self::Spot(x) => x.visit(v),
            Self::Grnd(x) => x.visit(v),
        }
    }
}

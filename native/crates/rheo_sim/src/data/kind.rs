//! `FourCC` kinds, the per-kind version gate, unit codes and the kind codec trait.

use crate::error::{DataProblem, SimError};

use super::reader::Reader;
use super::writer::Writer;

/// A major and minor version (spec §2.4). A reader accepts its own major only; a minor version
/// adds fields at the end and never changes old ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// Breaking changes.
    pub major: u16,
    /// Fields added at the end.
    pub minor: u16,
}

impl Version {
    /// A version.
    #[must_use]
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }
}

/// The data kinds of spec §4.2. The four letters are frozen names (`frozen_names.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Water volumes.
    Wvol,
    /// Force cones for jets and vents.
    Fcon,
    /// A baked spill.
    Spil,
    /// Flammable nodes, neighbour lists and a ground fuel grid.
    Fire,
    /// A spot's fixed environment.
    Spot,
    /// Ground height and obstacle bits of one chunk.
    Grnd,
}

impl Kind {
    /// Every kind, in a fixed order.
    pub const ALL: [Self; 6] = [
        Self::Wvol,
        Self::Fcon,
        Self::Spil,
        Self::Fire,
        Self::Spot,
        Self::Grnd,
    ];

    /// The four letters written in the file.
    #[must_use]
    pub const fn fourcc(self) -> [u8; 4] {
        match self {
            Self::Wvol => *b"WVOL",
            Self::Fcon => *b"FCON",
            Self::Spil => *b"SPIL",
            Self::Fire => *b"FIRE",
            Self::Spot => *b"SPOT",
            Self::Grnd => *b"GRND",
        }
    }

    /// The four letters as text.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Wvol => "WVOL",
            Self::Fcon => "FCON",
            Self::Spil => "SPIL",
            Self::Fire => "FIRE",
            Self::Spot => "SPOT",
            Self::Grnd => "GRND",
        }
    }

    /// The kind with these four letters.
    ///
    /// # Errors
    /// `Data { "kind", Unknown }` for letters no kind has.
    pub fn from_fourcc(letters: [u8; 4]) -> Result<Self, SimError> {
        Self::ALL
            .into_iter()
            .find(|k| k.fourcc() == letters)
            .ok_or(SimError::data("kind", DataProblem::Unknown))
    }

    /// The version this build writes and reads (RQ-53: 1.0 for every kind, provisional until
    /// each kind's consumer task lands).
    #[must_use]
    pub const fn version(self) -> Version {
        match self {
            Self::Wvol | Self::Fcon | Self::Spil | Self::Fire | Self::Spot | Self::Grnd => {
                Version::new(1, 0)
            }
        }
    }

    /// True when a file of this kind with version `file` is a newer minor than this build reads:
    /// unknown fields at the ends of the header, of the unit table, of each record and of the
    /// payload are then skipped.
    #[must_use]
    pub const fn is_newer(self, file: Version) -> bool {
        file.minor > self.version().minor
    }

    /// Accepts a file's kind version: the same major, any minor.
    ///
    /// # Errors
    /// `Data { "kind version", WrongVersion }` for another major.
    pub fn check_version(self, file: Version) -> Result<(), SimError> {
        if file.major == self.version().major {
            Ok(())
        } else {
            Err(SimError::data("kind version", DataProblem::WrongVersion))
        }
    }
}

/// The unit of a field, written as a one-byte code in every kind header (spec §4.2, §3 rule 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unit {
    /// Millimetres.
    Mm,
    /// Simulation ticks, 120 per second.
    Tick,
    /// 16.16 fixed point, 65536 = 1.0.
    Q16,
    /// 2.14 fixed point, 16384 = 1.0.
    Q14,
    /// 1/65536 of a turn.
    Turn16,
    /// One of eight directions.
    Dir8,
    /// Speed in 1/64 mm per tick.
    Vel64,
    /// Speed in mm per tick.
    MmPerTick,
    /// World milliseconds.
    WorldMs,
    /// A plain count, index, id or amount with no physical unit.
    Count,
    /// A bit field.
    Bits,
}

impl Unit {
    /// Every unit, in code order (code 1 first).
    pub const ALL: [Self; 11] = [
        Self::Mm,
        Self::Tick,
        Self::Q16,
        Self::Q14,
        Self::Turn16,
        Self::Dir8,
        Self::Vel64,
        Self::MmPerTick,
        Self::WorldMs,
        Self::Count,
        Self::Bits,
    ];

    /// The one-byte code written in the file.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Mm => 1,
            Self::Tick => 2,
            Self::Q16 => 3,
            Self::Q14 => 4,
            Self::Turn16 => 5,
            Self::Dir8 => 6,
            Self::Vel64 => 7,
            Self::MmPerTick => 8,
            Self::WorldMs => 9,
            Self::Count => 10,
            Self::Bits => 11,
        }
    }

    /// The short name used by `ovcd-dump`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mm => "mm",
            Self::Tick => "ticks",
            Self::Q16 => "q16",
            Self::Q14 => "q14",
            Self::Turn16 => "turn16",
            Self::Dir8 => "dir8",
            Self::Vel64 => "mm/64/tick",
            Self::MmPerTick => "mm/tick",
            Self::WorldMs => "world_ms",
            Self::Count => "count",
            Self::Bits => "bits",
        }
    }

    /// The unit with this code.
    ///
    /// # Errors
    /// `Data { "units", Unknown }` for an unknown code.
    pub fn from_code(code: u8) -> Result<Self, SimError> {
        Self::ALL
            .into_iter()
            .find(|u| u.code() == code)
            .ok_or(SimError::data("units", DataProblem::Unknown))
    }
}

/// Writes a kind's unit table: a count, then one code per entry.
pub(crate) fn write_units(w: &mut Writer, units: &[Unit]) -> Result<(), SimError> {
    let n =
        u8::try_from(units.len()).map_err(|_| SimError::data("units", DataProblem::WrongSize))?;
    w.u8(n);
    for unit in units {
        w.u8(unit.code());
    }
    Ok(())
}

/// Reads a unit table and checks it against `expected`, so a file whose fields use other units is
/// rejected instead of misread.
///
/// The table is append-only: a minor version that adds a field adds its code at the end of the
/// table, wherever the field itself sits. A `newer` file may therefore carry more codes than
/// `expected`; its first codes must still match, and the rest are skipped.
pub(crate) fn read_units(
    r: &mut Reader<'_>,
    expected: &[Unit],
    newer: bool,
) -> Result<(), SimError> {
    let n = usize::from(r.u8("units")?);
    if n < expected.len() || (!newer && n != expected.len()) {
        return Err(SimError::data("units", DataProblem::WrongSize));
    }
    for unit in expected {
        if Unit::from_code(r.u8("units")?)? != *unit {
            return Err(SimError::data("units", DataProblem::Invalid));
        }
    }
    r.take(n.saturating_sub(expected.len()), "units")?;
    Ok(())
}

/// A visitor over a kind's fields, in file order: `ovcd-dump` prints them and `RheoData` turns
/// them into Godot dictionaries.
pub trait Visit {
    /// One integer.
    fn int(&mut self, name: &'static str, unit: Unit, value: i64);
    /// A run of integers stored in 32 bits or fewer as signed values (`i32`, `u16`, `i16`, `u8`).
    fn ints(&mut self, name: &'static str, unit: Unit, values: &mut dyn Iterator<Item = i64>);
    /// A run of integers stored as `u32` or wider, which may not fit an `i32`. The field's type
    /// decides, not its values, so a reader sees the same type in every file.
    fn wide_ints(&mut self, name: &'static str, unit: Unit, values: &mut dyn Iterator<Item = i64>) {
        self.ints(name, unit, values);
    }
    /// Raw bytes, such as a hash.
    fn bytes(&mut self, name: &'static str, value: &[u8]);
    /// Text, such as a device name.
    fn text(&mut self, name: &'static str, value: &str);
    /// Opens a record, named in a parent record or unnamed (`""`) inside a list.
    fn open(&mut self, name: &'static str);
    /// Opens a list of records.
    fn open_list(&mut self, name: &'static str);
    /// Closes the innermost record or list.
    fn close(&mut self);
}

/// A kind's header and payload codec. The container (`container.rs`) wraps it in the front
/// fields, compression and the SHA-256 trailer.
pub trait KindCodec: Sized {
    /// The kind.
    const KIND: Kind;
    /// The header as decoded, before the payload is read.
    type Header;

    /// Writes the kind header (provenance first, then the unit table, then the kind's fields).
    ///
    /// # Errors
    /// `WrongSize` when a count does not fit its field.
    fn write_header(&self, w: &mut Writer) -> Result<(), SimError>;
    /// Writes the payload.
    ///
    /// # Errors
    /// `WrongSize` when the payload disagrees with the header's counts.
    fn write_payload(&self, w: &mut Writer) -> Result<(), SimError>;
    /// Reads the kind header of a file with kind version `version`.
    ///
    /// # Errors
    /// A `Data` error naming the field.
    fn read_header(r: &mut Reader<'_>, version: Version) -> Result<Self::Header, SimError>;
    /// The payload length in bytes, after decompression, that `header` announces.
    ///
    /// # Errors
    /// `WrongSize` when the length overflows.
    fn payload_len(header: &Self::Header) -> Result<usize, SimError>;
    /// Reads the payload and builds the value.
    ///
    /// # Errors
    /// A `Data` error naming the field.
    fn read_payload(header: Self::Header, r: &mut Reader<'_>) -> Result<Self, SimError>;
    /// Visits every field in file order.
    fn visit(&self, v: &mut dyn Visit);
}

/// `a * b` bytes, or `WrongSize` on `field` when it overflows.
pub(crate) fn bytes_of(a: usize, b: usize, field: &'static str) -> Result<usize, SimError> {
    a.checked_mul(b)
        .ok_or(SimError::data(field, DataProblem::WrongSize))
}

/// `a + b`, or `WrongSize` on `field` when it overflows.
pub(crate) fn add(a: usize, b: usize, field: &'static str) -> Result<usize, SimError> {
    a.checked_add(b)
        .ok_or(SimError::data(field, DataProblem::WrongSize))
}

#[cfg(test)]
mod tests {
    use super::{Kind, Unit, Version};

    #[test]
    fn fourcc_round_trips() {
        for kind in Kind::ALL {
            assert_eq!(Kind::from_fourcc(kind.fourcc()), Ok(kind));
            assert_eq!(kind.name().as_bytes(), kind.fourcc());
        }
        assert!(Kind::from_fourcc(*b"NOPE").is_err());
    }

    #[test]
    fn unit_codes_are_dense_and_round_trip() {
        for (i, unit) in Unit::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(unit.code()), i + 1);
            assert_eq!(Unit::from_code(unit.code()), Ok(unit));
        }
        assert!(Unit::from_code(0).is_err());
    }

    #[test]
    fn version_gate_takes_any_minor_of_the_same_major() {
        let v = Kind::Spil.version();
        assert!(Kind::Spil.check_version(Version::new(v.major, 9)).is_ok());
        assert!(
            Kind::Spil
                .check_version(Version::new(v.major + 1, 0))
                .is_err()
        );
    }
}

//! Bake provenance: tool version, parameter hash, date, device (TQI-023, spec §11).
//!
//! Every kind header starts with it. It is never simulation input: the staleness check and
//! people read it. The writer is handed every value and reads no clock (RQ-56).

use crate::error::{DataProblem, SimError};
use crate::hash::sha256;

use super::kind::{Unit, Visit};
use super::reader::Reader;
use super::writer::Writer;

/// The longest device name in bytes of UTF-8.
pub const DEVICE_MAX: usize = 64;

/// Where and when a file was made.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Provenance {
    /// The version of the tool that wrote the file: major, minor, patch.
    pub tool_version: [u16; 3],
    /// SHA-256 of the parameters the bake ran with.
    pub param_hash: [u8; sha256::LEN],
    /// The bake date as `YYYYMMDD`, for example `20261203` (RQ-56).
    pub date: u32,
    /// The device the bake ran on, at most [`DEVICE_MAX`] bytes of UTF-8.
    pub device: String,
}

impl Default for Provenance {
    fn default() -> Self {
        Self {
            tool_version: [0, 0, 0],
            param_hash: [0; sha256::LEN],
            date: ymd(2000, 1, 1),
            device: String::new(),
        }
    }
}

/// A `YYYYMMDD` date from its parts, for example `ymd(2026, 12, 3)` is `20261203`. The parts are
/// not checked; [`valid_date`] does that.
#[must_use]
pub const fn ymd(year: u32, month: u32, day: u32) -> u32 {
    // Saturating: an out-of-range part gives a large invalid date, never a wrapped valid one.
    year.saturating_mul(10_000)
        .saturating_add(month.saturating_mul(100))
        .saturating_add(day)
}

/// True when `date` is a real `YYYYMMDD` calendar date in years 1 to 9999 (Gregorian).
#[must_use]
pub fn valid_date(date: u32) -> bool {
    let year = date / 10_000;
    let month = (date / 100) % 100;
    let day = date % 100;
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1..=9999).contains(&year) && (1..=days).contains(&day)
}

impl Provenance {
    /// Writes the provenance block.
    ///
    /// # Errors
    /// `Data { "provenance date", Invalid }` for an impossible date, `Data { "provenance
    /// device", WrongSize }` for a name over [`DEVICE_MAX`] bytes.
    pub fn write(&self, w: &mut Writer) -> Result<(), SimError> {
        if !valid_date(self.date) {
            return Err(SimError::data("provenance date", DataProblem::Invalid));
        }
        let device = self.device.as_bytes();
        let len = u8::try_from(device.len())
            .ok()
            .filter(|&n| usize::from(n) <= DEVICE_MAX)
            .ok_or(SimError::data("provenance device", DataProblem::WrongSize))?;
        for v in self.tool_version {
            w.u16(v);
        }
        w.bytes(&self.param_hash);
        w.u32(self.date);
        w.u8(len);
        w.bytes(device);
        Ok(())
    }

    /// Reads a provenance block.
    ///
    /// # Errors
    /// `Truncated`, an invalid date, a device name too long or not UTF-8.
    pub fn read(r: &mut Reader<'_>) -> Result<Self, SimError> {
        let tool_version = [
            r.u16("provenance tool version")?,
            r.u16("provenance tool version")?,
            r.u16("provenance tool version")?,
        ];
        let param_hash = r.array("provenance parameter hash")?;
        let date = r.u32("provenance date")?;
        if !valid_date(date) {
            return Err(SimError::data("provenance date", DataProblem::Invalid));
        }
        let len = usize::from(r.u8("provenance device")?);
        if len > DEVICE_MAX {
            return Err(SimError::data("provenance device", DataProblem::WrongSize));
        }
        let device = std::str::from_utf8(r.take(len, "provenance device")?)
            .map_err(|_| SimError::data("provenance device", DataProblem::Invalid))?
            .to_owned();
        Ok(Self {
            tool_version,
            param_hash,
            date,
            device,
        })
    }

    /// Visits the block as a record named `provenance`.
    pub fn visit(&self, v: &mut dyn Visit) {
        v.open("provenance");
        v.ints(
            "tool_version",
            Unit::Count,
            &mut self.tool_version.iter().map(|&x| i64::from(x)),
        );
        v.bytes("param_hash", &self.param_hash);
        v.int("date", Unit::Count, i64::from(self.date));
        v.text("device", &self.device);
        v.close();
    }
}

#[cfg(test)]
mod tests {
    use super::{DEVICE_MAX, Provenance, valid_date, ymd};
    use crate::data::reader::Reader;
    use crate::data::writer::Writer;

    #[test]
    fn dates() {
        assert!(valid_date(ymd(2026, 12, 3)));
        assert!(valid_date(ymd(2024, 2, 29)));
        assert!(valid_date(ymd(2000, 2, 29)));
        assert!(!valid_date(ymd(1900, 2, 29)));
        assert!(!valid_date(ymd(2026, 13, 1)));
        assert!(!valid_date(ymd(2026, 4, 31)));
        assert!(!valid_date(ymd(2026, 12, 0)));
        assert!(!valid_date(ymd(0, 1, 1)));
    }

    #[test]
    fn round_trip_and_limits() {
        let p = Provenance {
            tool_version: [0, 1, 2],
            param_hash: [7; 32],
            date: ymd(2026, 12, 3),
            device: "Apple M1 · Metal".to_owned(),
        };
        let mut w = Writer::new();
        assert_eq!(p.write(&mut w), Ok(()));
        let bytes = w.into_bytes();
        let mut r = Reader::new(&bytes);
        assert_eq!(Provenance::read(&mut r), Ok(p.clone()));
        assert_eq!(r.remaining(), 0);

        let long = Provenance {
            device: "x".repeat(DEVICE_MAX + 1),
            ..p.clone()
        };
        assert!(long.write(&mut Writer::new()).is_err());
        let bad_date = Provenance {
            date: ymd(2026, 2, 30),
            ..p
        };
        assert!(bad_date.write(&mut Writer::new()).is_err());
    }
}

//! Packed environment state: the step's own state (last tick, event ids, wind) and one section
//! per rule (levels, valves, cone phases, fire), spec §8.2.
//!
//! `get_state()` returns it and `set_state()` takes it back, so a game can store a spot's state,
//! reset a run or bring a late joiner up to date (§9). Layout, all `i64`:
//!
//! ```text
//! STATE_MAGIC, STATE_VERSION, section count, then per section: id, length, data...
//! ```
//!
//! Sections appear in ascending id order, each at most once. Section [`CORE_SECTION`] is
//! [`EnvState`]; the rules use `RuleId::section`.

use crate::error::{DataProblem, SimError};
use crate::units::{Dir8, MmPerTick, Tick};

/// The first integer of a packed state: "RENV" in ASCII.
pub const STATE_MAGIC: i64 = 0x5245_4E56;

/// The packed state version. A newer plugin reads every older one.
pub const STATE_VERSION: i64 = 1;

/// The section id of [`EnvState`].
pub const CORE_SECTION: i64 = 1;

/// The step's own state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvState {
    /// The tick of the last finished step.
    pub last_tick: Tick,
    /// The id the next event gets, 0..=`i32::MAX`.
    pub next_event_id: i32,
    /// Where the wind blows to; `None` is calm.
    pub wind_dir: Option<Dir8>,
    /// Wind speed.
    pub wind_speed: MmPerTick,
}

impl EnvState {
    /// Integers in the core section.
    pub const INTS: usize = 4;

    /// The section data: last tick, next event id, wind direction (−1 calm), wind speed.
    #[must_use]
    pub fn to_ints(&self) -> [i64; Self::INTS] {
        [
            self.last_tick.0,
            i64::from(self.next_event_id),
            self.wind_dir.map_or(-1, |d| i64::from(d.get())),
            i64::from(self.wind_speed.0),
        ]
    }

    /// Reads [`Self::to_ints`] back.
    ///
    /// # Errors
    ///
    /// [`SimError::Data`] on a wrong length or a value out of range.
    pub fn from_ints(data: &[i64]) -> Result<Self, SimError> {
        let [tick, id, dir, speed] = <[i64; Self::INTS]>::try_from(data)
            .map_err(|_| SimError::data("state core", DataProblem::WrongSize))?;
        let invalid = |_| SimError::data("state core", DataProblem::Invalid);
        let next_event_id = i32::try_from(id).map_err(invalid)?;
        if next_event_id < 0 {
            return Err(SimError::data("state core", DataProblem::Invalid));
        }
        let wind_dir = if dir == -1 {
            None
        } else {
            let d = u8::try_from(dir).map_err(invalid)?;
            Some(
                Dir8::try_from(d)
                    .map_err(|_| SimError::data("state wind", DataProblem::Invalid))?,
            )
        };
        Ok(Self {
            last_tick: Tick(tick),
            next_event_id,
            wind_dir,
            wind_speed: MmPerTick(i32::try_from(speed).map_err(invalid)?),
        })
    }
}

/// Builds a packed state section by section.
#[derive(Debug)]
pub struct StateWriter {
    out: Vec<i64>,
    count: i64,
}

impl Default for StateWriter {
    fn default() -> Self {
        Self {
            out: vec![STATE_MAGIC, STATE_VERSION, 0],
            count: 0,
        }
    }
}

impl StateWriter {
    /// Appends a section. Call in ascending id order.
    pub fn section(&mut self, id: i64, data: &[i64]) {
        self.out.push(id);
        self.out.push(i64::try_from(data.len()).unwrap_or(i64::MAX));
        self.out.extend_from_slice(data);
        self.count = self.count.saturating_add(1);
    }

    /// The packed state.
    #[must_use]
    pub fn finish(mut self) -> Vec<i64> {
        if let Some(count) = self.out.get_mut(2) {
            *count = self.count;
        }
        self.out
    }
}

/// Splits a packed state into `(id, data)` sections, checking the header and the order.
///
/// # Errors
///
/// [`SimError::Data`] on a wrong magic, an unknown version, a length past the end, trailing
/// integers or ids out of order.
pub fn read_sections(state: &[i64]) -> Result<Vec<(i64, &[i64])>, SimError> {
    let (header, mut rest) = state
        .split_at_checked(3)
        .ok_or(SimError::data("state header", DataProblem::Truncated))?;
    let [magic, version, count] = <[i64; 3]>::try_from(header)
        .map_err(|_| SimError::data("state header", DataProblem::Truncated))?;
    if magic != STATE_MAGIC {
        return Err(SimError::data("state magic", DataProblem::Unknown));
    }
    if version != STATE_VERSION {
        return Err(SimError::data("state version", DataProblem::WrongVersion));
    }
    let mut sections = Vec::new();
    let mut last_id = 0;
    for _ in 0..count {
        let (head, tail) = rest
            .split_at_checked(2)
            .ok_or(SimError::data("state section", DataProblem::Truncated))?;
        let [id, len] = <[i64; 2]>::try_from(head)
            .map_err(|_| SimError::data("state section", DataProblem::Truncated))?;
        if id <= last_id {
            return Err(SimError::data("state section id", DataProblem::Invalid));
        }
        let len = usize::try_from(len)
            .map_err(|_| SimError::data("state section length", DataProblem::Invalid))?;
        let (data, tail) = tail
            .split_at_checked(len)
            .ok_or(SimError::data("state section", DataProblem::Truncated))?;
        sections.push((id, data));
        last_id = id;
        rest = tail;
    }
    if !rest.is_empty() {
        return Err(SimError::data("state", DataProblem::WrongSize));
    }
    Ok(sections)
}

#[cfg(test)]
mod tests {
    use super::{CORE_SECTION, EnvState, StateWriter, read_sections};
    use crate::units::{Dir8, MmPerTick, Tick};

    #[test]
    fn round_trips_sections() {
        let core = EnvState {
            last_tick: Tick(41),
            next_event_id: 3,
            wind_dir: Dir8::try_from(6).ok(),
            wind_speed: MmPerTick(12),
        };
        let mut w = StateWriter::default();
        w.section(CORE_SECTION, &core.to_ints());
        w.section(7, &[]);
        let packed = w.finish();
        let sections = read_sections(&packed).unwrap_or_default();
        assert_eq!(sections.len(), 2);
        let (id, data) = sections.first().copied().unwrap_or((0, &[]));
        assert_eq!(id, CORE_SECTION);
        assert_eq!(EnvState::from_ints(data), Ok(core));
    }

    #[test]
    fn refuses_broken_states() {
        assert!(read_sections(&[]).is_err());
        assert!(read_sections(&[1, 1, 0]).is_err());
        let mut w = StateWriter::default();
        w.section(2, &[5]);
        let mut packed = w.finish();
        packed.push(0);
        assert!(read_sections(&packed).is_err());
        let mut w = StateWriter::default();
        w.section(2, &[]);
        w.section(2, &[]);
        assert!(read_sections(&w.finish()).is_err());
        assert!(EnvState::from_ints(&[0, -1, -1, 0]).is_err());
        assert!(EnvState::from_ints(&[0, 0, 8, 0]).is_err());
    }
}

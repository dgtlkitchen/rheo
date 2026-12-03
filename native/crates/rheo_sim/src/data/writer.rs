//! Writer used by bakers and tests: little-endian integers into a growing buffer.

use crate::error::{DataProblem, SimError};

/// Appends little-endian integers to a byte buffer.
#[derive(Clone, Debug, Default)]
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    /// An empty writer.
    #[must_use]
    pub const fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    /// The bytes written so far.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// The number of bytes written so far.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.bytes.len()
    }

    /// True when nothing was written.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Raw bytes.
    pub fn bytes(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// A `u8`.
    pub fn u8(&mut self, x: u8) {
        self.bytes.push(x);
    }

    /// A little-endian `u16`.
    pub fn u16(&mut self, x: u16) {
        self.bytes(&x.to_le_bytes());
    }

    /// A little-endian `i16`.
    pub fn i16(&mut self, x: i16) {
        self.bytes(&x.to_le_bytes());
    }

    /// A little-endian `u32`.
    pub fn u32(&mut self, x: u32) {
        self.bytes(&x.to_le_bytes());
    }

    /// A little-endian `i32`.
    pub fn i32(&mut self, x: i32) {
        self.bytes(&x.to_le_bytes());
    }

    /// A little-endian `i64`.
    pub fn i64(&mut self, x: i64) {
        self.bytes(&x.to_le_bytes());
    }

    /// Three little-endian `i32` values.
    pub fn i32x3(&mut self, x: [i32; 3]) {
        for v in x {
            self.i32(v);
        }
    }

    /// A length or count as a `u32`.
    ///
    /// # Errors
    /// `Data { field, WrongSize }` when `n` does not fit a `u32`.
    pub fn count(&mut self, n: usize, field: &'static str) -> Result<(), SimError> {
        let n = u32::try_from(n).map_err(|_| SimError::data(field, DataProblem::WrongSize))?;
        self.u32(n);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Writer;

    #[test]
    fn writes_little_endian() {
        let mut w = Writer::new();
        w.u16(0x0201);
        w.i32(-1);
        w.u8(7);
        assert_eq!(w.into_bytes(), [0x01, 0x02, 0xff, 0xff, 0xff, 0xff, 0x07]);
    }
}

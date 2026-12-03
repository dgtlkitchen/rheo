//! Byte-slice reader: little-endian integers with bounds checks.
//!
//! Every read names the field it reads, so a short or broken file fails with an error that says
//! where (spec §4.1). The reader never panics and never reads past its slice.

use crate::error::{DataProblem, SimError};

/// Reads little-endian integers from a byte slice, front to back.
#[derive(Clone, Debug)]
pub struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    /// A reader over `bytes`.
    #[must_use]
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    /// The bytes not read yet.
    #[must_use]
    pub const fn rest(&self) -> &'a [u8] {
        self.bytes
    }

    /// The number of bytes not read yet.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.bytes.len()
    }

    /// Fails with `WrongSize` on `field` unless every byte was read.
    ///
    /// # Errors
    /// `Data { field, WrongSize }` when bytes are left.
    pub const fn finish(&self, field: &'static str) -> Result<(), SimError> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(SimError::data(field, DataProblem::WrongSize))
        }
    }

    /// The next `n` bytes.
    ///
    /// # Errors
    /// `Data { field, Truncated }` when fewer than `n` bytes are left.
    pub fn take(&mut self, n: usize, field: &'static str) -> Result<&'a [u8], SimError> {
        match self.bytes.split_at_checked(n) {
            Some((head, tail)) => {
                self.bytes = tail;
                Ok(head)
            }
            None => Err(SimError::data(field, DataProblem::Truncated)),
        }
    }

    /// The next `N` bytes as an array.
    ///
    /// # Errors
    /// `Data { field, Truncated }` when fewer than `N` bytes are left.
    pub fn array<const N: usize>(&mut self, field: &'static str) -> Result<[u8; N], SimError> {
        match self.bytes.split_first_chunk::<N>() {
            Some((head, tail)) => {
                self.bytes = tail;
                Ok(*head)
            }
            None => Err(SimError::data(field, DataProblem::Truncated)),
        }
    }

    /// A `u8`.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn u8(&mut self, field: &'static str) -> Result<u8, SimError> {
        self.array::<1>(field).map(u8::from_le_bytes)
    }

    /// A little-endian `u16`.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn u16(&mut self, field: &'static str) -> Result<u16, SimError> {
        self.array(field).map(u16::from_le_bytes)
    }

    /// A little-endian `i16`.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn i16(&mut self, field: &'static str) -> Result<i16, SimError> {
        self.array(field).map(i16::from_le_bytes)
    }

    /// A little-endian `u32`.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn u32(&mut self, field: &'static str) -> Result<u32, SimError> {
        self.array(field).map(u32::from_le_bytes)
    }

    /// A little-endian `i32`.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn i32(&mut self, field: &'static str) -> Result<i32, SimError> {
        self.array(field).map(i32::from_le_bytes)
    }

    /// A little-endian `i64`.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn i64(&mut self, field: &'static str) -> Result<i64, SimError> {
        self.array(field).map(i64::from_le_bytes)
    }

    /// A `u32` count, as a `usize`.
    ///
    /// # Errors
    /// `Truncated` on `field`; `Invalid` if the count does not fit a `usize`.
    pub fn count(&mut self, field: &'static str) -> Result<usize, SimError> {
        let n = self.u32(field)?;
        usize::try_from(n).map_err(|_| SimError::data(field, DataProblem::Invalid))
    }

    /// Three little-endian `i32` values, for a position or extent in mm.
    ///
    /// # Errors
    /// `Truncated` on `field`.
    pub fn i32x3(&mut self, field: &'static str) -> Result<[i32; 3], SimError> {
        Ok([self.i32(field)?, self.i32(field)?, self.i32(field)?])
    }

    /// `n` values read by `read`, after checking that `n * size` bytes are left, so a forged
    /// count cannot make the reader allocate more than the file holds.
    ///
    /// # Errors
    /// `Truncated` on `field` when the bytes are too few, or the error of `read`.
    pub fn many<T>(
        &mut self,
        n: usize,
        size: usize,
        field: &'static str,
        mut read: impl FnMut(&mut Self) -> Result<T, SimError>,
    ) -> Result<Vec<T>, SimError> {
        let bytes = n
            .checked_mul(size)
            .ok_or(SimError::data(field, DataProblem::WrongSize))?;
        if bytes > self.remaining() {
            return Err(SimError::data(field, DataProblem::Truncated));
        }
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(read(self)?);
        }
        Ok(out)
    }
}

impl<'a> Reader<'a> {
    /// `n` fixed-size records of `stride` bytes each, read by `read` from their own slice. This
    /// build's records are `own` bytes long. A file of the same version must use exactly `own`;
    /// a `newer` file may use a longer stride, and the bytes after `own` (fields added at the
    /// end of the record) are skipped.
    ///
    /// # Errors
    /// `WrongSize` on `field` for a stride this reader cannot use, `Truncated` when the records
    /// do not fit, or the error of `read`.
    pub fn records<T>(
        &mut self,
        n: usize,
        stride: usize,
        own: usize,
        newer: bool,
        field: &'static str,
        mut read: impl FnMut(&mut Reader<'a>) -> Result<T, SimError>,
    ) -> Result<Vec<T>, SimError> {
        if stride < own || (!newer && stride != own) {
            return Err(SimError::data(field, DataProblem::WrongSize));
        }
        self.many(n, stride, field, |r| {
            let mut record = Reader::new(r.take(stride, field)?);
            read(&mut record)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Reader;
    use crate::error::{DataProblem, SimError};

    #[test]
    fn reads_little_endian() {
        let bytes = [0x01, 0x02, 0xff, 0xff, 0xff, 0xff, 0x07];
        let mut r = Reader::new(&bytes);
        assert_eq!(r.u16("a"), Ok(0x0201));
        assert_eq!(r.i32("b"), Ok(-1));
        assert_eq!(r.u8("c"), Ok(7));
        assert_eq!(r.finish("end"), Ok(()));
    }

    #[test]
    fn short_input_names_the_field() {
        let mut r = Reader::new(&[1, 2, 3]);
        assert_eq!(
            r.u32("depth"),
            Err(SimError::data("depth", DataProblem::Truncated))
        );
    }

    #[test]
    fn records_skip_fields_of_a_newer_minor_only() {
        let bytes = [1, 0, 9, 2, 0, 9];
        let read = |r: &mut Reader<'_>| r.u16("x");
        assert_eq!(
            Reader::new(&bytes).records(2, 3, 2, true, "rec", read),
            Ok(vec![1, 2])
        );
        assert_eq!(
            Reader::new(&bytes).records(2, 3, 2, false, "rec", read),
            Err(SimError::data("rec", DataProblem::WrongSize))
        );
        assert_eq!(
            Reader::new(&bytes).records(3, 1, 2, true, "rec", read),
            Err(SimError::data("rec", DataProblem::WrongSize))
        );
    }

    #[test]
    fn many_rejects_a_forged_count_before_allocating() {
        let mut r = Reader::new(&[0; 8]);
        assert_eq!(
            r.many(usize::MAX / 2, 4, "cells", |r| r.u32("cell")),
            Err(SimError::data("cells", DataProblem::WrongSize))
        );
        assert_eq!(
            r.many(3, 4, "cells", |r| r.u32("cell")),
            Err(SimError::data("cells", DataProblem::Truncated))
        );
    }
}

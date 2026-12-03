//! FNV-1a 64 over little-endian integers (spec §3 rule 7): stream checksums.
//!
//! Constants from the FNV specification (IETF draft-eastlake-fnv, tables 1 and 2). Integers are
//! fed as their little-endian bytes, so a checksum is the same on every platform.

/// The FNV-1a 64 offset basis.
const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// The FNV 64 prime.
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// An incremental FNV-1a 64 checksum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fnv64(u64);

impl Default for Fnv64 {
    fn default() -> Self {
        Self::new()
    }
}

impl Fnv64 {
    /// A checksum of no input.
    #[must_use]
    pub const fn new() -> Self {
        Self(OFFSET_BASIS)
    }

    /// Adds raw bytes.
    #[must_use]
    pub fn bytes(mut self, bytes: &[u8]) -> Self {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(PRIME);
        }
        self
    }

    /// Adds a `u64` as 8 little-endian bytes.
    #[must_use]
    pub fn u64(self, x: u64) -> Self {
        self.bytes(&x.to_le_bytes())
    }

    /// Adds an `i64` as 8 little-endian bytes.
    #[must_use]
    pub fn i64(self, x: i64) -> Self {
        self.bytes(&x.to_le_bytes())
    }

    /// Adds an `i32` as 4 little-endian bytes.
    #[must_use]
    pub fn i32(self, x: i32) -> Self {
        self.bytes(&x.to_le_bytes())
    }

    /// The checksum so far.
    #[must_use]
    pub fn finish(self) -> u64 {
        self.0
    }
}

/// The FNV-1a 64 checksum of `bytes`.
///
/// ```
/// use rheo_sim::hash::fnv::fnv1a64;
/// assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
/// ```
#[must_use]
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    Fnv64::new().bytes(bytes).finish()
}

#[cfg(test)]
mod tests {
    use super::Fnv64;

    #[test]
    fn integers_are_little_endian() {
        assert_eq!(
            Fnv64::new().i32(1).finish(),
            Fnv64::new().bytes(&[1, 0, 0, 0]).finish()
        );
        assert_eq!(
            Fnv64::new().i64(-1).finish(),
            Fnv64::new().u64(u64::MAX).finish()
        );
    }
}

//! SHA-256 wrapper over the sha2 crate: file hashes and the `addons/rheo/` tree hash (spec §2.4).

use sha2::{Digest, Sha256};

/// The length of a SHA-256 digest in bytes.
pub const LEN: usize = 32;

/// An incremental SHA-256 hasher for inputs that arrive in pieces.
#[derive(Clone, Default)]
pub struct Hasher(Sha256);

impl Hasher {
    /// A hasher with no input yet.
    #[must_use]
    pub fn new() -> Self {
        Self(Sha256::new())
    }

    /// Adds `bytes` to the input.
    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// The digest of everything added so far.
    #[must_use]
    pub fn finish(self) -> [u8; LEN] {
        self.0.finalize().into()
    }
}

/// The SHA-256 digest of `bytes`.
///
/// ```
/// use rheo_sim::hash::sha256;
///
/// assert_eq!(
///     sha256::hex(&sha256::digest(b"abc")),
///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
/// );
/// ```
#[must_use]
pub fn digest(bytes: &[u8]) -> [u8; LEN] {
    Sha256::digest(bytes).into()
}

/// `digest` as 64 lowercase hex characters.
#[must_use]
pub fn hex(digest: &[u8; LEN]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(LEN * 2);
    for byte in digest {
        for nibble in [byte >> 4, byte & 0x0f] {
            if let Some(&c) = DIGITS.get(usize::from(nibble)) {
                out.push(char::from(c));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Hasher, digest, hex};

    // FIPS 180-2 test vectors.
    #[test]
    fn empty_input() {
        assert_eq!(
            hex(&digest(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn abc_in_one_piece_and_in_pieces() {
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(hex(&digest(b"abc")), expected);
        let mut hasher = Hasher::new();
        hasher.update(b"a");
        hasher.update(b"bc");
        assert_eq!(hex(&hasher.finish()), expected);
    }
}

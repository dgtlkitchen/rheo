//! OVCD header, container and kind versions, SHA-256 trailer (spec §4.1).
//!
//! The front is 32 bytes, all little-endian:
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 4 | magic `OVCD` |
//! | 4 | 2 + 2 | container version, major and minor |
//! | 8 | 4 | kind, four letters |
//! | 12 | 2 + 2 | kind version, major and minor |
//! | 16 | 4 | kind header size in bytes |
//! | 20 | 4 | payload size in bytes, as stored (after compression) |
//! | 24 | 1 | compression: 0 none, 1 zstd |
//! | 25 | 7 | reserved, zero |
//!
//! Then the kind header, the payload, and a 32-byte SHA-256 over everything before it.
//!
//! The reader checks in a fixed order: magic, container major, kind, kind major, compression,
//! reserved bytes (zero unless the container minor is newer), the exact file length and the
//! SHA-256. Only then is the kind header decoded, its announced payload size checked against
//! [`MAX_PAYLOAD`], and the payload decompressed and decoded. A flipped bit anywhere after the
//! front therefore fails the hash check, never a parse further on.

use crate::error::{DataProblem, SimError};
use crate::hash::sha256;

use super::compress::{Compression, compress, decompress};
use super::kind::{Kind, KindCodec, Version};
use super::reader::Reader;
use super::writer::Writer;

/// The magic at the start of every file.
pub const MAGIC: [u8; 4] = *b"OVCD";
/// The container version this build writes and reads.
pub const VERSION: Version = Version::new(1, 0);
/// The size of the front fields.
pub const FRONT_LEN: usize = 32;
/// The size of the SHA-256 trailer.
pub const HASH_LEN: usize = sha256::LEN;
/// The largest decoded payload any reader accepts, and any writer writes: 32 MiB (interview 24
/// R5.7), eight times the 4 MB spill target of spec §4.2. A header that announces more is
/// refused before anything is decoded. The SHA-256 is not authentication, so a crafted file
/// within the cap still costs memory: the payload, plus the decoded value, which for FIRE nodes
/// is about 2.4 times the payload (about 110 MB in all at the cap), and more again as Godot
/// dictionaries in `RheoData`.
pub const MAX_PAYLOAD: usize = 32 * 1024 * 1024;

/// A file split into its parts, after every container check and the hash check passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts<'a> {
    /// The container version of the file.
    pub container_version: Version,
    /// The kind.
    pub kind: Kind,
    /// The kind version of the file.
    pub kind_version: Version,
    /// How the payload is stored.
    pub compression: Compression,
    /// The kind header bytes.
    pub header: &'a [u8],
    /// The payload bytes as stored.
    pub payload: &'a [u8],
    /// The SHA-256 trailer, which is also the file's content hash (spec §4.1).
    pub hash: [u8; HASH_LEN],
}

/// Checks the container rules and the hash, and splits `bytes` into parts.
///
/// # Errors
/// A `Data` error naming the first field that fails, in the order of the module docs.
pub fn split(bytes: &[u8]) -> Result<Parts<'_>, SimError> {
    let mut r = Reader::new(bytes);
    if r.array::<4>("magic")? != MAGIC {
        return Err(SimError::data("magic", DataProblem::Unknown));
    }
    let container_version = Version::new(r.u16("container version")?, r.u16("container version")?);
    if container_version.major != VERSION.major {
        return Err(SimError::data(
            "container version",
            DataProblem::WrongVersion,
        ));
    }
    let kind = Kind::from_fourcc(r.array("kind")?)?;
    let kind_version = Version::new(r.u16("kind version")?, r.u16("kind version")?);
    kind.check_version(kind_version)?;
    let header_len = r.count("header size")?;
    let payload_len = r.count("payload size")?;
    let compression = Compression::from_code(r.u8("compression")?)?;
    // A newer container minor may give the reserved bytes a meaning; this build ignores them then.
    let reserved = r.array::<7>("reserved")?;
    let newer_container = container_version.minor > VERSION.minor;
    if !newer_container && reserved != [0; 7] {
        return Err(SimError::data("reserved", DataProblem::Invalid));
    }
    let total = [header_len, payload_len, HASH_LEN]
        .into_iter()
        .try_fold(FRONT_LEN, usize::checked_add)
        .ok_or(SimError::data("file size", DataProblem::WrongSize))?;
    if total != bytes.len() {
        return Err(SimError::data("file size", DataProblem::WrongSize));
    }
    let header = r.take(header_len, "header")?;
    let payload = r.take(payload_len, "payload")?;
    let hash = r.array::<HASH_LEN>("hash")?;
    let body = bytes
        .get(..bytes.len().saturating_sub(HASH_LEN))
        .ok_or(SimError::data("hash", DataProblem::Truncated))?;
    if sha256::digest(body) != hash {
        return Err(SimError::data("hash", DataProblem::HashMismatch));
    }
    Ok(Parts {
        container_version,
        kind,
        kind_version,
        compression,
        header,
        payload,
        hash,
    })
}

/// A file of kind `K` as bytes.
///
/// # Errors
/// `WrongSize` when a part does not fit its size field, or an error of the kind's writer.
pub fn write<K: KindCodec>(value: &K, compression: Compression) -> Result<Vec<u8>, SimError> {
    let mut header = Writer::new();
    value.write_header(&mut header)?;
    let mut payload = Writer::new();
    value.write_payload(&mut payload)?;
    let payload = payload.into_bytes();
    if payload.len() > MAX_PAYLOAD {
        return Err(SimError::data("payload size", DataProblem::WrongSize));
    }
    let payload = compress(&payload, compression);
    let header = header.into_bytes();
    let kind_version = K::KIND.version();

    let mut w = Writer::new();
    w.bytes(&MAGIC);
    w.u16(VERSION.major);
    w.u16(VERSION.minor);
    w.bytes(&K::KIND.fourcc());
    w.u16(kind_version.major);
    w.u16(kind_version.minor);
    w.count(header.len(), "header size")?;
    w.count(payload.len(), "payload size")?;
    w.u8(compression.code());
    w.bytes(&[0; 7]);
    w.bytes(&header);
    w.bytes(&payload);
    let digest = sha256::digest(&w.clone().into_bytes());
    w.bytes(&digest);
    Ok(w.into_bytes())
}

/// Reads a file of kind `K`.
///
/// A file with a newer minor kind version than this build reads: unknown header fields at the
/// end are skipped, and payload bytes after the known ones are ignored. A file with the same
/// minor must hold exactly the bytes its header announces.
///
/// # Errors
/// `Data { "kind", Unknown }` for a file of another kind, or any error of [`split`] and the
/// kind's reader.
pub fn read<K: KindCodec>(bytes: &[u8]) -> Result<K, SimError> {
    read_parts(&split(bytes)?)
}

/// Reads a file of kind `K` from parts that [`split`] returned.
///
/// # Errors
/// As [`read`], without the container checks.
pub fn read_parts<K: KindCodec>(parts: &Parts<'_>) -> Result<K, SimError> {
    if parts.kind != K::KIND {
        return Err(SimError::data("kind", DataProblem::Unknown));
    }
    let newer = parts.kind_version.minor > K::KIND.version().minor;
    let mut r = Reader::new(parts.header);
    let header = K::read_header(&mut r, parts.kind_version)?;
    if !newer {
        r.finish("header")?;
    }
    let expected = K::payload_len(&header)?;
    if expected > MAX_PAYLOAD {
        return Err(SimError::data("payload size", DataProblem::WrongSize));
    }
    // A newer minor may append payload bytes this build does not know, up to the cap.
    let limit = if newer { MAX_PAYLOAD } else { expected };
    let payload = decompress(parts.payload, parts.compression, limit, !newer)?;
    let mut r = Reader::new(&payload);
    let value = K::read_payload(header, &mut r)?;
    if !newer {
        r.finish("payload")?;
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::{FRONT_LEN, HASH_LEN, MAGIC, split};
    use crate::error::{DataProblem, SimError};
    use crate::hash::sha256;

    /// A hand-built SPOT front with a given header and payload, hashed.
    fn file(front_patch: impl Fn(&mut Vec<u8>), header: &[u8], payload: &[u8]) -> Vec<u8> {
        let mut f = MAGIC.to_vec();
        f.extend_from_slice(&[1, 0, 0, 0]);
        f.extend_from_slice(b"SPOT");
        f.extend_from_slice(&[1, 0, 0, 0]);
        f.extend_from_slice(&u32::try_from(header.len()).unwrap_or(0).to_le_bytes());
        f.extend_from_slice(&u32::try_from(payload.len()).unwrap_or(0).to_le_bytes());
        f.extend_from_slice(&[0; 8]);
        assert_eq!(f.len(), FRONT_LEN);
        front_patch(&mut f);
        f.extend_from_slice(header);
        f.extend_from_slice(payload);
        let h = sha256::digest(&f);
        f.extend_from_slice(&h);
        f
    }

    /// Sets byte `i` of `f`, if it exists.
    fn poke(f: &mut [u8], i: usize, v: u8) {
        if let Some(b) = f.get_mut(i) {
            *b = v;
        }
    }

    fn err(field: &'static str, problem: DataProblem) -> Result<(), SimError> {
        Err(SimError::data(field, problem))
    }

    fn check(f: &[u8]) -> Result<(), SimError> {
        split(f).map(|_| ())
    }

    #[test]
    fn a_valid_front_splits() {
        let f = file(|_| {}, &[1, 2], &[3, 4, 5]);
        let parts = split(&f);
        assert!(parts.is_ok());
        if let Ok(p) = parts {
            assert_eq!(p.header, [1, 2]);
            assert_eq!(p.payload, [3, 4, 5]);
            assert_eq!(f.len(), FRONT_LEN + 5 + HASH_LEN);
        }
    }

    #[test]
    fn each_front_field_is_checked_and_named() {
        type Case = (fn(&mut Vec<u8>), &'static str, DataProblem);
        let cases: [Case; 6] = [
            (|f| poke(f, 0, b'X'), "magic", DataProblem::Unknown),
            (
                |f| poke(f, 4, 2),
                "container version",
                DataProblem::WrongVersion,
            ),
            (|f| poke(f, 8, b'X'), "kind", DataProblem::Unknown),
            (
                |f| poke(f, 12, 9),
                "kind version",
                DataProblem::WrongVersion,
            ),
            (|f| poke(f, 24, 7), "compression", DataProblem::Unknown),
            (|f| poke(f, 31, 1), "reserved", DataProblem::Invalid),
        ];
        for (patch, field, problem) in cases {
            assert_eq!(check(&file(patch, &[], &[])), err(field, problem));
        }
    }

    #[test]
    fn sizes_and_hash_are_checked() {
        let mut f = file(|_| {}, &[1], &[2]);
        f.push(0);
        assert_eq!(check(&f), err("file size", DataProblem::WrongSize));
        let f = file(|f| poke(f, 16, 0xff), &[1], &[2]);
        assert_eq!(check(&f), err("file size", DataProblem::WrongSize));
        let f = file(|f| (16..20).for_each(|i| poke(f, i, 0xff)), &[1], &[2]);
        assert_eq!(check(&f), err("file size", DataProblem::WrongSize));
        let mut f = file(|_| {}, &[1], &[2]);
        poke(&mut f, FRONT_LEN + 1, 3);
        assert_eq!(check(&f), err("hash", DataProblem::HashMismatch));
        assert_eq!(check(&[]), err("magic", DataProblem::Truncated));
        f.truncate(14);
        assert_eq!(check(&f), err("kind version", DataProblem::Truncated));
    }
}

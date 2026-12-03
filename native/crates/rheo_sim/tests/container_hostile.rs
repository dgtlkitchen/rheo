//! `container_hostile`: crafted `.ovcd` files that pass the hash check (WT-077 review).
//!
//! A header that announces more payload than the cap, a huge record count, longer records of a
//! newer minor, and unused fields that must be zero. The SHA-256 is not authentication: anyone
//! can rehash a crafted file, so these must fail cleanly or read correctly, never allocate
//! without bound.

#[path = "vectors/container.rs"]
#[expect(
    dead_code,
    reason = "the shared vector file; these tests use only the golden files, not the hashes"
)]
mod vectors;

use proptest::collection::vec;
use proptest::prelude::{ProptestConfig, any, proptest};
use rheo_sim::data::compress::{Compression, compress};
use rheo_sim::data::container::{self, FRONT_LEN, MAX_PAYLOAD};
use rheo_sim::data::kinds::AnyKind;
use rheo_sim::data::kinds::fire::Fire;
use rheo_sim::data::kinds::wvol::Wvol;
use rheo_sim::error::{DataProblem, SimError};
use rheo_sim::hash::sha256;

/// Rebuilds a file from its front (patched by `front`), a header and a payload, and rehashes it.
fn rebuild(bytes: &[u8], front: impl Fn(&mut [u8]), header: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut f = bytes[..FRONT_LEN].to_vec();
    f[16..20].copy_from_slice(&u32::try_from(header.len()).unwrap_or(0).to_le_bytes());
    f[20..24].copy_from_slice(&u32::try_from(payload.len()).unwrap_or(0).to_le_bytes());
    front(&mut f);
    f.extend_from_slice(header);
    f.extend_from_slice(payload);
    let hash = sha256::digest(&f);
    f.extend_from_slice(&hash);
    f
}

/// The length of a kind header's common part: the provenance block and the unit table.
fn common_len(header: &[u8]) -> usize {
    let at = 43 + usize::from(header[42]);
    at + 1 + usize::from(header[at])
}

#[test]
fn a_header_announcing_more_than_the_cap_is_refused_before_decoding() {
    // A GRND chunk of 65535 × 65535 cells announces about 12.9 GB of payload. A small zstd
    // frame of zeros could decode towards that; the reader must refuse it from the header alone.
    let (_, base) = vectors::golden_files().swap_remove(5);
    let parts = container::split(&base).unwrap_or_else(|e| panic!("{e}"));
    let mut header = parts.header.to_vec();
    let size_at = common_len(&header) + 16;
    header[size_at..size_at + 4].copy_from_slice(&[0xff; 4]);
    for zstd in [false, true] {
        let payload = compress(&vec![0; 1 << 20], Compression::Zstd);
        let payload = if zstd { payload } else { vec![0; 64] };
        let file = rebuild(&base, |f| f[24] = u8::from(zstd), &header, &payload);
        // `payload size` is the cap's own field: the length check after decoding would say
        // `payload`.
        assert_eq!(
            AnyKind::read(&file).map(|_| ()),
            Err(SimError::data("payload size", DataProblem::WrongSize)),
            "zstd = {zstd}"
        );
    }
}

#[test]
fn a_newer_minor_frame_that_decodes_past_the_cap_is_cut_off() {
    // A newer minor may append payload bytes, so its decode limit is the cap itself. A frame
    // that decodes to more is stopped at the cap, not decoded to the end.
    let (_, base) = vectors::golden_files().swap_remove(5);
    let parts = container::split(&base).unwrap_or_else(|e| panic!("{e}"));
    let payload = compress(&vec![0; MAX_PAYLOAD + 1], Compression::Zstd);
    let file = rebuild(
        &base,
        |f| {
            f[14] = 1;
            f[24] = 1;
        },
        parts.header,
        &payload,
    );
    assert_eq!(
        AnyKind::read(&file).map(|_| ()),
        Err(SimError::data("payload", DataProblem::WrongSize))
    );
}

#[test]
fn a_huge_node_count_in_a_newer_minor_is_refused_without_reserving() {
    let (_, base) = vectors::golden_files().swap_remove(3);
    let parts = container::split(&base).unwrap_or_else(|e| panic!("{e}"));
    let mut header = parts.header.to_vec();
    let at = common_len(&header);
    // 1 000 000 nodes of 30 bytes stay under the payload cap, so the count reaches the FIRE
    // reader, which must check it against the 8 bytes present before reserving anything.
    header[at..at + 4].copy_from_slice(&1_000_000_u32.to_le_bytes());
    let file = rebuild(&base, |f| f[14] = 1, &header, &[0; 8]);
    assert_eq!(
        AnyKind::read(&file).map(|_| ()),
        Err(SimError::data("FIRE nodes", DataProblem::Truncated))
    );
}

/// Inserts `extra` bytes after each of `n` records of `size` bytes starting at `start`.
fn widen(bytes: &[u8], start: usize, n: usize, size: usize, extra: usize) -> Vec<u8> {
    let mut out = bytes[..start].to_vec();
    for i in 0..n {
        let at = start + i * size;
        out.extend_from_slice(&bytes[at..at + size]);
        out.extend(std::iter::repeat_n(0xee, extra));
    }
    out.extend_from_slice(&bytes[start + n * size..]);
    out
}

#[test]
fn longer_records_of_a_newer_minor_are_read() {
    // WVOL: volume records in the header, record size after the count.
    let (_, base) = vectors::golden_files().swap_remove(0);
    let value = container::read::<Wvol>(&base).unwrap_or_else(|e| panic!("{e}"));
    let parts = container::split(&base).unwrap_or_else(|e| panic!("{e}"));
    let at = common_len(parts.header);
    let mut header = widen(parts.header, at + 6, value.volumes.len(), 50, 3);
    header[at + 4..at + 6].copy_from_slice(&53_u16.to_le_bytes());
    let file = rebuild(&base, |f| f[14] = 1, &header, parts.payload);
    assert_eq!(container::read::<Wvol>(&file), Ok(value.clone()));
    let same_minor = rebuild(&base, |_| {}, &header, parts.payload);
    assert_eq!(
        container::read::<Wvol>(&same_minor),
        Err(SimError::data("WVOL volumes", DataProblem::WrongSize))
    );

    // FIRE: node records at the start of the payload, record size after the two counts.
    let (_, base) = vectors::golden_files().swap_remove(3);
    let value = container::read::<Fire>(&base).unwrap_or_else(|e| panic!("{e}"));
    let parts = container::split(&base).unwrap_or_else(|e| panic!("{e}"));
    let at = common_len(parts.header) + 8;
    let mut header = parts.header.to_vec();
    header[at..at + 2].copy_from_slice(&32_u16.to_le_bytes());
    let payload = widen(parts.payload, 0, value.nodes.len(), 30, 2);
    let file = rebuild(&base, |f| f[14] = 1, &header, &payload);
    assert_eq!(container::read::<Fire>(&file), Ok(value));
}

#[test]
fn unused_wvol_fields_must_be_zero_unless_newer() {
    // Volume 0 of the golden file has a vector current; its grid cell size (record bytes 46..50)
    // is unused and must be zero, so one value has one encoding and one content hash.
    let (_, base) = vectors::golden_files().swap_remove(0);
    let parts = container::split(&base).unwrap_or_else(|e| panic!("{e}"));
    let cell_at = common_len(parts.header) + 6 + 46;
    let mut header = parts.header.to_vec();
    header[cell_at] = 1;
    let same_minor = rebuild(&base, |_| {}, &header, parts.payload);
    assert_eq!(
        container::read::<Wvol>(&same_minor),
        Err(SimError::data("WVOL current mode", DataProblem::Invalid))
    );
    let newer = rebuild(&base, |f| f[14] = 1, &header, parts.payload);
    assert!(container::read::<Wvol>(&newer).is_ok());
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2048,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Mutates bytes of a golden file's header and payload, optionally as a newer minor and as
    /// zstd, and rehashes it: the reader must read the result or refuse it, never panic. Unlike
    /// random bytes, most mutations keep the counts plausible, so the kind decoders and their
    /// checks run deep.
    #[test]
    fn mutated_golden_files_never_panic(
        kind in 0_usize..6,
        edits in vec((any::<usize>(), any::<u8>()), 1..6),
        minor in 0_u8..2,
        zstd in any::<bool>(),
    ) {
        let (_, base) = vectors::golden_files().swap_remove(kind);
        let parts = container::split(&base)?;
        let mut body = parts.header.to_vec();
        let header_len = body.len();
        body.extend_from_slice(parts.payload);
        for (at, x) in edits {
            let i = at % body.len();
            body[i] ^= x;
        }
        let (header, payload) = body.split_at(header_len);
        let payload = if zstd { compress(payload, Compression::Zstd) } else { payload.to_vec() };
        let file = rebuild(
            &base,
            |f| {
                f[14] = minor;
                f[24] = u8::from(zstd);
            },
            header,
            &payload,
        );
        let _ = AnyKind::read(&file);
    }
}

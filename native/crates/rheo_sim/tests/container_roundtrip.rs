//! `container_roundtrip`: the `.ovcd` container and its six kinds (spec §4, WT-077, RQ-15).
//!
//! Proptest round trips of every kind, uncompressed and zstd; flipped bits caught by the hash;
//! wrong major versions rejected; newer minor versions read; broken input never panics; golden
//! bytes and hashes that every CI OS must reproduce.

#[path = "vectors/container.rs"]
mod vectors;

use std::collections::{BTreeMap, BTreeSet};

use proptest::collection::{btree_map, btree_set, vec};
use proptest::prelude::{
    Just, ProptestConfig, Strategy, any, prop_assert, prop_assert_eq, prop_oneof, proptest,
};
use rheo_sim::data::compress::{Compression, compress};
use rheo_sim::data::container::{self, FRONT_LEN, HASH_LEN};
use rheo_sim::data::kind::{Kind, KindCodec};
use rheo_sim::data::kinds::AnyKind;
use rheo_sim::data::kinds::fcon::{Fcon, ForceCone};
use rheo_sim::data::kinds::fire::{Fire, FireNode};
use rheo_sim::data::kinds::grnd::Grnd;
use rheo_sim::data::kinds::spil::{Keyframe, Spil};
use rheo_sim::data::kinds::spot::Spot;
use rheo_sim::data::kinds::wvol::{Current, WaterVolume, Wvol};
use rheo_sim::data::provenance::{Provenance, ymd};
use rheo_sim::error::{DataProblem, SimError};
use rheo_sim::hash::sha256;
use rheo_sim::units::{Dir8, Mm, MmPerTick, Q14, Q16, Tick, Turn16, WorldMs};

// ---------------------------------------------------------------------------------------------
// Strategies

fn mm() -> impl Strategy<Value = Mm> {
    any::<i32>().prop_map(|v| Mm(i64::from(v)))
}

fn mm3() -> impl Strategy<Value = [Mm; 3]> {
    [mm(), mm(), mm()]
}

/// A grid cell size: always positive.
fn cell() -> impl Strategy<Value = Mm> {
    (1..=i32::MAX).prop_map(|v| Mm(i64::from(v)))
}

/// Half extents of a box: never negative.
fn extent3() -> impl Strategy<Value = [Mm; 3]> {
    let e = || (0..=i32::MAX).prop_map(|v| Mm(i64::from(v)));
    [e(), e(), e()]
}

fn tick() -> impl Strategy<Value = Tick> {
    any::<u32>().prop_map(|v| Tick(i64::from(v)))
}

fn provenance() -> impl Strategy<Value = Provenance> {
    (
        any::<[u16; 3]>(),
        any::<[u8; 32]>(),
        (1_u32..=9999, 1_u32..=12, 1_u32..=28),
        "[a-zA-Z0-9 ._-]{0,64}",
    )
        .prop_map(|(tool_version, param_hash, (y, m, d), device)| Provenance {
            tool_version,
            param_hash,
            date: ymd(y, m, d),
            device,
        })
}

/// A `width × height` grid of `T`.
fn grid<T: std::fmt::Debug>(
    max: u16,
    cell: impl Strategy<Value = T> + Clone,
) -> impl Strategy<Value = (u16, u16, Vec<T>)> {
    (0..=max, 0..=max).prop_flat_map(move |(w, h)| {
        let n = usize::from(w) * usize::from(h);
        (Just(w), Just(h), vec(cell.clone(), n))
    })
}

fn wvol() -> impl Strategy<Value = Wvol> {
    let current = prop_oneof![
        any::<[i16; 2]>().prop_map(Current::Vector),
        (grid(5, any::<[i16; 2]>()), cell()).prop_map(|((width, height, cells), cell)| {
            Current::Grid {
                width,
                height,
                cell,
                cells,
            }
        }),
    ];
    let volume = (
        (
            any::<u32>(),
            mm3(),
            extent3(),
            any::<u16>(),
            mm(),
            any::<u8>(),
        ),
        vec(any::<i32>().prop_map(Q16), 0..6),
        current,
    )
        .prop_map(
            |((id, center, half_extents, yaw, level, depth_class), drag, current)| WaterVolume {
                id,
                center,
                half_extents,
                yaw: Turn16(yaw),
                level,
                depth_class,
                drag,
                current,
            },
        );
    (provenance(), vec(volume, 0..4)).prop_map(|(provenance, volumes)| Wvol {
        provenance,
        volumes,
    })
}

fn fcon() -> impl Strategy<Value = Fcon> {
    let axes = [
        [0, 16_384, 0],
        [16_384, 0, 0],
        [0, 0, -16_384],
        [11_585, 11_585, 0],
        [0, -11_585, 11_585],
    ];
    let cone = (
        (
            any::<u32>(),
            mm3(),
            0..axes.len(),
            0..=i32::MAX,
            0..=i32::MAX,
        ),
        (0_u32..100_000).prop_flat_map(|p| (Just(p), 0..=p, 0..p.max(1))),
        btree_map(0..=i32::MAX, any::<i32>(), 0..6),
    )
        .prop_map(
            move |((id, apex, axis, length, tan), (period, on, phase), table)| ForceCone {
                id,
                apex,
                axis: axes.get(axis).copied().unwrap_or([0, 16_384, 0]).map(Q14),
                length: Mm(i64::from(length)),
                half_angle_tan: Q16(tan),
                period: Tick(i64::from(period)),
                on: Tick(i64::from(on)),
                phase: Tick(i64::from(phase)),
                strength: table
                    .into_iter()
                    .map(|(d, s)| (Mm(i64::from(d)), Q16(s)))
                    .collect(),
            },
        );
    (provenance(), vec(cone, 0..4)).prop_map(|(provenance, cones)| Fcon { provenance, cones })
}

fn keyframe(width: u16, height: u16) -> impl Strategy<Value = Keyframe> {
    (0..=width, 0..=height)
        .prop_flat_map(move |(x, y)| (Just(x), Just(y), 0..=width - x, 0..=height - y))
        .prop_flat_map(|(x, y, w, h)| {
            let n = usize::from(w) * usize::from(h);
            (
                Just([x, y, w, h]),
                vec(any::<u16>(), n),
                vec(any::<[i16; 2]>(), n),
            )
        })
        .prop_map(|(rect, depth, velocity)| Keyframe {
            rect,
            depth,
            velocity,
        })
}

fn spil() -> impl Strategy<Value = Spil> {
    (0_u16..12, 0_u16..12)
        .prop_flat_map(|(w, h)| {
            (
                (provenance(), any::<u32>(), any::<u32>(), cell(), mm3()),
                (Just(w), Just(h), 1_u32..=u32::MAX),
                vec(keyframe(w, h), 0..4),
            )
        })
        .prop_map(
            |((provenance, patch_id, trigger_id, cell, origin), (width, height, iv), keyframes)| {
                Spil {
                    provenance,
                    patch_id,
                    trigger_id,
                    width,
                    height,
                    cell,
                    origin,
                    interval: Tick(i64::from(iv)),
                    keyframes,
                }
            },
        )
}

fn fire() -> impl Strategy<Value = Fire> {
    (0_u32..6)
        .prop_flat_map(|n| {
            let node = (
                (any::<u32>(), mm3(), any::<u32>(), any::<u32>(), tick()),
                vec((0..n.max(1), 0..=i32::MAX), 0..4),
            )
                .prop_map(move |((id, position, fuel, ignition, burn), mut links)| {
                    links.retain(|&(i, _)| i < n);
                    links.sort_by_key(|&(_, d)| d);
                    FireNode {
                        id,
                        position,
                        fuel,
                        ignition,
                        burn,
                        neighbours: links
                            .into_iter()
                            .map(|(i, d)| (i, Mm(i64::from(d))))
                            .collect(),
                    }
                });
            let count = usize::try_from(n).unwrap_or(0);
            (
                provenance(),
                vec(node, count),
                grid(6, any::<u8>()),
                cell(),
                mm3(),
            )
        })
        .prop_map(
            |(provenance, nodes, (width, height, ground_fuel), cell, origin)| Fire {
                provenance,
                nodes,
                width,
                height,
                cell,
                origin,
                ground_fuel,
            },
        )
}

fn spot() -> impl Strategy<Value = Spot> {
    (
        (
            provenance(),
            any::<u32>(),
            0..WorldMs::DAY.0,
            0_u8..8,
            0..=i32::MAX,
        ),
        btree_map(any::<u32>(), any::<i32>(), 0..5),
        btree_map(any::<u32>(), 0..=Q16::ONE.0, 0..5),
        btree_map(any::<u32>(), any::<u32>(), 0..5),
        btree_set(any::<u32>(), 0..5),
        btree_set(any::<u32>(), 0..5),
    )
        .prop_map(
            |((provenance, spot_id, tod, dir, wind), levels, valves, cycles, nodes, cells)| {
                let levels: BTreeMap<u32, i32> = levels;
                let nodes: BTreeSet<u32> = nodes;
                Spot {
                    provenance,
                    spot_id,
                    time_of_day: WorldMs(tod),
                    wind_dir: Dir8::try_from(dir).unwrap_or_default(),
                    wind: MmPerTick(wind),
                    water_levels: levels
                        .into_iter()
                        .map(|(k, v)| (k, Mm(i64::from(v))))
                        .collect(),
                    valves: valves.into_iter().map(|(k, v)| (k, Q16(v))).collect(),
                    cycles: cycles
                        .into_iter()
                        .map(|(k, v)| (k, Tick(i64::from(v))))
                        .collect(),
                    burning_nodes: nodes.into_iter().collect(),
                    burning_cells: cells.into_iter().collect(),
                }
            },
        )
}

fn grnd() -> impl Strategy<Value = Grnd> {
    (
        (provenance(), any::<i32>(), any::<i32>(), mm(), cell()),
        (0_u16..16, 0_u16..16).prop_flat_map(|(w, h)| {
            let n = usize::from(w) * usize::from(h);
            (Just(w), Just(h), vec(any::<u16>(), n), vec(any::<u8>(), n))
        }),
    )
        .prop_map(
            |((provenance, chunk_x, chunk_z, base, cell), (width, height, heights, obstacles))| {
                Grnd {
                    provenance,
                    chunk_x,
                    chunk_z,
                    base,
                    cell,
                    width,
                    height,
                    heights,
                    obstacles,
                }
            },
        )
}

// ---------------------------------------------------------------------------------------------
// Helpers

fn write<K: KindCodec>(value: &K, compression: Compression) -> Vec<u8> {
    match container::write(value, compression) {
        Ok(bytes) => bytes,
        Err(e) => panic!("writer refused a valid value: {e}"),
    }
}

/// Rebuilds a file from its front (patched by `front`), a header and a payload, and rehashes it,
/// so a test can make a file that is well formed except for the one thing it checks.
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

/// Every check one kind must pass, on one value.
fn check_kind<K: KindCodec + PartialEq + std::fmt::Debug + Clone>(
    value: &K,
    flip: usize,
) -> Result<(), proptest::test_runner::TestCaseError> {
    let plain = write(value, Compression::None);
    let packed = write(value, Compression::Zstd);
    // Round trips, and zstd reads back the same as uncompressed.
    prop_assert_eq!(&container::read::<K>(&plain)?, value);
    prop_assert_eq!(&container::read::<K>(&packed)?, value);
    let any_plain = AnyKind::read(&plain).map(|(_, v)| v)?;
    let any_packed = AnyKind::read(&packed).map(|(_, v)| v)?;
    prop_assert_eq!(any_plain, any_packed);
    // Writing is deterministic.
    prop_assert_eq!(&plain, &write(value, Compression::None));

    // One flipped bit after the front is caught by the hash check.
    let body = plain.len() - FRONT_LEN;
    let at = FRONT_LEN + flip % body;
    let mut bad = plain.clone();
    bad[at] ^= 1 << (flip % 8);
    prop_assert_eq!(
        container::read::<K>(&bad),
        Err(SimError::data("hash", DataProblem::HashMismatch))
    );

    let parts = container::split(&plain)?;
    let (header, payload) = (parts.header.to_vec(), parts.payload.to_vec());
    // A wrong major version, kind or container, is rejected even with a valid hash.
    let next_kind_major = rebuild(&plain, |f| f[12] = f[12].wrapping_add(1), &header, &payload);
    prop_assert_eq!(
        container::read::<K>(&next_kind_major),
        Err(SimError::data("kind version", DataProblem::WrongVersion))
    );
    let next_container = rebuild(&plain, |f| f[4] = f[4].wrapping_add(1), &header, &payload);
    prop_assert_eq!(
        container::read::<K>(&next_container),
        Err(SimError::data(
            "container version",
            DataProblem::WrongVersion
        ))
    );
    // A newer minor version as a real bump writes it: one more code at the end of the unit
    // table, a new field at the end of the header and new bytes at the end of the payload.
    let mut longer_header = with_extra_unit(&header);
    longer_header.extend_from_slice(&[0xab; 5]);
    let mut longer_payload = payload_plain(&plain)?;
    longer_payload.extend_from_slice(&[0xcd; 7]);
    let newer = rebuild(
        &plain,
        |f| f[14] = f[14].wrapping_add(1),
        &longer_header,
        &longer_payload,
    );
    prop_assert_eq!(&container::read::<K>(&newer)?, value);
    // The same newer file with a zstd payload.
    let newer_zstd = rebuild(
        &plain,
        |f| {
            f[14] = f[14].wrapping_add(1);
            f[24] = 1;
        },
        &longer_header,
        &compress(&longer_payload, Compression::Zstd),
    );
    prop_assert_eq!(&container::read::<K>(&newer_zstd)?, value);
    // A newer container minor may use the reserved bytes.
    let newer_container = rebuild(
        &plain,
        |f| {
            f[6] = 1;
            f[31] = 9;
        },
        &header,
        &payload,
    );
    prop_assert_eq!(&container::read::<K>(&newer_container)?, value);
    // The same extra bytes without a newer minor are refused.
    let mut padded_header = header.clone();
    padded_header.extend_from_slice(&[0xab; 5]);
    let padded = rebuild(&plain, |_| {}, &padded_header, &payload);
    prop_assert_eq!(
        container::read::<K>(&padded),
        Err(SimError::data("header", DataProblem::WrongSize))
    );
    let extra_unit = rebuild(&plain, |_| {}, &with_extra_unit(&header), &payload);
    prop_assert_eq!(
        container::read::<K>(&extra_unit),
        Err(SimError::data("units", DataProblem::WrongSize))
    );

    // Every truncation fails, and none panics.
    for len in (0..plain.len()).step_by(plain.len() / 17 + 1) {
        prop_assert!(container::read::<K>(&plain[..len]).is_err());
    }
    Ok(())
}

/// `header` with one more unit code (count) appended to its unit table. The table follows the
/// provenance block: 6 bytes of tool version, 32 of parameter hash, 4 of date, then the device
/// name's length byte (offset 42) and its bytes.
fn with_extra_unit(header: &[u8]) -> Vec<u8> {
    let at = 43 + usize::from(header[42]);
    let n = usize::from(header[at]);
    let mut h = header.to_vec();
    h[at] += 1;
    // 200 is no unit code this build knows: a newer minor's extra codes are skipped unread.
    h.insert(at + 1 + n, 200);
    h
}

/// The length of a kind header's common part: the provenance block and the unit table.
fn common_len(header: &[u8]) -> usize {
    let at = 43 + usize::from(header[42]);
    at + 1 + usize::from(header[at])
}

/// The payload of an uncompressed file.
fn payload_plain(bytes: &[u8]) -> Result<Vec<u8>, SimError> {
    container::split(bytes).map(|p| p.payload.to_vec())
}

// ---------------------------------------------------------------------------------------------
// Properties

proptest! {
    // No regression files in the tree: a failure prints its minimal input instead.
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn wvol_round_trips(v in wvol(), flip in any::<usize>()) { check_kind(&v, flip)?; }

    #[test]
    fn fcon_round_trips(v in fcon(), flip in any::<usize>()) { check_kind(&v, flip)?; }

    #[test]
    fn spil_round_trips(v in spil(), flip in any::<usize>()) { check_kind(&v, flip)?; }

    #[test]
    fn fire_round_trips(v in fire(), flip in any::<usize>()) { check_kind(&v, flip)?; }

    #[test]
    fn spot_round_trips(v in spot(), flip in any::<usize>()) { check_kind(&v, flip)?; }

    #[test]
    fn grnd_round_trips(v in grnd(), flip in any::<usize>()) { check_kind(&v, flip)?; }

    #[test]
    fn random_bytes_never_panic(bytes in vec(any::<u8>(), 0..512)) {
        prop_assert!(AnyKind::read(&bytes).is_err());
    }

    #[test]
    fn random_kind_fields_never_panic(
        kind in 0_usize..6,
        minor in 0_u8..2,
        fields in vec(any::<u8>(), 0..200),
        payload in vec(any::<u8>(), 0..400),
        zstd in any::<bool>(),
    ) {
        // A valid front, provenance block and unit table, then random kind fields and a random
        // payload (as a valid zstd frame when `zstd`), at kind minor 0 and 1: the bytes reach
        // the kind decoders, which must refuse them cleanly or read them, never panic.
        let base = vectors::golden_files().swap_remove(kind).1;
        let parts = container::split(&base)?;
        let mut header = parts.header[..common_len(parts.header)].to_vec();
        header.extend_from_slice(&fields);
        let payload = if zstd { compress(&payload, Compression::Zstd) } else { payload };
        let file = rebuild(
            &base,
            |f| {
                f[14] = minor;
                f[24] = u8::from(zstd);
            },
            &header,
            &payload,
        );
        let _ = AnyKind::read(&file);
    }
}

// ---------------------------------------------------------------------------------------------
// Golden files

#[test]
fn golden_spot_bytes_match_the_documented_layout() {
    let (_, bytes) = vectors::golden_files().swap_remove(4);
    assert_eq!(&bytes[..bytes.len() - HASH_LEN], vectors::SPOT_BODY);
}

#[test]
fn golden_hashes_are_the_same_on_every_os() {
    let files = vectors::golden_files();
    assert_eq!(files.len(), vectors::GOLDEN_SHA256.len());
    for ((name, bytes), (expected_name, expected)) in files.iter().zip(vectors::GOLDEN_SHA256) {
        assert_eq!(name, &expected_name);
        let parts = container::split(bytes);
        assert!(parts.is_ok(), "{name}: {parts:?}");
        let file_hash = sha256::hex(&sha256::digest(bytes));
        assert_eq!(file_hash, *expected, "{name}: SHA-256 of the whole file");
        let trailer = parts.map_or_else(|_| String::new(), |p| sha256::hex(&p.hash));
        assert_eq!(
            trailer,
            sha256::hex(&sha256::digest(&bytes[..bytes.len() - HASH_LEN]))
        );
    }
}

#[test]
fn zstd_golden_file_reads_back_the_uncompressed_value() {
    for (name, plain) in vectors::golden_files() {
        let (_, value) = AnyKind::read(&plain).unwrap_or_else(|e| panic!("{name}: {e}"));
        let packed = match &value {
            AnyKind::Wvol(v) => write(v, Compression::Zstd),
            AnyKind::Fcon(v) => write(v, Compression::Zstd),
            AnyKind::Spil(v) => write(v, Compression::Zstd),
            AnyKind::Fire(v) => write(v, Compression::Zstd),
            AnyKind::Spot(v) => write(v, Compression::Zstd),
            AnyKind::Grnd(v) => write(v, Compression::Zstd),
        };
        let back = AnyKind::read(&packed).map(|(_, v)| v);
        assert_eq!(back, Ok(value), "{name}");
    }
}

#[test]
fn errors_name_the_field() {
    let (_, mut bytes) = vectors::golden_files().swap_remove(0);
    bytes[0] = b'X';
    assert_eq!(
        AnyKind::read(&bytes).map(|_| ()).map_err(|e| e.to_string()),
        Err("magic: unknown value".to_owned())
    );
}

#[test]
fn versions_match_frozen_names() {
    let names = include_str!("../../../../frozen_names.toml");
    for kind in Kind::ALL {
        let v = kind.version();
        let entry = format!("\"{} {}.{}\"", kind.name(), v.major, v.minor);
        assert!(
            names.contains(&entry),
            "{entry} is not in frozen_names.toml"
        );
    }
    let c = container::VERSION;
    let entry = format!("container = \"{}.{}\"", c.major, c.minor);
    assert!(
        names.contains(&entry),
        "{entry} is not in frozen_names.toml"
    );
}

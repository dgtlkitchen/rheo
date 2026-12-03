//! Golden `.ovcd` files: one small uncompressed file per kind, and the SHA-256 every CI OS must
//! reproduce (spec §4.1, WT-077). The SPOT file is also written out byte by byte, so the layout
//! in `rheo_sim::data` is pinned against its documentation, not only against itself.
//!
//! A changed hash here is a format change: bump the kind's version and say so in the task Log.

use rheo_sim::data::compress::Compression;
use rheo_sim::data::container;
use rheo_sim::data::kind::KindCodec;
use rheo_sim::data::kinds::fcon::{Fcon, ForceCone};
use rheo_sim::data::kinds::fire::{Fire, FireNode};
use rheo_sim::data::kinds::grnd::Grnd;
use rheo_sim::data::kinds::spil::{Keyframe, Spil};
use rheo_sim::data::kinds::spot::Spot;
use rheo_sim::data::kinds::wvol::{Current, WaterVolume, Wvol};
use rheo_sim::data::provenance::{Provenance, ymd};
use rheo_sim::units::{Dir8, Mm, MmPerTick, Q14, Q16, Tick, Turn16, WorldMs};

/// The SHA-256 of each whole golden file (front, header, payload and trailer), in kind order.
pub const GOLDEN_SHA256: [(&str, &str); 6] = [
    (
        "WVOL",
        "69211d3c98a07a44251d56d6283c298084a8693f0169fb83935382a8a68f627f",
    ),
    (
        "FCON",
        "a3cd1923ad8af838622e7e0540c9406e5badeb2465b1149c727a7c7812c02596",
    ),
    (
        "SPIL",
        "61c3898c81492c73042ee3d465a90a7a87930cbdf243456190efcb6cd68b06d7",
    ),
    (
        "FIRE",
        "a8cae8e03d39a2e56cc0c237c8a5ba8b9e2478f1fa21eec640787f72f924326f",
    ),
    (
        "SPOT",
        "e1f3f7964587cebb73909408378e72f87bdc7a82ffbc339ba3b4bfecab53b343",
    ),
    (
        "GRND",
        "5fe826f6d01e7f11017a68609cd9e2a491533b1acab0226f15d6dbb4dfd77482",
    ),
];

/// The golden SPOT file without its 32-byte trailer, written by hand from the layout docs.
#[rustfmt::skip]
pub const SPOT_BODY: &[u8] = &[
    // Front: magic, container 1.0, kind, kind 1.0, header 105 bytes, payload 28 bytes, no
    // compression, 7 reserved zeros.
    b'O', b'V', b'C', b'D', 1, 0, 0, 0, b'S', b'P', b'O', b'T', 1, 0, 0, 0,
    105, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    // Provenance: tool 1.2.3, parameter hash 32 × 0x11, date 20261203, device "M1".
    1, 0, 2, 0, 3, 0,
    0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
    0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
    83, 41, 53, 1, 2, b'M', b'1',
    // Units: 20 codes. id count, time world_ms, wind dir8, wind mm/tick, five counts, three
    // record sizes, then volume id, level mm, valve id, valve q16, cycle id, phase ticks, node,
    // cell.
    20, 10, 9, 6, 8, 10, 10, 10, 10, 10, 10, 10, 10, 10, 1, 10, 3, 10, 2, 10, 10,
    // Spot 7, 12:00 (43 200 000 ms), wind east (2) at 5 mm/tick, counts 1, 1, 1, 1, 0, record
    // sizes 8, 8, 8.
    7, 0, 0, 0, 0, 46, 147, 2, 2, 5, 0, 0, 0,
    1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
    8, 0, 8, 0, 8, 0,
    // Payload: volume 1 at -250 mm, valve 4 half open, cycle 9 at tick 60, node 3 burning.
    1, 0, 0, 0, 6, 255, 255, 255,
    4, 0, 0, 0, 0, 128, 0, 0,
    9, 0, 0, 0, 60, 0, 0, 0,
    3, 0, 0, 0,
];

fn provenance() -> Provenance {
    Provenance {
        tool_version: [1, 2, 3],
        param_hash: [0x11; 32],
        date: ymd(2026, 12, 3),
        device: "M1".to_owned(),
    }
}

fn file<K: KindCodec>(value: &K) -> Vec<u8> {
    container::write(value, Compression::None).unwrap_or_default()
}

fn wvol() -> Wvol {
    Wvol {
        provenance: provenance(),
        volumes: vec![
            WaterVolume {
                id: 1,
                center: [Mm(1000), Mm(-500), Mm(2000)],
                half_extents: [Mm(4000), Mm(1500), Mm(3000)],
                yaw: Turn16(16_384),
                level: Mm(-200),
                depth_class: 2,
                drag: vec![Q16(6554), Q16(32_768)],
                current: Current::Vector([64, -32]),
            },
            WaterVolume {
                id: 2,
                current: Current::Grid {
                    width: 2,
                    height: 1,
                    cell: Mm(500),
                    cells: vec![[1, 2], [-3, -4]],
                },
                ..WaterVolume::default()
            },
        ],
    }
}

fn fcon() -> Fcon {
    Fcon {
        provenance: provenance(),
        cones: vec![ForceCone {
            id: 5,
            apex: [Mm(0), Mm(100), Mm(0)],
            axis: [Q14(0), Q14(16_384), Q14(0)],
            length: Mm(3000),
            half_angle_tan: Q16(17_560),
            period: Tick(240),
            on: Tick(120),
            phase: Tick(30),
            strength: vec![(Mm(0), Q16::ONE), (Mm(3000), Q16::ZERO)],
        }],
    }
}

fn spil() -> Spil {
    Spil {
        provenance: provenance(),
        patch_id: 3,
        trigger_id: 8,
        width: 4,
        height: 3,
        cell: Mm(250),
        origin: [Mm(-1000), Mm(0), Mm(500)],
        interval: Tick(12),
        keyframes: vec![
            Keyframe {
                rect: [1, 1, 2, 1],
                depth: vec![10, 20],
                velocity: vec![[64, 0], [0, -64]],
            },
            Keyframe::default(),
        ],
    }
}

fn fire() -> Fire {
    Fire {
        provenance: provenance(),
        nodes: vec![
            FireNode {
                id: 10,
                position: [Mm(0), Mm(0), Mm(0)],
                fuel: 500,
                ignition: 100,
                burn: Tick(600),
                neighbours: vec![(1, Mm(800))],
            },
            FireNode {
                id: 11,
                position: [Mm(800), Mm(0), Mm(0)],
                fuel: 300,
                ignition: 80,
                burn: Tick(360),
                neighbours: vec![(0, Mm(800))],
            },
        ],
        width: 2,
        height: 2,
        cell: Mm(1000),
        origin: [Mm(0), Mm(0), Mm(0)],
        ground_fuel: vec![0, 1, 2, 255],
    }
}

fn spot() -> Spot {
    Spot {
        provenance: provenance(),
        spot_id: 7,
        time_of_day: WorldMs(43_200_000),
        wind_dir: Dir8::try_from(2).unwrap_or_default(),
        wind: MmPerTick(5),
        water_levels: vec![(1, Mm(-250))],
        valves: vec![(4, Q16(32_768))],
        cycles: vec![(9, Tick(60))],
        burning_nodes: vec![3],
        burning_cells: vec![],
    }
}

fn grnd() -> Grnd {
    Grnd {
        provenance: provenance(),
        chunk_x: -2,
        chunk_z: 5,
        base: Mm(-1500),
        cell: Mm(500),
        width: 3,
        height: 2,
        heights: vec![0, 100, 200, 300, 400, 65_535],
        obstacles: vec![0, 1, 0, 3, 0, 128],
    }
}

/// The golden files, in kind order, uncompressed.
pub fn golden_files() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("WVOL", file(&wvol())),
        ("FCON", file(&fcon())),
        ("SPIL", file(&spil())),
        ("FIRE", file(&fire())),
        ("SPOT", file(&spot())),
        ("GRND", file(&grnd())),
    ]
}

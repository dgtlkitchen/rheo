//! `container_io`: criterion benches of the `.ovcd` container (WT-077). Never in CI.
//!
//! The file is a spill at the size target of spec §4.2: a 128 × 128 grid, 40 keyframes of the
//! whole grid (about 3.9 MB of payload), with a smooth wave so zstd sees realistic data.

use criterion::{Criterion, criterion_group, criterion_main};
use rheo_sim::data::compress::Compression;
use rheo_sim::data::container;
use rheo_sim::data::kinds::spil::{Keyframe, Spil};
use rheo_sim::hash::sha256;
use rheo_sim::units::{Mm, Tick};

fn spill() -> Spil {
    let side: u16 = 128;
    let keyframes = (0..40_u16)
        .map(|k| {
            let cells = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
            let depth = cells
                .clone()
                .map(|(x, y)| ((x + y + k * 3) % 64) * 8)
                .collect();
            let velocity = cells
                .map(|(x, y)| {
                    let vx = i16::try_from(x % 32).unwrap_or(0) - 16;
                    let vz = i16::try_from((y + k) % 32).unwrap_or(0) - 16;
                    [vx * 8, vz * 8]
                })
                .collect();
            Keyframe {
                rect: [0, 0, side, side],
                depth,
                velocity,
            }
        })
        .collect();
    Spil {
        width: side,
        height: side,
        cell: Mm(250),
        interval: Tick(60),
        keyframes,
        ..Spil::default()
    }
}

fn container_io(c: &mut Criterion) {
    let spil = spill();
    let plain = container::write(&spil, Compression::None).unwrap_or_default();
    let packed = container::write(&spil, Compression::Zstd).unwrap_or_default();
    println!(
        "spill file: {} bytes uncompressed, {} bytes zstd",
        plain.len(),
        packed.len()
    );
    let mut g = c.benchmark_group("container_io");
    g.sample_size(20);
    g.bench_function("write_none", |b| {
        b.iter(|| container::write(&spil, Compression::None));
    });
    g.bench_function("write_zstd", |b| {
        b.iter(|| container::write(&spil, Compression::Zstd));
    });
    g.bench_function("read_none", |b| {
        b.iter(|| container::read::<Spil>(&plain));
    });
    g.bench_function("read_zstd", |b| {
        b.iter(|| container::read::<Spil>(&packed));
    });
    g.bench_function("sha256_only", |b| b.iter(|| sha256::digest(&plain)));
    g.finish();
}

criterion_group!(benches, container_io);
criterion_main!(benches);

//! `container_io`: criterion benches, filled in by their task.

use criterion::{Criterion, criterion_group, criterion_main};

fn container_io(_c: &mut Criterion) {}

criterion_group!(benches, container_io);
criterion_main!(benches);

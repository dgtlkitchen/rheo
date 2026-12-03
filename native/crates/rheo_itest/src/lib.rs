//! Rust integration tests run inside Godot (RQ-28): headless tests started by
//! `tests/itest/runner.tscn`, and windowed GPU tests started by `tests/gpu/runner.tscn` (WT-079).

mod data_load;
mod entry;
mod gpu;
mod physics;
mod rig;
mod runner;

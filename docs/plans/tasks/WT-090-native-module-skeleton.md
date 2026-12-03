---
id: WT-090
title: "Native workspace: gdext build, determinism lints and CI on three platforms"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-001]
ideas: [TQI-029]
---

# WT-090 · Native workspace: gdext build, determinism lints and CI on three platforms

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-001 | TQI-029 |

## Goal

Make Rheo's Rust library build, load and pass its checks on Windows, macOS and Linux before any rule is written in it (TQ-13, RQ-03, technical spec §2.5).

## Work

- [ ] The Cargo workspace of [repository_layout.md](../repository_layout.md): `godot =0.5.6` with `api-4-7`, edition 2024, toolchain 1.100.0 pinned in `rust-toolchain.toml` (RQ-04, RQ-14). `addons/rheo/rheo.gdextension` names `librheo` per platform, `compatibility_minimum` 4.7.
- [ ] Release profile: opt-level 3, fat LTO, codegen-units 1, `panic = "unwind"`, line tables; `target-cpu=x86-64-v3` on x86_64 in `.cargo/config.toml` (RQ-17).
- [ ] Determinism lints in `rheo_sim`: `float_arithmetic`, the `cast_*` lints, `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` denied; `clippy.toml` disallows `f32`/`f64` maths and transcendentals (RQ-16). No strict-float compiler flags are needed: Rust never contracts a multiply-add by itself.
- [ ] cargo-deny with the crate allow-list (RQ-07, RQ-20, RQ-21).
- [ ] cargo-nextest with `.config/nextest.toml` (default and ci profiles, JUnit), doctests, a first proptest and insta test in `rheo_sim` (RQ-15).
- [ ] `rheo_itest` loaded by `tests/itest/runner.tscn` in headless Godot (RQ-28).
- [ ] CI on Windows x64, macOS universal and Linux x64, debug and release: fmt, clippy, deny, nextest, `cargo xtask check`, and a headless Godot run that loads the library.
- [ ] A release job (`cargo xtask package`) that attaches the libraries for the three platforms with `LICENSE` (Apache-2.0) and `NOTICE` (RQ-02). The game vendors these (RQ-05).
- [ ] Frozen class names in `frozen_names.toml`: `RheoPhysics`, `RheoEnvEvents`.

## Done when

- [ ] The library loads in a headless Godot run on all three CI platforms, and a trivial `RheoPhysics` node is created from GDScript.
- [ ] A planted `f32` multiplication in `rheo_sim` and a planted `use godot::` in `rheo_sim` each fail CI.

## Notes

- The game no longer builds this library; it vendors the release libraries (RQ-05, WP-1032).

## Log

- 2026-12-03 — Written after interview 23, revision R2 (TQ-13).
- 2026-12-03 — Rewritten after interview 24 for Rust (RQ-03 to RQ-05, RQ-14 to RQ-17).

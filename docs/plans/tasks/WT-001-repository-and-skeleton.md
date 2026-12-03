---
id: WT-001
title: "Repository and plugin skeleton"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: []
ideas: [WI-609, WI-601, WI-606, WI-611, WI-614, WI-615, WI-617, WI-618, WI-619, TQI-001, TQI-004]
---

# WT-001 · Repository and plugin skeleton

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | — | WI-609, WI-601, WI-606, WI-611, WI-614, WI-615, WI-617, WI-618, WI-619, TQI-001, TQI-004 |

## Goal

Create the Rheo repository with an empty but working plugin.

## Work

- [ ] The repository `~/Repos/godot-rheo` exists since 2026-12-03 with the plans, a `.gitignore` and the git-ignored `references/` (TQ-19, TQ-20). Add (the user creates the remote) the tree of [repository_layout.md](../repository_layout.md) (RQ-31): one root Godot project holding `addons/rheo/`, `examples/` and `tests/` (RQ-01); the Cargo workspace (`rheo_sim`, `rheo`, `rheo_editor`, `rheo_itest`, `xtask`, RQ-06) with `rust-toolchain.toml` 1.100.0, `[workspace.lints]`, `clippy.toml` and `deny.toml` (RQ-14, RQ-16); `.gitattributes` with the LFS patterns (RQ-09); GdUnit4 6.2.3, Debug Draw 3D and `godot_mcp` as dev addons (RQ-08); CI on Windows, macOS and Linux; `LICENSE` (Apache-2.0) and `NOTICE` (RQ-02).
- [ ] `plugin.cfg` and a short `plugin.gd` that calls `RheoEditorPlugin` (RQ-29); `addons/rheo/rheo.gdextension` loading `librheo` (RQ-12); the rig node (`RheoRig`, Rust) that owns module children; an optional autoload that other projects can switch on.
- [ ] The plugin registers its `rheo_*` global shader values and project settings when enabled, and removes nothing a project still uses when disabled.
- [ ] A module contract: every module reads a state object, handles a time jump, and has a quality tier. The plugin runs with zero modules.
- [ ] `frozen_names.toml` at the repository root: the folder, the class names, the shader parameter prefix, the include paths, the state value names; checked by `cargo xtask check names` (RQ-12).
- [ ] The module layout and dependency table of the [technical spec](../technical_spec.md) §2.1: `cargo xtask check modules` fails on a forbidden `use` path, and the clippy deny lists of `rheo_sim` fail on float maths, casts and panics (RQ-16). This replaces the GDScript core check.
- [ ] `addons/rheo/VERSION` with the version, the commit and a tree hash, recomputed by `cargo xtask hash` (spec §2.4).

## Done when

- [ ] The `references/` folder stays git-ignored and holds a `.gdignore`; a CI check fails if any file under it is tracked.
- [ ] The demo project opens on Godot 4.7.2 with the plugin enabled and no errors.
- [ ] A test enables and disables the plugin and finds the global values registered and the project clean.
- [ ] The module check fails on a planted forbidden `use` in `rheo::gpu`, and clippy fails on a planted `f32` arithmetic in `rheo_sim::data` (RQ-16).
- [ ] `cargo xtask check` passes on the stub tree, `cargo build` loads `librheo` in the root project, and an empty `rheo_itest` run passes.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): module rule, core check, version file.
- 2026-12-03 — Edits after revision R4 of interview 23 (TQ-19 to TQ-21): the name Rheo, its own repository, Linux CI.
- 2026-12-03 — Edits after interview 24 (RQ-01, RQ-02, RQ-06, RQ-08, RQ-09, RQ-12, RQ-14, RQ-16, RQ-29, RQ-31).

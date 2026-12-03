---
id: WT-001
title: "Repository and plugin skeleton"
status: done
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

- [x] The repository `~/Repos/godot-rheo` exists since 2026-12-03 with the plans, a `.gitignore` and the git-ignored `references/` (TQ-19, TQ-20). Add (the user creates the remote) the tree of [repository_layout.md](../repository_layout.md) (RQ-31): one root Godot project holding `addons/rheo/`, `examples/` and `tests/` (RQ-01); the Cargo workspace (`rheo_sim`, `rheo`, `rheo_editor`, `rheo_itest`, `xtask`, RQ-06) with `rust-toolchain.toml` 1.100.0, `[workspace.lints]`, `clippy.toml` and `deny.toml` (RQ-14, RQ-16); `.gitattributes` with the LFS patterns (RQ-09); GdUnit4 6.2.3, Debug Draw 3D and `godot_mcp` as dev addons (RQ-08); CI on Windows, macOS and Linux; `LICENSE` (Apache-2.0) and `NOTICE` (RQ-02).
- [x] `plugin.cfg` and a short `plugin.gd` that calls `RheoEditorPlugin` (RQ-29); `addons/rheo/rheo.gdextension` loading `librheo` (RQ-12); the rig node (`RheoRig`, Rust) that owns module children; the always-on `Rheo` singleton (RQ-38; was "an optional autoload that other projects can switch on").
- [x] The plugin registers its `rheo_*` global shader values and project settings when enabled, and removes nothing a project still uses when disabled.
- [x] A module contract: every module reads a state object, handles a time jump, and has a quality tier. The plugin runs with zero modules.
- [x] `frozen_names.toml` at the repository root: the folder, the class names, the shader parameter prefix, the include paths, the state value names; checked by `cargo xtask check names` (RQ-12).
- [x] The module layout and dependency table of the [technical spec](../technical_spec.md) §2.1: `cargo xtask check modules` fails on a forbidden `use` path, and the clippy deny lists of `rheo_sim` fail on float maths, casts and panics (RQ-16). This replaces the GDScript core check.
- [x] `addons/rheo/VERSION` with the version, the commit and a tree hash, recomputed by `cargo xtask hash` (spec §2.4).

## Done when

- [x] The `references/` folder stays git-ignored and holds a `.gdignore`; a CI check fails if any file under it is tracked.
- [x] The demo project opens on Godot 4.7.2 with the plugin enabled and no errors.
- [x] A test enables and disables the plugin and finds the global values registered and the project clean.
- [x] The module check fails on a planted forbidden `use` in `rheo::gpu`, and clippy fails on a planted `f32` arithmetic in `rheo_sim::data` (RQ-16).
- [x] `cargo xtask check` passes on the stub tree, `cargo build` loads `librheo` in the root project, and an empty `rheo_itest` run passes.

## Evidence

Machine: MacBook (Apple M1, macOS), Godot 4.7.2.stable.official.ed1daf0bf, Rust 1.100.0, base commit `3beadd6` plus the working-copy changes of this task (not committed). 2026-12-03.

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | passes |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | passes |
| Clippy, release variant | `cargo clippy -p rheo --no-default-features -- -D warnings` | passes |
| Tests | `cargo nextest run --workspace --no-tests=pass` | 7 passed (SHA-256 vectors, tier ids, module-path resolver, module table, TOML subset, tree hash) |
| Doctests | `cargo test --workspace --doc` | passes |
| Own checks | `cargo xtask check` | `modules: ok`, `names: ok`, `references: ok`, `size: ok` |
| cargo-deny | `cargo deny check bans licenses sources` | ok; advisories not run: the local cargo-deny is 0.18.3 and cannot parse the advisory database (0.22.3 needed) |
| gdtoolkit | `gdformat --check` and `gdlint` on our 7 `.gd` files | unchanged; no problems |
| Build | `cargo xtask locked build -- cargo xtask build` | `librheo.dylib` copied to `addons/rheo/bin/debug/` |
| Headless editor import, plugin enabled | `cargo xtask locked godot -- godot --headless --path . --import` | exit 0, no `ERROR`/`SCRIPT ERROR` lines; the editor layout loads; a second import leaves `project.godot` byte-identical |
| Main scene | `cargo xtask locked godot -- godot --headless --path . --quit-after 30` | exit 0, no errors |
| rheo_itest | `cargo build -p rheo_itest`, copy the dylib, `cargo xtask locked godot -- godot --headless --path . res://tests/itest/runner.tscn` | exit 0: `rig_runs_with_zero_modules passed`, `0 failures` |
| GdUnit4 | `cargo xtask locked godot -- godot --headless --path . -s res://addons/gdUnit4/bin/GdUnitCmdTool.gd -a res://tests/gdunit --ignoreHeadlessMode` | 5 test cases, 0 errors, 0 failures (`test_enable_and_disable`, `test_settings_start_at_defaults`, `test_classes_registered`, two physics stubs) |
| Always-on singleton (RQ-38) | `cargo xtask locked godot -- godot --headless --path . -s res://addons/gdUnit4/bin/GdUnitCmdTool.gd -a res://tests/gdunit --ignoreHeadlessMode` | `test_singleton_is_always_on` passes: `Rheo.version()` named bare in GDScript, `Engine.has_singleton(&"Rheo")` true; 6 of 6 cases |
| VERSION | `cargo xtask hash`, then `cargo xtask hash --check` | written (`0.1.0`, `3beadd6…`, tree `16afc416…`); `--check` matches, and fails after a one-byte edit to `addons/rheo/README.md` (edit then reverted) |
| Licence | `cmp LICENSE addons/rheo/LICENSE`, `cmp NOTICE addons/rheo/NOTICE` | identical; Apache-2.0 |
| references/ | `git check-ignore -v references/fluidninja`; `ls -a references`; `git ls-files references` | ignored by `.gitignore:2:/references/`; `.gdignore` present; 0 tracked files |
| Dev addons | `addons/gdUnit4/plugin.cfg` | `version="6.2.3"` (RQ-08); Debug Draw 3D 1.7.3 and `godot_mcp` pinned in `addons/README.md`; all three are outside `addons/rheo/`, so the release libraries (`--no-default-features`), the VERSION tree hash and the package never include them |

Planted violations, in an `rsync` copy under the scratchpad with its own `CARGO_TARGET_DIR` (the shared copy was never changed; the copy was deleted afterwards):

```
$ echo 'use crate::rig::RheoRig;' >> native/crates/rheo/src/gpu/device.rs
$ cargo xtask check modules
native/crates/rheo/src/gpu/device.rs:2: module `gpu` may not use `rig` (spec §2.1)
check modules: 1 problem(s)
xtask: failed: modules          (exit 1)

$ # appended to native/crates/rheo_sim/src/data.rs: pub fn planted(a: f32, b: f32) -> f32 { a + b }
$ cargo clippy -p rheo_sim -- -D warnings
error: floating-point arithmetic detected
  --> native/crates/rheo_sim/src/data.rs:14:5
note: the lint level is defined here
  --> native/crates/rheo_sim/src/lib.rs:12:5   clippy::float_arithmetic

$ # also appended: `a as i32`, `v[0]`, `Some(1).unwrap()`
error: casting `i64` to `i32` may truncate the value
error: using a potentially dangerous silent `as` conversion
error: indexing may panic
error: used `unwrap()` on an `Option` value
```

Not verified:
- CI workflows (`rust.yml`, `godot.yml` now on three OSes, `lint.yml` now running `cargo xtask check`) are files only: there is no remote yet.
- The failing path of the `references/` check was exercised by the user on 2026-12-03: with `references/probe.txt` force-added, `cargo xtask check references` printed `references/probe.txt: tracked, but references/ is never committed` and failed; after the probe was removed it passed again. `lint.yml` runs the same `cargo xtask check`; it has not run on CI yet (no remote).
- The project was opened by the headless editor, not in a windowed editor.
- cargo-deny advisories (tool version, see above).
- The macOS and Windows paths of `setup-godot` (the `_console.exe` name inside the Windows zip, `unzip` in Git Bash, `cygpath` for the settings folder) have not run anywhere.
- The provisional names tagged WT-001 (`Rheo`, the `rheo/` prefix, `rheo/quality/default_tier`, `rheo/data/folder`) were decided in interview 24 R2 (RQ-35, RQ-36, RQ-38). Moving them to `[frozen]` belongs to whoever marks this task done.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): module rule, core check, version file.
- 2026-12-03 — Edits after revision R4 of interview 23 (TQ-19 to TQ-21): the name Rheo, its own repository, Linux CI.
- 2026-12-03 — Edits after interview 24 (RQ-01, RQ-02, RQ-06, RQ-08, RQ-09, RQ-12, RQ-14, RQ-16, RQ-29, RQ-31).
- 2026-12-03 — Started by rheo-implementer (Claude Opus 5.5): audit of the scaffold from commit 3beadd6 against the layout and spec §2.
- 2026-12-03 — Built by rheo-implementer (Claude Opus 5.5). Most of the tree existed from the scaffold; this task filled in the behaviour:
  - `cargo xtask check` (modules, names, references, size; `check all` adds fmt, clippy, deny, gdtoolkit) and `cargo xtask hash [--check]`. The hash algorithm is documented in `xtask/src/hash.rs`. SHA-256 comes from `rheo_sim::hash::sha256` over `sha2` (allow-listed for `rheo_sim`); xtask gained a path dependency on `rheo_sim`, and `Cargo.lock` changed accordingly.
  - Globals and settings: `rheo::globals` registers `rheo_view_state` (a sampler2D, provisional; WT-078 and WT-035 fill and freeze it); `rheo::settings` registers `rheo/general/server_singleton`. `rheo_editor` cannot depend on `rheo`, so `rheo`'s entry hands over a registration function (`rheo_editor::plugin::install_project_hooks`). `enable` adds only what is missing and saves only in the editor; `disable` removes nothing. The first editor import added `[shader_globals] rheo_view_state` to `project.godot`; Godot's save also reordered sections and dropped the `; Dev only` comment above the `godot_mcp` autoload (the same note is in `addons/README.md`).
  - Module contract: `rheo::rig::module::RheoModule` (read state, time jump, tier) and `rheo::tier::Tier`. The runtime modules may not reference `rig` (spec §2.1), so their impls will live in `rig/`. `rheo_sim::core::state::RheoState` is an empty placeholder for WT-002.
  - Optional autoload: the `RheoServer` engine singleton, turned on by the setting; it needs no autoload scene.
  - Fixed `xtask build`: it now replaces the library file instead of writing into it. Writing in place made macOS kill the next Godot run with SIGKILL (Code Signature Invalid).
  - `.gitattributes`: `* text=auto eol=lf`, so the tree hash is the same on every OS. No tracked file had CRLF.
- 2026-12-03 — Reviewed by rheo-reviewer (Claude Opus 5.5): approve with changes. Review fixes by the orchestrator (Claude Opus 5.5), because the implementer hit a usage limit:
  - `xtask check modules`: `settings` and `globals` are rows of their own, allowed only to `rig`, `debug`, `authoring` and the root files, so `physics` and `gpu` can no longer reach `ProjectSettings` or `RenderingServer` through them. Path aliases (`crate as`, `self as`, `super as`) are reported below the crate root, and `extern crate` and `#[macro_use]` everywhere. `strip` blanks raw strings. The scanning helpers moved to `xtask/src/check/rust_text.rs` to stay under the 600-line cap; the layout lists the new file. Evidence [M1], in a scratch copy that was deleted afterwards: `use crate as c;` in `gpu.rs`, `crate::globals::register()` in `physics/apply.rs` and `extern crate self as rheo2;` in `lib.rs` each gave one violation, and `check modules` exited 1.
  - `xtask` uses `sha2` directly and no longer depends on `rheo_sim` (RQ-32). `hash.rs` documents that the hash covers the files on disk and that `commit` names the parent commit. The hash is unchanged (`16afc416…`).
  - `RheoServer` uninstall unregisters only a `RheoServer`; the `RheoRig.tier` export defaults to `medium`; `build.rs` explains the short window between removing and copying the library.
  - The `.gitattributes` rule and the missing `project.godot` comment were accepted by the user (RQ-33, RQ-34).
  - Rerun [M1]: fmt, both clippy builds, nextest 9 of 9, `cargo xtask check` ok, `hash --check` ok, build, headless import exit 0, rheo_itest 0 failures, GdUnit4 5 of 5.
  - Still open: the user is planning the full `rheo/` settings keys and the singleton design, so the names `RheoServer` and `rheo/general/server_singleton` stay provisional until that plan is decided.
- 2026-12-03 — Interview 24 R2 (RQ-35 to RQ-39), applied by the orchestrator (Claude Opus 5.5): `RheoServer` and `rheo/general/server_singleton` are replaced by the always-on `Rheo` singleton, registered at the scene stage; the settings are `rheo/quality/default_tier` and `rheo/data/folder` with editor hints; tiers are low to ultra; a new `RheoRig` takes its tier from the setting. Evidence [M1]: fmt, both clippy builds, nextest 10 of 10, `cargo xtask check` ok, build, headless import with no errors and no change to `project.godot`, rheo_itest 0 failures, GdUnit4 6 of 6 including `test_singleton_is_always_on`, which names `Rheo` bare in GDScript.
- 2026-12-03 — Done (orchestrator, Claude Opus 5.5). The `references/` Done-when item is ticked on the user's probe run. The WT-001 names are frozen: the class `Rheo`, the `rheo/` settings prefix with `rheo/quality/default_tier` and `rheo/data/folder`, and the three shader include paths; `cargo xtask check names` now reads them from `[frozen]`. The changes made after the review (the review fixes and interview 24 R2) were checked by the full local suite but had no second review.

---
id: WT-092
title: "The examples project: numbering, docs pages and test hooks"
status: done
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-079]
ideas: [TQI-035, AQI-506, AQI-512]
---

# WT-092 · The examples project: numbering, docs pages and test hooks

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001, WT-079 | TQI-035, AQI-506, AQI-512 |

## Goal

Give Rheo one place where every effect can be seen, copied and tested ([examples](../examples.md), TQ-22, TQ-25).

## Work

- [x] The `examples/` folder of the one root project (RQ-01), using the plugin from `addons/rheo/`, with `examples/main.tscn` a menu listing every example scene by family and id, with collapsible families, search, a physics engine dropdown, and back, previous, next and quick navigation in each example (RQ-63). Scenes are `examples/<family>/ex_nnn_<slug>.tscn` (for example `examples/100_sky/ex_101_day_in_one_minute.tscn`), RQ-11.
- [x] A scene template, `examples/_template/ex_template.tscn`: a fixed camera path, a fixed start time and seed, a title card with the id, and placeholder art only (primitives, CSG, the generated checker, RQ-09). `cargo xtask new-example` scaffolds a scene and its docs page (RQ-27).
- [x] Examples run on `GodotPhysics3D` and `Jolt Physics` with no game: the menu selects the engine (RQ-63). The demo adapter for Godot's bodies moved to WT-036 (TQ-29).
- [x] A docs page template, `docs/examples/_template.md`; each page is `docs/examples/EX-nnn.md`: what it shows, which nodes and settings, how to copy it (RQ-11).
- [x] Test hooks: the bench of WT-079 runs any example as an image test, and an example marked **cost** as a cost scene with its budget per tier.
- [x] A check that every id in the catalogue has a scene and a docs page once its building task is done, and that no id is reused.
- [x] A first example to prove the chain: EX-101 as a stub, until WT-004 builds it.

## Done when

- [x] The start scene lists every built example (RQ-63), and opening any example runs it with no errors.
- [x] One command runs every built example as an image test on the Mac, and on Linux CI through software Vulkan (TQ-21).
- [x] An example copied into an empty project with the plugin runs there unchanged.

## Evidence

Machine M1: MacBookPro17,1 (Apple M1), macOS 27.3.0, Godot 4.7.2.stable.official.ed1daf0bf, Rust 1.100.0. Commit `9dabb10 + uncommitted` (the shared working copy also held WT-077's and WT-081's uncommitted work). 2026-12-03.

| Machine | OS | GPU / driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|
| M1 | macOS 27.3.0 | Apple M1 (Apple7), Metal | 4.7.2-stable | `9dabb10 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --driver metal` | 3 of 3 pass: kernel max abs error 3.43e-7 (tol 1e-5); `img_smoke` and `img_ex_101` mean diff 0.000, 0% over 8 |
| M1 | macOS 27.3.0 | Apple M1, Vulkan (MoltenVK) | 4.7.2-stable | `9dabb10 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --driver vulkan` | 3 of 3 pass, same numbers |
| Docker linux/amd64 on the M1 | Ubuntu 24.04 | llvmpipe (LLVM 20.1.2), Vulkan (lavapipe) | 4.7.2-stable | `9dabb10 + uncommitted` | `cargo xtask locked gpu -- docker compose -f docker/compose.yaml run --rm linux-gpu-test` | 3 of 3 pass: kernel error 0; images 0.000, 0% over 8 |
| M1 | macOS 27.3.0 | Apple M1, MoltenVK | 4.7.2-stable | `9dabb10 + uncommitted` | `cargo xtask locked gpu -- cargo xtask bench --example EX-101 --tier low --frames 60 --warmup 20 --repeats 1` | cost hook resolves the example and tier; FAILs as intended, "no rheo:<group>:begin/end timestamps arrived" (EX-101 captures none) |
| GitHub Actions `ubuntu-latest`, `rheo-linux-gpu-test:4.7.2` image | Linux (container) | llvmpipe (LLVM 20.1.2), Vulkan (lavapipe) | 4.7.2-stable | `cecfb74` (includes `3f4c7cb`) | `gpu-lavapipe.yml` → `cargo xtask gpu-test --driver vulkan`, [run 47297082768](https://github.com/dgtlkitchen/rheo/actions/runs/47297082768), 2026-12-04 | 3 of 3 pass: `kernel_wave_step` max abs error 0 (tol 1e-5); `img_smoke` and `img_ex_101` mean diff 0.000 (max 0.5), 0.0000% over 8 (max 0.1000%). EX-101 is the only built example at that commit |
| Windows, Steam Deck, Intel Mac | — | D3D12, Vulkan, MoltenVK x86_64 | — | — | `cargo xtask gpu-test` | not run: no machine (TQ-05) |
| M1 | macOS 27.3.0 | Apple M1, windowed editor | 4.7.2-stable | `9dabb10 + uncommitted` | `godot --path <fresh project with addons/rheo, no .godot> --editor --quit-after 300` | exit 0, no crash, no errors. With `--quit-after 5` it crashes (signal 11), the upstream bug |

**Reference images.** The template changed, so `img_ex_101.{metal,moltenvk,lavapipe}.png` were re-blessed (user approved). The Metal and lavapipe captures were looked at. Blessing also rewrote `img_smoke.*`; all three stayed byte-identical.

**Headless** [M1]:

| Check | Result |
|---|---|
| `--headless --import` | exit 0, no `ERROR` or `SCRIPT ERROR`; `project.godot` unchanged, also while the Jolt override is set |
| `res://tests/itest/runner.tscn` (default engine) | 0 failures: the Rust tests of `rheo_itest` and 18 GDScript tests, among them the menu listing every scene, search, every example running 30 frames with no error, the engine override and the restart arguments |
| the same with `--physics-engine="Jolt Physics" --only=test_physics,test_examples` after selecting Jolt | 0 failures; without the argument it fails: "the physics engine is Jolt Physics, expected DEFAULT" |
| `main.tscn`, EX-101, the template, and `-- --example=…`, each `--quit-after` | exit 0, no errors |
| Planted tests in a scratch copy (failing check, runtime error, `push_error`, parse error) | the runner reports all 4 and exits 4 |

**Engine dropdown, end to end** [M1], scratch copy with a probe autoload: choosing "Jolt Physics" inside EX-101 restarted the project from another folder; the new process ran Jolt and reopened EX-101. This showed that Godot omits `--path` and `--headless` from its reported arguments; the picker adds both.

**Copy into an empty project** (Done when 3) [M1]: a new project holding only `addons/rheo/` (with the built library), `examples/100_sky/`, `examples/_template/` and `examples/shared/`, after the documented `extension_list.cfg` step: headless import and run exit 0 with no errors and no invalid-UID warnings; the three copied folders were byte-identical to the originals afterwards; a Metal capture of EX-101 there differs from the repository's reference by mean 0.0000, 0% over 8.

**Scaffold and catalogue check** [M1], scratch copy: `new-example EX-102` and `EX-105` wrote scene and page, `check examples` passed, and a second `new-example EX-102` was refused. `bench --example EX-105` refused an empty budget table. Planted faults (a duplicate row, a second scene, a wrong family, a wrong `example_id`, a bad file name, a missing page, an orphan reference image, a done task without a scene) gave 8 problems and exit 1.

**Native and own checks** [M1]: `cargo fmt --all --check`; clippy, default and `--no-default-features`; nextest 119 of 119; doctests; `cargo xtask check` (modules, names, references, size, crates, examples) ok; `cargo deny check bans licenses sources` ok (advisories not run: old local cargo-deny); gdformat 4.3.3 and gdlint clean; `actionlint` clean; `cargo xtask hash --check` matches.

**GdUnit4 removal** (RQ-60): addon (516 tracked files), `tests/gdunit/` and the plugin entry removed; its 14 cases live in `tests/itest/test_*.gd` (the two identical physics cases became one, run once per engine).

**After the review** (a `rheo-reviewer` pass, 11 findings, all addressed) [M1]. Base `22f89c6 + uncommitted`; the rows and checks above are from before these fixes.

| Fix | Evidence |
|---|---|
| The runner fails on a test script that does not compile, has no `test_` method or does not extend `rheo_test.gd`; on errors after an `await`, late deferred errors and errors outside a test; and on an `--only` name that matches nothing. Rust tests that expect errors are listed in `rheo_itest/src/runner.rs` | planted faults in a new scratch copy: exit 4; an unknown `--only` name fails |
| Engine selection: tests use a scratch override file; `GodotPhysics3D` counts as the default; the Jolt recipe takes both locks | default and Jolt headless runs 0 failures, no override file left behind; `--physics-engine=GodotPhysics3D` passes on the default |
| Navigation: keys by character or key code, input handled before the scene changes; new headless test of `]`, Page Up and Esc in a running example | passes on both engines |
| Menu reads titles from the scene text instead of loading every scene; the dropdown reverts if selecting fails; restart arguments drop `--scene` and scene files | headless tests; the end-to-end dropdown restart repeated and passed |
| Cost runs: `scene_total` is the time covered by any pass group, so nested groups count once, and only it is compared with the scene budget; a bad `--budget-ms` fails; `--tier` needs `--example` and refuses `--scene` | the GPU runner, invoked directly: cost run on WT-081's probe, `--budget-ms=5`, MoltenVK: `scene_total` 0.3125 ms (p95 0.6280), 0.06x of 5 ms; `--budget-ms=nonsense` fails; the four `bench` argument combinations behave as stated |
| README no longer says the headless crash was seen on Rheo's own CI; scaffold, camera comment and example discovery tidied | read; `cargo xtask check` ok at the time |

GPU image and kernel tests after the fixes: Metal, MoltenVK and Docker lavapipe 3 of 3 each (images 0.000), run before the last change, which touched `gpu/cost.rs` only. Then clippy (both variants), nextest 121 of 121, doctests 9, `cargo xtask check` (six checks), `cargo deny check bans licenses sources`, actionlint, gdformat, gdlint and the headless runs passed.

The final `--tier` guard (`xtask/src/main.rs`) was added on `e6e6ada + uncommitted`, while another session was editing `rheo_sim`: `xtask` clippy and its 23 tests pass and `hash --check` matches. The whole workspace did not build then (`rheo/src/core_api.rs:44`), `fmt --check` flagged `rheo_sim` files and `check size` flagged `rheo_sim/tests/container_roundtrip.rs`; none of those are this task's files.

**The committed tree on its own** [M1]: the staged files were exported from the index on `e6e6ada`, without other sessions' uncommitted work, and built in a separate target folder: fmt, clippy (both variants), nextest 86 of 86, doctests 9, `cargo xtask check` (six checks), `hash --check`, gdformat, gdlint, the debug library, a headless import with no errors, and the headless tests on the default engine and on Jolt with 0 failures. The GPU tests were not rerun on this tree.

**Not verified:**
- `release.yml`, changed by this task, has not run on GitHub. `godot.yml` ([run](https://github.com/dgtlkitchen/rheo/actions/runs/47297082904)), `lint.yml` ([run](https://github.com/dgtlkitchen/rheo/actions/runs/47297082835)) and `rust.yml` ([run](https://github.com/dgtlkitchen/rheo/actions/runs/47297082799)) passed on `cecfb74`.
- No **cost** example exists, so `bench --example` has not compared a tier budget from a docs page with real pass groups; the ratio itself was printed through WT-081's probe.
- The menu and navigation were seen in captures and driven by a headless test, not clicked or typed by hand in a window.
- The restart from the editor's Play button was not tried.
- Errors raised during engine shutdown are not collected by the test runner.
- The check cannot notice a removed example's number being reused (TQ-28).
- The first-import crash was reproduced and the documented step tested; the windowed editor's first open was tried only with an automatic quit, never by hand.

## Log

- 2026-12-03 — Written after revision R5 of interview 23 (TQ-22 to TQ-25).
- 2026-12-03 — Edits after interview 24 (RQ-01, RQ-09, RQ-11, RQ-27).
- 2026-12-03 — The user made EX-101 (`examples/100_sky/ex_101_day_in_one_minute.tscn`) the project's `run/main_scene` "for now" (WT-079 session: "We need to make the 101 example scene the default scene for this project for now."). This task switches it back to `examples/main.tscn` when the catalogue lists the examples.
- 2026-12-03 — Started by the WT-092 task session (Claude Sonnet 5.5). User Briefing approved with all defaults, except that GdUnit4 is removed by this session before WT-092's own work (interview 24 R6, RQ-60 to RQ-64; interview 23 R8, TQ-28, TQ-29).
- 2026-12-03 — Built by the WT-092 task session (Claude Sonnet 5.5). GdUnit4 removed first (RQ-60). Then: the examples menu and navigation (RQ-63), the physics engine dropdown, the template and the EX-101 stub, `cargo xtask new-example`, `cargo xtask check examples`, image tests for every example scene, `bench --example --tier`, `run/main_scene` back to `examples/main.tscn`, the frozen names and `cloud_q16` (RQ-62), the layout rule (RQ-61) and the first-import note (RQ-64). Status: in_review.
- 2026-12-03 — Review run at the user's request; all 11 findings fixed (see "After the review"). `native/crates/rheo_itest/src/runner.rs` (shared with WT-077) now also holds this task's hunk. Status stays in_review; Done when 2 waits for CI.
- 2026-12-03 — Committed by the WT-092 task session at the user's request (RQ-65). In shared files only this task's hunks went in; in `rheo_itest/src/runner.rs` the `data_load` tests and their two `EXPECT_ERRORS` names stay with WT-077's uncommitted work.
- 2026-12-04 — CI passed on `cecfb74`; the lavapipe log shows `img_ex_101` ran and passed on Linux. Done when 2 ticked. Status: done.

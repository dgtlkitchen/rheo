---
id: WT-090
title: "Native workspace: gdext build, determinism lints and CI on three platforms"
status: done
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

- [x] The Cargo workspace of [repository_layout.md](../repository_layout.md): `godot =0.5.6` with `api-4-7`, edition 2024, toolchain 1.100.0 pinned in `rust-toolchain.toml` (RQ-04, RQ-14). `addons/rheo/rheo.gdextension` names `librheo` per platform, `compatibility_minimum` 4.7.
- [x] Release profile: opt-level 3, fat LTO, codegen-units 1, `panic = "unwind"`, line tables; `target-cpu=x86-64-v3` on x86_64 in `.cargo/config.toml` (RQ-17).
- [x] Determinism lints in `rheo_sim`: `float_arithmetic`, the `cast_*` lints, `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` denied; `clippy.toml` disallows `f32`/`f64` maths and transcendentals (RQ-16). No strict-float compiler flags are needed: Rust never contracts a multiply-add by itself.
- [x] cargo-deny with the crate allow-list (RQ-07, RQ-20, RQ-21).
- [x] cargo-nextest with `.config/nextest.toml` (default and ci profiles, JUnit), doctests, a first proptest and insta test in `rheo_sim` (RQ-15).
- [x] `rheo_itest` loaded by `tests/itest/runner.tscn` in headless Godot (RQ-28).
- [x] CI on Windows x64, macOS universal and Linux x64, debug and release: fmt, clippy, deny, nextest, `cargo xtask check`, and a headless Godot run that loads the library.
- [x] A release job (`cargo xtask package`) that attaches the libraries for the three platforms with `LICENSE` (Apache-2.0) and `NOTICE` (RQ-02). The game vendors these (RQ-05).
- [x] Frozen class names in `frozen_names.toml`: `RheoPhysics`, `RheoEnvEvents`.

## Done when

- [x] The library loads in a headless Godot run on all three CI platforms, and a trivial `RheoPhysics` node is created from GDScript.
- [x] A planted `f32` multiplication in `rheo_sim` and a planted `use godot::` in `rheo_sim` each fail CI.

## Notes

- The game no longer builds this library; it vendors the release libraries (RQ-05, WP-1032).

## Evidence

Machine: MacBook (Apple M1, macOS 27.3), Godot 4.7.2.stable.official.ed1daf0bf, Rust 1.100.0, cargo-nextest 0.9.152, cargo-deny 0.22.3, base commit `17a321a` plus uncommitted changes of this and sibling tasks. 2026-12-03.

| Check | Command | Result |
|---|---|---|
| Universal build, debug and release | `cargo xtask locked build -- cargo xtask build [--release] --universal`; `lipo -archs` | `x86_64 arm64` both times (the release file was removed afterwards) |
| Release profile, both slices | `cargo build -p rheo --release --no-default-features --locked --target <triple>` | 3,458,960 bytes arm64, 3,546,648 bytes x86_64, 7,014,288 bytes joined; profile in `Cargo.toml`, `target-cpu=x86-64-v3` in `.cargo/config.toml` |
| Release library loads | the joined release library in a scratch project whose `.gdextension` points both keys at it, run by the editor binary as `arch -arm64` and `arch -x86_64` (Rosetta; loading and creating one node, no vector-heavy code) | both: `RheoPhysics` created from GDScript, no `RheoEditorPlugin`, exit 0 |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings`; `-p rheo --no-default-features` | passes |
| Tests | `cargo nextest run --workspace --no-tests=pass`; `cargo test --workspace --doc` | 21 passed; 1 doctest passed |
| cargo-deny | `cargo deny check` | advisories, bans, licenses, sources ok |
| Own checks | `cargo xtask check`; `cargo xtask hash --check` | modules, names, references, size, crates ok; VERSION matches |
| rheo_itest | `res://tests/itest/runner.tscn` under `locked godot` | 0 failures |
| GdUnit4 | `-a res://tests/gdunit` under `locked godot` | 6 of 6, with `test_rheo_physics_can_be_created` |

Planted violations, in copies under the scratchpad with their own target folder:

| Planted | Caught by |
|---|---|
| `a * b` on `f32` in `rheo_sim::data` | clippy: `float_arithmetic` and 3 disallowed-type errors |
| `1.5_f32.mul_add(2.0, 1.0)` | clippy passes it; `cargo xtask check modules`: "no floats in `rheo_sim` (found `5_f32`)" |
| `use godot::prelude::Node;` in `rheo_sim` | clippy: `E0433` |
| `godot.workspace = true` in `rheo_sim` | `cargo deny check bans`: `error[banned]` |
| `rand = "0.9"` in `rheo_sim` | `cargo xtask check crates` |

Not verified: no CI run (no remote yet); nothing built or loaded on Windows or Linux; a CPU without AVX2.

### Package and release leg (RQ-41, RQ-42), 2026-12-03, same machine

| Check | Command | Result |
|---|---|---|
| Release libraries, macOS | `cargo xtask package` | `release/librheo.dylib` built, universal, 7,014,288 bytes. The universal editor-enabled build **did not finish**: the disk filled up |
| Editor-enabled library, stand-in | `CARGO_PROFILE_RELEASE_LTO=thin cargo build -p rheo --release --target-dir <scratch>` | arm64 only, thin LTO |
| Missing libraries refused | `cargo xtask package --from <folder>` with only some files | fails and names them |
| Zip | `--from` a folder with the two Mac libraries and stand-in files for Windows and Linux, twice | 79 files, 2,987,094 bytes, identical SHA-256 both runs; `SHA256SUMS` 78 of 78 OK; `LICENSE` and `NOTICE` equal the root ones; an independent recomputation of the tree hash equals the packed `VERSION` |
| Packaged addon loads | unpacked into a minimal project; second `--import`, then a script | `bin/debug`: `RheoPhysics` created, `RheoEditorPlugin` present; the release library in its place: `RheoPhysics` created, no `RheoEditorPlugin`; the import registered `rheo_view_state` |
| Release leg of `release.yml` | clean copy of the checkout, release library in `bin/debug/` | `rheo_itest` 0 failures; GdUnit4 physics case 1 of 1 |
| Clean checkout import | copy without `.godot/`, `--import` | exit 0, no errors |
| Final suite | fmt, both clippy runs, nextest (ci profile), doctests, `cargo deny check`, `cargo xtask check`, `hash --check`, `actionlint` | all pass; 23 tests |

Observed, not fixed: the **first** headless `--import` of a minimal new project holding one GDExtension crashes Godot 4.7.2 (signal 11) on this Mac, with Rheo's packaged and development libraries and with `rheo_itest` alone; the second import passes, a project without an extension passes, and so does a project with `.godot/extension_list.cfg` written first. This repository's own clean checkout did not crash.

Not run: no remote, so no CI on any platform; Windows and Linux libraries never built.

### Review fixes, 2026-12-03, same machine

Evidence for Work 4 (RQ-43). `xtask check crates` now reads the direct dependencies Cargo resolved (`cargo tree --depth 1`, all features, targets and kinds). It no longer requires `workspace = true` in a member manifest. Planted in a scratch copy of the tree, lock updated:

| Planted | `cargo xtask check crates` |
|---|---|
| nothing | ok |
| `[workspace.dependencies.rand]`, used by `rheo_sim` | `rand` is not in the allow-list |
| `smallvec = { package = "rand", ... }` | `rand` is not in the allow-list |
| a dev-dependency table with a comment after its header | `rand` is not in the allow-list |
| a path dependency into `references/` | `evil` ... is not one of Rheo's crates in its folder |

| Check | Result |
|---|---|
| `Duration::from_millis(ms).as_secs_f64()` with `mul_add` and `log2` planted in `rheo_sim` | `check modules`: found `as_secs_f64` |
| `xtask package --from` with a modified or an untracked file in `addons/rheo/` | refused, naming the files |
| `xtask package --from` in a committed scratch copy | zip written; `target/.gdignore` present |
| `cargo xtask build`, then `--import`, on the shared tree | `target/.gdignore` written; exit 0 |
| Shared tree (with sibling tasks' work): fmt, both clippy runs, nextest, `xtask check`, `cargo deny check`, `hash --check`, `actionlint` | pass; 75 tests |
| This task alone on `17a321a` in a scratch folder: the same, and doctests | pass; 21 tests |

### CI, 2026-12-03, GitHub Actions, `dgtlkitchen/rheo` at `64dfc2e` (WT-090 is `f70663b`)

All debug profile. Godot 4.7.2.stable.official.ed1daf0bf. The tree also holds WT-079 and WT-002.

| Workflow | Runner | Run | Result |
|---|---|---|---|
| `rust` (push) | `ubuntu-latest` | https://github.com/dgtlkitchen/rheo/actions/runs/47165304873 | success; nextest 77 of 77 |
| `godot` (push) | `ubuntu-latest` | https://github.com/dgtlkitchen/rheo/actions/runs/47165304982 | success: import, `rheo_itest` 0 failures, GdUnit4 14 cases 0 failures, with `test_rheo_physics_can_be_created` |
| `lint` (push) | `ubuntu-latest` | https://github.com/dgtlkitchen/rheo/actions/runs/47165304973 | success |
| `gpu-lavapipe` (push, WT-079's) | `ubuntu-latest` | https://github.com/dgtlkitchen/rheo/actions/runs/47165304899 | success |
| `windows` (manual) | `windows-latest` | https://github.com/dgtlkitchen/rheo/actions/runs/47165417944 | success: rust job (nextest 77 of 77, `xtask check`) and headless Godot (`rheo_itest` 0 failures, GdUnit4 14 cases 0 failures) |
| `macos` (manual), attempt 1 | `macos-latest` | https://github.com/dgtlkitchen/rheo/actions/runs/47165424777 | rust job success; the Godot job never started: "The job was not acquired by Runner of type hosted even after multiple attempts" |
| `macos`, attempt 2 (failed job rerun) | `macos-26-arm64` | same run | success: universal build with `lipo -verify_arch arm64 x86_64`, import, `rheo_itest` 0 failures, GdUnit4 14 cases 0 failures; nextest 77 of 77. The x86_64 slice was built, not loaded |

Not run in CI: `release.yml` (release-profile tests, release libraries, `xtask package` with real Windows and Linux libraries, the draft release), so Work 7's release leg and Work 8 stay unticked. The planted violations of the second Done-when have run only locally.

### CI Rust cache (commit 7cae5fb, Linux runners `ubuntu-26.04`)

| Workflow | Run | First attempt (no entry) | Second attempt | Cache entry |
|---|---|---|---|---|
| `rust` | https://github.com/dgtlkitchen/rheo/actions/runs/47176502160 | job 328 s: clippy 100 s, nextest 176 s | `exact hit`: job 53 s, nextest 11 s, save skipped | 527 MB |
| `godot` | https://github.com/dgtlkitchen/rheo/actions/runs/47176502179 | job 185 s: build librheo 142 s | `exact hit`: job 60 s, build librheo 7 s, save skipped | 259 MB |
| `gpu-lavapipe` | https://github.com/dgtlkitchen/rheo/actions/runs/47176502134 | job 357 s: tests step 211 s | `exact hit`: job 83 s, tests step 38 s, save skipped | 259 MB |

All six attempts succeeded. All Actions caches of the repository together: 1930 MB. Not measured: macOS and Windows with a cache.

### Release run (commit aafdb16, `release.yml`, tag `v0.1.0`)

A pipeline test only. The draft release and the library artifacts of both release runs were removed afterwards at the user's request (see Log), so the draft link below no longer resolves.

https://github.com/dgtlkitchen/rheo/actions/runs/47178695813: success on all jobs. This supersedes "Not run in CI: `release.yml`" above.

| Job | Time | Release-profile nextest | Editor-enabled library, headless Godot | Release library, headless Godot |
|---|---|---|---|---|
| `libraries (ubuntu-22.04)` | 627 s | 77 of 77 | `rheo_itest` 0 failures, GdUnit4 14 cases 0 failures | `rheo_itest` 0 failures, GdUnit4 physics 1 case 0 failures |
| `libraries (windows-latest)` | 1075 s | 77 of 77 | same | same |
| `libraries (macos-latest)` | 1994 s | 77 of 77 | same | same |
| `package` | 45 s | | `rheo-0.1.0.zip`, 79 files, from the three platforms' libraries | |

Draft release https://github.com/dgtlkitchen/rheo/releases/tag/untagged-0fa6f83e34904f931e4d, target aafdb16, assets: `rheo-0.1.0.zip` (22583563 bytes, SHA-256 `27c786d0f5cda26a6529a70f1fdae6192c37ad9de83e7a7ea039135abd99751c`), `rheo-0.1.0.zip.sha256`, `SHA256SUMS`. `LICENSE` and `NOTICE` are tracked in `addons/rheo/`, and `package` packs every tracked file there. The assets were not downloaded, so the zip's contents were not opened. The Windows log has no `PeekNamedPipe` line. Also green on aafdb16: `rust`, `godot`, `lint`, `gpu-lavapipe`. The debug-profile Windows and macOS workflows last ran at 64dfc2e.

### Planted violations in CI (branch `ci/wt090-planted-violations` from 9dabb10, since deleted)

The user approved a temporary branch; the orchestrator pushed it from a scratch clone, cancelled its other runs and deleted it. No PR, nothing merged. This supersedes "have run only locally" above.

| Plant in `rheo_sim/src/lib.rs` | Commit | `rust` run | Result |
|---|---|---|---|
| `pub fn planted(x: f32) -> f32 { x * 2.0 }` | 31bb4db | https://github.com/dgtlkitchen/rheo/actions/runs/47186765918 | clippy step fails: `disallowed type f32` (twice) and `floating-point arithmetic detected` |
| `use godot::prelude::*;` (without the float) | 2e8d3f2 | https://github.com/dgtlkitchen/rheo/actions/runs/47186932611 | clippy step fails: `error[E0433]: cannot find module or crate godot` (`rheo_sim` has no `godot` dependency) |

## Log

- 2026-12-03 — Written after interview 23, revision R2 (TQ-13).
- 2026-12-03 — Rewritten after interview 24 for Rust (RQ-03 to RQ-05, RQ-14 to RQ-17).
- 2026-12-03 — Started by the task session (Claude Sonnet 5.5) after the User Briefing. The user's corrections: the release zip also carries editor-enabled libraries in `bin/debug/`; the crate allow-list is enforced by cargo-deny and a new `xtask check`; Windows and macOS CI are separate manual workflows; fat LTO and release-profile tests are a manual step before a release; the repository `dgtlkitchen/rheo` is created and pushed once the task is verified.
- 2026-12-03 — Claude Sonnet 5.5: float type ban in `clippy.toml` and a float check in `xtask check modules`; `godot` wrappers in `deny.toml`; new `xtask check crates`; `xtask build --universal`; first proptest, insta and doctest. Waiting: CI workflows, `xtask package` and the layout rows (hot files, asked of the orchestrator; zip crate and GdUnit4 answers from the user).
- 2026-12-03 — Interview 24 R3, logged by the orchestrator: RQ-41 (the zip holds release libraries and editor-enabled ones in `bin/debug/`; VERSION covers `bin/release/` only, the SHA-256 list both), RQ-42 (automated CI is Linux only; Windows and macOS manual; fat LTO and release-profile tests a manual pre-release step), RQ-43 (cargo-deny wrappers plus `xtask check crates`; cargo-deny 0.22.3, nextest 0.9.152; each bump or trim goes to the user). The Evidence rows for the crate checks and tool versions are RQ-43's.
- 2026-12-03 — Claude Sonnet 5.5, in a hot-file window: `rust.yml`, `godot.yml`, `lint.yml`, `release.yml` rewritten, `windows.yml` and `macos.yml` new (RQ-42); `xtask package` (RQ-41), not yet verified; layout rows; `rheo-verify`; `addons/rheo/README.md` and VERSION. Not yet confirmed by the user: manual-only release trigger, system `zip`.
- 2026-12-03 — Claude Sonnet 5.5: package verified as in Evidence; in review. Work items 7 and 8 and both Done-when items stay unticked until CI has run (no remote). The disk filled during the editor-enabled build; this session deleted its own build folders.
- 2026-12-03 — Claude Sonnet 5.5: fixed a defect of this task's `xtask package`. Its staged copy under `target/package/` was inside the project, Godot listed that second `rheo.gdextension`, and every run on the shared tree aborted at gdext init. `package` now writes `target/package/.gdignore`. Verified with a staged copy present: `--import` exit 0, the extension list unchanged; then `rheo_itest` 0 failures, GdUnit4 6 of 6, xtask tests 11 of 11.
- 2026-12-03 — Interview 24 R3 round 2, logged by the orchestrator: RQ-44 (`release.yml` is `workflow_dispatch` only; the package uses the system `zip`) and RQ-45 (`dgtlkitchen/rheo` is public; the orchestrator creates it and pushes once this task is verified). Both match what is built.
- 2026-12-03 — The user approved the Actions bumps (RQ-43): `checkout@v7`, `setup-python@v7`, `upload-artifact@v7`, `download-artifact@v8` stay. Asked: "Keep the newer GitHub Actions versions I used in the new workflows?" Answer: "Keep them". Not yet run in CI.
- 2026-12-03 — Claude Sonnet 5.5: review fixes asked by the orchestrator (1, 3, 6, 7). Work 4 was unticked and is ticked again on the evidence above: the crate check was rebuilt on `cargo tree` with tests for the four evasions; the float check also flags names ending in `_f32` or `_f64` (unsuffixed float literals are not flagged); `package` refuses a dirty `addons/rheo/`; `xtask build` and `package` write `target/.gdignore`; removed `rheo_sim/tests/snapshots/.gitkeep`. Unchanged until the user answers: the place of `SHA256SUMS`, and whether debug exports carry the editor library.
- 2026-12-03 — The user's answers, logged by the orchestrator in interview 24: RQ-46 (the four Actions bumps), RQ-47 (the package writes `addons/rheo/SHA256SUMS`, outside the tree hash like VERSION), RQ-48 (a debug export may carry the editor-enabled library; no change).
- 2026-12-03 — Claude Sonnet 5.5: RQ-47 built; this supersedes the zip-root list in the Evidence above. Evidence, same machine: in a committed scratch copy, `xtask package --from` with stand-in libraries wrote a zip whose only top folder is `addons/`; two runs identical; `shasum -a 256 -c addons/rheo/SHA256SUMS` 78 of 78 OK (79 files with the list, which does not list itself); `xtask hash --check` over the unpacked addon matches VERSION. Shared tree: fmt, both clippy runs, nextest 75 of 75, doctests, `xtask check`, `cargo deny check`, `actionlint` pass. VERSION rewritten for the changed `addons/rheo/README.md` (tree `4cef9ba9...`). No `SHA256SUMS` exists in the repository tree.
- 2026-12-03 — Claude Sonnet 5.5: after the orchestrator's push, started `windows.yml` and `macos.yml`; all runs pass (one macOS job rerun for runner capacity). Ticked the first Done-when. Stays `in_review`: Work 7 (release leg), Work 8 and the second Done-when are not proven in CI.
- 2026-12-03 — Claude Sonnet 5.5: on the user's request, Rust caching in CI, in a window granted by the orchestrator: new `actions/rust-cache` (restore and save, `actions/cache@v4`); `rust.yml`, `godot.yml` and `gpu-lavapipe.yml` cache downloads and debug builds, `release.yml` downloads only. Also fixed: on macOS `rheo_itest` was built without `--target` and compiled gdext a third time (453 s of the 1326 s job in run 47165424777; 805 s was the two-slice `librheo`; on Linux the itest step took 1.9 s). actionlint and `xtask check` pass; `docker compose config` shows the lavapipe volume override. Not yet run in CI: no cache save or hit and no macOS timing is proven.
- 2026-12-03 — Claude Sonnet 5.5: release run 47174461381 (`v0.1.0`, b9c001b) failed on Windows in the headless import of the editor-enabled library: the `godot_mcp` dev addon starts a Node sidecar in the editor, and Godot on Windows printed `ERROR:` lines (`PeekNamedPipe`, `sidecar.gd`) when it polled the pipes, which the step's log check rejects. Linux passed. The log does not say why the sidecar's pipes broke. The `windows` run 47165417944 had the same addon on and no such line, so it is intermittent and can hit that workflow too. Fix, not yet run in CI: `setup-godot` removes the addon's plugin and autoload from the checkout's `project.godot`; `godot.yml` compares with that copy after the import. `override.cfg` was tried first and the editor ignored it. Local, scratch project, M1, Godot 4.7.2: sidecar start reached once without the edit, not at all with it, `project.godot` unchanged by the import; actionlint passes.
- 2026-12-03 — Claude Sonnet 5.5: release run 47178695813 on aafdb16 passed and created the draft release `v0.1.0`; Work 7 and 8 ticked. Stays `in_review`: the second Done-when (planted violations fail CI) has run only locally.
- 2026-12-03 — Claude Sonnet 5.5: checked the logs of both planted-violation runs and that only `main` is left on the remote. Ticked the second Done-when and set `done`, as the orchestrator asked.
- 2026-12-03 — Claude Sonnet 5.5: the user asked to retire and remove the 0.1.0 release: it only tested the pipeline and nothing is release worthy yet. Deleted the draft release `v0.1.0` with its three assets and the five `rheo-libs-*` artifacts of runs 47174461381 and 47178695813. No git tag had been created. Kept: `release.yml`, the run logs and the workspace version `0.1.0`.

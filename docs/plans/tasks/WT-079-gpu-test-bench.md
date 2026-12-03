---
id: WT-079
title: "GPU test bench and the evidence protocol"
status: done
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001]
ideas: [TQI-018, TQI-020, TQI-034]
---

# WT-079 · GPU test bench and the evidence protocol

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001 | TQI-018, TQI-020, TQI-034 |

## Goal

Make GPU checks repeatable on the one machine we have, and make their results reviewable (technical spec §12, TQ-03, TQ-05).

## Work

- [x] **A bench runner, `cargo xtask gpu-test` and `cargo xtask bench` (RQ-27).** It starts Godot with a window (not `--headless`, which has no rendering device, spec E13), runs one test scene or kernel test, and writes a JSON result to a scratch folder outside the repository:
  - machine, OS, GPU, driver;
  - Godot version and plugin commit;
  - the command;
  - the numbers.
- [x] **Kernel tests:** run one kernel on a local device, read the result back, and compare it with a CPU reference in Rust within a stated tolerance.
- [x] **Image tests:** a fixed scene at a fixed time, captured and compared with a stored image within a tolerance. The stored images live in `tests/gpu/reference/` through Git LFS (RQ-09, RQ-28); kernel and image tests in `tests/gpu/kernels/` and `tests/gpu/images/`.
- [x] **Cost runs:**
  - timestamps from the main device over a fixed number of frames, after a warm-up;
  - p50 and p95 per pass group, written in the format of the cost table of WT-007;
  - the M1 figures stored as relative numbers, never as Deck numbers.
- [x] **The evidence protocol** in the plugin's docs:
  - how a task records a GPU result: a table row with machine, driver, commit and numbers;
  - a back end with no machine is recorded as "not run: no machine (TQ-05)".
- [x] **Linux CI on software Vulkan (TQ-21).**
  - First a spike: Godot 4.7.2 on Linux with Mesa's lavapipe driver under a virtual display (for example `xvfb-run`), `--rendering-driver vulkan`. Does the rendering device run a compute kernel and read it back? Write the answer down [unverified].
  - If it does: a CI job on Linux runs every kernel and image test there, with tolerances for a software rasteriser. It checks correctness, never speed.
  - A container run on the Mac reproduces the job locally.
  - If it does not: say so, mark Linux kernel tests "not run", and bring it back to the user.
- [x] **Driver selection:** run the same test on Metal and, when a machine exists, on Vulkan and D3D12, with `--rendering-driver`. Intel Macs (MoltenVK) are listed as best effort (TQ-07).

## Done when

- [x] One command runs every kernel and image test on the Mac and prints a pass or fail per test.
- [x] Breaking a kernel on purpose makes its test fail.
- [x] The Linux CI job runs the kernel and image tests on lavapipe and passes, or the spike's written answer says why it cannot (TQ-21).
- [x] A cost run of a test scene repeated three times varies by less than 10% at p50, or the variance is written down.

## Evidence

Machine M1: MacBookPro17,1 (Apple M1), macOS 27.3.0, Godot 4.7.2.stable.official.ed1daf0bf, Rust 1.100.0. Commit `17a321a + uncommitted` (this task's working-copy changes). 2026-12-03. Reports are in `$TMPDIR/rheo-gpu/` (outside the repository). The protocol is in [docs/gpu_tests.md](../../gpu_tests.md).

| Machine | OS | GPU / driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|
| M1 | macOS 27.3.0 | Apple M1 (Apple7), Metal 4.0 | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test` | 3 of 3 pass: `kernel_wave_step` max abs error 3.43e-7 (tol 1e-5); `img_smoke` and `img_ex_101` mean diff 0.000 (tol 0.5), 0% over 8 (tol 0.1%) |
| M1 | macOS 27.3.0 | Apple M1, Vulkan 1.2.334 (MoltenVK) | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --driver vulkan` | 3 of 3 pass: kernel 3.43e-7; both images 0.000. The MoltenVK smoke image is byte-identical to Metal's |
| Docker linux/amd64 on the M1 (Rosetta) | Ubuntu 24.04 | llvmpipe (LLVM 20.1.2), Vulkan 1.4.318 (lavapipe) | 4.7.2-stable | `17a321a + uncommitted` | `docker compose -f docker/compose.yaml run --rm linux-gpu-test` | 3 of 3 pass: kernel max abs error 0 (tol 1e-5); both images 0.000 (tol 1.5), 0% over 8 (tol 1%) |
| M1 | macOS 27.3.0 | Apple M1, Vulkan 1.2.334 (MoltenVK) | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask bench --driver vulkan` (60 warm-up + 300 frames, 3 repeats) | `wave_x1`: p50 0.1305 / 0.1374 / 0.1365 ms, spread 5.2%, p95 0.2361 ms. `wave_x8`: p50 0.3755 / 0.3778 / 0.3842 ms, spread 2.3%, p95 0.7266 ms. Relative M1 figures, not Deck figures |
| M1 | macOS 27.3.0 | Apple M1, Metal 4.0 | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask bench` | FAIL by design: "the metal driver reports every GPU timestamp as 0". Metal cannot produce cost numbers in Godot 4.7.2 (finding below) |
| Windows | — | D3D12, Vulkan | — | — | `cargo xtask gpu-test --driver d3d12` | not run: no machine (TQ-05) |
| Steam Deck | SteamOS | RADV Vulkan | — | — | — | not run: no machine (TQ-05) |
| Intel Mac | macOS x86_64 | MoltenVK | — | — | — | not run: no machine (TQ-05; best effort, TQ-07) |
| M1 (rerun after the review fixes and WT-090's library fix) | macOS 27.3.0 | Apple M1 (Apple7), Metal 4.0 | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --driver metal` | 3 of 3 pass, same numbers as above (images now run with `--fixed-fps 60`) |
| M1 (rerun) | macOS 27.3.0 | Apple M1, Vulkan 1.2.334 (MoltenVK) | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --driver vulkan` | 3 of 3 pass, same numbers as above |
| Docker linux/amd64 (rerun) | Ubuntu 24.04 | llvmpipe, Vulkan 1.4.318 (lavapipe) | 4.7.2-stable | `17a321a + uncommitted` | `docker compose -f docker/compose.yaml run --rm linux-gpu-test` (entry point now `locked gpu`) | 3 of 3 pass: kernel error 0; images 0.000 |
| M1 (rerun) | macOS 27.3.0 | Apple M1, Vulkan 1.2.334 (MoltenVK) | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask bench --driver vulkan` | `wave_x1`: p50 0.1278 / 0.1284 / 0.1290 ms, spread 0.9%, p95 0.2524 ms. `wave_x8`: p50 0.5470 / 0.5503 / 0.5478 ms, spread 0.6%, p95 0.8791 ms. 300 frames measured in each repeat. Relative M1 figures |
| M1 (rerun) | macOS 27.3.0 | Apple M1, Metal 4.0 | 4.7.2-stable | `17a321a + uncommitted` | `cargo xtask locked gpu -- cargo xtask bench` | FAIL by design: Metal reports every timestamp as 0 (root cause below) |
| GitHub Actions `ubuntu-latest` | Ubuntu 24.04 (Docker image `docker/linux.Dockerfile`) | llvmpipe (LLVM 20.1.2), Vulkan 1.4.318 (lavapipe) | 4.7.2-stable | `64dfc2e` | `gpu-lavapipe.yml`, run [47165304899](https://github.com/dgtlkitchen/rheo/actions/runs/47165304899) on push to main | success, 3 of 3 pass: kernel max abs error 0 (tol 1e-5); `img_smoke` and `img_ex_101` mean diff 0.000, 0% over 8, against the references made on the Mac's emulated lavapipe |
| Docker linux/amd64 on the M1 (after the tolerance change) | Ubuntu 24.04 | llvmpipe, Vulkan 1.4.318 (lavapipe) | 4.7.2-stable | `64dfc2e + uncommitted` | `docker compose -f docker/compose.yaml run --rm linux-gpu-test` | 3 of 3 pass with the lavapipe tolerance tightened to mean 0.5, 0.1%: kernel error 0; images 0.000 |

Cost-table rows (the WT-007 format), MoltenVK on the M1, bench kernel on a 512×512 grid:

| Pass group | Tier | p50 | p95 | Frames | Warm-up | Ratio to share |
|---|---|---|---|---|---|---|
| wave_x1 | bench kernel (512x512) | 0.1365 ms | 0.2361 ms | 300 | 60 | n/a until a §5.11 share applies |
| wave_x8 | bench kernel (512x512) | 0.3778 ms | 0.7266 ms | 300 | 60 | n/a until a §5.11 share applies |

8 steps at 512² take about 47 µs per step, in line with the 56 µs local-device figure of spec E1.

Breaking a kernel on purpose: in an `rsync` copy under the scratchpad with its own `CARGO_TARGET_DIR` (the shared copy was never changed; the copy was deleted afterwards):

```
$ # tests/gpu/kernels/wave_step.glsl, planted: the damping factor dropped
    next[i] = (2.0 * c - previous[i] + params.c2 * (sum - 4.0 * c)); // planted: damping dropped
$ cargo xtask locked gpu -- cargo xtask gpu-test --suite kernels
rheo_gpu: FAIL kernels/kernel_wave_step: 16 steps on 64x64, max abs error 3.623498e-1, tolerance 1e-5
xtask: 1 GPU test(s) failed            (exit 1)
```

Breaking an image on purpose, in a scratch copy that was deleted afterwards: the box in `img_smoke.tscn` moved by 0.2 m, and `img_smoke.metal.png` replaced by the lavapipe one. Run with Metal, `--suite=images`:
- `img_smoke` FAILs: mean diff 0.906 (tol 0.5), 1.0174% of pixels over 8 (tol 0.1%). The capture was written as `img_smoke.metal.actual.png` next to the report.
- `img_ex_101` still PASSes.

All JSON reports (MoltenVK kernels+images, MoltenVK cost, Linux) parse with `jq`.

Lavapipe spike (TQ-21), answered [M1, Docker]:
- **The answer is yes.** Godot 4.7.2 on Linux under Xvfb, with `--rendering-driver vulkan` on Mesa lavapipe, creates a local rendering device, runs a compute kernel, and reads the result back. The result equals the CPU reference exactly.
- **How the first try failed:** the ICD file name was wrong (`lvp_icd.x86_64.json`; Ubuntu 24.04 names it `lvp_icd.json`). Godot then fell back to OpenGL 3 without saying so in its exit code. The runner now fails a run whose driver differs from the one asked for (`--expect-driver`).

Findings:
- **Metal timestamps read 0** [M1]. On Godot 4.7.2's Metal driver, every `capture_timestamp` GPU time reads 0. On the same M1, MoltenVK reports real times.
  - **Root cause, read at the source:** in Godot 4.7.2-stable, `drivers/metal/rendering_device_driver_metal.cpp` (lines 2342–2355), `command_timestamp_write` is empty and `timestamp_query_pool_get_results` fills the results with zeros ("Metal doesn't support timestamp queries"). The engine does not implement timestamps on Metal at all; no setting or capture point changes that.
  - **The hardware can do it** [M1, Swift probe]: the M1 offers a `timestamp` counter set, sampled only at stage boundaries (not at draw, dispatch or blit boundaries).
  - **Upstream** [read on GitHub, not run]: Godot `master` adds Metal GPU timestamps through stage-boundary counter sampling (PR #121392, merged 2026-08-31, milestone 4.8; fixed by PR #125196, merged 2026-11-11, milestone 4.8). PR #103014, an open PR that only warns, says viewport GPU time "always returns 0.0" on Metal.
  - **Ways forward, for the user to choose:**
    - MoltenVK as a second benchmark on the same M1 (works today);
    - Xcode's Metal System Trace for one-off Metal numbers;
    - Godot 4.8, once released, for native Metal timestamps.
  - Cost runs on the Mac use `--driver vulkan` for now. The runner detects the zeros and fails with that message.
  - Godot's own viewport timer agrees, probed in a scratch scene: `viewport_get_measured_render_time_gpu` reads 0.000 ms on Metal and 0.35 to 0.54 ms on MoltenVK. So Godot 4.7.2's Metal driver has no GPU timing at all, not only `capture_timestamp`.
  - This contradicts what spec E11 and §12 assume for Metal. It is for the user to decide (revision, or an engine fact).
- **Covered windows stall cost runs** [M1]. Captures made in `_process` while the window was covered overflowed Godot's 256-entry timestamp list.
  - The runner now records from `RenderingServer.frame_pre_draw`, so only in drawn frames, and the window stays on top (`--always-on-top`).
- **Metal and MoltenVK give the same images** [M1]. Both references are kept anyway, one file per test and back end (the user's decision).

Checks run:
- `cargo fmt --all --check` passes.
- Clippy passes, both the default build and the `--no-default-features` build.
- nextest: 23 of 23 pass, including new unit tests for the wave reference, JSON escaping, the image comparison and the percentiles.
- Doctests pass.
- `cargo xtask check`: modules, names, references, size and crates are all ok.
- gdformat and gdlint report no problems in `tests/gpu/runner.gd`.
- The headless import exits 0 with no errors, and `project.godot` is unchanged.
- `rheo_itest`: 0 failures.
- GdUnit4: 6 of 6 pass.

Not verified:
- **No D3D12, Windows Vulkan, Deck or Intel Mac runs** (TQ-05, TQ-07).
- **The lavapipe image tolerance is settled from the first CI difference.** CI's lavapipe matched the Mac-made lavapipe references exactly (0.000, 0%), so lavapipe now uses the same tolerance as the hardware back ends: mean 0.5, 0.1% of pixels. The old 1% limit would have missed the planted 1.0174% break.
- **`bench --scene` [unverified]:** it has run only with a scene that captures no timestamps, where it failed as intended. No scene with real pass groups has been measured; WT-081 is the first.
- **Reference images are not committed.** The six PNGs in `tests/gpu/reference/` (`img_smoke` and `img_ex_101` × metal, moltenvk, lavapipe) go through LFS, which `.gitattributes` already sets up. The user commits them.

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Edits after revision R4 of interview 23 (TQ-19 to TQ-21): the name Rheo, its own repository, Linux CI.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-09, RQ-27, RQ-28).
- 2026-12-03 — Started by the WT-079 task session (Claude Opus 5.5). Briefing approved by the user with changes: the Linux image is our own `docker/linux.Dockerfile` with a `docker/compose.yaml` (linux/amd64); reference images are one file per test per back end, overwritten in place; the cost table columns are pass group, tier, p50, p95, frames, warm-up, ratio to the §5.11 share; results go to `$TMPDIR/rheo-gpu/`; EX-101 becomes the main scene (orchestrator edits `project.godot` and the layout).
- 2026-12-03 — Built by the WT-079 task session (Claude Opus 5.5).
  - `cargo xtask gpu-test` and `cargo xtask bench` (`xtask/src/gpu_test.rs`, `bench.rs`, `godot.rs`; `locked::acquire` so gpu-test takes the `godot` lock inside `gpu`).
  - The runner is `tests/gpu/runner.tscn` and the `RheoGpuBench` node in `rheo_itest` (`src/gpu.rs`, `gpu/kernels.rs`, `images.rs`, `cost.rs`, `report.rs`).
  - Test kernel `tests/gpu/kernels/wave_step.glsl`; image scene `tests/gpu/images/img_smoke.tscn` plus EX-101; references in `tests/gpu/reference/` (with `.gdignore`).
  - Docker image `docker/linux.Dockerfile` and `docker/compose.yaml`; the protocol in `docs/gpu_tests.md`.
  - `bench --scene` measures any scene's `rheo:<group>` timestamps, for WT-081.
  - The Linux CI item and its Done-when stay open until `gpu-lavapipe.yml` runs on a remote. Metal timestamps are 0 in Godot 4.7.2: a decision for the user.
- 2026-12-03 — Review fixes (orchestrator review, approve with changes), by the WT-079 task session (Claude Opus 5.5):
  - Cost rows: the Frames column and `frames_measured` give the smallest per-repeat sample count, and a group fails below `--frames`. Saturating frame arithmetic. A note that `Rc<RefCell>` relies on the "Safe" thread model.
  - Image runs get `--fixed-fps 60`; cost runs never do.
  - `--bless` results print `BLESSED` and carry `"blessed": true`, not a pass.
  - A failed `save_png` is reported in the detail. An LFS pointer reference suggests `git lfs pull`.
  - The exit code is clamped to 1..=255.
  - Lock order is enforced: `locked::run` exports `RHEO_HELD_LOCKS`; `acquire` refuses a lock its caller holds; `gpu-test` and `bench` require `gpu`. The Docker entry point now runs `cargo xtask locked gpu -- cargo xtask gpu-test`.
  - `bench --scene` and the lavapipe tolerance are marked [unverified].
  - The kernel comment names `wave_steps_reference`, and `groups()` documents its coupling to `RHEO_GROUP_SIZE`.
  - The `examples/100_sky/ex_101_day_in_one_minute.tscn` re-save (uids, `unique_id`) is not from this task: it was already in the working copy at the briefing, before any WT-079 Godot run.
- 2026-12-03 — Decided by the user: on the M1, cost runs use MoltenVK (`--driver vulkan`) while Godot's Metal driver reports no GPU timing. `cargo xtask bench` now defaults to `--driver vulkan` on macOS. The orchestrator logs the revision against spec E11 and §12.
- 2026-12-03 — Revised by the user: MoltenVK is one benchmark beside Metal, not its replacement; first find out why Metal reports 0. The `bench` default on macOS is back to the host driver (Metal).
- 2026-12-03 — Metal investigation: Godot 4.7.2's Metal driver stubs timestamps out (source read; upstream fix in 4.8); the M1 supports stage-boundary counter sampling. Mac suites rerun after WT-090 restored a loadable `librheo`: Metal and MoltenVK 3 of 3, MoltenVK cost spread 0.9% and 0.6%, Metal cost fails by design. Lavapipe rerun 3 of 3.
- 2026-12-03 — Decided by the user: MoltenVK for M1 cost numbers, then Metal with Godot 4.8. `cargo xtask bench` defaults to `--driver vulkan` on macOS temporarily, until the 4.8 upgrade; `--driver metal` still runs Metal. The orchestrator logged it as TQ-26 (interview 23 R6) and updated AGENTS.md, spec E11, E23 and §12.

- 2026-12-03 — Committed by the orchestrator as c8a1632 and pushed to https://github.com/dgtlkitchen/rheo (main at 64dfc2e). The first CI run of `gpu-lavapipe.yml` ([47165304899](https://github.com/dgtlkitchen/rheo/actions/runs/47165304899)) succeeded, 3 of 3 pass with zero difference. The lavapipe image tolerance is set from it: the same as hardware, mean 0.5 and 0.1% (`rheo_itest/src/gpu/images.rs`). Local lavapipe rerun: 3 of 3. The Linux CI Work item and Done-when are ticked. Done (WT-079 task session, Claude Opus 5.5). Still open by design: `bench --scene` [unverified] until WT-081 measures a real scene; D3D12, Windows Vulkan, the Deck and Intel Macs: not run, no machine (TQ-05, TQ-07).

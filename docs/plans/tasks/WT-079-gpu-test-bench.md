---
id: WT-079
title: "GPU test bench and the evidence protocol"
status: todo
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

- [ ] **A bench runner, `cargo xtask gpu-test` and `cargo xtask bench` (RQ-27).** It starts Godot with a window (not `--headless`, which has no rendering device, spec E13), runs one test scene or kernel test, and writes a JSON result to a scratch folder outside the repository:
  - machine, OS, GPU, driver;
  - Godot version and plugin commit;
  - the command;
  - the numbers.
- [ ] **Kernel tests:** run one kernel on a local device, read the result back, and compare it with a CPU reference in Rust within a stated tolerance.
- [ ] **Image tests:** a fixed scene at a fixed time, captured and compared with a stored image within a tolerance. The stored images live in `tests/gpu/reference/` through Git LFS (RQ-09, RQ-28); kernel and image tests in `tests/gpu/kernels/` and `tests/gpu/images/`.
- [ ] **Cost runs:**
  - timestamps from the main device over a fixed number of frames, after a warm-up;
  - p50 and p95 per pass group, written in the format of the cost table of WT-007;
  - the M1 figures stored as relative numbers, never as Deck numbers.
- [ ] **The evidence protocol** in the plugin's docs:
  - how a task records a GPU result: a table row with machine, driver, commit and numbers;
  - a back end with no machine is recorded as "not run: no machine (TQ-05)".
- [ ] **Linux CI on software Vulkan (TQ-21).**
  - First a spike: Godot 4.7.2 on Linux with Mesa's lavapipe driver under a virtual display (for example `xvfb-run`), `--rendering-driver vulkan`. Does the rendering device run a compute kernel and read it back? Write the answer down [unverified].
  - If it does: a CI job on Linux runs every kernel and image test there, with tolerances for a software rasteriser. It checks correctness, never speed.
  - A container run on the Mac reproduces the job locally.
  - If it does not: say so, mark Linux kernel tests "not run", and bring it back to the user.
- [ ] **Driver selection:** run the same test on Metal and, when a machine exists, on Vulkan and D3D12, with `--rendering-driver`. Intel Macs (MoltenVK) are listed as best effort (TQ-07).

## Done when

- [ ] One command runs every kernel and image test on the Mac and prints a pass or fail per test.
- [ ] Breaking a kernel on purpose makes its test fail.
- [ ] The Linux CI job runs the kernel and image tests on lavapipe and passes, or the spike's written answer says why it cannot (TQ-21).
- [ ] A cost run of a test scene repeated three times varies by less than 10% at p50, or the variance is written down.

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Edits after revision R4 of interview 23 (TQ-19 to TQ-21): the name Rheo, its own repository, Linux CI.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-09, RQ-27, RQ-28).

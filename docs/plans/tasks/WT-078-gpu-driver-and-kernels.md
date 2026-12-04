---
id: WT-078
title: "GPU frame driver, kernel library, format probe and view slots"
status: done
stage: water
where: godot-rheo
depends_on: [WT-031, WT-079]
ideas: [TQI-005, TQI-006, TQI-010, TQI-031, TQI-032]
---

# WT-078 · GPU frame driver, kernel library, format probe and view slots

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | godot-rheo | WT-031, WT-079 | TQI-005, TQI-006, TQI-010, TQI-031, TQI-032 |

## Goal

Build the one way any Rheo module runs compute on the GPU, and the kernels they share (technical spec §5.1 to §5.3, §5.9).

## Work

- [x] **The frame driver** (`gpu/`):
  - it connects to `RenderingServer.frame_pre_draw` and records each module's passes in the order of spec §5.2;
  - it runs them through `RenderingServer.call_on_render_thread`;
  - nothing else in the plugin touches the main device;
  - it must work under the "Safe" and the "Separate" thread models. *(Both run; "Separate" needed gdext's `experimental-threads`, RQ-81.)*
- [x] **Find out and write down** whether work queued in `frame_pre_draw` is drawn in the same frame (spec §15.3). Then fix how the interpolation of spec §5.7 uses it. *(It is, under both thread models: spec E26, §5.1, §5.7, §15.3.)*
- [x] **Resources:**
  - ping-pong pairs, plus published textures with stable RIDs that materials keep; *(While an array exists, the wrapper object that materials and its global hold stays the same: its RID changes when view slot 1 is taken or given back, and on a tier change in place. `driver_tier_change` checks the object.)*
  - the previous state for interpolation; *(Two layers per slot in every published array.)*
  - `Texture2DRD` and `Texture2DArrayRD` wrappers;
  - frees in a fixed order on shutdown and on a tier change.
- [x] **Pipelines are built at load.** Check whether the export shader baker covers `RDShaderFile` compute shaders, and write the answer down. *(It does not: spec E29.)*
- [x] **The kernel library**, all on 8×8 groups with less than 16 KB shared memory: *(No kernel uses shared memory.)*
  - copy with an integer offset; *(`shift`)*
  - gather splat; *(`inject`, and folded into `ripples`, `advect` and `maccormack`)*
  - semi-Lagrangian and clamped MacCormack advection; *(`advect` for the velocity and for scalars, `maccormack` for the velocity)*
  - divergence;
  - red-black over-relaxed pressure with a warm start, with wall cells from the obstacle bits (spec §5.3.1); *(`pressure_rb` with the cell mask of `mask`)*
  - the separable filter pressure step with a leak, warm-started, if WT-031 adopted it on any tier (TQ-16); filters are our own fit, never taken from another product; *(Built and tested as the last fallback of Low, FQ-18; no tier uses it.)*
  - a restrict and prolong pair for half-resolution pressure, if WT-031 adopted it (TQ-18); *(Not built: WT-031 did not adopt half-resolution pressure, TQ-31.)*
  - projection;
  - damped wave step; *(`ripples`)*
  - virtual-pipe shallow water with clamps; *(`flood_flux`, `flood_depth`)*
  - thin-film spreading; *(`film`)*
  - fade;
  - indirect dispatch over an atlas tile table. *(A mode of `gpu/dispatch.rs`: every kernel reads the tile table, and a window is a table with one tile.)*
- [x] **The format probe:**
  - at start-up, check every format of spec §5.3 with `texture_is_format_supported_for_usage` and `sampler_is_format_supported_for_filter`;
  - swap a missing half format for its 32-bit twin;
  - turn off a module whose 32-bit format is missing, and log it.
- [x] **View slots** (spec §5.9):
  - array globals with one layer per slot; *(Two layers per slot: the current and the previous state, so no copy is needed for the blend. Spec §5.9 says so now.)*
  - an `RGBA32F` view-state texture with one row per slot;
  - the `instance uniform int rheo_view_slot` convention;
  - two slots, the second made only while it is used.
- [x] **Timestamps:** one `capture_timestamp` pair per pass group, read one frame late into the budget view (WT-047). *(One pair per module, as WT-031 found; `RheoGpu.get_timestamps` is what the budget view will read.)*
- [x] **A local-device mode** of the same kernels for bakes and kernel tests (TQI-005). *(`RheoGpuLocal`.)*

## Done when

- [x] Every kernel has a kernel test on the Mac against a CPU reference with a stated tolerance, run through the bench of WT-079. *(Evidence rows 1, 3 and 5; breaking each kernel fails its test, row 7.)*
- [x] The pressure kernels also pass a divergence bound: after one step for the relaxation, after k still steps for the filter step. A wall-cell test shows no flow through a closed face. *("The pressure bounds" below.)*
- [x] A test scene draws two views at once (play and a clip-export viewport) with two windows in different places, and each view shows its own field. *(`driver_two_views`, rows 1 to 5.)*
- [x] Forcing a format to "unsupported" in the probe swaps it or turns the module off, as in spec §13. *(`driver_format_swap`, `driver_format_module_off`.)*
- [x] A frame with no field step records no compute work. A frame with a step records the passes in the order of spec §5.2 (a debug list). *(`driver_idle_frame`, `driver_pass_order`, `driver_shift_pass`, `driver_step_cap`.)*

## Notes

- Results on native Vulkan and D3D12 are marked "not run: no machine (TQ-05)". MoltenVK and lavapipe did run.
- **The stand-in field** (`gpu/stand_in.rs`) is the module that records passes until WT-035 exists: one small window per view slot, built from the real kernels. It is in the default (debug) library only, behind the cargo feature `stand_in`, never in a release library, and it is off until `RheoGpu.stand_in_start`. WT-035 replaces it and removes the run-time globals `rheo_stand_in_ripples` and `rheo_stand_in_dye`.
- **`RheoGpu`** is an engine singleton that owns the driver and has the debug calls; **`RheoGpuLocal`** is the kernel library on a local device. Both names are provisional in `frozen_names.toml`.

## Result

Run on 2026-12-04 on one machine: MacBookPro17,1 (Apple M1), macOS 27.3.0, Godot 4.7.2-stable (official), Rust 1.100.0, at `0533dd4 + uncommitted` (this task's working-copy changes; sibling sessions had uncommitted work in `sky/`, `physics/` and `rheo_sim`).

### What was built

- **`native/crates/rheo/src/gpu/`**:
  - the frame driver: `driver.rs` with `driver/passes.rs` (the pass groups and the debug list), `api.rs` (`RheoGpu`);
  - devices and resources: `device.rs`, `resource.rs` (`OwnedRid`), `texture.rs`, `buffer.rs`, `memory.rs`;
  - the kernel library: `pipeline.rs`, `kernels.rs` with `kernels/params.rs`, `kernels/filter_fit.rs` and `kernels/cache.rs`, `dispatch.rs` (the tile table), `walls.rs` (the walls and their cell mask), `local.rs` (`RheoGpuLocal`);
  - `probe.rs`, `view_slots.rs`, `timestamps.rs`;
  - the stand-in: `stand_in.rs`, `stand_in/strokes.rs`, `stand_in_api.rs`.
- **14 kernels in 36 pipeline versions** under `addons/rheo/shaders/compute/`: `shift`, `inject`, `ripples`, `advect`, `maccormack`, `divergence`, `pressure_rb`, `pressure_filter`, `project`, `flood_flux`, `flood_depth`, `film`, `fade`, `mask`, with the includes `common`, `layout`, `forces` and `segments`. A kernel that writes a half-float layer has a twin for the 32-bit format.
- **`view_slot.gdshaderinc`**: the reader side of the view slots.
- **Tests** in `rheo_itest`: a CPU reference per kernel that mirrors it term by term (`gpu/kernels/`), and the driver suite (`gpu/driver.rs`, `tests/gpu/driver/`).
- **`xtask`**: `gpu-test` got `--render-thread` and the suite `driver`; `check` got a seventh check, `kernels`, with `check stamp-kernels`. The stamp is one comment line, also in the seven stub kernels of later tasks (`vorticity`, `scalars`, `floaters`, `binning`, `publish`, `cloud_raymarch`, `cloud_accumulate`) and in WT-004's `sky_fog.glsl` (that session was told).

### Answers

1. **Is work queued in `frame_pre_draw` drawn in the same frame? Yes**, under "Safe" and "Separate", on Metal and MoltenVK, and under "Safe" on lavapipe: in 60 of 60 frames the frame read back shows the serial that a compute pass stamped in that frame's `frame_pre_draw` (`driver_same_frame`; work drawn a frame late would read 1). `frame_pre_draw` is emitted on the main thread under both models. So readers blend with the fraction of the frame being drawn, and no frame of lag is added (spec E26, §5.1, §5.7).
2. **Does the export shader baker cover `RDShaderFile` compute shaders? No.** A pack exported with the baker on holds the same 80 baked entries with and without a compute kernel in the project, all of them the engine's own shaders (spec E29). All 36 pipelines are built at load: 31 to 58 ms on Metal, 15 to 86 ms through MoltenVK, 110 to 203 ms on lavapipe (wall clock, for the log only).
3. **"Separate" needs gdext's `experimental-threads`** (RQ-81, the user's decision): without it gdext panics on any engine call from the render thread.
4. **A stored half float is truncated, not rounded**, on every back end that ran (spec E27). The kernel tests measure it and their references round the same way.
5. **Two engine quirks under "Separate"** with `Texture2DRD` are worked around in `gpu::texture` (spec E28).
6. **An edit to a `.glslinc` alone leaves every kernel on its old SPIR-V** (WT-031 found it). Each kernel now carries a hash of its includes, and `cargo xtask check kernels` fails when one is out of date.

### Design points that differ from the task's wording

- **View slots have two layers per slot** (current and previous state), and a blend column per publish group (field, clouds, gas), because groups step at different rates (spec §5.9).
- **One kernel reads the walls.** `mask.glsl` packs them into a cell mask; every other kernel reads the mask, and `gpu::walls::Walls` makes it again whenever the walls or the tiles change (spec §5.3).
- **Inject is folded into each layer's own pass**, after the layer's step, and the scalars' fade into the same pass (spec §5.2 row 3). A separate `inject` kernel stays.
- **One pair of timestamps per module**, not per pass group (TQ-31).
- **A tier change** replaces a module in one step (`RheoGpu::replace_module`): a published array registered again with another size is made again, and its wrapper stays the same object, so a material that holds it keeps working (`driver_tier_change` checks the object's identity, from 64² to 96²). A module that is removed altogether (`remove_module`) takes its arrays with it; readers then get 0 through `rheo_view_sample`.

### The pressure bounds (spec §5.3.1)

A 64² Low window (0.25 m cells, 30 Hz) with a steady jet that starts at 5.4 m/s from rest; a step is advect (with the jet), divergence, pressure, projection. The velocity is stored in half floats, as every tier stores it. Divergence is the root mean square over the solved cells, in m/s per cell; a share is against the same flow with no pressure step. Identical on Metal and MoltenVK; lavapipe agrees to two digits.

| Check | Measured | Bound |
|---|---|---|
| Red-black, 8 iterations: left after one cold step | 33.3 % | 45 % |
| Red-black: left after 60 steps | 0.22 % (3.0e-4) | 0.6 % (8.0e-4) |
| The same with a 32-bit velocity | 2.9e-4 | — |
| Filter step, radius 5: left after k = 60 steady steps | 0.95 % (1.3e-3) | 3 % (4.0e-3) |
| No pressure, after 60 steps | 0.137 | — |

WT-031 measured 39 % after one cold step and 0.27 % settled in its own scene, and the filter step 3.5 times red-black; here it is 4.3 times.

**The wall-cell test.** A kerb one cell thick crosses the window but for a gap of 12 cells away from the jet's axis; 120 steps.

| Check | Measured | Bound |
|---|---|---|
| Fastest flow through any face of a wall cell, red-black | exactly 0 | 0 |
| The same with the filter step | exactly 0 | 0 |
| Dye in a wall cell | exactly 0 | 0 |
| Divergence with the kerb in place, red-black | 1.1e-4 | 5.0e-4 |
| The flow reaches the kerb, goes through the gap, and is behind the kerb | 2.6, 0.21 and 0.13 m/s | above 0.2, 0.05 and 0.02 m/s |

### The performance pass (the user, 2026-12-04: "another performance optimisation pass")

| Change | Effect |
|---|---|
| A pass is prepared once (`Prepared`, `PassCache`) and its debug-list entry is plain data; push constants are borrowed; the report is not cloned for a status read; timestamps are read only while someone asks; view-state texels go with the frame's job | The CPU time to record a frame fell from 0.53 ms for 113 entries to 0.15 to 0.27 ms for 90 entries [M1, wall clock on the render thread, in the driver suite, debug build] |
| Each of ripples, velocity and scalars gathers its disturbers in its own pass, and the scalars' fade is in the same pass | A Low step of the stand-in is 21 kernel passes, not 25 |
| Every kernel reads one texel of the cell mask, not the walls of up to five cells; a red or black half sweep visits only its own cells | A pressure sweep makes 7 texture reads per updated cell, not 11, on half the invocations; `ripples`, `film` and `flood_flux` read 4 texels fewer per cell. Not measured on native Metal: it has no GPU timing (E23) |
| The carried component on its own face is one fetch, not a four-texel blend; the scalars' centre velocity takes 3 fetches, not 8; both faces' disturbers are gathered in one loop | 6 fetches fewer per cell in `advect` and `maccormack`, 5 fewer in the scalar `advect`. The values are bit-identical |
| A frame with more steps publishes only its last two | 2 texture copies fewer per extra step |

Cost through MoltenVK, `cargo xtask bench --scene res://tests/gpu/driver/stand_in_bench.tscn` (300 frames after 60, 3 repeats, vsync off), the stand-in's window with ripples, velocity, red-black 8 and dye, 21 kernel passes per step:

| Grid, steps per frame | p50 per frame | p95 | Per step | Spread of the repeats |
|---|---|---|---|---|
| 256², 4 | 3.17 ms | 3.44 ms | 0.79 ms | 0.9 % |
| 256², 1 | 1.00 ms | 1.19 ms | 1.00 ms | 3.1 % |
| 64², 4 | 2.90 ms | 3.18 ms | 0.73 ms | 0.6 % |

- These are relative M1 figures through MoltenVK, never Deck figures (TQ-05, TQ-26). They were taken with no other session's build or GPU run going; a first set, taken while a Docker build ran, read 3.44, 0.98 and 2.88 ms with a spread of up to 12.7 % and is not used.
- A frame with one step carries the frame's fixed part (three buffer uploads, the timestamp pair): about 0.2 ms.
- WT-031 measured 1.06 ms for its Low window step of 27 passes. The grid hardly matters here either (0.73 against 0.79 ms): through MoltenVK the number of passes sets the cost. No Done-when item depends on these figures.

### Evidence

| # | Machine | OS | GPU / driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|---|
| 1 | MacBookPro17,1 (M1) | macOS 27.3.0 | Apple M1 (Apple7), Metal 4.0 | 4.7.2-stable | `0533dd4 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --suite kernels,driver` | 32 of 32 pass. Kernels (19): copies exact; 32-bit layers within 1.4e-5 of the CPU reference (limits 1e-5 to 4e-5); half-float layers within 4.9e-4 (limits one half step at the layer's values, 4.9e-4 to 2.0e-3); 8-bit layers exact. Driver, "Safe": 13 of 13 |
| 2 | same | same | same | same | same | `... gpu-test --suite kernels,driver --render-thread separate` | 32 of 32 pass under "Separate" |
| 3 | same | same | Apple M1, Vulkan 1.2.334 (MoltenVK) | same | same | `... gpu-test --suite kernels,driver --driver vulkan` | 32 of 32 pass, the same numbers as Metal |
| 4 | same | same | same | same | same | `... gpu-test --suite kernels,driver --driver vulkan --render-thread separate` | 32 of 32 pass under "Separate" |
| 5 | Docker linux/amd64 on the M1 (Rosetta) | Ubuntu 24.04 | llvmpipe (LLVM 20.1.2), Vulkan 1.4.318 (lavapipe) | same | same | `docker compose -f docker/compose.yaml run --rm -e RUSTFLAGS="-C target-cpu=x86-64" -e CARGO_TARGET_DIR=/cache/target/baseline linux-gpu-test --suite kernels,driver` | 32 of 32 pass. Most kernel comparisons match the CPU reference to the last bit (error 0); the rest are within 5.7e-6 (1.2e-4 for a half-float version). Driver, "Safe": 13 of 13, same frame included. Built for plain x86-64, because WT-004 found that this emulation can compute wrong floats in the AVX2 build (RQ-17) |
| 6 | MacBookPro17,1 (M1) | macOS 27.3.0 | Apple M1, Metal 4.0 | same | same | `cargo xtask locked gpu -- cargo xtask gpu-test` | The default suites, 23 of 23: 19 kernel tests and 4 image tests |
| 7 | same | same | same | same | a scratch copy of the working copy with one planted bug in each of the 14 kernels and in `segments.glslinc` | `godot ... res://tests/gpu/runner.tscn -- --suite=kernels` under the `gpu` and `godot` locks | All 17 tests of the kernel library FAIL; only the bench's own wave test and the build check pass. The copy was deleted |
| 8 | same | same | Apple M1, Vulkan 1.2.334 (MoltenVK) | same | same | `RHEO_STAND_IN_BENCH="cells=256,steps=4,slots=1" cargo xtask locked gpu -- cargo xtask bench --driver vulkan --scene res://tests/gpu/driver/stand_in_bench.tscn`, and with `steps=1`, and with `cells=64` | The cost table above |
| 9 | same | same | Apple M1, Metal 4.0 | same | a scratch project | `godot --path <scratch> --rendering-driver metal --always-on-top --export-pack "macOS" <pack>` with `shader_baker/enabled` on, with and without a compute kernel | Both packs hold the same 80 `.godot/shader_cache/*ShaderRD/...metal.cache` entries; the kernel is exported as its imported resource only (E29) |
| — | Linux and Windows on native Vulkan, the Steam Deck (RADV) | — | — | — | — | — | not run: no machine (TQ-05) |
| — | Windows on D3D12 | — | — | — | — | — | not run: no machine (TQ-05) |
| — | Intel Mac (MoltenVK on x86_64) | — | — | — | — | — | not run: no machine (TQ-05, TQ-07) |

Checks: `cargo fmt --all --check`, clippy (workspace, and `rheo` without default features), nextest, doctests, `cargo xtask check` (seven checks), `cargo deny check`, gdformat and gdlint, headless import (exit 0, no error, every kernel re-imported), `rheo_itest` headless (0 failures): all pass. Not run: the Jolt physics pass of step 8 (no physics code changed), `cargo xtask ci`.

### Proposals (not done here)

1. **`cargo xtask gpu-test` default suites:** add `driver`, so the default run covers the frame driver. It opens a second window.
2. **`rheo::error`:** `gpu::GpuError` is a small type of its own because `error.rs` is still a stub; fold it into `RheoError` when that exists.
3. **Half floats are truncated on store (E27):** each store loses up to one step toward zero. The bounds above hold with half floats, and the divergence they add is small (3.0e-4 against 2.9e-4). Decide per layer whether the extra damping matters before a tier keeps a half format; WT-031 found no cost gain from half floats on the M1, only half the memory.
4. **Fewer pressure passes, if a Deck-class machine behaves like MoltenVK** (a fixed cost per pass): several red-black iterations per dispatch on blocks held in shared memory, or one pass per iteration that reads 13 texels. Both cost more per cell on a native back end, and the divergence bound must be measured again. Measure before choosing.
5. **Further kernel savings, each small:** the ripple step in the dye's pass (one pass fewer); `textureGather` for the one-channel blends; an 8-bit mask; per-tile segment ranges and per-tile parameters in the tile table's reserved fields; one tile table per tile size class in an atlas; one reused byte array for push constants.
6. **WT-035:** step single-pass layers directly in the published array's layers, so nothing is copied; add a hook to `RenderModule` if the field needs to hear about slot changes.
7. **WT-031's open proposals** (engine facts for spec §1, §5.5 lead, §5.8 footprint radius) are still open; this task applied its proposals 2, 5, 8 and 9 (TQ-31).
8. **`rheo::globals`:** the doc comment of `VIEW_STATE` could name the columns of `gpu::view_slots`.
9. **The debug list** does not show the view-state upload (`texture_update`), which is not a compute pass.
10. **The Docker image** builds with AVX2 by default, which this emulation can get wrong (WT-004's finding); the lavapipe command above overrides it.

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
- 2026-12-04 — Interview 22 revision R2 (FQ-18): the filter pressure step stays buildable as the last fallback of the Low field. WT-031's results (staggered grid, gain cap, one upload per frame, one timestamp pair per module, folded shift, kernels built on Metal and Vulkan) are in its task file.
- 2026-12-04 — Briefing approved by the user ("Approve as recommended"), task session on Claude Fable 5.2 (the briefing was written on Claude Opus 5.5). Agreed: the filter pressure step is built and tested but no tier turns it on (FQ-18); no restrict and prolong pair (half-resolution pressure is not adopted); the view-slot mechanism lives in `gpu/` with `view_slot.gdshaderinc` and a test-only client, `field/` stays for WT-035; the kernel tests call Rheo's real code through a `RheoGpuLocal` class; the filter is fitted on the CPU at load; the atlas indirect dispatch is a mode of `gpu/dispatch.rs`; the dye fade subtracts; three milestones (driver, kernels, view slots). WT-031's results enter the spec as interview 23 revision R10 (TQ-31). Status in_progress.
- 2026-12-04 — Found before the driver was written [M1, a scratch project, Metal and MoltenVK]: `frame_pre_draw` is emitted on the main thread; under "Separate", `call_on_render_thread` runs on a second thread, where gdext 0.5.6 panics on any engine call unless its `experimental-threads` feature is on. The user chose to enable the feature (interview 24 revision R10, RQ-81); `Cargo.toml` edited, the workspace still compiles. A first scratch run also showed that work queued in `frame_pre_draw` is drawn in the same frame under both thread models; the recorded check follows in the test scene.
- 2026-12-04 — Built (Claude Fable 5.2): the frame driver with `RheoGpu`, the kernel library with 14 kernels in 36 versions, the local-device mode `RheoGpuLocal`, the format probe, the view slots, timestamps and memory counters, the stand-in field, a CPU reference per kernel and the driver suite. Answers: work queued in `frame_pre_draw` is drawn in the same frame under both thread models (E26); the export shader baker does not cover compute kernels (E29); a stored half float is truncated (E27); two `Texture2DRD` quirks under "Separate" (E28). Spec: E26 to E29, §5.1, §5.2 row 3, §5.3, §5.6, §5.7, §5.9, §15.3. The downhill force got its own shift for the dye (`density_shift`), because the velocity may already be shifted when the force reads last step's dye. World time is column 2 of the view state, asked for by WT-004.
- 2026-12-04 — The user asked for "another performance optimisation pass since this is our absolute core mechanic": prepared passes and a plain-data pass list (the CPU cost per pass fell about sevenfold), the disturbers and the fade folded into each layer's own pass (21 kernel passes per Low step, not 25; spec §5.2 row 3), a cell mask and checkerboard dispatches for the pressure sweeps (spec §5.3, §5.6). All tests pass again on Metal, MoltenVK and lavapipe. Status in_review.
- 2026-12-04 — Reviewed twice, as the user asked ("reviewed by at least one Fable 5.2 high and Opus 5.5 extra high"): `rheo-reviewer` on Claude Fable 5.2 (high) and on Claude Opus 5.5 (extra high). Both: approve with changes, no blocker, no kernel defect; both reran the suites on Metal and MoltenVK under both thread models. Fixed after the reviews (Claude Fable 5.2):
  - view slots: a blend column per publish group, a live check in `rheo_view_sample`, arrays made again on a size change, textures freed only after the main thread says its wrappers have moved;
  - a tier-change path (`remove_module`, `RenderModule::retire`, `driver_tier_change`); a module whose `record` fails is turned off once;
  - one kernel reads the walls and every other reads the cell mask, with `gpu::walls::Walls` keeping the two in step;
  - an include stamp in every kernel with `cargo xtask check kernels`;
  - texture roles, so an input no longer asks for storage use; walls and ground are in the probe;
  - the filter's gain capped at 0.98 on a finer grid and checked positive; the stability note corrected;
  - the flood gain's formula corrected in the docs (`g·dt²/dx`);
  - tests: the bounds with a half-float velocity, a connected wall scene, the pressure path on a ragged two-tile atlas, `maccormack/half`, `fade/rg_half`, `shift/rgba_half`;
  - the stand-in is behind the feature `stand_in` and out of release libraries;
  - the remaining per-frame costs named by the reviews (see the performance table).
  Left as proposals 4, 5, 6 and 9.
- 2026-12-04 — Second verdicts: Claude Opus 5.5 (extra high): "satisfied (approve). Nothing left blocks done"; Claude Fable 5.2 (high): "satisfied with the code", with two things to settle, both settled: the timestamps decision has its own row in interview 23 (R10.2), and a tier change in place now keeps the wrapper object (`RheoGpu::replace_module`, one job on the render thread), which `driver_tier_change` checks. Also from the second pass: a group's column says whether the group has anything published, so readers of a removed module get 0; the timestamp countdown is one atomic step; publish-group columns are guarded. Reran: 32 of 32 on Metal and MoltenVK under both thread models. The user asked to mark the task done and commit once the reviewers were satisfied. Status done.
- 2026-12-04 — Committed on the user's request (RQ-65), by the task session, staging only this task's hunks. The evidence rows' `0533dd4 + uncommitted` is the tree of the commit that adds this line; sibling tasks' uncommitted work (WT-004, WT-084) was in the working copy during the runs and is not part of it.

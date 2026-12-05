# GPU tests and the evidence protocol

How Rheo checks its GPU code, and how a task records a GPU result (WT-079; technical spec §12; TQ-03, TQ-05, TQ-07, TQ-21, TQ-30).

Headless Godot has no rendering device (spec E13). Kernel tests, image tests and cost runs therefore need a window and a GPU: the Apple Silicon Mac (TQ-03), or Linux on Mesa's lavapipe software Vulkan for correctness only (TQ-21).

## Commands

Always run them under the `gpu` lock. `gpu-test` and `bench` take the `godot` lock themselves, so the lock order is always `gpu`, then `godot`. Both rules are enforced:
- `cargo xtask locked` names the locks it holds in `RHEO_HELD_LOCKS` for the command it starts;
- `gpu-test` and `bench` refuse to run unless `gpu` is held;
- `acquire` refuses a lock its caller already holds, instead of waiting for itself (for example `locked godot -- ... locked godot`).

```sh
cargo xtask locked build -- cargo xtask build                          # librheo must be built first
cargo xtask locked gpu -- cargo xtask gpu-test                         # kernels and images, host driver
cargo xtask locked gpu -- cargo xtask gpu-test --driver vulkan         # the same on MoltenVK (macOS)
cargo xtask locked gpu -- cargo xtask gpu-test --bless                 # rewrite this back end's references
cargo xtask locked gpu -- cargo xtask gpu-test --suite driver          # the frame driver, "Safe" thread model
cargo xtask locked gpu -- cargo xtask gpu-test --suite driver --render-thread separate   # the same, "Separate"
cargo xtask locked gpu -- cargo xtask bench --driver vulkan            # cost run: 60 warm-up + 300 frames, 3 repeats
docker compose -f docker/compose.yaml run --rm linux-gpu-test          # Linux, lavapipe, under Xvfb
```

What `gpu-test` does:

1. It checks that `debug_draw_3d/settings/telemetry_state = 2` is set in the editor settings. It only reads the file. No window opens without the opt-out.
2. It builds `rheo_itest`, and checks that `librheo` is built.
3. Under the `godot` lock, it copies the `rheo_itest` library to `tests/itest/bin/`, imports the project headless (so new kernels are imported), and starts `tests/gpu/runner.tscn` with a 640×360 window that stays on top. An image run also gets `--fixed-fps 60`, so each frame advances the scene by exactly 1/60 s; a cost run never does.
4. The runner fails at once if Godot runs another driver than the one asked for (a silent fallback, such as Vulkan to OpenGL 3).

The runner prints one `PASS`, `FAIL` or `BLESSED` line per test. `BLESSED` means `--bless` wrote the reference instead of comparing; it is not a pass. The runner exits with the failure count, clamped to 255. It writes a JSON report to `$TMPDIR/rheo-gpu/<unix time>-<suites>.json`, or to the path given with `--out`. The report is outside the repository.

`--driver` is `metal`, `vulkan` or `d3d12`. The default is the host's: Metal on macOS, D3D12 on Windows, Vulkan on Linux. The back end name in reports and reference files is one of these:

- `metal`;
- `moltenvk`: Vulkan on macOS;
- `vulkan`;
- `lavapipe`: Mesa's software Vulkan;
- `d3d12`.

## The suites

| Suite | What it checks | Where |
|---|---|---|
| `kernels` | One kernel runs on a local device, is read back, and is compared with a CPU reference in Rust within a stated tolerance | Kernels in `tests/gpu/kernels/` (test-only) or `addons/rheo/shaders/compute/`; tests in `native/crates/rheo_itest/src/gpu/kernels.rs` |
| `driver` | Rheo's frame driver on the main device, through the `RheoGpu` singleton and the stand-in field (in the default library only, feature `stand_in`): start and format probe, no work in a frame without a step, the pass order of spec §5.2, the four-step cap, work drawn in the frame that queued it, two views in two windows, a tier change, and the format fallbacks of spec §13. Not in the default suites; opens a second window | `rheo_itest/src/gpu/driver.rs`, `tests/gpu/driver/` |
| `images` | A fixed scene renders into a 320×180 `SubViewport` for 12 frames and is compared with `tests/gpu/reference/<test>.<backend>.png` | `tests/gpu/images/img_smoke.tscn` and every example scene, found in `examples/` and named `img_ex_<nnn>` (`rheo_itest/src/gpu/images.rs`) |
| `cost` (`bench`) | Main-device timestamps per pass group; p50 and p95 over a fixed number of frames after a warm-up; repeated | `rheo_itest/src/gpu/cost.rs` |

### Kernel tests

- A kernel test names its tolerance in code, and the tolerance is printed in the result.
- The bench's own kernel, `tests/gpu/kernels/wave_step.glsl` (16 damped wave steps on 64×64), uses 1e-5 absolute. Breaking it on purpose fails the test (WT-079 evidence).
- Rheo's kernel library (WT-078) is tested through the `RheoGpuLocal` class, because `rheo_itest` never links `rheo`. So a test runs Rheo's own pipeline, tile-table and dispatch code on a local device:
  1. `kernels/harness.rs` makes a `RheoGpuLocal` and checks that every kernel built;
  2. a test uploads grids, runs passes by kernel name with named parameters, and reads a texture back; `Local::walls` uploads the walls and makes the cell mask that every kernel but `mask` binds;
  3. `kernels/reference.rs` and `reference_flow.rs` hold a CPU reference per kernel that mirrors it term by term, in `f32`, on the grid rules of `kernels/grid.rs` (the mirror of `include/layout.glslinc`);
  4. the result lists each comparison with its error and its limit.
- **Tolerances** (`kernels.rs`): `FLOAT_TOLERANCE` 1e-5 for a 32-bit layer of values of order 1, a stated multiple of it for chains and larger values; `HALF_TOLERANCE`, one step of a half float at 1; `UNORM_TOLERANCE`, one 8-bit step. Copies and wall tests are exact (limit 0).
- **A stored half float is not rounded to nearest.** Every back end that ran (the M1 on Metal and through MoltenVK, and lavapipe) drops the bits a half float cannot hold (WT-078, spec E27). The harness measures what the device does and the references round the same way, so they follow the device over many steps; a device that does neither fails the suite.
- **The pressure tests** (`tests_pressure.rs`, spec §5.3.1): the divergence bounds of both pressure steps on a steady jet, with the velocity in half floats as every tier stores it, and the wall-cell test (a kerb with a gap: the flow goes round, and every face of every wall cell is exactly 0).
- **Atlas tests** (`tests_atlas.rs`): two tiles of odd sizes in one texture, one at an odd origin, one open and one closed, run by indirect dispatches, for ripples and for the whole pressure path.
- **Test inputs use exact operations only**, never a library sine or cosine: those may differ in their last bit between platforms, and one bit can move a trace across a cell edge.
- **Under the "Separate" thread model** a test that reads what the render thread reported first calls `RenderingServer.force_sync()`, as `driver.rs` does every frame; otherwise it may read the frame before.

### Image tests

- **One reference per test and back end.** `--bless` overwrites the file in place, so there is never more than one per pair. Review the new image before committing it.
- **Where a failed capture goes:** a failed comparison writes the capture next to the report as `<test>.<backend>.actual.png`. It is overwritten on the next run and never lands in the repository.
- **Tolerances:** the mean absolute channel difference (RGB, 0 to 255) and the share of pixels whose largest channel difference is over 8.
  - Every back end, lavapipe included: mean ≤ 0.5, ≤ 0.1% of pixels. Each back end has its own reference, and the first CI run on lavapipe (run 47165304899) matched the Mac-made lavapipe references exactly, so software rasterising needs no looser limit.
- **Test scenes:** nothing in them may depend on wall time or `TIME` (E15). A scene runs at the time set in the scene and is captured after a fixed number of frames.
- **A reference that will not load:** if the file is a Git LFS pointer (never pulled), the failure says to run `git lfs pull` first, not `--bless`.
- **Storage:** `tests/gpu/reference/` holds a `.gdignore`, so Godot does not import the PNGs. Git stores them through LFS (RQ-09, RQ-28).

### Cost runs

- **How the run records its work:** from `RenderingServer.frame_pre_draw` through `call_on_render_thread`. Each pass group is bracketed with `capture_timestamp("rheo:<group>:begin")` and `"rheo:<group>:end"`. Godot reports a frame's timestamps a few frames later (E5); each reported frame is read once.
- **Drawn frames only:** a covered or minimised window draws no frames. Godot then stops resetting its timestamp list (observed as a 256-entry overflow after the first repeat, before the run moved to `frame_pre_draw` and the window stayed on top [M1]), so the run captures only in drawn frames, and the window stays on top.
- **Metal has no timestamps in Godot 4.7.2.** Every GPU timestamp on the Metal driver reads 0 [M1, 2026-12-03]. The runner detects this and fails with a message.
  - MoltenVK on the same M1 (`--driver vulkan`) reports real timestamps. **Until Godot 4.8, `bench` defaults to `--driver vulkan` on macOS** (the user, 2026-12-03: MoltenVK now, native Metal timestamps with 4.8). `--driver metal` still runs Metal, which fails with the zero-timestamp message. Remove the default when the project moves to Godot 4.8.
  - **The cause:** Godot 4.7.2's Metal driver does not implement timestamps. `command_timestamp_write` is empty and the results are zero-filled (`drivers/metal/rendering_device_driver_metal.cpp`, 4.7.2-stable).
  - **The fix upstream:** Godot `master` adds them with stage-boundary counter sampling (milestone 4.8). The M1 supports that sampling point.
  - The M1 figures are MoltenVK figures until Godot's Metal driver reports timestamps.
- **Examples:** `cargo xtask locked gpu -- cargo xtask bench --example EX-nnn --tier <tier>` measures an example's scene, giving every `RheoRig` in it that tier. For an example marked **cost** it reads the tier's budget from the "Cost budgets" table of `docs/examples/EX-nnn.md`, and the run adds the group `scene_total`, the time of each frame covered by any pass group (nested or overlapping groups count once), whose ratio column shows p50 against it. On the Mac that ratio is a MoltenVK figure, never a Deck pass or fail (TQ-05). No cost example exists yet, so the ratio is [unverified] on real pass groups.
- **Physics engine:** the GPU runner refuses to run on any engine but the default, so a choice left over from the examples menu cannot change a capture (RQ-63).
- **Scenes:** `bench --scene res://...` opens a scene and measures every `rheo:<group>` pair it captures. WT-081's cloud probe ran it with real pass groups [M1, MoltenVK, 2026-12-03]: it reads the groups.
- **Mac timestamps are unreliable per pass (E25, WT-081):**
  - With frames uncapped (vsync off), a `capture_timestamp` pair recorded inside a `CompositorEffect` callback does not bracket the dispatches between them (a 256k-ray trace read 0.022 ms; the same pair read 1.28 ms with vsync on). The cause is unknown.
  - With vsync on, the M1 lowers its GPU clock, and identical work reads 0.57 or 1.0 ms. Such figures are valid within a run but not comparable across runs.
  - Until this is solved, a cost run must either force full GPU load or report the clock state. WT-081 measured the viewport GPU time (`viewport_get_measured_render_time_gpu`) minus a run without the feature, which resolves about ±0.3 ms. That metric comes from Godot's own timestamps on the same device, so it is [unverified] until checked against an independent measure.
  - A baseline taken through `bench --scene` in a scene that captures no `rheo:` groups runs to the frame limit (about 4,500 frames) and read about 0.4 ms high on the M1. Take baselines with the same frame count as the runs they are subtracted from (WT-081).
  - A better method for the budget view: a paired A/B inside one run, switching the feature on and off every N frames [proposal].
- **Frames:** the Frames column is the smallest number of frames any repeat actually measured. A group whose repeat measured fewer than `--frames` fails.
- **Output:** p50 and p95 per pass group per repeat, the median over the repeats, and the spread of p50 across repeats. A spread of 10% or more is printed and must be written down.
- **Rows:** the run prints rows in the cost-table format of WT-007:

  | Pass group | Tier | p50 | p95 | Frames | Warm-up | Ratio to share |
  |---|---|---|---|---|---|---|

  - "Ratio to share" divides the M1 p50 by the module's Deck share in spec §5.11 (for example "0.4× of 1.8 ms").
  - M1 figures are relative numbers. They never go in a Deck column (TQ-05).

## The evidence protocol

A GPU check that cannot run in CI records its result in the task file before the matching **Done when** box is ticked (spec §12).

1. **Add one row per run** to the task's Evidence section:

   | Machine | OS | GPU / driver | Godot | Commit | Command | Result |
   |---|---|---|---|---|---|---|
   | MacBookPro17,1 (M1) | macOS 27.3.0 | Apple M1, Metal 4.0 | 4.7.2-stable | `abc1234 + uncommitted` | `cargo xtask gpu-test` | 3 of 3 pass; kernel max error 3.4e-7 (tol 1e-5) |

2. **Copy the values from the run.** The machine, OS, GPU, driver, Godot version, commit and command come from the run's `rheo_gpu:` lines or its JSON report. Do not retype them from memory.
   - The commit is `git rev-parse --short HEAD`, with "+ uncommitted" if the working copy has changes.
   - The result holds the numbers: errors against tolerances, image differences, p50 and p95.
3. **A back end with no machine** gets a row whose Result reads **"not run: no machine (TQ-05)"**. Today that is D3D12, Windows Vulkan, the Steam Deck and Intel Macs (MoltenVK on x86_64, best effort, TQ-07). A Done-when item that needs such a back end is ticked only with that row, and its risk stays open.
4. **A lavapipe result** proves correctness on Linux only, never speed (TQ-21).
5. **A failing test is a result.** Record it. Never change a tolerance, a reference image or a kernel to make a run pass without saying so in the task's Log.

## Linux: the Docker image

`docker/linux.Dockerfile` is the reusable Linux test image, and `docker/compose.yaml` runs it. The image holds:

- Ubuntu 24.04 on linux/amd64, the CI architecture, emulated on the Mac;
- Mesa lavapipe, forced with `VK_ICD_FILENAMES`;
- Xvfb;
- Godot 4.7.2, with the same checksum as `.github/actions/setup-godot`;
- Rust 1.100.0;
- the Debug Draw 3D opt-out.

How it runs:

- The repository is mounted read-only and copied inside the container. The container never writes the host's `.godot/`, `target/` or libraries.
- Reports go to `$RHEO_GPU_OUT`, which defaults to `$TMPDIR/rheo-gpu`.
- `--bless` copies only `*.lavapipe.png` back to `tests/gpu/reference/`.
- CI builds the same image and runs the same entry point, **only by hand** (TQ-30): `gh workflow run godot.yml -f gpu=true`, and in a release dry run (`.github/actions/lavapipe-tests`). No push runs a shader, so run the GPU tests yourself after changing one.
- The first manual CI run, [47314313287](https://github.com/dgtlkitchen/rheo/actions/runs/47314313287) (2026-12-04, commit `9dda200`): 3 tests, 0 failures. The job took 290 s without a cache entry of its own, 59 s of it building the image.

## Adding a test

- **A kernel test:** a function in `rheo_itest/src/gpu/kernels/tests_*.rs` that takes the `Local` and returns a `TestResult`, added to `run_all` in `kernels.rs`. Give it a CPU reference in `reference*.rs` and a stated tolerance, and check that a planted bug fails it. After editing a `.glslinc`, run `cargo xtask check stamp-kernels` and import the project: Godot re-imports a kernel only when its own text changes, so every kernel carries a hash of its includes (`// rheo-includes:`), and `cargo xtask check kernels` fails when one is out of date.
- **An image test:** an example scene is one automatically (TQ-22); scaffold it with `cargo xtask new-example EX-nnn`. A scene in `tests/gpu/images/` is added to `tests()` in `images.rs`. Run `--bless` on each back end you have, review the images, and commit them through LFS.
- **A pass group for cost runs:** capture `rheo:<group>:begin` and `rheo:<group>:end` on the main device in a drawn frame.
- **A new file:** add it to `repository_layout.md` first (RQ-31).

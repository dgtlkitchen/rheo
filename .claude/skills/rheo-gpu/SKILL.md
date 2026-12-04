---
name: rheo-gpu
description: Rheo's GPU side - the RenderingDevice frame driver in Rust (rheo::gpu), GLSL compute kernels (addons/rheo/shaders/compute/*.glsl, .glslinc includes), Godot shaders and includes, rheo_* global shader parameters and view slots, and GPU tests (kernel, image, cost runs, the evidence protocol, lavapipe). Read before touching gpu/, field/, clouds/, any shader, or running or recording a GPU test.
---

# Rheo GPU

Spec §1 (engine facts E1 to E19), §5 (field), §6 (clouds), §5.11 (budgets), §12 (tests). Decisions TQ-01 to TQ-03, TQ-05, TQ-16 to TQ-18, TQ-21, TQ-30, RQ-10, RQ-30.

## Threads and devices

- **Everything displayed runs on the main device** (E7). Local devices are for bakes and kernel tests with readback only.
- **One frame driver** (`gpu::driver`) hooks `RenderingServer.frame_pre_draw` and runs the frame's work through `call_on_render_thread`.
  - No other code touches the main device. That keeps us correct under the "Separate" thread model (E10).
  - `gpu::device` asserts the render thread.
- **Every RID is owned by `gpu::resource::OwnedRid`** and freed on Drop. No bare `Rid` is stored.
- **Pipelines are built at load** and checked with `compute_pipeline_is_valid`. A failure turns the module off and logs it (§13).
- **No readback** in a frame's critical path. `texture_get_data_async` is for tools and tests only.
- **Barriers:** use `compute_list_add_barrier` between dependent dispatches (`RenderingDevice.barrier()` is a no-op, E14).
- **Groups:** 8×8, under 16 KB shared memory (E4). No float atomics; only `R32_UINT` has image atomics (E3), so inputs are gathered.
- **Formats** come from `gpu::probe`. A missing half-float format falls back to its 32-bit twin.
- **Buffers:** upload `#[repr(C)]` structs deriving `bytemuck::Pod` with `buffer_update`.

## Shader files

| What | Where | Rule |
|---|---|---|
| Compute kernels | `addons/rheo/shaders/compute/<name>.glsl` | Start with `#[compute]` and `#version 450`. Imported by Godot as `RDShaderFile`; Rust loads them by frozen path |
| Compute includes | `addons/rheo/shaders/compute/include/*.glslinc` | Godot does not import `.glslinc`; `#include "include/common.glslinc"` resolves (verified 2026-12-03) |
| Godot shaders | `addons/rheo/shaders/*.gdshader` | No `rheo_` prefix in file names |
| Shader includes | `addons/rheo/shaders/*.gdshaderinc` | `globals`, `field`, `view_slot` |
| Global parameters | `rheo_*` | Prefix frozen (spec §2.4). Registered by `rheo::globals` |

- **No `TIME`** in any shader (E15): time arrives through globals as day plus ms.
- **View slots:** textures are `sampler2DArray` globals, one layer per slot. A reader picks its slot with `instance uniform int rheo_view_slot`.
- **`StandardMaterial3D` cannot read globals.** Every field reader is a Rheo shader.

A kernel that fails to compile shows up in a headless import, or with this check:

```sh
cargo xtask locked godot -- godot --headless --path . --import
```

## GPU tests and evidence

- **Headless Godot has no rendering device** (E13). Kernel, image and cost tests need a window and a GPU: the Mac (Metal), or Linux on lavapipe for correctness only (TQ-21). No push runs them: CI runs lavapipe only by hand (`gh workflow run godot.yml -f gpu=true`, TQ-30), so run the GPU tests yourself after changing a kernel or shader. Run them under the `gpu` lock:
  ```sh
  cargo xtask locked gpu -- cargo xtask gpu-test
  ```
- **Kernel test:** one kernel on a local device against a CPU reference, within a stated tolerance. Breaking the kernel on purpose must fail it.
- **Image test:** every example scene at a fixed time and camera path, compared with `tests/gpu/reference/` (LFS) within a tolerance.
- **Cost run:** timestamps from the main device (`capture_timestamp`) after a warm-up; p50 and p95 per pass group. Wall-clock time is never a budget figure.
- **Evidence row** in the task file, before ticking a Done-when item:

  | Machine | OS | GPU / driver | Godot | Commit | Command | Result |
  |---|---|---|---|---|---|---|

- **Missing machine:** a back end with no machine is recorded as "not run: no machine (TQ-05)", and the risk stays open.
- **Budgets:** Deck figures are targets only. Record M1 results as relative numbers, never as Deck numbers.

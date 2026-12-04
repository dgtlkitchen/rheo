---
id: WT-078
title: "GPU frame driver, kernel library, format probe and view slots"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-031, WT-079]
ideas: [TQI-005, TQI-006, TQI-010, TQI-031, TQI-032]
---

# WT-078 · GPU frame driver, kernel library, format probe and view slots

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-031, WT-079 | TQI-005, TQI-006, TQI-010, TQI-031, TQI-032 |

## Goal

Build the one way any Rheo module runs compute on the GPU, and the kernels they share (technical spec §5.1 to §5.3, §5.9).

## Work

- [ ] **The frame driver** (`gpu/`):
  - it connects to `RenderingServer.frame_pre_draw` and records each module's passes in the order of spec §5.2;
  - it runs them through `RenderingServer.call_on_render_thread`;
  - nothing else in the plugin touches the main device;
  - it must work under the "Safe" and the "Separate" thread models.
- [ ] **Find out and write down** whether work queued in `frame_pre_draw` is drawn in the same frame (spec §15.3). Then fix how the interpolation of spec §5.7 uses it.
- [ ] **Resources:**
  - ping-pong pairs, plus published textures with stable RIDs that materials keep;
  - the previous state for interpolation;
  - `Texture2DRD` and `Texture2DArrayRD` wrappers;
  - frees in a fixed order on shutdown and on a tier change.
- [ ] **Pipelines are built at load.** Check whether the export shader baker covers `RDShaderFile` compute shaders, and write the answer down.
- [ ] **The kernel library**, all on 8×8 groups with less than 16 KB shared memory:
  - copy with an integer offset;
  - gather splat;
  - semi-Lagrangian and clamped MacCormack advection;
  - divergence;
  - red-black over-relaxed pressure with a warm start, with wall cells from the obstacle bits (spec §5.3.1);
  - the separable filter pressure step with a leak, warm-started, if WT-031 adopted it on any tier (TQ-16); filters are our own fit, never taken from another product;
  - a restrict and prolong pair for half-resolution pressure, if WT-031 adopted it (TQ-18);
  - projection;
  - damped wave step;
  - virtual-pipe shallow water with clamps;
  - thin-film spreading;
  - fade;
  - indirect dispatch over an atlas tile table.
- [ ] **The format probe:**
  - at start-up, check every format of spec §5.3 with `texture_is_format_supported_for_usage` and `sampler_is_format_supported_for_filter`;
  - swap a missing half format for its 32-bit twin;
  - turn off a module whose 32-bit format is missing, and log it.
- [ ] **View slots** (spec §5.9):
  - array globals with one layer per slot;
  - an `RGBA32F` view-state texture with one row per slot;
  - the `instance uniform int rheo_view_slot` convention;
  - two slots, the second made only while it is used.
- [ ] **Timestamps:** one `capture_timestamp` pair per pass group, read one frame late into the budget view (WT-047).
- [ ] **A local-device mode** of the same kernels for bakes and kernel tests (TQI-005).

## Done when

- [ ] Every kernel has a kernel test on the Mac against a CPU reference with a stated tolerance, run through the bench of WT-079.
- [ ] The pressure kernels also pass a divergence bound: after one step for the relaxation, after k still steps for the filter step. A wall-cell test shows no flow through a closed face.
- [ ] A test scene draws two views at once (play and a clip-export viewport) with two windows in different places, and each view shows its own field.
- [ ] Forcing a format to "unsupported" in the probe swaps it or turns the module off, as in spec §13.
- [ ] A frame with no field step records no compute work. A frame with a step records the passes in the order of spec §5.2 (a debug list).

## Notes

- Results on Vulkan, D3D12 and MoltenVK are marked "not run: no machine (TQ-05)".

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
- 2026-12-04 — Interview 22 revision R2 (FQ-18): the filter pressure step stays buildable as the last fallback of the Low field. WT-031's results (staggered grid, gain cap, one upload per frame, one timestamp pair per module, folded shift, kernels built on Metal and Vulkan) are in its task file.

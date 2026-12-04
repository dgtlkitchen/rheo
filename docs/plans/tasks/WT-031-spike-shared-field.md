---
id: WT-031
title: "Spike: the shared field on Metal and the Deck profile"
status: done
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-079]
ideas: [AQI-516, AQI-001, AQI-002, AQI-013, AQI-017, AQI-019, FQI-008, TQI-006, TQI-012, TQI-031, TQI-033]
---

# WT-031 · Spike: the shared field on Metal and the Deck profile

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-001, WT-079 | AQI-516, AQI-001, AQI-002, AQI-013, AQI-017, AQI-019, FQI-008, TQI-006, TQI-012, TQI-031, TQI-033 |

## Goal

Prove the field core on our weakest targets and measure it, before anything is built on it.

## Work

- [x] A throwaway demo scene: a follow window that moves in whole-cell steps and shifts its content, so marks stay fixed in the world.
- [x] The three solver layers as compute kernels on the main rendering device: ripples, velocity, and a shallow-water patch. The textures reach materials through `Texture2DRD`.
- [x] Three readers: a water surface, an opaque wet-ground material and a particle shader.
- [x] A scripted disturber at skate speed (10 to 15 m/s) to find the window size, the cell size and whether the window must lead the anchor.
- [x] Run it on Apple Silicon (Metal), on Vulkan, on D3D12 and on the Deck profile. Check every texture format at start-up. *(Ran on Metal and on Vulkan through MoltenVK only; native Vulkan, D3D12 and a Deck-class machine are "not run: no machine (TQ-05)".)*
- [x] Measure field cost and reader cost apart at 128², 256² and 512², at full and half step rate. *(Three grids measured. The half rate was not measured as its own run for the window: a step's passes do not depend on the step length, so half rate halves the mean per frame. The flood patch was measured at both rates.)*
- [x] One upright gas container with buoyancy and a ray-marched smoke card beside the water field: sim and drawing cost apart, with the card small and filling the screen (FQ-03).
- [x] Every figure comes from timestamps on the main device through the bench of WT-079 (technical spec E11). Wall clock around a submit is not a figure. *(The figures are Godot's own main-device timestamps for the viewport, switched inside one run; the bench confirms two of them; see "Method". The user accepted this method on 2026-12-04.)*
- [x] Try the formats of spec §5.3 and the pressure iterations per tier; report the divergence left after n iterations.
- [x] **Pressure method (TQ-16):** beside the red-black relaxation, build a warm-started separable filter step with filters we fit ourselves from the published Poisson filters (research 13, public sources). Compare GPU time, divergence after 1 and after k still steps, and the leak through a kerb and a bench one and two cells thick (spec §5.3.1).
- [x] **Measured options (TQ-18):** pressure on a half-resolution grid on Deck and Low; downhill flow from the `GRND` slope; the cheap floater mode on the Deck (height from the field, no vertical inertia). Each against its full version, cost and look.
- [x] Measure against the shares of TQ-02: field 1.0 ms, water 1.2 ms, gas 0.9 ms.
- [x] Only the Mac exists (TQ-05): the Vulkan, D3D12 and Deck-profile rows read "not run: no machine".

## Done when

- [x] A cost table per grid size and tier, with the Deck figure set against the 14 ms frame (render §3). *("Cost of one field step, per tier and grid"; the Deck column reads "not run: no machine (TQ-05)", so the risk stays open.)*
- [x] A written answer: window size, cell size, grid size per tier, and whether compute holds on all three back ends. *("The written answer": it holds on Metal and on Vulkan through MoltenVK; native Vulkan and D3D12 are "not run: no machine (TQ-05)".)*
- [x] If compute fails or is too slow somewhere, the parked ideas AQI-018 (a second back end) and AQI-020 (a floor tier with no solver) go back to the user. *(No failure and no "too slow" on the two back ends that ran, so nothing goes back now; the back ends without a machine keep this open, TQ-05.)*
- [x] The sum of water and gas on the Deck profile is brought to the user as a new interview round, which decides what gives way if it does not fit (FQ-07). *(Interview 22 revision R2, FQ-18: gas cards capped, then water without refraction, then the filter pressure step. The Deck sum itself is "not run: no machine (TQ-05)".)*
- [x] The written answer names which back ends ran and which did not (TQ-05). *(The table "Which back ends ran".)*
- [x] A per-tier answer for the pressure method, half-resolution pressure, downhill flow and the cheap floater mode, each with its figure and a before-and-after capture. An option is adopted only where it saves cost with no visible loss. *("The measured options, per tier" and "Captures".)*

## Notes

- **The probe is kept** (the user, 2026-12-03, approving the briefing): it lives in `tests/gpu/probes/field_probe/`, so WT-078, WT-035 and WT-047 can run the same benchmark again. This replaces "throwaway".
- **"Deck profile"** is a leftover name (the user, 2026-12-03). It means the Low tier, which must hold 60 fps on Steam Deck class hardware. No such machine exists, so every Deck cell reads "not run: no machine (TQ-05)".
- **Sweeps open one small window** (the user, 2026-12-03): every list of runs goes through `tests/gpu/probes/sweep.tscn` in one Godot process. The `godot-spike` skill holds the rule and the measuring method.

## Result

Everything below was run on 2026-12-03 and in the first hour of 2026-12-04, on one machine: MacBookPro17,1 (Apple M1), macOS 27.3.0, Godot 4.7.2-stable (official). Cost figures are from Vulkan through MoltenVK (TQ-26). They are relative M1 figures and never Deck figures (TQ-05).

### What was built

All of it is in `tests/gpu/probes/field_probe/`. Nothing under `addons/rheo/` or `native/` was touched.

- **Scene** (`probe.gd`, `probe_world.gd`): a 1280×800 `SubViewport`, a camera that carries the field's `CompositorEffect`, a scripted skater on a straight path with a slow weave, and up to 63 slow walkers. Everything depends on the frame count only. Settings come from `RHEO_FIELD_PROBE="key=value,..."`; the keys are listed at the top of `probe.gd`.
- **Field** (`field_sim.gd` and 15 kernels), in the pass order of spec §5.2, on the main device (one difference: the window's publish pass runs before the gas tile, the flood patch and the floaters, because the floaters read the published field):
  - shift by whole cells, as copy passes or folded into each layer's first read;
  - disturbers gathered per cell from line segments (no scatter, E3);
  - ripples: a damped wave step with the Courant clamp, walls that reflect and an 8-cell sponge at the edge;
  - velocity on a **staggered grid** (u and v on cell faces), semi-Lagrangian advection, optional MacCormack and vorticity passes;
  - pressure by red-black over-relaxation in place, or by the filter step of TQ-16, each at full or half resolution;
  - walls as closed faces (spec §5.3.1) or as damping masks;
  - dye and foam advection, publish into two textures that never change their RID;
  - a virtual-pipe shallow-water patch, a gas tile with buoyancy, and floaters that a compute pass writes straight into a MultiMesh buffer (E12).
- **Readers:** a water surface with refraction (and one without), an opaque wet ground, a particle shader, and the gas card that ray-marches the density as a thickness field. Each reads the field through `Texture2DRD` and one include (`field_read.gdshaderinc`).
- **The filter fit** (`fit_filter.gd`): our own, written from the idea in the public Poisson filter papers (research 13). It takes the response of a few relaxation sweeps to one cell of divergence, keeps its leading separable part by power iteration, and caps the gain (see "Pressure method").
- **Diagnostics** (`probe_diag.gd`): readbacks that give numbers for the window, the divergence, the leak, the injection and the flood volume.
- **Run lists** for the one-window sweep runner: `sweep_cost.txt`, `sweep_checks.txt`, `sweep_captures.txt`, `sweep_metal_bound.txt`.

### Method and findings about measuring

1. **Cost = a switch inside one run.** One setting flips between two values every 40 frames. The cost is the difference of the viewport's measured GPU time (Godot's own timestamps on the main device) between the two phases. For the field, the number of steps per frame flips (for example 8 and 24), and the difference divided by 16 is the cost of one step. For a reader, its visibility flips while the field runs 8 steps a frame in both phases. Every setting ran three times, interleaved; the tables give the median and the range.
2. **Cross-checks.**
   - The frame time (from the clock) grows by the same amount as the GPU time in every field run: both differences agree within 3 %, so the frames are bound by the GPU and the figure is real.
   - `cargo xtask bench --scene` with one pair of timestamps around the whole field gives 0.997 ms per Low step (7.438 ms at 8 steps, 23.391 ms at 24) against 1.06 ms from the viewport, and 0.430 ms against 0.44 ms with the filter step. This is also the first run of `bench --scene` with real pass groups ([gpu_tests](../../gpu_tests.md) marks it unverified): it works.
3. **A timestamp costs about 0.035 ms of GPU time on MoltenVK**, and a `buffer_update` about 0.02 to 0.06 ms [M1]. A pair of timestamps around one ripple pass read 0.077 ms; the pass alone costs 0.040 ms. Per-pass pairs therefore inflate what they measure, and seven pairs per step times 24 steps overflowed Godot's timestamp list. This does not explain spec E25, where a pair read too little; an extra cost can only make a pair read too much. One more oddity stays open [unverified]: in the bench runs the pair around the whole field reads about 0.55 ms less at the low step count than its slope predicts (7.44 ms for 8 steps at 0.997 ms a step). The cost runs use no per-pass timestamps and one upload of the parameters per frame.
4. **Through MoltenVK, a pass that depends on the pass before it has a fixed cost of about 0.036 to 0.041 ms up to 256²** [M1]. The velocity layer with 8 red-black iterations is 19 such passes: 0.69 ms at 64² (0.036 ms a pass) and 0.78 ms at 256² (0.041 ms). At 512² the per-cell part dominates: 1.89 ms (0.100 ms a pass). Passes that do not depend on each other seem far cheaper: four shift copies cost 0.036 ms together (one data point).
5. **Native Metal does not have this cost.** Metal has no GPU timing in Godot 4.7.2 (E23), but with many steps per frame the frame time bounds the GPU time: a step cannot take longer than the frame time divided by the steps. That bound is 0.071 ms for the same 19 passes at 64² (under 0.004 ms a pass) and 0.61 ms for the whole Low step, against 1.06 ms through MoltenVK. It is wall clock, so it is a bound and a cross-check, not a budget figure (E11). **So the MoltenVK figures overstate settings with many passes: by at least 1.3 to 2.4 times per row of the tier table, and by more at small grids.** The bound is loose where the probe's own script time bounds the frame (Low alone and Low with everything both read 0.61 ms). Whether a native Vulkan driver (the Deck's RADV) behaves like Metal or like MoltenVK is not known: not run, no machine (TQ-05).
6. **Independent domains are cheaper together.** The Low window step alone costs 1.06 ms, the gas tile 0.77 ms, the flood patch 0.17 ms and the floaters 0.03 ms. Together in one step they cost 1.21 ms, not 2.03 ms. The cause is not shown; the likely one is that passes of different domains do not depend on each other. It was measured only through MoltenVK, so it should not shape WT-078's design.
7. **The window's size and position change nothing.** The Low step read 1.03, 0.99, 1.01 and 1.01 ms, and the High step 1.84, 1.83, 1.85 and 1.85 ms, in a 320×200 window at the corner, a 640×360 window, a 320×200 window elsewhere and a 160×100 window.
8. **The low phase must itself be bound by the GPU.** With 4 and 12 steps the frame time grew by 0.70 ms a step against 0.99 ms of GPU time, so that run is rejected by the cross-check; with 8 and 24 steps (about 9 ms of GPU time in the low phase) the two agree.
9. **The machine must be quiet.** The first repeat of the sweep ran while other work used the GPU and read up to 75 % higher on a few settings; the ranges show it.

### Evidence

| Machine | OS | GPU / driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|
| MacBookPro17,1 (Apple M1) | macOS 27.3.0 | Apple M1 / Vulkan 1.2.334, MoltenVK | 4.7.2-stable (official) | `b9c001b` to `df7c66e` + uncommitted (other sessions committed during the runs; no commit touched the probe) | `RHEO_SWEEP_SCENE=res://tests/gpu/probes/field_probe/probe.tscn RHEO_SWEEP_LIST=tests/gpu/probes/field_probe/sweep_cost.txt RHEO_SWEEP_OUT=<folder> RHEO_SWEEP_REPEATS=3 xtask locked gpu -- xtask locked godot -- godot --rendering-driver vulkan --resolution 320x200 --position 0,60 --always-on-top --path . res://tests/gpu/probes/sweep.tscn` | 228 runs, 0 errors. The cost tables below. `xtask` was the last built binary: `cargo xtask` did not compile then, because a sibling session's `rheo_sim` edit was half done |
| same | same | same | same | `df7c66e + uncommitted` | the same with `RHEO_SWEEP_ONLY=rd_water,rd_water_top,rd_water_plain,rd_water_plain_top` and with `RHEO_SWEEP_ONLY=rd_water_128,rd_water_512,rd_ground_128,rd_ground_512,rd_ground,rd_water` | Water without refraction; readers at 128² and 512² |
| same | same | same | same | `b9c001b` to `df7c66e` + uncommitted | the same with `RHEO_SWEEP_LIST=tests/gpu/probes/field_probe/sweep_checks.txt`, no repeats | 61 runs, 0 errors. The check tables below |
| same | same | Apple M1 / Metal 4.0 | same | `df7c66e + uncommitted` | the same checks with `--rendering-driver metal` | 61 runs, 0 errors. **Every number is identical to the MoltenVK run**, and all seven formats are storage images with linear filtering |
| same | same | Apple M1 / Metal 4.0 | same | `df7c66e + uncommitted` | `RHEO_SWEEP_LIST=tests/gpu/probes/field_probe/sweep_metal_bound.txt RHEO_SWEEP_REPEATS=2 ... --rendering-driver metal ...` | The "Metal bound" column: frame time of the phase with many steps, divided by its steps (wall clock, an upper bound) |
| same | same | Apple M1 / Vulkan 1.2.334, MoltenVK | same | `df7c66e + uncommitted` | `RHEO_FIELD_PROBE="timed=total,lean=1,readers=none,ab=reps,reps=8:24" cargo xtask locked gpu -- cargo xtask bench --driver vulkan --scene res://tests/gpu/probes/field_probe/probe.tscn` | `field_total_a` p50 7.4382 ms (spread 0.6 %), `field_total_b` p50 23.3910 ms (spread 0.3 %), 300 frames after 60, 3 repeats: 0.997 ms per Low step |
| same | same | same | same | `df7c66e + uncommitted` | the same with `reps=16:48,pressure=filter,walls=mask` | `field_total_a` 6.3127 ms, `field_total_b` 20.0760 ms: 0.430 ms per Low step with the filter step |
| same | same | same | same | `df7c66e + uncommitted` | `RHEO_SWEEP_LIST=tests/gpu/probes/field_probe/sweep_captures.txt ... --rendering-driver vulkan ...` | 16 runs, 0 errors: the images in `tests/gpu/probes/field_probe/captures/` |
| same | same | Apple M1 / Vulkan 1.2.334, MoltenVK, then Apple M1 / Metal 4.0 | same | `df7c66e + uncommitted` | the checks list again on both back ends, after the review fixes and a fresh import of every probe kernel | 63 runs each (two new ones), 0 errors. The 61 earlier results are unchanged, and the two back ends still agree on every number |
| Steam Deck | — | — | — | — | — | not run: no machine (TQ-05) |
| Linux and Windows on Vulkan | — | — | — | — | — | not run: no machine (TQ-05) |
| Windows on D3D12 | — | — | — | — | — | not run: no machine (TQ-05) |
| Intel Mac (MoltenVK on x86_64) | — | — | — | — | — | not run: no machine (TQ-05, TQ-07) |

The raw reports (one JSON per run) are not kept in the repository; the lists and the command reproduce them.

### Cost of one field step, per tier and grid

Window step = shift, inject (the tier's disturber cap), ripples, velocity with pressure, dye, publish. "Passes" counts compute passes per step. GPU time per step through MoltenVK: median [range] of three runs. The Low tier steps on every second frame, so its mean per frame is half its step cost, but a frame that steps pays the whole step.

| Tier | Grid, cell, rate | Pressure | Passes | MoltenVK, per step | Metal bound, per step | Mean per frame at 60 fps | Share (TQ-02: 1.0 ms, Low only) | Steam Deck, against its 14 ms frame |
|---|---|---|---|---|---|---|---|---|
| Low | 256², 0.25 m, 30 Hz | red-black, 8 | 27 | 1.06 ms [1.03 to 1.55] | ≤ 0.61 ms | 0.53 ms | step 1.06, mean 0.53 | not run: no machine (TQ-05) |
| Low | same | filter step | 13 | 0.44 ms [0.40 to 0.63] | ≤ 0.33 ms | 0.22 ms | step 0.44, mean 0.22 | not run: no machine (TQ-05) |
| Low, with gas tile 128², flood patch 128² and 256 floaters | same | red-black, 8 | 53 | 1.21 ms [1.18 to 1.22] | ≤ 0.61 ms | 0.60 ms | step 1.21, mean 0.60 | not run: no machine (TQ-05) |
| Low, the same, folded shift | same | filter step | 22 | 0.52 ms [0.52 to 0.74] | ≤ 0.31 ms | 0.26 ms | step 0.52, mean 0.26 | not run: no machine (TQ-05) |
| Medium | 256², 0.2 m, 60 Hz | red-black, 12 | 35 | 1.51 ms [1.51 to 1.64] | ≤ 0.65 ms | 1.51 ms | no share set | — |
| Medium | same | filter step | 13 | 0.52 ms [0.51 to 0.64] | — | 0.52 ms | no share set | — |
| High | 256², 0.2 m, 60 Hz | red-black, 16, MacCormack, vorticity | 46 | 1.88 ms [1.86 to 1.92] | ≤ 0.80 ms | 1.88 ms | no share set | — |
| High | same | filter step, MacCormack, vorticity | 16 | 0.55 ms [0.55 to 1.04] | — | 0.55 ms | no share set | — |
| High, with gas, flood and 1,024 floaters | same | red-black, 16, MacCormack, vorticity (also in the gas tile) | 89 | 2.21 ms [2.13 to 2.22] | — | 2.21 ms | no share set | — |
| Very High | 512², 0.125 m, 60 Hz | red-black, 16, MacCormack, vorticity | 46 | 5.08 ms [5.03 to 5.90] | ≤ 3.46 ms | 5.08 ms | no share set | — |
| Very High | same | filter step | 16 | 1.95 ms [1.87 to 2.72] | — | 1.95 ms | no share set | — |
| Ultra | 512², 0.1 m, 60 Hz | red-black, 24, MacCormack, vorticity | 62 | 6.90 ms [6.75 to 12.16] | ≤ 4.39 ms | 6.90 ms | no share set | — |
| Ultra | same | filter step | 16 | 1.95 ms [1.89 to 2.73] | — | 1.95 ms | no share set | — |

Spec §5.3 names no iteration count for Very High; the probe used 16.

**The same settings at the three grid sizes:**

| Settings | 64² | 128² | 256² | 512² |
|---|---|---|---|---|
| Low (red-black, 8), MoltenVK | 0.80 ms [0.78 to 0.96] | 0.96 ms [0.96 to 1.29] | 1.06 ms | 2.94 ms [2.94 to 3.56] |
| Low, Metal bound | ≤ 0.12 ms | — | ≤ 0.61 ms | ≤ 1.97 ms |
| High (red-black, 16, MacCormack, vorticity), MoltenVK | — | 1.54 ms [1.43 to 1.59] | 1.88 ms | 5.07 ms [5.00 to 6.13] |

Through MoltenVK the grid hardly matters up to 256², because the passes' fixed cost dominates (finding 4). On Metal the cost follows the cell count.

**Full and half step rate.** Not measured as separate runs for the window: every cost run steps on every frame, because a frame that steps and one that does not cannot share one median. A window step's passes do not depend on the step length, so its cost is the same at 30 and at 60 Hz; half rate halves the mean per frame, not the cost of a frame that steps. The flood patch was measured at both rates: at 30 Hz it needs 2 substeps per step (0.17 ms), at 60 Hz 1 (0.085 ms), so its cost per second is the same.

**One layer at a time** (Low tier, 256², MoltenVK, median of two or three runs):

| Layer | Passes | Per step |
|---|---|---|
| Shift, four copy passes | 4, independent | 0.036 ms |
| Shift folded into the first reads (only pressure is copied) | 1 | 0.035 ms; the whole Low step drops from 1.06 to 1.02 ms |
| Inject, 1 / 32 / 64 disturbers | 1 | 0.036 / 0.098 / 0.156 ms |
| Ripples | 1 | 0.040 ms |
| Dye and foam | 1 | 0.041 ms |
| Publish | 1 | 0.039 ms |
| Velocity: advect and project, no pressure | 2 | 0.081 ms |
| … with MacCormack | 3 | 0.123 ms |
| … with vorticity | 4 | 0.179 ms |
| Velocity with red-black 8 / 12 / 16 / 24 | 19 / 27 / 35 / 51 | 0.777 / 1.282 / 1.601 / 2.338 ms |
| Velocity with red-black 8 at 64² / 512² | 19 | 0.691 / 1.892 ms |
| Velocity with the filter step, radius 3 / 5 / 7 | 5 | 0.205 / 0.207 / 0.204 ms |
| Velocity with the filter step at 512² | 5 | 0.532 ms |
| Velocity with red-black 8, pressure at half resolution | 19 | 0.708 ms |
| Velocity with the filter step, pressure at half resolution | 5 | 0.195 ms |
| Flood patch 128², 30 Hz / 60 Hz; 256², 30 Hz | 4 / 2 / 4 | 0.168 / 0.085 / 0.165 ms |
| Gas tile 128², red-black 8 / filter step; 256², red-black 8 | 21 / 7 / 21 | 0.766 / 0.289 / 0.832 ms |
| Floaters, 256 or 2,048, full or cheap mode | 1 | 0.033 to 0.034 ms |

**Other figures.**
- 32-bit formats for ripples and velocity: 1.07 ms against 1.06 ms. Half floats save nothing measurable on the M1; they halve the memory.
- Uploading the parameters and the disturbers on every step, not once per frame: 1.17 ms against 1.06 ms.
- Memory of the textures: Low window 3.75 MiB; with the gas tile and the flood patch 4.94 MiB; a 512² window with MacCormack 16.0 MiB. All inside the 24 MB field share of spec §5.11.

### Cost of the readers and the gas card

At 1280×800, MoltenVK, each alone, median [range] of three runs. The chase camera is 6 m behind the skater at 2.2 m; the top camera looks straight down, so the reader fills the screen.

| Reader | Chase camera | Fills the screen | Share (TQ-02) |
|---|---|---|---|
| Water surface with refraction through the screen texture (as WT-041 plans) | 1.78 ms [1.77 to 1.79]; 1.94 ms in a later run | 2.27 ms [2.23 to 2.30]; 2.46 ms in a later run | 1.2 ms: over by 1.5 to 2 times |
| Water surface without refraction (no screen copy) | 0.78 ms [0.77 to 0.80] | 1.29 ms [1.27 to 1.33] | 1.2 ms: fits, or just over when it fills the screen |
| Wet ground, opaque | 0.77 ms [0.76 to 0.78] | 1.24 ms [1.23 to 1.26] | none of its own |
| Particles: 4,096 / 16,384 flecks that ride the field | 0.12 ms / 0.24 ms | — | 0.6 ms with splashes and floaters |
| Floaters drawn, 256 boxes | below the noise (about 0.1 ms) | — | part of the 0.6 ms |
| Water, wet ground and particles together | 2.62 ms [2.61 to 4.22] | — | — |

The grid size does not change the wet ground's cost within the noise: 0.83, 0.76 and 0.75 ms at 128², 256² and 512². The water surface costs more on the largest grid: 1.87, 1.93 and 2.44 ms.

**The gas card** (FQ-03), one upright 128² tile with buoyancy:

| Card | March steps, light steps | Draw cost | Share (0.9 ms) |
|---|---|---|---|
| Small: a 3 m plume 14 m away | 16, 2 | 0.05 ms [0.04 to 0.09] | fits |
| Fills the screen | 8, unlit | 0.55 ms [0.49 to 0.58] | fits |
| Fills the screen | 8, 2 | 0.68 ms [0.68 to 0.73] | fits |
| Fills the screen | 16, unlit | 0.83 ms [0.80 to 0.84] | fits |
| Fills the screen | 16, 2 | 1.15 ms [1.12 to 1.20] | over |
| Fills the screen | 32, 2 | 2.02 ms [1.96 to 2.10] | over |

The tile's simulation costs 0.77 ms on its own with red-black and 0.29 ms with the filter step, but only about 0.11 ms more when it runs in the same step as the window (finding 6).

### Against the shares of TQ-02 (Low tier, M1 through MoltenVK, relative)

| Module | Share | Measured | Reading |
|---|---|---|---|
| Field simulation (window, one gas tile, one flood patch, 256 floaters) | 1.0 ms | step 1.21 ms, mean per frame 0.60 ms; with the filter step and folded shift 0.52 and 0.26 ms; Metal bound ≤ 0.61 ms per step | The mean fits. Through MoltenVK a frame that steps is 0.2 ms over with red-black |
| Water surfaces | 1.2 ms | 1.78 to 2.46 ms with refraction; 0.78 to 1.29 ms without | Does not fit with refraction |
| Gas cards | 0.9 ms | 0.05 ms small; 0.55 to 2.02 ms filling the screen | Fits up to 16 unlit or 8 lit steps when it fills the screen |
| Sum of the three | 3.1 ms | best case 0.60 + 1.78 + 0.05 = 2.4 ms; worst case measured (a 16-step lit card filling the screen) 1.21 + 2.46 + 1.15 = 4.8 ms | **Does not fit in the worst case** |
| The same on a Steam Deck | — | — | not run: no machine (TQ-05) |

**What gives way (FQ-18, the user, 2026-12-04):** if Low does not fit on a Deck-class machine: first the gas cards are capped at 8 march steps, unlit when they fill the screen; then water loses its refraction; last the field uses the filter pressure step. Nothing gives way on the M1 figures alone.

Field cost and reader cost are apart in every row: the field in "Cost of one field step", the readers in "Cost of the readers".

### The written answer

**Which back ends ran (TQ-05).**

| Back end | Ran | Result |
|---|---|---|
| Metal, native (macOS arm64) | yes | All 61 check runs end without a failure and with the same numbers as MoltenVK (the checks assert no thresholds; the numbers were read by hand). Every format of spec §5.3 is a storage image with linear filtering. No GPU timing (E23); cost only as a frame-time bound |
| Vulkan through MoltenVK (macOS arm64) | yes | All 61 check runs end without a failure. All cost figures |
| Vulkan, native (Linux, Windows, the Deck's RADV) | no | not run: no machine (TQ-05) |
| D3D12 (Windows) | no | not run: no machine (TQ-05) |
| MoltenVK on an Intel Mac | no | not run: no machine (TQ-05, TQ-07) |

**Does compute hold?** On Metal and on MoltenVK, yes: every kernel builds and runs on the main device, the textures reach materials and a particle shader through `Texture2DRD`, and a compute pass writes MultiMesh transforms directly. Two portability faults showed up and are fixed in the probe; WT-078 must avoid both:
- MoltenVK cannot translate a dynamic vector index (`v[axis]`, SPIR-V `OpVectorExtractDynamic`); the pipeline is silently not created.
- Native Metal rejects a kernel function named `component`, because Metal has its own `metal::component`. MoltenVK accepts it. So every kernel must be built on both back ends.

Nothing can be said about the three back ends without a machine. No compute failure and no "too slow" was found on the two that ran, so the parked ideas AQI-018 (a second back end) and AQI-020 (a floor tier with no solver) do not come back now. They stay parked until another back end is measured.

**Window, cell and grid per tier.** The targets of spec §5.4 hold; none needs to change.

| Tier | Grid | Cell | Window | Why |
|---|---|---|---|---|
| Low | 256² | 0.25 m | 64 m | The window covers all visible ground within 40 m of the chase camera and 97 to 98 % within 80 m. A 128² window (32 m) covers 94 to 96 % within 40 m and saves 0.1 ms per step through MoltenVK; it is the fallback if a Deck-class machine is too slow, because on a native back end the cost follows the cell count |
| Medium, High | 256² | 0.2 m | 51 m | Covers 99 to 99.8 % of the visible ground within 40 m |
| Very High, Ultra | 512² | 0.125 m, 0.1 m | 64 m, 51 m | Works. On the M1 a step costs 5.1 and 6.9 ms with red-black (Metal bound 3.5 and 4.4 ms), so these tiers need a GPU several times faster than an M1, or the filter step (1.95 ms) |

**The cell size sets a smallest disturber.** The injected impulse must not depend on where inside a cell the disturber is. With a footprint radius of 1.8 cells it varies by 1.3 % along the path, with 1.5 cells by 0.4 %, with 1.2 cells by 4.9 %, and with 0.6 cells by 45 % (a flicker). **Rule for WT-036: widen every disturber to a radius of at least 1.5 cells and scale its strength so the total stays the same.** At 0.25 m that is 0.375 m.

**Must the window lead the anchor at 10 to 15 m/s?** No.
- The shift is exact at 10, 12.5 and 15 m/s: marks keep their world position (to 1e-6 m), their mass and their peak to the last bit, and the number of marked cells stays the same, while the window moves 7.6 to 18 m. At 15 m/s and 30 Hz the window moves 2 cells per step. This holds for copy passes and for the folded shift, on both back ends.
- A lead of a quarter of the width along the velocity gains 0 to 1.5 points of visible ground coverage with the chase camera, and it cuts the wake behind the skater at 16 m instead of 32 m, where the wake still has about 93 % of its height.
- **Recommendation: no lead by default** (spec §5.5 says "up to a quarter of its width [target]"). If a lead is kept as an option, it should follow the direction the view looks in, not the velocity, because the anchor belongs to a view (AQ-13).

**Design answers for WT-078, from what the spike measured.**
- Use a staggered velocity grid. Wall faces then close exactly: with red-black, nothing at all appears behind a wall (0 flow, 0 dye).
- Upload the parameters and the disturbers once per frame and pass per-pass values in push constants.
- Take one pair of timestamps per module for the budget view, not one per pass; per-pass pairs are a debug mode.
- Fold the shift into each layer's first read. Marks at rest come out identical to the last bit, and with flow the result equals the copy shift up to rounding (see "Checks"). It removes three passes. Every texture that still holds last step's state must then be read at the position plus the shift; the probe first missed one such read (the dye in the downhill force), which the review found and a new check now covers.
- Running the window, the containers and the flood patches in the same step was cheaper through MoltenVK (finding 6); whether that holds on a native back end is not known.
- Read and write one image in a pass only with `R32_SFLOAT` (pressure, flood depth). Linear filtering of `R32_SFLOAT` is needed only for half-resolution pressure, which is not adopted.
- Each material logged one "not a valid texture" error in the frame it first got a `Texture2DRD` when the probe ran on its own, then drew correctly; hosted by the sweep runner it logged none. The cause is not found [unverified].

### Formats and pressure iterations (spec §5.3)

- **Formats at start-up:** `R16_SFLOAT`, `R16G16_SFLOAT`, `R16G16B16A16_SFLOAT`, `R32_SFLOAT`, `R32G32_SFLOAT`, `R32G32B32A32_SFLOAT` and `R8G8B8A8_UNORM` are sampled storage images with linear filtering on Metal and on MoltenVK. The probe stops with a message if one is not a storage image; whether it filters linearly is reported.
- **Half or 32-bit:** ripples and velocity in 32-bit leave the same divergence and cost the same within 1 %. Pressure in `R16_SFLOAT` also left the same divergence in this scene (1.3e-4), so half floats did not hurt convergence here. Pressure stays `R32_SFLOAT` anyway, because it is relaxed in place.
- **Divergence left** (rms / largest, in m/s per cell): a steady jet on open ground, Low tier. Step 1 is the cold start; step 240 is the settled, warm-started state.

| Pressure | Step 1 | Step 10 | Step 60 | Step 240 | Left at step 240, against no pressure |
|---|---|---|---|---|---|
| none | 3.1e-3 / 0.20 | 2.7e-2 / 2.8 | 4.9e-2 / 5.8 | 4.9e-2 / 5.8 | 100 % |
| red-black, 8 | 1.2e-3 / 0.025 | 5.0e-4 / 0.003 | 2.0e-4 / 0.005 | 1.3e-4 / 0.004 | 0.27 % |
| red-black, 12 | 7.4e-4 / 0.014 | 3.3e-4 / 0.003 | 1.4e-4 / 0.004 | 9.8e-5 / 0.003 | 0.20 % |
| red-black, 16 | 5.5e-4 / 0.010 | 2.5e-4 / 0.002 | 8.2e-5 / 0.004 | 9.4e-5 / 0.004 | 0.19 % |
| red-black, 24 | 3.7e-4 / 0.005 | 1.7e-4 / 0.001 | 7.3e-5 / 0.004 | 8.9e-5 / 0.004 | 0.18 % |
| red-black, 8, half resolution | 1.1e-3 / 0.074 | 5.9e-3 / 0.34 | 1.2e-2 / 0.51 | 1.6e-2 / 0.57 | 33 % |
| filter step, radius 3 | 1.7e-3 / 0.095 | 1.6e-3 / 0.029 | 1.2e-3 / 0.036 | 5.4e-4 / 0.013 | 1.1 % |
| filter step, radius 5 | 1.6e-3 / 0.089 | 1.3e-3 / 0.026 | 9.8e-4 / 0.031 | 4.5e-4 / 0.010 | 0.92 % |
| filter step, radius 7 | 1.4e-3 / 0.081 | 7.9e-4 / 0.022 | 5.9e-4 / 0.022 | 3.1e-4 / 0.009 | 0.63 % |
| filter step, radius 5, twice per step | 1.1e-3 / 0.050 | 6.9e-4 / 0.014 | 5.8e-4 / 0.017 | 3.5e-4 / 0.008 | 0.71 % |
| filter step, radius 5, half resolution | 1.5e-3 / 0.11 | 5.8e-3 / 0.34 | 1.2e-2 / 0.52 | 1.6e-2 / 0.57 | 33 % |

- **Reading.** With a warm start, more than 8 iterations buy almost nothing once a flow has settled (0.27 % against 0.18 % left); they help in the first steps after a change (39 % left at step 1 with 8, 12 % with 24).
- **Over-relaxation factor**, 8 iterations: 1.6 is the best of 1.0, 1.4, 1.6 and 1.8 at step 1 (largest divergence 0.062, 0.036, 0.025, 0.056).
- **For WT-078's convergence test (spec §5.3.1):** in this scene red-black with 8 iterations stays below 1.2e-3 rms after one step from rest and below 2.0e-4 after 60 steps; the filter step (radius 5) stays below 2.2e-3 in the first steps and below 1.0e-3 after k = 60 still steps.
- **The gas tile** (a rising plume) leaves much more: with red-black 8, 2.5e-2 rms at step 60 and 2.0e-2 at step 240; with the filter step 5.7e-2 and 1.5e-2. The filter step is between 0.75 and 2.3 times red-black there.

### Pressure method: red-black against the filter step (TQ-16)

- **The filter.** Radius 5 (11 taps), fitted at start-up from 8 relaxation sweeps (the radius 3 and 7 rows use 6 and 16 sweeps). One step is three passes: the residual (divergence minus the Laplacian of the last pressure), one pass along x, one along y. The result is added to the last pressure times a leak of 0.98. Projection runs in the same step.
- **A stability bound we had to find.** With the gain that leaves the least residual on average, the step blew up after about 60 steps (divergence 0.7 rms at step 120). Cause: the projection runs in the same step and the divergence a step leaves behind stays in the velocity, so pressure and velocity form a loop. For one wavelength, with x the share of the residual the step removes, the loop's matrix has trace 1 + leak − 2x and determinant leak − x, and it is stable only while 0 < x < 2(1 + leak)/3, which is 4/3 without a leak and 1.32 with a leak of 0.98. The uncapped fit reaches x = 1.3 to 1.6. The fit now caps the gain so that x ≤ 1 at every wavelength. With the cap the step is stable in every run. With a cap of 1.25 the radius-5 filter stayed stable in the jet scene, but a radius-7 filter blew up in an earlier run, so the cap stays at 1.
- **GPU time:** see the tables. Per Low step 0.44 against 1.06 ms through MoltenVK, and at most 0.33 against at most 0.61 ms by the Metal bound.
- **Divergence after 1 and after k steps:** see the table above. The filter step leaves about 3.5 times what red-black with 8 iterations leaves once settled.
- **The leak through a kerb and a bench** (spec §5.3.1). A steady jet of 5.4 m/s pushes at a wall 2.5 m away that crosses the whole window. Measured behind the wall at step 240:

| Wall | Method | Fastest flow behind the wall | Energy behind, against in front | Dye behind | Divergence, rms / largest |
|---|---|---|---|---|---|
| none (the open case) | red-black | 5.21 m/s | 390 % | 87 % of the dye | 1.3e-4 / 0.004 |
| kerb, 1 cell | red-black, closed faces | 0 | 0 | 0 | 7.3e-5 / 0.003 |
| kerb, 1 cell | filter step, closed faces | 0.37 m/s (7 % of the jet) | 0.65 % | 0 | 8.8e-3 / 0.83 |
| kerb, 1 cell | filter step, damping masks | 0.78 m/s (14 %) | 1.9 % | 0 | 5.0e-4 / 0.044 |
| bench, 2 cells | red-black, closed faces | 0 | 0 | 0 | 7.3e-5 / 0.003 |
| bench, 2 cells | filter step, closed faces | 0.28 m/s (5 %) | 0.34 % | 0 | 6.4e-3 / 0.66 |
| bench, 2 cells | filter step, damping masks | 0.50 m/s (9 %) | 0.80 % | 0 | 5.0e-4 / 0.040 |

- **Reading.** With the filter step no dye crosses a wall, because advection does not trace into wall cells. What leaks is motion: pressure spreads through the wall and stirs the water behind it, at 5 to 14 % of the speed in front. Closing the faces as well halves that, but the water then piles up against the wall (the divergence is about 18 times higher).
- Captures: `pressure_kerb1_red_black.png` and `pressure_kerb1_filter.png`, `pressure_kerb2_red_black.png` and `pressure_kerb2_filter.png` (dye on the left, speed on the right, walls in red); `gas_red_black.png` and `gas_filter.png`.

### The measured options, per tier (TQ-16, TQ-18)

An option is adopted only where it saves cost with no visible loss. These are the spike's answers; the tiers' table in spec §5.4 is updated from them by the decision owner.

| Option | Figure | Loss | Low | Medium | High | Very High, Ultra |
|---|---|---|---|---|---|---|
| **Filter step for the window's pressure** | saves 0.62 ms per step through MoltenVK (1.06 to 0.44); at most 0.28 ms by the Metal bound | visible: flow at 5 to 14 % of the jet's speed behind kerbs and benches; 3.5 times the divergence | **not adopted; the last of the three fallbacks of FQ-18** if a Deck-class machine misses the shares | not adopted | not adopted | not adopted; the only way to a step under 2 ms on an M1-class GPU |
| **Filter step for gas tiles** (no walls inside a tile) | saves 0.48 ms per tile step on its own through MoltenVK (0.77 to 0.29) | the divergence left is 0.75 to 2.3 times red-black's; the two columns look alike (`gas_red_black.png`, `gas_filter.png`), but the probe's plume is smooth, so this says little about a turbulent one | **recommended; WT-066 confirms the look** | **recommended; WT-066 confirms the look** | keep red-black unless WT-066 finds no loss | the same |
| **Pressure at half resolution** | saves 0.07 ms per step (0.78 to 0.71 for the velocity layer; 1.06 to 0.99 for the step) | large: 33 % of the divergence is left against 0.27 %, and the dye spreads further along the wall (`pressure_kerb1_red_black.png`, `pressure_half_res.png`) | **not adopted** | — | — | — |
| **Downhill flow from the ground slope** | costs nothing measurable (velocity layer 0.080 against 0.081 ms; step 1.04 against 1.06 ms). The full version, a flood patch, costs 0.17 ms per step | none: it is an addition. A spill runs downhill without a flood patch (`downhill_off.png`, `downhill_on.png`) | **adopt** | **adopt** | **adopt** | **adopt** |
| **Cheap floater mode** (height from the field, no vertical inertia) | saves nothing: 0.033 against 0.034 ms for 256 and for 2,048 floaters | every floater is pinned to the surface and loses its vertical inertia (`floaters_full.png`, `floaters_cheap.png`; a still image shows only the resting heights) | **not adopted** | — | — | — |
| **Folded shift** (not in TQ-18; found by the spike) | saves 0.04 ms per step and three passes | none: identical to the last bit for marks at rest, equal up to rounding with flow | **adopt** | **adopt** | **adopt** | **adopt** |

### Checks behind the answers

| Check | Result (identical on Metal and MoltenVK) |
|---|---|
| The follow window keeps marks fixed in the world: copy and folded shift, 10, 12.5 and 15 m/s, Low and Medium | Centre of the marks (16.0000, 0.0000) m before and after; mass 32.7843 and peak 0.9059 unchanged; 80 marked cells before and after; the origin moved by 38 to 72 cells. Captures `window_shift_before.png`, `window_shift_after.png` |
| The folded shift against the copy shift with flow: dye on a slope with the downhill force, window moving at 12.5 m/s (added after the review) | Steps 14 and 20: identical (centre, mass, peak, cells). Step 50: centre 16.4467 against 16.4479 m, mass 29.898 against 29.906, peak 0.4706 and 190 cells in both. Before the fix the folded shift gave mass 35.23 and peak 0.561 |
| The flood patch keeps its water | The volume grows by exactly the source: 3.21616, 6.43232, 9.64849, 12.86465 m³ after 30, 60, 90 and 120 steps at 30 Hz (2 substeps), and by exactly the source at 60 Hz too (1 substep; the probe's source is per substep, so it adds half as much per second there) |
| Every tier runs with all layers, all readers, the gas card and the floaters | Low to Ultra: no failure. The Low tier also runs when the field is started from `RenderingServer.frame_pre_draw` instead of the `CompositorEffect`; whether that work is drawn in the same frame is WT-078's check, not done here |
| Floaters written into the MultiMesh buffer by a compute pass (E12) | They are drawn where the pass puts them, on both back ends (`floaters_full.png`) |

### Captures

In `tests/gpu/probes/field_probe/captures/` (LFS, with a `.gdignore`), made by `sweep_captures.txt`. They are evidence, never compared by a test.

| Pair | Files |
|---|---|
| The window before and after it moved 14.6 m (top view; red marks against the posts) | `window_shift_before.png`, `window_shift_after.png` |
| Pressure method beside a kerb and a bench | `pressure_kerb1_red_black.png`, `pressure_kerb1_filter.png`, `pressure_kerb2_red_black.png`, `pressure_kerb2_filter.png` |
| Pressure at full and half resolution | `pressure_kerb1_red_black.png` (full), `pressure_half_res.png` |
| Downhill flow off and on (the probe uses four times gravity, to show it in 10 s) | `downhill_off.png`, `downhill_on.png` |
| Floaters, full and cheap mode | `floaters_full.png`, `floaters_cheap.png` |
| Gas tile with red-black and with the filter step | `gas_red_black.png`, `gas_filter.png` |
| Views for the record | `view_skate.png`, `view_card_small.png`, `view_card_full.png` |

### Proposals (not done here: they change files this task does not own)

1. **New engine facts for spec §1** [M1, Godot 4.7.2]:
   - through MoltenVK each `capture_timestamp` costs about 0.035 ms of GPU time and each `buffer_update` 0.02 to 0.06 ms, and a compute pass that depends on the one before has a fixed cost of about 0.036 to 0.041 ms up to 256²; native Metal shows no such pass cost (frame-time bound under 0.004 ms a pass);
   - MoltenVK cannot translate a dynamic vector index in a kernel; native Metal rejects a function named `component`;
   - a compute pass can write MultiMesh transforms through `multimesh_get_buffer_rd_rid` and they are drawn (E12 confirmed on Metal and MoltenVK);
   - in Godot 4.7.2 a changed `.glslinc` does not re-import the kernels that include it: their imported copies must be removed before the next import.
2. **Spec §5.3:** state the staggered grid; state the filter step's gain cap (x ≤ 1) and the residual form; name an iteration count for Very High.
3. **Spec §5.5:** no lead by default; a lead follows the view direction.
4. **Spec §5.8:** a disturber's footprint radius is at least 1.5 cells.
5. **Spec §12 and WT-047:** the budget view takes one pair of timestamps per module; per-pass pairs are a debug mode.
6. **TQ-26:** MoltenVK cost figures overstate settings with many passes by at least 1.3 to 2.4 times against native Metal. After the move to Godot 4.8, rerun `sweep_cost.txt` on Metal before any tier value is fixed.
7. **`docs/gpu_tests.md`:** `bench --scene` is verified with real pass groups (this task and WT-081); the "[unverified]" note can go.
8. **Spec §5.3, dye in `R8G8B8A8_UNORM`:** a fade of a fraction of a percent per step rounds back to the same 8-bit value, so faint dye never fades (with the probe's 0.9965 per step, anything at or below 142/255). The fade needs a subtraction, a dither or a wider format. By arithmetic, not by a run.
9. **The window's edge:** the probe's divergence treats the missing far face of the last column and row as equal to the near one, while its projection uses pressure 0 outside. This leaves divergence at two edges and may set the "largest" figures. WT-078 should state one edge rule.
10. **WT-041 (water surface):** refraction through the screen texture costs about 1.1 ms at 1280×800 on the M1, which is most of the 1.2 ms water share.


## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Widened to one gas container after interview 22 (FQ-03, FQ-07).
- 2026-12-03 — Technical edits after interview 23 (TQ-02, TQ-05): timestamps, formats, shares, Mac-only evidence.
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
- 2026-12-03 — Briefing approved by the user: the probe is kept in `tests/gpu/probes/field_probe/` (as WT-081's); readers are measured in a 1280×800 viewport; "Deck profile" is a leftover name and means the Low tier, aimed at 60 fps on Steam Deck class hardware (no such machine exists, TQ-05); captures are evidence images in `captures/`. Cost runs on Vulkan through MoltenVK (TQ-26). Status in_progress (Claude Fable 5.2).
- 2026-12-04 — Probe built and measured (Claude Fable 5.2): the field on the main device with three readers, a gas tile and card, a flood patch and floaters; cost tables per tier and grid; the written answer; the options of TQ-16 and TQ-18 per tier; 17 captures. Ran on Metal and on Vulkan through MoltenVK; every other back end "not run: no machine (TQ-05)". Also built: the one-window sweep runner `tests/gpu/probes/sweep.tscn` (the user asked for it), with the cloud probe converted to it, and the `godot-spike` skill. The user accepted the cost method and decided the order of FQ-18 (interview 22 revision R2). Checks: gdformat --check and gdlint clean on all 25 scripts; headless import exit 0 with no error (every probe kernel compiles); `cargo xtask check` ok; itest runner 0 failures; the 61 probe checks pass on both back ends. No Rust changed. Status in_review.
- 2026-12-04 — Reviewed by `rheo-reviewer` (Fable 5.2, high): no blocker; its own rerun of 20 runs reproduced the headline figures. Fixes (Claude Fable 5.2): with a folded shift the downhill force read the dye in the last window frame (`forces.glslinc`), now read at the position plus the shift, with two new check runs; a hosted probe writes its report only at the end, so a stopped sweep resumes safely (field and cloud probe); the sweep runner refuses a relative output folder; a credited PCG hash in the particle shader; the duplicate capture removed (16 images). Task file: the back-end tick and the half-rate tick qualified; the E25 explanation withdrawn; the per-pass cost and the MoltenVK-against-Metal factor restated with their ranges; smaller wording fixes; two more proposals. Records: plan README index line, spec §13 wording, a DISCARDED row for FQ-18. Found on the way: a changed `.glslinc` does not re-import the kernels that include it. All 63 check runs pass again on Metal and MoltenVK with unchanged numbers. Status in_review.
- 2026-12-04 — The user, asked in the WT-097 session whether to close this task: "Check, then mark done". Claude Sonnet 5.5 checked: all six Done-when boxes ticked; the review fixes are in `9f2a9e9` on `origin/main`; `cargo xtask check` passes; gdlint and gdformat pass on `tests/gpu/probes/`; the headless import in CI passes on `79125ff`. The GPU measurements were not rerun. Status done.

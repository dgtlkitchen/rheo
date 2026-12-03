---
id: WT-081
title: "Cloud cost probe: a bare ray-march measured before WT-005"
status: done
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001]
ideas: [TQI-019, TQI-012]
---

# WT-081 · Cloud cost probe: a bare ray-march measured before WT-005

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001 | TQI-019, TQI-012 |

## Goal

Measure the biggest risk first: what ray-marched clouds cost (README risk 1, WX-20, TQ-06). It builds no look (interview 20, 7.4).

## Work

- [x] **A throwaway scene:** a CompositorEffect compute pass that ray-marches one tiling 3D noise and one 2D coverage map into a reduced-resolution texture. A sky shader composites it by screen position. There is no lighting model beyond Beer's law and one light sample.
- [x] **A sweep at 1280×800:**
  - render scale 1/2 and 1/4;
  - 32, 64 and 96 primary steps;
  - 4 and 6 light steps;
  - with and without a 1-in-16 temporal update and reprojection.
- [x] **Timestamps** on the main device (technical spec E11) through the bench of WT-079, with p50 and p95 per setting. **Met by the accepted substitute metric** (the user, 2026-12-03: "Accept the metric"). Not met as written: Every setting ran through `cargo xtask bench --scene`, but the bench's `rheo:<group>` timestamps are either invalid (frames uncapped) or taken at a varying GPU clock (vsync on); see Findings 1 and 2. The cost column comes instead from Godot's own viewport GPU time minus a no-cloud baseline. The user accepted that metric for WT-081.
- [x] Write down the noise texture sizes and the memory of every target.
- [x] Check whether changing a global that the sky shader reads triggers a refresh of the sky's radiance (spec §15.3), and write the result down.

## Done when

- [x] A table of cost per setting on the Mac, with the settings that fit the 1.8 ms cloud share of TQ-02 if the Mac were the target, is written in this file.
- [x] The Deck columns read "not run: no machine (TQ-05)".
- [x] WT-005 has a starting setting from this table.

## Notes

- WT-005 starts from this task's table, so stage 1 waits for it.
- **The probe is kept** (the user, 2026-12-03, approving the briefing): it lives in `tests/gpu/probes/cloud_probe/`, so WT-005 can re-run the same benchmark. This replaces "the code is not merged". It follows research 14 §4.1 and §4.2 (TQ-27: built from research 14 and public material only).

## Results

### What was built

`tests/gpu/probes/cloud_probe/` (layout: `repository_layout.md`, tests). It follows research 14 §4.1 and is our own code (TQ-27). It goes beyond the first Work item, which asked for one light sample and no reconstruction, because the user approved the full pass structure.

- **Scene** (`probe.gd`):
  - a 1280×800 `SubViewport`, a fixed size whatever the window, with no TAA and no MSAA;
  - a block of boxes 15 to 90 m tall on both sides of a 40 m street;
  - a gradient probe sky (`probe_sky.gdshader`) that composites the clouds by `SCREEN_UV`, but not in the radiance passes;
  - the camera moves along a path fixed by the frame count: a rooftop at 95 m (the default) or the street at 1.7 m.
- **Settings:** from the environment, `RHEO_CLOUD_PROBE="key=value,..."`. The keys are listed at the top of `probe.gd`.
- **Passes** (`probe_effect.gd`), one `CompositorEffect` at `PRE_OPAQUE`:
  1. cloud shadow map: 256², 24 steps, three numbers per texel; optionally refreshed in slices;
  2. sky classification: a mask at reconstruction resolution from the depth buffer, dilated by one pixel in the trace;
  3. trace at a reduced resolution, one pixel per k×k block per frame, with:
     - length-scaled steps;
     - a double step through empty space (where the map bound is zero). The noise read is skipped there in every run, because `style_density` returns early when the bound is zero, so "skip off" only turns off the double step;
     - interleaved gradient noise for the start jitter, not the rotating blue noise of research 14 §4.1: equivalent for cost;
     - flow-advected two-phase detail noise;
     - early exit;
     - marched or shadow-map light;
     - an optional thin second layer;
  4. reconstruction: camera reprojection, neighbourhood clamp, blend, history ping-pong.
- **Density and shading** sit in `style.glslinc` as `style_bound`, `style_density` and `style_shade`, the shape of the WX-29 interface. Noise, coverage and flow are generated at start by `noise.glsl` from our own hash, value and cellular noise.
- **The main layer:** 1.5 to 4 km on a spherical planet; the second layer: 7 to 7.3 km.

### Method and findings about measuring

Every run was on Vulkan through MoltenVK (TQ-26), under the `gpu` lock. The probe files land with WT-081's commit; the orchestrator gives the hash.

1. **With frames uncapped, the probe's own timestamp pairs are invalid.** With vsync off, `capture_timestamp` pairs recorded inside the `CompositorEffect` callback do not bracket the dispatches between them, on Godot 4.7.2 with MoltenVK:
   - a full-resolution trace of 256,000 rays read 0.022 ms;
   - the shadow pass timed on its own read 0.016 ms;
   - the four passes timed one at a time summed to 0.80 ms against a measured total of 0.53 ms.

   **With vsync on, the same pairs look valid.** Control runs with `vsync=1`:
   - the lone trace read 1.28 ms (spread 41%);
   - the lone shadow pass 0.99 ms (spread 9%).

   Why uncapped frames break the pairs is not known [unverified]. The bench's `rheo:<group>` rows from the uncapped sweep are not used (spec E25).
2. **Vsync lowers the M1's GPU clock.** With the 60 fps cap, the GPU idles and drops its clock, so identical work read 0.57 ms in one run and 1.0 ms in another (bimodal). Vsync-on timestamps are therefore valid but taken at an unknown, varying clock, and they are not comparable across runs. The probe defaults to vsync off (`vsync=0`). The first sweep, run with vsync, is discarded.
3. **The cost metric, accepted by the user.** Cost = the viewport's GPU time (`RenderingServer.viewport_get_measured_render_time_gpu`, p50) minus a baseline of the same scene with no cloud pass (`clouds=0`).
   - **[unverified]:** Godot builds this value from its own timestamps on the same device, the same mechanism Finding 1 distrusts with frames uncapped.
   - **Cross-check.** Uncapped frame time against viewport GPU time, on GPU-bound runs at 1280×800:

     | Run | Viewport GPU p50 | Frame time p50 |
     |---|---|---|
     | No clouds | 1.44 to 1.52 ms | 2.50 to 2.78 ms (CPU-bound) |
     | Reference | 2.41 to 2.43 ms | 2.71 to 2.78 ms |
     | Heavy (96 steps, every frame, RGBA8 noise, overcast, 6 light steps) | 8.66 to 8.91 ms | 9.03 to 9.27 ms |
     | Heavier (the same at full resolution) | 20.86 to 21.76 ms | 21.30 to 22.14 ms |

     When the GPU bounds the frame, the frame time is the viewport GPU time plus about 0.4 ms (the window's own viewport and present), and the step from heavy to heavier adds 12.5 ms of viewport time and 12.6 ms of frame time. So the viewport metric tracks real GPU load at least above about 1 ms. Below that the frame is CPU-bound, and the check cannot reach it.
   - **Where the frames come from.** The sweep's p50 and p95 pool every frame after frame 120 of the Godot run, which includes the bench's warm-ups and its three repeats: 960 frames per sweep run (direct runs: 1,380). This is not the bench's "3 × 300 after 60 warm-up", and there is no per-repeat spread.
4. **Baselines.** The baselines first taken through the bench (roof 1.82 to 2.00 ms, street 2.67 to 2.97 ms) are **too high**. The bench found no timestamp groups there and ran each to its frame limit, about 4,500 frames. Direct runs (`quit=1500`, 1,380 frames each) agree within 0.09 ms:
   - roof 1.521, 1.436, 1.495, 1.478 ms (mean **1.4825**; p95 1.74 to 4.76, contaminated);
   - street 1.863, 1.872 ms (mean **1.8675**; p95 2.04 to 2.06).

   The same direct runs reproduce the sweep's cloud runs: reference 2.41 to 2.43 against 2.45; overcast 3.37 against 3.36. **The tables use the direct baselines.** One sweep cell disagrees with its direct run: overcast with 8 slices, 2.88 in the sweep against 2.40 direct. Sweep cells therefore carry about ±0.3 ms of drift from shared GPU use (sibling sessions, an open editor). The direct check table below is the better source for the settings it covers.

   Different frame counts and run contexts for the baselines are a further reason for a paired A/B inside one run, with clouds on and off every N frames: proposal for WT-005.
5. **The fits columns use p50 only.** p95 is contaminated by shared GPU use: the baseline's own p95 was 1.74 to 4.76 ms direct and up to 6.9 ms through the bench. No conclusion is drawn from p95, although TQ-02 measures spikes against the budget.
6. **Rays and samples** come from a separate stats run of each setting: atomic counters over 60 frames, not timed.

### Evidence

| Machine | OS | GPU / driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|
| MacBookPro17,1 (Apple M1) | macOS 27.3.0 | Apple M1 / Vulkan 1.2.334, MoltenVK | 4.7.2-stable (official) | `7cae5fb + uncommitted` to `9dabb10 + uncommitted` (the working copy moved during the sweep) | `RHEO_CLOUD_PROBE="<setting>,timed=none" cargo xtask locked gpu -- cargo xtask bench --driver vulkan --scene res://tests/gpu/probes/cloud_probe/probe.tscn` | Tables A and B: viewport GPU p50 and p95 per setting over the run's frames after frame 120 (Method 3); vsync off |
| same | same | same | same | `9dabb10 + uncommitted` | `RHEO_CLOUD_PROBE="<setting>,timed=none,quit=1500" cargo xtask locked gpu -- cargo xtask locked godot -- godot --rendering-driver vulkan --resolution 640x360 --always-on-top --path . res://tests/gpu/probes/cloud_probe/probe.tscn` | Baselines, direct check and cross-check (Method 3 and 4) |
| same | same | same | same | `9dabb10 + uncommitted` | bench with `vsync=1`, `timed=all` or `timed=cloud_shadow`, and once with `vsync=0` | Finding 1 controls: lone trace 1.28 ms (vsync on) against 0.022 ms (uncapped); lone shadow pass 0.99 ms (vsync on) |
| same | same | same | same | `7cae5fb + uncommitted` | `RHEO_CLOUD_PROBE="<setting>,stats=1,quit=200" cargo xtask locked gpu -- cargo xtask locked godot -- godot …` | Ray and sample counters, table A |
| same | same | Apple M1 / Metal | same | `9dabb10 + uncommitted` | `RHEO_RADIANCE_OUT=… cargo xtask locked gpu -- cargo xtask locked godot -- godot --rendering-driver metal --resolution 640x360 --always-on-top --path . res://tests/gpu/probes/cloud_probe/radiance_check.tscn` | In all 4 sky process modes: sky changed by the global, yes; radiance changed by the global, **no**; radiance changed by a material uniform, yes |
| same | same | Apple M1 / Vulkan (MoltenVK) | same | same | same with `--rendering-driver vulkan` | Same result as Metal |
| Steam Deck | — | — | — | — | — | not run: no machine (TQ-05) |
| Windows (D3D12, Vulkan), Intel Mac | — | — | — | — | — | not run: no machine (TQ-05) |

Every row is "+ uncommitted": the probe files were untracked, so no row pins the code. `probe_effect.gd` changed during the sweep and `noise.glsl` after it; the direct runs taken afterwards still match the sweep (2.41 to 2.43 against 2.45). Known coarse spots, visual only: `hits_ground` loses float precision at 1.7 m, so the street horizon skip is approximate, and the shadow map repeats beyond 30 km. The M1 figures are relative MoltenVK figures with the GPU at full clock. They are never Deck figures. Godot 4.7.2's Metal driver has no GPU timing (E23).

### Direct check of the key settings (rooftop, direct runs, two each)

| Setting | Viewport GPU p50 | Cloud cost (− 1.4825) | Fits 1.8 ms at p50 (M1) | Deck |
|---|---|---|---|---|
| Reference, broken cover (sky about 5% cloud) | 2.41 to 2.43 | 0.94 | yes | not run: no machine (TQ-05) |
| Reference, overcast | 3.37, 3.37 | **1.89** | **no** | not run: no machine (TQ-05) |
| Overcast, shadow map in 8 slices | 2.40, 2.41 | 0.92 | yes | not run: no machine (TQ-05) |
| Overcast, 4 marched light steps | 2.52, 2.52 | 1.04 | yes | not run: no machine (TQ-05) |
| Reference, street camera (− 1.8675) | 2.64 | 0.77 | yes | not run: no machine (TQ-05) |

### Table A: the reference and one change at a time (research 14 §4.2)

**Reference:** `scale=2,steps=64,lmode=shadow,light=0,cycle=4,skip=1,geo=1,flow=1`. That is:
- 1/2 scale (640×400 reconstruction);
- step cap 64, steps scaled with traced length;
- light from the shadow map with 0 marched steps;
- 1-in-4 update (2×2);
- map-bound skip on, geometry skip on;
- flow noise on;
- 128³ R8 noise;
- rooftop camera, broken cover, sun at 60°, one multiple-scattering octave, early exit at T < 0.01.

**"Broken" is a nearly empty sky.** About 5% of the view holds cloud (the reference has 17 noise reads and roughly half a lit sample per ray or more), so broken-cover costs are mostly bound evaluation over empty space. **Overcast is the loaded figure.**

Baselines: roof 1.4825 ms; street rows 1.8675 ms. "Rays traced of due" = rays that reached the march, of those plus the rays the geometry skip removed. Rays removed by the horizon skip are in neither number, hence "35,973 of 35,973" with `geo=0`.

**Not a bare ray-march.** These costs include the two-lobe phase function, one multiple-scattering term, ambient light, the cloud shadow map (except with marched light) and the reconstruction pass.

| Run | Change from the reference | Viewport GPU p50 | Viewport GPU p95 | Cloud cost (p50 − baseline) | Fits 1.8 ms at p50 if the M1 were the target | Rays traced of due per frame | Samples / noise reads per ray | Deck |
|---|---|---|---|---|---|---|---|---|
| ref | `(reference)` | 2.45 | 4.63 | 0.97 | yes | 35,973 of 63,429 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| camera_street | `camera=street` | 2.67 | 7.36 | 0.80 | yes | 6,797 of 63,997 | 19.2 / 0.3 | not run: no machine (TQ-05) |
| cover_clear | `cover=clear` | 1.99 | 2.14 | 0.51 | yes | 35,973 of 63,429 | 27.0 / 3.5 | not run: no machine (TQ-05) |
| cover_overcast | `cover=overcast` | 3.36 | 3.57 | 1.88 | **no** | 35,973 of 63,429 | 33.1 / 39.0 | not run: no machine (TQ-05) |
| sun_low | `sun=low` | 2.38 | 11.09 | 0.90 | yes | 35,973 of 63,429 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| light_march4 | `lmode=march,light=4` | 2.12 | 6.72 | 0.64 | yes | 35,973 of 63,429 | 29.9 / 20.7 | not run: no machine (TQ-05) |
| light_march6 | `lmode=march,light=6` | 2.22 | 7.77 | 0.74 | yes | 35,973 of 63,429 | 29.9 / 21.3 | not run: no machine (TQ-05) |
| light_shadow1 | `lmode=shadow1` | 2.60 | 2.77 | 1.11 | yes | 35,973 of 63,429 | 29.9 / 17.9 | not run: no machine (TQ-05) |
| cycle_1 | `cycle=1` | 2.81 | 2.97 | 1.33 | yes | 143,891 of 253,716 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| cycle_16 | `cycle=16` | 2.37 | 2.54 | 0.88 | yes | 8,993 of 15,857 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| rule_fixed | `rule=fixed` | 2.46 | 2.60 | 0.97 | yes | 35,973 of 63,429 | 35.2 / 19.8 | not run: no machine (TQ-05) |
| rule_grow | `rule=grow` | 2.47 | 2.59 | 0.99 | yes | 35,973 of 63,429 | 36.7 / 25.1 | not run: no machine (TQ-05) |
| horizon_off | `horizon=0` | 2.47 | 13.26 | 0.98 | yes | 36,544 of 64,000 | 29.5 / 16.7 | not run: no machine (TQ-05) |
| geo_off | `geo=0` | 2.42 | 8.16 | 0.94 | yes | 35,973 of 35,973 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| geo_off_horizon_off | `geo=0,horizon=0` | 2.62 | 12.69 | 1.14 | yes | 64,000 of 64,000 | 16.8 / 9.5 | not run: no machine (TQ-05) |
| layer2_on | `layer2=1` | 2.55 | 11.73 | 1.06 | yes | 35,973 of 63,429 | 36.5 / 18.9 | not run: no machine (TQ-05) |
| ms_shape | `ms=shape` | 2.41 | 2.56 | 0.93 | yes | 35,973 of 63,429 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| noise_64r8 | `noise=64r8` | 2.12 | 2.26 | 0.64 | yes | 35,973 of 63,429 | 30.0 / 17.0 | not run: no machine (TQ-05) |
| noise_128rgba8 | `noise=128rgba8` | 3.17 | 8.07 | 1.69 | yes | 35,973 of 63,429 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| exit_0.002 | `exit=0.002` | 2.59 | 9.57 | 1.11 | yes | 35,973 of 63,429 | 30.2 / 17.1 | not run: no machine (TQ-05) |
| exit_0.05 | `exit=0.05` | 2.48 | 8.16 | 1.00 | yes | 35,973 of 63,429 | 29.7 / 16.7 | not run: no machine (TQ-05) |
| shadow_slices_8 | `sslice=8` | 2.03 | 2.21 | 0.55 | yes | 35,973 of 63,429 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| composite_off | `composite=0` | 2.45 | 2.75 | 0.96 | yes | 35,973 of 63,429 | 29.9 / 17.0 | not run: no machine (TQ-05) |
| street_geo_off | `camera=street,geo=0` | 2.83 | 2.96 | 0.96 | yes | 45,120 of 45,120 | 26.8 / 13.1 | not run: no machine (TQ-05) |
| overcast_march4 | `cover=overcast,lmode=march,light=4` | 2.51 | 2.66 | 1.02 | yes | 35,973 of 63,429 | 33.1 / 61.3 | not run: no machine (TQ-05) |
| overcast_sslice8 | `cover=overcast,sslice=8` | 2.88 | 4.49 | 1.40 | yes | not counted | not counted | not run: no machine (TQ-05) |

### Table B: the base grid (WT-081 as written)

All runs: light marched (no shadow map), geometry skip off, rooftop camera, broken cover. "Double step in empty space" is the probe's `skip` key. The noise read is skipped where the bound is zero in every row, so **no row measures a march without a conservative bound**: a WX-29 style without one would cost more than any row here. Baseline 1.4825 ms.

| Scale | Steps cap | Light steps | Update | Double step in empty space | Flow | Viewport GPU p50 | Viewport GPU p95 | Cloud cost (p50 − baseline) | Fits 1.8 ms at p50 if the M1 were the target | Deck |
|---|---|---|---|---|---|---|---|---|---|---|
| 1/2 | 32 | 4 | every frame | off | off | 1.91 | 2.07 | 0.43 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | every frame | off | on | 2.12 | 2.32 | 0.64 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | every frame | on | off | 1.80 | 1.96 | 0.32 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | every frame | on | on | 2.01 | 2.18 | 0.52 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | 1-in-16 | off | off | 1.67 | 1.85 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | 1-in-16 | off | on | 1.73 | 6.41 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | 1-in-16 | on | off | 1.72 | 6.53 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 4 | 1-in-16 | on | on | 1.77 | 7.83 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | every frame | off | off | 1.97 | 6.65 | 0.48 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | every frame | off | on | 2.19 | 6.80 | 0.71 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | every frame | on | off | 1.86 | 6.53 | 0.37 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | every frame | on | on | 2.06 | 2.29 | 0.58 | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | 1-in-16 | off | off | 1.69 | 1.88 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | 1-in-16 | off | on | 1.74 | 1.90 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | 1-in-16 | on | off | 1.77 | 8.19 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 32 | 6 | 1-in-16 | on | on | 1.74 | 2.01 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | every frame | off | off | 2.37 | 2.57 | 0.89 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | every frame | off | on | 2.58 | 2.74 | 1.10 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | every frame | on | off | 2.06 | 2.25 | 0.58 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | every frame | on | on | 2.43 | 2.59 | 0.95 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | 1-in-16 | off | off | 1.81 | 2.02 | 0.33 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | 1-in-16 | off | on | 1.85 | 2.01 | 0.37 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | 1-in-16 | on | off | 1.73 | 1.90 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 4 | 1-in-16 | on | on | 1.81 | 2.03 | 0.33 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | every frame | off | off | 2.31 | 2.50 | 0.83 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | every frame | off | on | 2.65 | 2.91 | 1.17 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | every frame | on | off | 2.16 | 2.36 | 0.68 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | every frame | on | on | 2.56 | 2.82 | 1.07 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | 1-in-16 | off | off | 1.79 | 2.01 | 0.31 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | 1-in-16 | off | on | 1.85 | 2.02 | 0.37 | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | 1-in-16 | on | off | 1.76 | 1.95 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/2 | 64 | 6 | 1-in-16 | on | on | 1.84 | 2.01 | 0.36 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | every frame | off | off | 2.59 | 2.75 | 1.10 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | every frame | off | on | 3.06 | 3.26 | 1.58 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | every frame | on | off | 2.31 | 2.58 | 0.83 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | every frame | on | on | 2.84 | 2.98 | 1.35 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | 1-in-16 | off | off | 1.86 | 2.06 | 0.37 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | 1-in-16 | off | on | 1.92 | 2.08 | 0.44 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | 1-in-16 | on | off | 1.79 | 1.96 | 0.31 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 4 | 1-in-16 | on | on | 1.90 | 2.09 | 0.42 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | every frame | off | off | 2.65 | 2.80 | 1.17 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | every frame | off | on | 3.16 | 3.45 | 1.68 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | every frame | on | off | 2.37 | 2.55 | 0.88 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | every frame | on | on | 2.90 | 3.09 | 1.42 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | 1-in-16 | off | off | 1.86 | 2.04 | 0.38 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | 1-in-16 | off | on | 2.07 | 2.30 | 0.59 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | 1-in-16 | on | off | 1.83 | 2.02 | 0.35 | yes | not run: no machine (TQ-05) |
| 1/2 | 96 | 6 | 1-in-16 | on | on | 1.94 | 2.12 | 0.46 | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | every frame | off | off | 1.62 | 1.80 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | every frame | off | on | 1.75 | 1.99 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | every frame | on | off | 1.62 | 1.83 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | every frame | on | on | 1.67 | 1.87 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | 1-in-16 | off | off | 1.85 | 2.21 | 0.37 | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | 1-in-16 | off | on | 1.60 | 1.81 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | 1-in-16 | on | off | 1.59 | 1.82 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 4 | 1-in-16 | on | on | 1.74 | 1.98 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | every frame | off | off | 1.62 | 1.77 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | every frame | off | on | 1.70 | 1.86 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | every frame | on | off | 1.60 | 1.77 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | every frame | on | on | 1.67 | 1.84 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | 1-in-16 | off | off | 1.59 | 1.82 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | 1-in-16 | off | on | 1.61 | 1.83 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | 1-in-16 | on | off | 1.59 | 1.81 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 32 | 6 | 1-in-16 | on | on | 1.61 | 1.81 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | every frame | off | off | 1.72 | 1.89 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | every frame | off | on | 1.88 | 2.04 | 0.39 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | every frame | on | off | 1.68 | 1.83 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | every frame | on | on | 1.86 | 2.03 | 0.38 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | 1-in-16 | off | off | 1.65 | 1.87 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | 1-in-16 | off | on | 1.65 | 1.84 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | 1-in-16 | on | off | 1.66 | 1.87 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 4 | 1-in-16 | on | on | 1.64 | 1.84 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | every frame | off | off | 1.78 | 1.93 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | every frame | off | on | 1.93 | 2.11 | 0.45 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | every frame | on | off | 1.87 | 2.12 | 0.39 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | every frame | on | on | 1.89 | 2.07 | 0.41 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | 1-in-16 | off | off | 1.72 | 2.96 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | 1-in-16 | off | on | 2.44 | 7.99 | 0.95 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | 1-in-16 | on | off | 2.56 | 7.18 | 1.08 | yes | not run: no machine (TQ-05) |
| 1/4 | 64 | 6 | 1-in-16 | on | on | 2.14 | 7.22 | 0.66 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | every frame | off | off | 2.66 | 7.80 | 1.18 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | every frame | off | on | 2.08 | 2.26 | 0.60 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | every frame | on | off | 2.32 | 3.22 | 0.83 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | every frame | on | on | 2.03 | 2.19 | 0.54 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | 1-in-16 | off | off | 1.68 | 1.87 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | 1-in-16 | off | on | 2.64 | 7.16 | 1.16 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | 1-in-16 | on | off | 2.16 | 7.74 | 0.68 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 4 | 1-in-16 | on | on | 1.90 | 2.14 | 0.42 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | every frame | off | off | 2.35 | 3.04 | 0.86 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | every frame | off | on | 2.13 | 2.32 | 0.65 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | every frame | on | off | 2.49 | 6.01 | 1.01 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | every frame | on | on | 2.12 | 2.33 | 0.64 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | 1-in-16 | off | off | 2.58 | 7.48 | 1.10 | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | 1-in-16 | off | on | 1.76 | 1.94 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | 1-in-16 | on | off | 1.68 | 1.87 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |
| 1/4 | 96 | 6 | 1-in-16 | on | on | 1.76 | 1.96 | < 0.3 (noise) | yes | not run: no machine (TQ-05) |

### Reading the tables

- **At p50, every setting fits 1.8 ms if the M1 were the target, except the reference under overcast.** That one is 1.88 ms in the sweep and 1.89 ms direct, with the shadow map refreshed in full every frame.
  - Refreshing the shadow map in 8 slices (0.92 ms direct) or using 4 marched light steps instead (1.04 ms direct) brings overcast back under the share.
  - Next come RGBA8 noise volumes (1.69 ms) and 96 steps every frame with flow noise (up to 1.68 ms).
  - These are relative M1 figures and say nothing about the Deck (TQ-05). Only differences larger than the ±0.3 ms floor can be ranked.
- **Clear signals, larger than the noise:**
  - **Cover** drives the cost: clear 0.51 ms, broken 0.97 ms, overcast 1.88 ms. Noise reads per ray: 3.5, 17 and 39.
  - **Shadow-map refresh** is the most expensive part under overcast: 256² × 24 noise-reading steps every frame.
    - Refreshed in 8 slices it costs 0.55 ms (broken) and 0.92 ms (overcast, direct).
    - 4 marched light steps cost 0.64 ms (broken) and 1.04 ms (overcast, direct); 6 steps 0.74 ms (broken).
  - **Noise format:** 128³ RGBA8 combined at run time costs about +0.7 ms over 128³ R8 pre-combined. 64³ R8 (2 MiB to 0.25 MiB) reads 0.64 against 0.97 ms, right at the noise floor.
  - **Update cycle:** every frame 1.33 ms, 1-in-4 0.97 ms, 1-in-16 0.88 ms. 1-in-4 and 1-in-16 are within the noise of each other, which fits research 14 §4.1: at 1-in-16 the fixed passes (shadow, classify, reconstruct) dominate.
  - **Base grid at 1/2 scale, every frame:** cost rises with the step cap: 0.32 to 0.71 ms at 32, 0.58 to 1.17 ms at 64, 0.83 to 1.68 ms at 96.
  - At 1/4 scale, and with 1-in-16 at 1/2 scale, the cells are mostly at or below the noise floor. Some 1/4-scale cells are **not consistent**:
    - some cost more than their 1/2-scale twins;
    - some invert, for example 96 steps, 4 light steps, every frame: flow off 1.18 ms against flow on 0.60 ms;
    - several raw viewport times (1.59 to 1.62 ms) sit near the baseline.

    Read the 1/4-scale half of Table B as noise, apart from the "fits" column.
- **A trend, not resolved per cell:** in the 1/2-scale, every-frame base grid, the double step through empty space reads 0.2 to 0.3 ms cheaper and flow noise 0.2 to 0.5 ms dearer. Both are at or near the ±0.3 ms floor.
- **Below the noise floor:**
  - step rule;
  - early-exit threshold;
  - horizon skip;
  - multiple-scattering mode;
  - sun height;
  - the sky composite (`composite=0`: no difference);
  - the second (cirrus) layer, 1.06 against 0.97 ms;
  - geometry skip at street level, 0.80 against 0.96 ms, although it cuts the traced rays from 45,000 to 6,800 per frame.

### Memory per target (reference unless named)

| Texture | Size | Format | Memory |
|---|---|---|---|
| 3D noise | 128³ (64³ in `noise_64r8`) | R8 (RGBA8 in `noise_128rgba8`) | 2 MiB (0.25 MiB; 8 MiB) |
| Coverage map | 512² | R8 | 0.25 MiB |
| Flow map | 128² | RG16F | 0.06 MiB |
| Cloud shadow map | 256² | RGBA16F | 0.5 MiB (not made with marched light) |
| Sky mask | 640×400 | R8 | 0.24 MiB (geometry skip only) |
| Output (read by the sky) | 640×400 | RGBA16F | 1.95 MiB |
| History, two | 640×400 | RGBA16F | 3.9 MiB (not made when the update is every frame) |
| Trace colour | 320×200 (1-in-4); 160×100 (1-in-16) | RGBA16F | 0.49 MiB; 0.12 MiB (shares the output every frame) |
| Trace depth | 320×200; 160×100; 640×400 every frame | R32F | 0.24; 0.06; 0.98 MiB |
| **Total** | | | **9.65 MiB** reference; 9.10 at 1-in-16; 5.99 every frame; 15.65 with RGBA8 noise; 3.82 at 1/4 scale, marched light, 1-in-16 |

All of these fit the 40 MB cloud share of spec §5.11. The baked loops of WT-065 are not included.

### Callback order (research 14 §4.1, item 8)

- The probe runs at `EFFECT_CALLBACK_TYPE_PRE_OPAQUE`.
- **The depth prepass is available there.** The geometry skip, which reads the depth buffer in that callback, removed 27,000 of 63,000 rays per frame on the rooftop and 57,000 of 64,000 in the street.
- **The sky reads the cloud output in the right place:** the clouds appear behind the buildings and at the horizon (smoke-test image).
- **Not checked:** whether the sky reads this frame's output or the previous frame's. The probe never moves the camera or the clouds fast enough for one frame of lag to show.

### Sky radiance and globals (spec §15.3)

`radiance_check.tscn` checks this with a mirror sphere and a matte sphere lit only by the sky.
- **Changing a global that the sky shader reads changes the visible sky at once.**
- **It never refreshes the sky's radiance:** no change in reflections or ambient light after 90 frames, in all four process modes (`AUTOMATIC`, `QUALITY`, `INCREMENTAL`, and even `REALTIME`), on Metal and on Vulkan.
- Changing a material uniform of the sky refreshes the radiance in every mode.

**Consequence for WT-005 (WI-128):** globals alone never refresh the radiance, and a sky material uniform does. A stepped ambient refresh can therefore set a material uniform at the chosen step. Whether anything else refreshes it is **not tested**: the check has no light and its sky reads no `LIGHT0_*`, so a moving sun (which the real sky reads) may refresh the radiance on its own [unverified].

### Starting setting for WT-005

Start from the reference with the cloud shadow map refreshed in 8 slices. **The sliced shadow map is WT-005's default** (the user, 2026-12-03: "Use the sliced shadow map as WT-005's default."). 4 marched light steps remain a measured alternative (1.04 ms in overcast, direct).

| Setting | Start |
|---|---|
| Reconstruction | 1/2 scale |
| Update | 1-in-4 (2×2); try 1-in-16 once reconstruction holds at skate speed |
| Primary steps | cap 64, scaled with traced length |
| Light | **default:** cloud shadow map refreshed in 8 slices (the user's decision); alternative: 4 marched steps |
| Skips | map bound on, geometry skip on, horizon skip on, early exit at T < 0.01 |
| Noise | 128³ R8 pre-combined (64³ R8 if detail holds up), flow-advected (two phases) |
| Measured on the M1 (relative, p50) | **0.92 ms overcast with 8 slices (direct)**; 1.89 ms overcast with full refresh (direct, does not fit); 0.55 ms broken with 8 slices (sweep; a nearly empty sky); Deck: not run: no machine (TQ-05) |

## Log

- 2026-12-03 — Written after interview 23 (TQ-06).
- 2026-12-03 — Revision R1 of interview 23 (TQ-06): note fixed: WT-005 waits for this probe.
- 2026-12-03 — Research 14 §4 recommends what the probe builds and a base grid plus one-factor deltas (including a thin second layer, WX-28). Interview 20 revision R2 (WX-28 to WX-30).
- 2026-12-03 — Interview 23 revision R7 (TQ-27): build from research 14 and public material only; never open the Unreal checkout.
- 2026-12-03 — Briefing approved by the user: full pass structure of research 14 §4.1, base grid of 96 plus one-factor deltas (§4.2), probe kept in `tests/gpu/probes/cloud_probe/`, cost runs on Vulkan through MoltenVK (TQ-26). Status in_progress (Claude Opus 5.5).
- 2026-12-03 — Probe built and measured (Claude Opus 5.5): tables A and B, memory, radiance check, WT-005 starting setting. Finding 1 narrowed by vsync-on control runs: only uncapped frames break the timestamp pairs. The Timestamps Work item stays unticked (the user decides on the viewport metric). Checks: gdformat --check and gdlint on the probe scripts clean; headless import exit 0 with no errors (every probe kernel compiles); `cargo xtask check` ok; rheo_itest runner 0 failures. No Rust changed, so steps 1 to 4 and 6 were not needed. Status in_review.
- 2026-12-03 — The user accepted the viewport GPU time minus a no-cloud baseline as WT-081's cost metric ("Accept the metric"); Timestamps Work item ticked on that basis.
- 2026-12-03 — Review fixes (orchestrator): the baselines were re-measured directly (roof 1.49, street 1.865 ms; the bench-run baselines were about 0.4 ms too high), and the tables were rebuilt. Overcast at the reference (full shadow refresh) is now 1.87 to 1.88 ms and does **not** fit 1.8 ms. The viewport metric is marked [unverified] with a frame-time cross-check; fits are p50 only; skip and flow are a trend, not resolved; a direct check table was added; the radiance global was renamed `rheo_probe_sky_tint` and the check re-run; the noise hash was credited.
- 2026-12-03 — The user chose the sliced shadow map (8 slices) as WT-005's default light method: "Use the sliced shadow map as WT-005's default."
- 2026-12-03 — Fixes after a Fable reviewer subagent (read-only): "skip off" relabelled (the bound skip always runs; only the double step toggles); "broken" flagged as a nearly empty sky, overcast leads; callback order recorded (PRE_OPAQUE has depth; same-frame read not checked); radiance claim limited (light changes untested); frame counts, baselines (1.4825 and 1.8675 ms), the rays column and the evidence commit corrected; tables rebuilt.
- 2026-12-03 — Accepted by the user ("I accept WT-081 so now commit it and set it to done"). Status done; committed by the WT-081 session at the user's request.

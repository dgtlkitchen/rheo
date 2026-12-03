# Research 12: FluidNinja LIVE-2, performance and gas effects

A second read of FluidNinja, asked for on 2026-12-03 ([interview 22](../../interviews/22_fluid_field_gas.md)). It adds to [research 06](06_fluidninja.md) and does not repeat it. The questions: why is it fast on mid-range cards, and could one field of our own carry steam, smoke, clouds and rain as well as water?

**Sources.** The LIVE-2 [manual](https://majorsmash.github.io/fnl-docs-v2/manual/ninjalive2-manual/) (M) and [parameter reference](https://majorsmash.github.io/fnl-docs-v2/parameters/) (P), read through a fetch agent that summarises. Re-check a number at the source before a design depends on it. Godot facts marked "4.7.2 editor" were read from ClassDB.

## Why it is fast

| Reason | Detail |
|---|---|
| The sim is 2D | The default grid is 256 x 256, about 65 thousand cells. A 128³ 3D grid has about 2.1 million, 32 times more |
| Parts run below grid size | Paint buffer at 1/2, field buffer at 1/4. For RTX 3050-class cards the manual advises 1/4 to 1/6 and 1/6 to 1/8 (M §12.4) |
| The pressure step carries over | Pressure is a feedback buffer that fades (`PressureFeedback`), blurred with kernels of 5 to 15 texels (P.5.2). No iteration count or method is stated. Our reading: the solve is spread over frames. **Confirmed 2026-12-03** by the source study ([research 13](13_fluidninja_source_study.md) §2): a warm-started separable blur with a leak, with the projection one step late |
| Small window, passive outside | Only the area near the action is simulated |
| Sleep and rate LOD | Pause when not visible, wake by proximity, 60 to 30 sim steps per second by distance (off by default) |
| Inputs stay on the GPU | Hashing, painting and field sampling run on the GPU; bodies and bones are collected on the CPU (M §12.5, §15.1) |
| Painter-only mode | Skips the solver entirely |
| Detail is faked | Sim velocity moves a fine noise texture. Volumes treat 2D density as a height field |

## Figures

No page states a display resolution, and most figures come from videos with no stated build type.

| GPU | Scene | Figure | Source |
|---|---|---|---|
| RTX 3080 | Camera-facing smoke, 512² | sim 0.2 ms; drawn as a self-shadowed 512 x 512 x 128 volume 2 ms | M §12.0 |
| RTX 3080 | Creek water, 2048² | sim 1.2 ms; heavy water shading and whitewater 3 ms | M §12.0 |
| GTX 1070 | The same smoke on four flat camera-facing planes | 300 FPS | M §12.0 |
| GTX 1070 | The same water, reduced | 120 FPS | M §12.0 |
| GTX 1070 / Steam Deck | Fog volume without self-shadows | 200 FPS / 45 FPS | M §12.5 |
| Steam Deck | Said next to the simple-painter figure; the scene is ambiguous | 60 FPS | M §12.5 |
| RTX 3050 Ti (laptop) | All test levels | only a comparison: a desktop GTX 1070 was 10 to 25 % faster | M §12.1 |

The manual's own lesson: drawing usually costs more than the sim, up to ten times.

## Gas, clouds and rain in FluidNinja

- **Smoke, steam and fire** use the same 2D solver on an upright, camera-facing plane. A cubic interaction volume lets bodies in front of and behind the plane stir it (P.1.0.10). There is no fire renderer; fire is emissive colour from density plus sparks.
- **The cheap smoke renderer** (its own smoke volume) is drawn on a camera-facing plane in the translucent pass, with self-shadow from one light and an unlit mode for low-end machines (M §11, §12.5).
- **Clouds and fog** use density as a height field with 3D noise advected by velocity, through Unreal's volumetric cloud, fog and heterogeneous volume systems (M §11). Godot has no counterpart to the first or the last.
- **Rain** is not mentioned in the pages read. Snow appears only as level names.

## What this means for us

| Effect | Fit | Where the plan stands |
|---|---|---|
| Ripples, wakes, floods, blood | Fits | Accepted (AQ-07, AQ-15, AQ-28) |
| Wet ground, tracks in snow | Fits, painter and wet channels | Accepted, after v1 (AQ-37, WI-222) |
| Litter, plants, banners moved by the field | Fits, velocity readers | Accepted (AQ-14) |
| Steam, smoke, crash dust, exhaust | Fits well, but needs a new kind of container: upright, camera-facing, with buoyancy | **Gap.** Mist and steam exist only as fog volumes (AQI-024, WI-110) |
| Fire | Possible with the same container plus emissive colour | Not in any plan |
| Rain in the air, falling snow | Poor fit: drops do not behave as a fluid on a grid | Stateless streaks (WX-23). The field takes their ripples and wetness |
| Sky clouds | Poor fit: a live sim has history, so it is not a pure function of seed and time, and a small window cannot cover a sky | Ray-marched from one cloud map (WX-10, WX-14, WX-20). Flow detail mapping and baked tiling loops can still be borrowed |

**The Deck gap.** Volumetric fog is off on the Deck preset (render §3), and mist and steam exist only on tiers that have it. So the Deck has no steam in the current plan. A camera-facing smoke card with its own short ray-march in a spatial shader does not need volumetric fog. Its cost is unmeasured and it is overdraw-bound, which hurts most when the camera is close.

## Godot notes

- Compute on the main rendering device with `Texture2DRD` is the same base the water field uses ([research 09](09_godot_water_and_engine.md)).
- Global shader parameters allow `sampler2D` and `sampler3D` (4.7.2 editor: `GLOBAL_VAR_TYPE_SAMPLER2D`, `GLOBAL_VAR_TYPE_SAMPLER3D`). `Texture3DRD` exists. This settles an open point of research 09.
- Not checked: the cost of a ray-marched smoke card in Godot, and its sorting against other transparent surfaces and the water.

## Clean room

We build from published techniques (grid fluid solvers, Poisson filters, flow mapping, flipbook blending) and from our own measurements. This note was written from public pages only. On 2026-12-03 the owned FluidNinja files were studied for their techniques ([research 13](13_fluidninja_source_study.md)). No FluidNinja code, shader, kernel weight, constant, texture, preset or name is copied, nothing of theirs enters our repositories, and the plugin does not use its name. Parts of the products carry a ShareAlike licence header and are never ported. LIVE-2 is Windows only, so it was still not run here.

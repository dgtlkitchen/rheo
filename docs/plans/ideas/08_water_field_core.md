# Ideas 08 · Water: the shared field and its core

The heart of the plugin (AQ-07): one fluid field in a window that follows the action, read by many outputs.

**Sources.** `R06#3` means idea seed 3 in [research 06](../research/06_fluidninja.md); `R09 §B` means a section of [research 09](../research/09_godot_water_and_engine.md). `AQ-nn` is a decision in [interview 21](../../interviews/21_water_system.md). `WI-nnn` and `WX-nn` are the weather ideas and decisions of this plan ([README](../README.md)); water and weather are one plugin (AQ-09).

**Status values:** `new` · `accepted (AQ-nn)` · `accepted-later (AQ-nn)` · `discarded (AQ-nn)` · `merged (into id)`.

| ID | Idea | From | Status |
|---|---|---|---|
| AQI-001 | **One shared field, many readers.** A small compute core owns a few textures: velocity, height, wetness, and foam or dye. Water surfaces, street materials, particles, fog, foliage and litter only read them, through global shader parameters that also give the window's origin and size | R06#2, R09#1, R10#1 | accepted (AQ-07) |
| AQI-002 | **A follow window with world-pinned content.** The window follows an anchor in whole-cell steps and shifts its content by the same step, so ripples and wet marks stay where they happened | R06#1, R09#2 | accepted (AQ-07) |
| AQI-003 | **The anchor belongs to a view, never to "the player".** The gameplay camera, the replay camera and the clip camera each name an anchor. Global shader values are one set per project, so one view shows the field at a time (the limit in WI-618) | WI-011, WI-618 | accepted (AQ-13) |
| AQI-004 | **Fixed containers beside the follow window.** A fountain basin, a pool or a hydrant patch gets its own small grid with an activation distance, a pause when unseen and a lower step rate when far. It starts from a saved snapshot, so it looks alive on first sight | R06#11 | accepted (AQ-14) |
| AQI-005 | **A container atlas.** All fixed containers live in one atlas texture, with a level of detail by distance, so twenty puddles and basins cost one texture and one dispatch | R08#2 | accepted (AQ-14) |
| AQI-006 | **A disturber list as the only body input.** Each tick the game hands over plain data: capsules and spheres with position, radius and velocity for wheels, board, ragdoll bones, props and vehicles. The plugin draws them into force and obstacle textures. No physics type appears in the interface | R09#3, R07#3, R08#5 | accepted (AQ-13) |
| AQI-007 | **Line splats between ticks.** A disturber is drawn as a segment from its last to its current position, so a fast board leaves a continuous wake and not dots | R06#8 | accepted (AQ-13) |
| AQI-008 | **Stir-only sources and speed gates.** Each source says whether it adds matter or only stirs, and is ignored below a speed threshold. A rolling wheel stirs a puddle, a slamming body adds a ring, a resting body adds nothing | R06#7 | accepted (AQ-13) |
| AQI-009 | **The determinism firewall.** Sources that add water (a splash, a jet switching on, a spill starting, a bleed) come from simulation events with tick stamps. The field writes only to presentation. Nothing reads the field back into gameplay | R06#15, R09#9, R10#3 | accepted (AQ-06, AQ-11) |
| AQI-010 | **The time contract.** The field steps on simulation time with a fixed internal step and a step cap. Slow motion, hit-stop and pause scale it. A seek resets the field and replays the last few seconds of recorded events as a warm-up | R10#14 | accepted (AQ-11) |
| AQI-011 | **Passive first, field on top.** Every water and wet material has a passive pattern (tiling flow, noise, a baked loop) and blends in field data only inside the window, with an edge fade. Nothing pops when the window moves on | R06#3 | accepted (AQ-13) |
| AQI-012 | **Two modes on one solver.** Sparse: ripples and foam on an existing water surface (puddle, canal, pool). Dense: the height is a thin water sheet that runs over a baked ground height (a hydrant into the street). Same code, different feedback values | R06#9 | merged (into AQI-013) |
| AQI-013 | **Three solver layers, added in order.** (1) A wave-equation ripple layer, cheap and everywhere. (2) A velocity layer that carries foam, dye and detail. (3) Shallow water with the pipe model, only inside bounded flood patches | R10 matrix, R09 §A | accepted (AQ-15) |
| AQI-014 | **One baked top-down map of the district, many uses.** Ground height and an obstacle mask per chunk, made offline. The field uses it for collision and downhill flow, puddles use it for low spots, and it is the same bake as the weather plan's cover map (WI-202) | R06#10, R07#2, R08#1, R10#6, WI-202 | accepted (AQ-16) |
| AQI-015 | A live top-down capture around the anchor for things that move (a bus, a fallen wall) and for projects with no bake (WI-203) | R09#6, WI-203 | discarded (AQ-16) |
| AQI-016 | **Flow detail mapping instead of resolution.** The field stays at 256 to 512 cells; its velocity moves a fine normal, foam or caustic texture. Most of the visible detail comes from this layer | R06#14, R07#4 | accepted (AQ-13) |
| AQI-017 | **Compute shaders on the main rendering device.** The textures are shared with materials through `Texture2DRD`. No native code and no binaries per platform (in line with WI-614) | R09 §B | accepted (AQ-13) |
| AQI-018 | A second back end to compare in a spike: texture blits with a custom shader (`DrawableTexture2D`, new and experimental in 4.7) or a SubViewport ping-pong, in case compute is fragile on some GPU | R09#15 | accepted-later (AQ-13) |
| AQI-019 | **Quality tiers:** grid size, step rate, staggered updates (one layer per frame) and the number of readers. The Deck runs a small grid at half rate | R09#16 | accepted (AQ-12) |
| AQI-020 | **A floor tier with no solver.** If compute is missing or too slow, everything falls back to authored data: flow maps, ripple loops and painted stamps for trails. Every water feature must look right at this tier | R06#4, R10#15 | accepted-later (AQ-13) |
| AQI-021 | **Wet memory.** A slow wetness channel that dries over time. Cells that leave the window are saved into a coarse district-wide map, so a wet street is still wet when the view comes back | R06#5, R09#8, WI-002, WI-220 | accepted (AQ-14, AQ-37) |
| AQI-022 | **Weather writes into the same field.** Rain adds ripples and raises wetness, wind pushes the velocity layer. The field replaces the weather plan's separate ripple and trail textures (WI-212, WI-222) | AQ-09, WI-212, WI-222 | accepted (AQ-13, AQ-37) |
| AQI-023 | **The field moves the street.** Leaves, litter, steam, banners and plants read the velocity layer in their vertex shaders, so one splash moves the things around it | R09#17 | accepted (AQ-14) |
| AQI-024 | Mist and steam read the field: small fog volumes near spray and over warm wet streets, on the tiers that have volumetric fog | R09#12 | accepted (AQ-14) |
| AQI-025 | A debug-only readback of the field for tools and tests, marked as late and never exact | R08#10 | accepted (AQ-31) |

## Questions raised when the ideas were written

Most were answered in interview 21. The rest are settled by the spikes (WT-031 to WT-034) or by the task that builds the idea.

- **Window size and cell size.** FluidNinja defaults to 256² (R01). At skate speed (10 to 15 m/s) a 32 m window is crossed in about two seconds. How large must the window be, and does it lead the anchor along its velocity?
- **How many windows?** One for the gameplay view only, or a second for split screen and for the clip renderer?
- **AQI-013:** is the pipe-model layer in the first version, or do ripples and velocity come first?
- **AQI-014 against AQI-015:** bake only, or bake plus live capture?
- **AQI-017 against AQI-018:** which back end, decided by a spike on Metal, Vulkan and D3D12.

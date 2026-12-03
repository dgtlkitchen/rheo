# Research 06: FluidNinja

FluidNinja is a family of Unreal Engine tools by Andras Ketzer built on one idea: a cheap 2D grid fluid sim whose density and velocity buffers drive 3D-looking surfaces, volumes, particles and foliage.
LIVE runs the sim at runtime in a small window that follows the player, and blends to passive (non-simulated) patterns outside that window.
VFX Tools runs the same kind of sim in the editor and bakes it to small flipbooks, flowmaps and player materials.
LIVE-2 (released autumn 2026, UE 5.6+, Win64 only) is a full rewrite on Niagara Grid2D sim stages; LIVE-1 (UE 4.26 to 5.8) was a Blueprint + material + render-target chain.
For us the transferable part is the architecture (windowed sim, shared buffers, passive fallback, painter mode, bake vs live), not the code; the sim is cosmetic, non-deterministic and not replicated.

Research date: 2026-12-02. Stage: idea collecting.

**How claims are marked.** `(verified: KEY)` means the claim was read on the page behind that key in [Sources](#sources) during this research. `(unverified/from memory)` means it was not confirmed on a fetched page. Pages were read through a fetch tool that summarises; numbers were copied from those summaries, so re-check a number at the source before a design depends on it. The VFX Tools manual PDF was read directly as extracted text.

## What it is

- Two products plus a small player:
  - **FluidNinja LIVE**: responsive, non-baked sim that runs with the game. Meant to be placed in the game in numbers, as local containers for character and area effects. (verified: VFXM ch. 1; FAB-LIVE)
  - **FluidNinja VFX Tools**: an editor-only tool level. It bakes sims to flipbooks, flowmaps, vector fields and "container" player materials. It does not run with the game. (verified: VFXM ch. 1)
  - **NinjaPLAY**: the flipbook player as a standalone item. (verified: FAB-VFX)
- The author's own rule for choosing: hundreds of candles in a church need baked; a flame on the player's hand or a portal that reacts needs live. Both can be combined. (verified: VFXM ch. 1)
- LIVE covers water, fog, smoke, clouds, fire, sand and snow with one mechanism. (verified: FAB-LIVE)
- **LIVE-1**: plugin-like content, "blueprints (CPU) + materials (GPU)". Minimum UE 4.26; latest v1.9.54 targets UE 5.4 and works on 5.5 to 5.8. Tested over the years on Android, VR, PlayStation, Xbox, Linux and iOS. (verified: M2 ch. 15)
- **LIVE-2**: legally an upgrade for LIVE-1 owners, in content a new piece of software. It is a project folder, not a plugin, and is mostly Niagara wrapped in Blueprints, no C++. First version v2.0.0.56, minimum UE 5.6, works on 5.7 and 5.8. Win64 only for now; more platforms are planned. (verified: M2 ch. 15; 80LV-MUD)
- On Fab one listing holds both: choosing UE 5.5 or lower downloads LIVE-1, 5.6 or higher downloads LIVE-2. (verified: M2 ch. 15)
- Release date of LIVE-2 is not consistent across sources: the Fab listing says September 2026, a CG Channel post is dated 3 September 2026 (page itself returned 403, date seen in search results only), CGWORLD says 16 October 2026. (verified: FAB-LIVE; CGW)
- Development history of LIVE-2: sources give the development time as two years (said in December 2024) and three years (said at release). Pre-alpha videos appeared from December 2024; a closed alpha and a Discord beta ran through 2025. (verified: 80LV-PRE; 80LV-GAPS; FAB-LIVE)
- Price on Fab at research time: LIVE 138.13 EUR, VFX Tools 92.08 EUR, both before tax. Earlier marketplace prices were 49.99 USD (early 2021) and 74.99 USD (mid 2021). (verified: FAB-LIVE; FAB-VFX; 80LV-TUT; 80LV-14)
- LIVE-2 is free for non-commercial use (students, hobbyists) through the author's Discord server; commercial use is bought on Fab. VFX Tools has a free student version the same way. (verified: CGW; FAB-VFX)
- Licence tier details on Fab could not be read (the page showed a tier selector without content). An 80.lv article mentions that large companies need a "tier-2" Fab licence. (verified: 80LV-GAPS; tier contents unverified)
- Reference users named by the author include Clair Obscur: Expedition 33, Dune: Awakening, High on Life 2, Stellar Blade, Kena, Wuthering Waves and others. (verified: M2 ch. 16)
- No 3D solver was found announced anywhere. The stated philosophy stays "2D sim drives 3D visuals". Announced or hinted next steps: better particle output "in later releases such as LIVE 2.1", more platforms, an LLM answer bot and an MCP plugin for agent-driven setup. (verified: M2 ch. 2.10, 15, 17)

## Simulation core

- It is a 2D Eulerian grid solver of the Navier-Stokes family. The VFX Tools manual calls it a material based implementation of the Navier-Stokes fluid model. (verified: VFXM ch. 1)
- **LIVE-1 / VFX Tools implementation**: a chain of materials that feed each other through render targets, driven by Blueprints. LIVE-1 exposed density, velocity and pressure buffers as RenderTargets. (verified: M2 ch. 15.1; 80LV-14)
- **LIVE-2 implementation**: the solver runs fully on the GPU as Niagara Simulation Stages on Niagara Grid 2D structures, inside one Niagara System called the Live Niagara Core. Stages can be switched off with static switches. (verified: M2 ch. 2.3, 12.5, 15.1)
- **Buffer layout in LIVE-2** (three buffers, the contract every output reads):
  - PaintBuffer RGBA: paint velocity (RG), paint density (B), height field (A).
  - VelocityDensityBuffer RGBA: sim velocity (RG), density (B), wet map (A).
  - PressureDivergenceBuffer RG: pressure (R), divergence (G).
  (verified: M2 ch. 4.9)
- **Pipeline order** as the manual describes it: detect overlaps, map object positions to the sim plane, paint position and velocity into the paint buffer, drive the sim with that density and velocity, hand the raw buffers to surfaces, volumes and particles. (verified: M2 ch. 4.1)
- **Resolution**: default 256 x 256, non-square allowed (ResolutionX/Y with matching extents). Demos use 512 for smoke and 2048 for water; LIVE-1 advertised up to a 4K container. Changing resolution changes the look of the dynamics, so the manual says to tune it once and leave it. (verified: PARAMS; M2 ch. 12; 80LV-14)
- **Sub-resolution buffers**: the paint buffer runs at 1/2 and the field buffer (SDF, spline, height) at 1/4 of sim resolution by default. Both are the main low-end tuning knobs. (verified: PARAMS; M2 ch. 12.4)
- **Named solver controls** (no solver equations are published):
  - `Divergence` 0 to 1, described as controlling vorticity and turbulence.
  - `PressureFeedback`, `DivergenceFeedback`, `VelocityFeedback` (default 0.99): how fast the previous frame's value fades. Lower velocity feedback gives a viscous feel.
  - `DensityAccumulation` (default 0.85): density feedback; the sparse/dense switch (see Outputs).
  - `VelocityClamp` (default 5).
  - `SimSpeed`: changes the neighbour sampling distance. The docs call it a faux method; it does not add sub-steps.
  - `EnableCrudePressureSolver`: cheaper pressure solve for quality loss.
  - `KernelIndexOffset`, `KernelMult` (experimental): Gaussian kernel size used by the pressure solver.
  - `SimEdgeBounciness`: reflection at edges and collision masks.
  - Edge masks for pressure, paint, velocity/density and wet map: fade values to zero near the buffer border.
  - Noise injectors: velocity direction noise, velocity amplitude noise texture, density noise texture.
  (verified: PARAMS)
- No parameter named vorticity confinement, advection scheme or pressure iteration count appears in the LIVE-2 parameter list. The kernel parameters suggest the pressure step is a wide-kernel blur style solve rather than many Jacobi iterations. (inference from PARAMS; **confirmed 2026-12-03** by the source study, [research 13](13_fluidninja_source_study.md) §2: a warm-started separable blur with a leak, no iterative solve)
- VFX Tools does expose an `Iterations` slider, to be lowered for very large canvases such as 2K, plus `Turbulence`, velocity `Offset`/`Rotate`/`Amplify`, input and output density weights. (verified: VFXM ch. 10)
- The classic recipe (semi-Lagrangian advection, divergence, Jacobi pressure iterations, gradient subtraction, vorticity confinement) is what LIVE-1 most likely did in its material chain. No fetched page confirms the exact steps or iteration counts. (unverified/from memory; **corrected 2026-12-03** by [research 13](13_fluidninja_source_study.md) §6: LIVE-1 offers two pressure solvers, an iterative relaxation and the same separable blur as LIVE-2)
- **Viscous fluids** (mud, blood) are the same solver with other numbers, for example Divergence 0.04, VelocityFeedback 0.9, DensityAccumulation 1.225, SimSpeed 10, VelocityClamp 50. (verified: M2 ch. 8.3)
- **Not deterministic.** The VFX Tools manual says its sims are non-deterministic and influenced by random factors. LIVE adds variable sampling rates, visibility pauses and noise. LIVE is also not replicated in multiplayer; only actor transforms are synced and each client runs its own sim. (verified: VFXM ch. 10; M2 ch. 14.10; FAB-LIVE)

## Sim areas and scaling

- **Three nested layers**: Live Niagara Core (the solver), Live Component (wrapper: caching, presets, input collection, output distribution, 323 parameters), Live Actor (wrapper with two trigger boxes, usually attached to the player). (verified: M2 ch. 2.3 to 2.5)
- **Sim area** is set in metres by `ExtentsXYZ` (default 5 x 5 x 1). X and Y are the simulated plane; Z is the height slab in which point inputs count. Never scale or rotate the actor to resize; change extents and resolution together. (verified: PARAMS; M2 ch. 4.5, 8.2)
- **Three separate volumes**, each with its own size:
  - Sim area: where the grid is.
  - Interaction volume (default 5 x 5 x 1 m): collects overlapping primitives and bones on the CPU.
  - Activation volume (default 50 x 50 x 50 m): wakes the sim when an activator (pawn, camera, vehicle, physics body or one named actor) is inside; leaving shuts it down and clears buffers.
  (verified: PARAMS; M2 ch. 4.4, 12.3, 14.5)
- **The follow trick.** The sim is a small finite window attached to the pawn. Outside it, the same materials show passive patterns. (verified: M2 ch. 15.1; FAB-LIVE)
  - The window moves in quantised steps (`QuantizerStepSize`, default: automatic offset, 1-unit step). LIVE 1.7 release notes describe this as the local solver moving in large discrete steps. (verified: PARAMS; ITCH-17)
  - When the window steps, buffer content is offset the other way so painted and simulated data stays pinned to world positions (`TextureOffsetAutomatic`). The alternative pins buffers to local space (`NoSimBufferOffset`). (verified: M2 ch. 4.5)
  - `VeloFromSimAreaMotion` adds inverse velocity when the window moves, so a local-space sim (torch flame in the hand) shows inertia. (verified: PARAMS; M2 ch. 4.5)
  - The display surface is large and world-locked; the sim is small and moving. Every output material gets sim position and size each tick (`TraceMeshPos`, `TraceMeshSize`) to map the buffer onto the display. (verified: M2 ch. 4.8, 4.9)
  - Edge masks fade the sim to nothing at the window border, so the hand-over to passive patterns has no seam. (verified: PARAMS)
- **Five transform recipes** are documented: world-facing in world space (lakes, low fog; common), world-facing rotatable in world or local space (rare), local density with world velocity (moving containers), and camera-facing with world density and velocity (hand-held torch; common). (verified: M2 ch. 4.5)
- **Camera-facing mode** turns the 2D sim towards the camera for flames, smoke and explosions. (verified: PARAMS; M2 ch. 1)
- **Wrap mode**: `SimAreaClamp = false` makes the sim tile. VFX Tools uses the same idea to bake a small tiling patch that covers a whole sky or ground-fog layer. (verified: M2 ch. 8.4; VFXM ch. 22.4)
- **Many containers**: several Live Actors can run at once. Stress levels in the project hold 49 fluid containers and 65 simple-painter containers. A typical setup is one Live Actor plus one to four external systems. (verified: M2 ch. 2.1, 12.1)
- **LOD and sleep**:
  - Activation by proximity (above).
  - `PauseSimWhenNotVisible` with a 0.2 s delay: sleeps when the camera looks away or the sim is occluded. (The manual lists its default as 0 in one place and 1 in another.)
  - Distance-based sampling rate: between a near and far bound (defaults 2000 and 5000, units not stated) the sim tick rate drops in 5 steps from `MaxSamplingFPS` 60 to `MinSamplingFPS` 30; the manual's example is a 60 FPS game running the sim at 10 cycles per second.
  - External mesh grids have their own distance LOD (`LODsensitivity` 0 to 3).
  (verified: M2 ch. 12.3, 12.4; PARAMS)
- **Simple Painter Mode** skips the solver and shows the paint buffer directly. It is the cheapest mode and is used for footprints, tracks and trails. (verified: PARAMS; M2 ch. 4.1)
- **Sim cache**: the three buffers can be saved as one-frame snapshots and a sim can start from them. A top-down height capture can be baked the same way. (verified: M2 ch. 7.3, 7.4)

## Inputs

Inputs fall into two classes. This split is the most useful concept in the manual.

**Points** (position plus velocity, drawn as brushes; work anywhere inside the height slab, cannot describe shape):

- Object pivots and skeletal mesh bones. Collected on the CPU by the interaction volume, by collision class or by tag. Bone lists should be named explicitly; tracking all bones is flagged as slow. Safe range 10 to 200 points. (verified: M2 ch. 4.2, 5.8, 12.5; PARAMS)
- Particles, through Niagara Data Channels. Highest throughput: 1K is cheap, 10K is the real-time limit. (verified: M2 ch. 5.6, 12.5)
- Destructible chunk pivots from Chaos (trailing, breaking, collision events). Safe range 10 to 500. (verified: M2 ch. 5.7, 10.4, 12.5)
- Mouse or touch. (verified: PARAMS)
- Points are binned into a hash grid (default 16 x 16 cells, one cell per metre, caps of 16000 per area and 256 per cell). (verified: PARAMS; M2 ch. 12.5)
- A ragdoll note in the parameter docs: a pawn that turns into a ragdoll switches its collision off, so there is a flag to keep tracking such objects, and a second capsule is advised so a ragdoll triggers on entry. (verified: PARAMS)

**Fields** (sampled per grid cell, only where the object crosses the sim plane):

- Static mesh distance fields, by tag. The scalar SDF is sampled and its gradient is injected as velocity, which makes water flow around and away from shapes. The same SDF can act as a dynamic collision mask. (verified: M2 ch. 4.3, 5.2; 80LV-SDF)
- Destructible chunk SDFs (currently leaks memory in UE 5.6 to 5.8, practical for cinematics only). (verified: M2 ch. 10.5, 14.7)
- Splines give a flow direction field for rivers; horizontal and vertical curvature scale flow and rapids speed. (verified: M2 ch. 5.3, 9.4; PARAMS)
- Terrain height: read from Landscape directly, or from a Runtime Virtual Texture, or from a top-down scene-capture depth image for mesh-only terrain. Slope becomes downhill velocity (`VeloFromLandscapeGradient`). (verified: M2 ch. 2.12, 5.4, 6.2; PARAMS)
- Bitmaps and render targets: density, velocity, or both in one texture; a static collision mask texture. (verified: M2 ch. 5.1)
- Skeletal meshes cannot produce fields; the advice is to parent static meshes to bones. (verified: M2 ch. 4.3)

**Brush controls** worth noting: per-source brush size, size from object bounds, strength, hardness, persistency; velocity multiplier, power and clamp; lines drawn between successive points for fast movers; kill brush below a velocity; selectively drop density but keep velocity (stir without adding matter); fade brush by height; eraser and inverse brush; position, density and velocity noise; "puncture". (verified: PARAMS; M2 ch. 8.1, 8.4)

**Direct forces**: uniform velocity in X, Y, Z for wind or current, in sim or world axes. (verified: PARAMS)

**What LIVE-2 removed from LIVE-1**: CPU line tracing to project world positions into sim space, and the "trace mesh" object, which the author says caused many problems. Projection, velocity computation and the quantiser now run on the GPU. (verified: M2 ch. 15.1)

**VFX Tools inputs**: Niagara or Cascade particle systems captured from a fixed view as density, bitmaps, and a real-time mouse painter. The painter's velocity option is described in the manual as the seed of the later LIVE product. (verified: VFXM ch. 11 to 13)

## Outputs

- **Output materials are compositors.** They mix sim buffers, parameters, noise and passive pattern generators. About seven base materials (decal, foliage, surface, cloud, fog, heterogeneous and smoke volume) and three base functions (surface, volume, water) sit under hundreds of instances. (verified: M2 ch. 2.15)
- **Direct Drive**: the component creates dynamic material instances, assigns them to tagged target objects and pushes buffers plus sim position and size every tick. Niagara targets receive the same as user parameters. Buffers can also be written to on-disk render targets for manual wiring. (verified: M2 ch. 4.8, 4.9)
- **What each buffer is used for**: velocity accelerates particles, bends foliage and drives flowmaps; density is a height map for volumes or an alpha mask; pressure drives vertex displacement and refraction. (verified: M2 ch. 4.9)
- **Flow detail mapping**: sim velocity advects a static detail or noise texture, masked by density. This is where most apparent detail comes from; the sim itself stays low resolution. (verified: M2 ch. 2.15, 4.10)
- **Water**:
  - Sparse setups (`DensityAccumulation` at or below 1): a flat or spline water mesh already exists; the sim adds ripples, wakes and foam detail on top. Used for lakes, rivers, flat water.
  - Dense setups (above 1): density is the water itself, effectively a 1-bit mask, flowing downhill over the height field and pooling against a clamp height. Used for creeks, flooding, mud, blood. Less ripple and foam detail.
  - Wet map channel that dries over time (`WetmapFeedback` 0.93).
  - Caustics, including flow-advected caustics, and refraction.
  - Unreal's Single Layer Water shading model is the usual render step for the composite material.
  - Experimental coastal wave generator from the landscape gradient; bitmap-driven and passive tile-map waves as alternatives.
  (verified: M2 ch. 6.1 to 6.4, 9.3; PARAMS; 80LV-RIVER; 80LV-CAUST)
- **Beyond the sim area**: "Surface Aligned Meshes" is a GPU-spawned grid of tiles that follows terrain height, with sim-driven patterns in the centre and passive tile maps outside. The same utility places foliage. (verified: M2 ch. 2.8, 6.3)
- **Rivers**: a spline mesh generator clones a mesh along a spline. Passive patterns use local UVs so they follow the curve; sim-driven visuals use world UVs; the material blends both. Currents are masked at the bank by height or RVT. (verified: M2 ch. 2.11, 9.1 to 9.6)
- **Volumes**: fog (cheap, laggy, 10 m to 1 km), cloud (0.5 km and up), heterogeneous volume (1 m to 1 km, self-shadowed, expensive), and a custom unlit-capable smoke volume for low-end. Density is treated as a height field or extruded; velocity advects 3D noise. Volumes can follow terrain. (verified: M2 ch. 11)
- **Fake 3D on flat cards** from the older toolset: parallax occlusion mapping and 2D ray marching with Beer-Lambert absorption for self-shadowed smoke. (verified: M2 ch. 4.10; 80LV-DEPTH)
- **Ground traces**: sand, snow and mud tracks, usually simple painter mode into a landscape material. (verified: M2 ch. 2.1, 2.7; FAB-LIVE)
- **Particles** read sim buffers; surface-aligned particles sit on terrain plus water height. Marked experimental: particles cannot yet leave the surface, so real splashes are a known gap. (verified: M2 ch. 2.10)
- **Not provided**: buoyancy, a waterline effect, and proper underwater post-processing. Workarounds are listed, none is good. (verified: M2 ch. 14.8, 14.9)
- **Pairing with other water systems**: forum users describe FluidNinja as a VFX layer with decent water effects that is best paired with a dedicated water system; Fluid Flux is seen as the stronger choice for whole water bodies (2D shallow water), Oceanology for oceans and multiplayer. (verified: FORUM-CHOOSE; FORUM-NIAGARA)
- Specific integration with Epic's Water plugin could not be confirmed on a fetched page. LIVE-1 use-case levels that sit on Water-plugin lakes and oceans are remembered but not verified. (unverified/from memory)

## Baking (VFX Tools)

- Version 1.8.54 for UE 5.4; manual last updated 7 June 2024. (verified: VFXM p. 1; FAB-VFX)
- It is one GUI on a dedicated level with modules: the sim core, a painter, NinjaFlow (animate any texture with velocity maps), NinjaFields (velocity maps to 3D vector fields), and config. (verified: VFXM ch. 6)
- **Bake flow**: press record; frames are captured into an atlas (for example 256 x 256 canvas, 16 frames, 4 x 4 atlas at 1024 x 1024). A baked-sequence viewport plays the result next to the live sim for comparison. Record again for another take; only takes marked for saving are kept. (verified: VFXM ch. 8, 10)
- **Controls**: frame range, record every N-th frame (2 to 5 smooth, above 12 looks like stop motion), loopback (crossfade the end into the start for a loop), atlas or image sequence, mask velocity by density. (verified: VFXM ch. 10)
- **Outputs**: a density flipbook, a velocity flipbook at lower resolution (`VelocityMapDownscaleFactor`, because velocity needs little detail), PNG export for other engines, FGA vector fields, and a generated player material that embeds the data. (verified: VFXM ch. 3, 14 to 17)
- **NinjaPlay, the player material**, has three blend modes: none, linear crossfade, and velocity-based blending. The last moves pixels along the baked velocity between two frames. It makes slow playback smooth with few frames; the manual's example is a dense smoke column loop in 16 frames. Strength, floor and ceiling of the push are tuned per playback speed. (verified: VFXM ch. 4, 22.3)
- **Time control**: a `CustomTime` input lets Blueprints or particles retime a baked sequence at will, described as a bullet-time effect when combined with velocity blending. (verified: VFXM ch. 4)
- **FlowPlay**: a single baked velocity frame distorts any target texture as a flowmap; or a detail noise layer flows along with an animated low-resolution flipbook to add high-frequency detail (8-frame flame plus flowing noise). (verified: VFXM ch. 5, 18)
- **Sizes**: the example dry-ice effect uses a 2048 x 1024 one-channel density atlas (about 1 MB) and a 1024 x 512 velocity atlas (about 0.25 MB), 32 frames. The Fab page quotes 1 to 4 MB per baked asset against 100 to 400 MB for VDB. (verified: 80LV-DEPTH; FAB-VFX)
- **Cost of blending** in that example on a GTX 1070 at 1080p: 92 instructions per pixel for velocity blending, 64 linear, 36 none. (verified: 80LV-DEPTH)
- **Tiling**: sim space can wrap, so one baked tile covers a sky or ground. Atlas neighbours bleed at frame borders under bilinear filtering; the manual's fix is a single-row atlas. (verified: VFXM ch. 22.4)
- **Bootstrapping**: a simple painted sim yields a vector field, which drives a particle system, which is fed back in as density input for a richer final bake. (verified: 80LV-DEPTH)
- **Niagara both ways**: particle systems feed the bake; baked velocity flipbooks drive GPU particles at runtime (sample the flipbook in the particle update, add as acceleration). (verified: VFXM ch. 21; 80LV-NIAGARA)
- **Why both exist**: baked is for many cheap, repeated, non-reactive instances and for platforms where a live sim is too costly; live is for things that must answer to the player. Same look either way. (verified: VFXM ch. 1)

## Performance and limits

Author-given figures:

- RTX 3080: a 512 x 512 smoke sim costs about 0.2 ms; drawing it as a 512 x 512 x 128 self-shadowed volume costs about 2 ms. A 2048 x 2048 water sim costs about 1.2 ms; heavy surface shading plus GPU whitewater about 3 ms. (verified: M2 ch. 12; CGW)
- GTX 1070: four camera-facing translucent sims at 300 FPS; reduced water at 120 FPS; fog without self-shadow at 200 FPS; a simple-painter setup at 280 FPS. (verified: M2 ch. 12; CGW)
- Steam Deck: fog demo 45 FPS, simple painter 60 FPS. (verified: M2 ch. 12.5; CGW)
- LIVE-1 river at 2K sim resolution on a GTX 1070: sim plus composite water material cost about 2.8 ms. (verified: 80LV-RIVER)
- Pre-alpha LIVE-2: 100 m area at 2K, 260 FPS on an RTX 3080. (verified: 80LV-GAPS)
- The lesson the manual repeats: the sim is cheap, the visualisation is up to ten times more expensive. Single Layer Water with caustics and flow maps and self-shadowed volumes dominate. (verified: M2 ch. 12.5)
- Project settings matter more than sim settings: the same level ran at 70, 95 and 210 FPS depending on anti-aliasing, RHI, shader model, Lumen and Nanite. (verified: M2 ch. 12.7)
- Minimum for the full LIVE-2 demo is stated as RTX 2080; a separate low-end build targets GTX 1050 to RTX 3060. (verified: ITCH-2; M2 ch. 12.1)

Known limits and complaints:

- Water can only be a thin layer (about 1 m) over terrain; it cannot fill deep pools. Deep water needs a static surface mesh with a sparse sim on top. (verified: M2 ch. 14.1)
- No buoyancy, no waterline, no real underwater. Particles cannot leave the surface. (verified: M2 ch. 14.8, 14.9, 2.10)
- Objects spawned inside the interaction volume are not tracked until they re-enter. (verified: M2 ch. 14.4)
- Not replicated; dedicated servers need changes. (verified: M2 ch. 14.10)
- **Corrected 2026-12-03, see "Correction: objects carried by the water" below.** The two "no buoyancy" lines above hold for stock LIVE v2.0 only. They were too absolute as a summary of what FluidNinja can show.
- Engine-side bugs the tool inherits: Niagara user parameters cleared when systems are copied between levels; destructible data interface memory leak; wrong chunk size data. (verified: M2 ch. 10, 14.6, 14.7)
- Learning curve: the listing itself says it is not drag-and-drop and takes about a week. Forum users name cost and unfamiliar workflow as the barriers, and praise visuals and performance against Epic's Niagara Fluids. (verified: FAB-LIVE; FORUM-NIAGARA)
- LIVE-1 pain points the author admits by removing them: line-trace setup, the trace mesh, a separate floor-snapping utility, a separate preset manager window, loosely ordered parameters. (verified: M2 ch. 15.1)
- VFX Tools user complaints: particle input looks different from the particle editor because of the fixed capture angle; preset scope depends on folder placement; no native normal-map baking; an oversized canvas can crash the editor. (verified: BLOG-VFX; FORUM-VFX)
- Platform: LIVE-2 is Win64 only today. No source mentions macOS for either version. Console and mobile were LIVE-1 territory. (verified: M2 ch. 15; macOS absence is an observation, not a statement by the author)
- Fab ratings at research time: LIVE 4.7 of 5 (about 90 ratings), VFX Tools 4.8 of 5 (about 100). No review texts could be read. (verified: FAB-LIVE; FAB-VFX)

## Correction: objects carried by the water (2026-12-03)

The user pointed out a mistake. A screenshot from the video "FluidNinja LIVE 1.7, Caustics" (YouTube `WCdWoUKxqn8`, a LIVE-1 demo; title read on the page, description not readable) shows a character wading through shallow water while hundreds of small floating balls and a few large buoys drift along the flow and the wakes. The water in FluidNinja does move floating things.

What the sources say, checked on 2026-12-03:

- **Stock LIVE v2.0.** The manual's buoyancy section says v2.0 does not support buoyancy, because point data loses its object identity on the GPU. It lists stand-ins: particles aligned to the water, a physics body locked to a flat surface, a vertex offset, and sending height data back to the CPU. (summary of M2 ch. 14.8 by a fetch agent; not read verbatim)
- **A third-party plugin**, FluidNinja Buoyancy (MIT, GitHub `timelery/FluidNinjaBuoyancy`, page header shows another owner name), adds floating physics bodies. It keeps a top-down depth capture of the water surface and reads the sim's velocity buffer, so bodies float on the visible water and drift with the flow. One GPU pass gathers the water for every body. It needs a modified FluidNinja core and has no fallback. The readback API, latency and body count are not stated in the README. (README read at the source)
- **The balls in the LIVE-1 video** may be GPU particles reading the velocity buffer or physics bodies fed by a readback. No source we read says which. (unverified)
- No source claims determinism or replication for any of this.

**What it means for us** (our reading): floating and drifting things driven by the field are possible, in two ways. (1) GPU-only floaters: particles or instanced meshes that read height and velocity in their own shader, with no readback. (2) Physics bodies fed by an asynchronous GPU readback, with a delay of a few frames. Way (2) gives results that differ between graphics cards and frame rates, so it cannot feed the deterministic simulation, replays or scores (physics spec §6, AQ-06, FQ-05). How the plan uses this is asked in [interview 23](../../interviews/23_overcast_technical.md).

Sources: [FluidNinja LIVE-2 manual](https://majorsmash.github.io/fnl-docs-v2/manual/ninjalive2-manual/), [FluidNinja Buoyancy](https://github.com/timelery/FluidNinjaBuoyancy), [the LIVE 1.7 video](https://www.youtube.com/watch?v=WCdWoUKxqn8).

## UX and workflow

- **Learning path is levels, not docs first**: a starting guide, numbered tutorial levels (basics, inputs and interaction, key concepts for water, presets/spawning/caching, tricks, spline rivers), then demo levels by theme. Manual chapters mirror tutorial levels one to one. (verified: M2 ch. 3.2, 5 to 9)
- **Three-level addressing**: Level, numbered Stage, lettered Setup. More than 200 setups. Stages are folders in the outliner; keys 0 to 9 jump to them in play. "Possess nearest pawn" drops you into the pawn nearest the editor camera, so you fly to a stage, press play and are there. (verified: M2 ch. 3.2, 2.6)
- **Copy a setup, do not build one**: the porting chapter is "find a setup, copy the stage folder, fix this ordered checklist" (missing pieces, input tags, output tags, world location, parenting, height, rotation/scale). (verified: M2 ch. 3.3, 3.4)
- **Presets**: one file stores the whole component and actor state. Read and write buttons in the editor, init-from-preset at runtime, and a spawner example that spawns a container from a preset. External systems are not covered by presets. (verified: M2 ch. 1, 7.1, 7.2)
- **Parameters**: 323 on the component, ordered as the data flows (core, input fields, input points, simulation, output), every one with a tooltip, plus a searchable online list with deep links and machine-readable descriptor files. (verified: M2 ch. 2.4, 15.1, 17; PARAMS)
- **Live tuning**: output material instances can be tuned while playing. (verified: M2 ch. 2.15)
- **Debug aids**: show extents and volumes as wire boxes, capacity warnings when the point budget overflows, activation event prints. (verified: PARAMS)
- **Built-in benchmark** in the packaged demos, and stress-test levels in the project. (verified: M2 ch. 12.1; CGW)
- **Free playable demos** on itch.io, including a low-end build. (verified: ITCH-2)
- **VFX Tools UX**: four live viewports (input density and velocity, output density and velocity), sliders with immediate effect, verbose tooltips, bake preview beside the live sim, record many takes and keep the best, presets as shareable data tables with their input assets in the same folder. A reviewer liked that each control gives a clear visible change and that particle edits show up in the tool live. (verified: VFXM ch. 7 to 10; BLOG-VFX)

## What transfers to Godot 4.7

This section is our own reading. The Godot statements are from memory and were not checked against Godot documentation during this research. (unverified/from memory)

Maps well:

- **Solver on RenderingDevice compute.** A handful of compute passes over `rgba16f` / `rg16f` textures with ping-pong is the direct equivalent of Niagara Grid2D sim stages. At 256 to 512 squared this is far below a millisecond on desktop GPUs.
- **The three-buffer contract.** Expose paint, velocity/density/wet and pressure textures through `Texture2DRD` and publish them, with sim origin and extent, as global shader parameters. That is Direct Drive without per-object material instances: any spatial, particle or fog shader can sample them.
- **Following window with world-pinned content.** Snap the window origin to whole texels and shift the buffers by the same integer offset in the first compute pass. Pure index arithmetic, no resampling blur.
- **Point inputs.** Our physics bodies, ragdoll bones, wheels and deck are already known on the CPU per tick. Upload them as a small storage buffer of capsules/spheres with velocity and splat them in one compute pass. This is simpler than Unreal's overlap volumes and needs no hash grid at our counts.
- **Simple painter mode.** One splat pass and one fade pass. Enough for wet tyre lines, footprints and drag marks.
- **Passive plus simulated compositing.** A water or wet-street shader that works with no sim at all, and adds sim detail where the window covers it, with an edge fade.
- **Baked flipbooks with velocity blending.** A pure shader technique. Bake offline (our own compute sim in an editor tool, or any external tool) and play back with a two-frame velocity-warped blend.
- **Fog volumes.** A `FogVolume` with a fog shader can read the density texture as a height or mask, like the cheap fog output. Godot's volumetric fog is froxel-based too, so the same latency and resolution caveats apply.
- **Activation and LOD.** Trivial to copy: sleep by distance, pause when off screen, lower tick rate with distance.

Maps with changes:

- **Field inputs.** Godot has no per-mesh distance field we can sample. Substitutes: analytic shapes for dynamic bodies, and a baked top-down height and obstacle texture per city chunk for static geometry (our district is static, so bake offline instead of capturing at runtime).
- **Height field at runtime.** A top-down orthographic `SubViewport` depth capture works but costs a scene pass; prefer the bake.
- **LIVE-1 style material chain.** A chain of `SubViewport`s with canvas shaders can do the same sim without compute, but update order and one-frame latency per viewport make it awkward. Only interesting as a fallback.
- **Particles.** Particle process shaders can read the global sim textures, so spray and foam can follow velocity. Particles writing into the sim (Unreal's data channels) has no direct equivalent; emit CPU-side events instead.
- **Fixed tick.** Unreal's version runs at a variable, LOD-dependent rate. We can step the fluid on our fixed tick for stable behaviour, but GPU floating point still differs across vendors.

Does not map:

- **Determinism.** The original is explicitly non-deterministic and unreplicated. On our side the fluid must be presentation only: it consumes simulation events and never feeds score, physics or replay state. No GPU read-back into gameplay.
- **Unreal-specific render features**: Single Layer Water, heterogeneous volumes, volumetric cloud actor, Runtime Virtual Textures, Niagara mesh grids, Chaos destructible feeds. We write our own water shader and keep volumes to fog.
- **Surface-following dense water over arbitrary terrain** depends on a continuous height field. A city with kerbs, stairs and overhangs is not a height field everywhere; treat dense flow as a special-case effect on selected flat-ish zones (gutter, plaza, ramp) rather than a general system.
- **Buoyancy, waterline, underwater**: stock LIVE v2.0 does not solve these. Floating things that drift with the flow are possible through GPU-only floaters or a readback (see the correction above), but never for the deterministic simulation. Canals and pools need their own answer.
- **macOS**: nothing in FluidNinja tells us anything about Metal. Our compute path has to be proven there by us.

## Idea seeds

1. **Follow window with world-pinned buffers.** One 2D sim window per local player, snapped to texel steps, with buffer content shifted by the same step so ripples and wet marks stay where they happened.
2. **Three public textures as the plugin contract.** Paint (velocity, density, height), sim (velocity, density, wetness) and pressure, published as global shader parameters with window origin and size; every water, street, fog and particle shader reads the same data.
3. **Passive first, sim on top.** Every water material ships a passive pattern (tiling flow, noise, baked flipbook) and blends in sim data only inside the window, with an edge fade, so nothing pops when the window moves on.
4. **Painter-only mode as the cheap tier.** Skip the solver and show the paint buffer: wet wheel lines out of a puddle, blood and scuff trails from a sliding ragdoll, footprints. Use it as the low-quality setting and for far containers.
5. **Wet map that dries.** A wetness channel with slow decay, written by splashes and by anything leaving water, read by the street shader for darkening and gloss. Rain raises its floor value.
6. **Points and fields as two input kinds.** Points are capsules with velocity from board, wheels and ragdoll bones (cheap, shapeless). Fields are per-cell textures: baked obstacle mask, baked height, optional flow direction. Fields run at a quarter of sim resolution.
7. **Velocity-only brushes and speed gates.** Per source, choose whether it adds matter or only stirs, and ignore sources below a speed threshold. A rolling wheel stirs a puddle; a slamming body adds a splash ring; a resting body adds nothing.
8. **Line splats between ticks.** Draw a segment between a source's last and current position so a fast board leaves a continuous wake instead of dots.
9. **Sparse and dense modes with one solver.** Sparse: ripples and foam on an existing flat water mesh (puddle, canal, pool, fountain basin). Dense: the density is a thin water sheet that runs down a baked height field (burst hydrant into the gutter). Same code, different feedback values.
10. **Baked city height and obstacle tiles.** Because the district is static, bake top-down height and obstacle textures per chunk offline. The window samples them for collision masks and downhill velocity at no runtime capture cost.
11. **Fixed containers beside the follow window.** Small, separately placed sims for a fountain or hydrant, each with an activation distance, pause-when-unseen and a lower tick rate when far. Start them from a saved snapshot so they look alive on first sight.
12. **Bake tool for repeated water.** An editor tool that records our own sim to a density atlas plus a smaller velocity atlas and generates a player material. Use it for fountain jets, gutter streams, drain swirls and steam, which exist in dozens.
13. **Velocity-blended flipbooks for slow motion.** Play baked water with velocity-warped frame blending and an external time input, so the crash slow-mo and replay scrubbing stay smooth with 16 to 32 frames.
14. **Flow detail mapping instead of resolution.** Keep the sim at 256 to 512 and let its velocity advect a high-frequency normal, foam or caustic texture. Most of the perceived detail comes from this layer.
15. **Determinism firewall.** The fluid consumes deterministic simulation events (contacts, entries, impacts) and writes only to presentation. A replay re-feeds the same events; the water need not match bit for bit. State this as a rule in the plugin's first paragraph.
16. **Whole-state presets and a spawner.** One resource holds all container settings; a spawn call takes a preset. Designers pick "puddle", "canal", "hydrant", "mud" and tune from there.
17. **Gallery scene with numbered stages.** A demo scene organised as Stage number and Setup letter, with jump keys and spawn-at-nearest, where every supported water case exists once and can be copied. Docs mirror the stages.
18. **Parameters in data-flow order with debug boxes.** Group settings as input, simulation, output; give each a tooltip; draw window, interaction slab and activation range as wire boxes; warn when the point budget overflows.
19. **Budget view and benchmark.** Show sim cost and visualisation cost separately, because the material is usually the expensive part, and ship a benchmark scene with many containers.
20. **Viscous variants by numbers only.** Mud, blood, oil and slush as presets of the same solver (low velocity feedback, high accumulation), not new code.

## Sources

Keys used above:

- **FAB-LIVE** https://www.fab.com/listings/80fcf53e-49f7-4635-a71c-ba81280c6618 : Fab listing for FluidNinja LIVE (LIVE-1 and LIVE-2), features, price, links.
- **FAB-VFX** https://www.fab.com/listings/90266972-0597-4404-a54a-8c0b7e00a005 : Fab listing for FluidNinja VFX Tools 1.8, price, links.
- **M2** https://majorsmash.github.io/fnl-docs-v2/manual/ninjalive2-manual/ : official LIVE-2 online manual, chapters 1 to 18. Main source for LIVE.
- **PARAMS** https://majorsmash.github.io/fnl-docs-v2/parameters/ : official LIVE-2 parameter reference with defaults.
- **VFXM** https://drive.google.com/file/d/1eRQtcUtkkL6idelmbsfXCO03pbqBuwRu : official VFX Tools manual PDF (26 pages, v1.8.54, 7 June 2024), linked from FAB-VFX. Read as extracted text.
- **CGW** https://cgworld.jp/flashnews/01-202611-FluidNinjaLIVE2.html : CGWORLD news on the LIVE-2 release, with licence, platform and performance figures.
- **80LV-MUD** https://80.lv/articles/fluidninja-live-2-for-ue5-showcases-realistic-mud-effects : LIVE-2 release coverage, architecture statement, games list.
- **80LV-PRE** https://80.lv/articles/check-out-ue5-s-fluidninja-live-2-0-pre-alpha-demo : first LIVE-2 pre-alpha report, December 2024.
- **80LV-GAPS** https://80.lv/articles/check-out-water-filling-gaps-in-ninjalive-2-0-pre-alpha-for-ue5 : water filling a creek bed, timeline, performance.
- **80LV-SDF** https://80.lv/articles/smooth-water-repulsion-with-mesh-distance-field-in-fluidninjalive-2-0 : SDF gradient injected as velocity.
- **80LV-RIVER** https://80.lv/articles/realistic-river-simulation-made-with-the-fluidninja-live-plug-in-unreal-engine : LIVE 1.8 river, timings on a GTX 1070.
- **80LV-CAUST** https://80.lv/articles/fluidninja-live-for-unreal-engine-gets-caustics : LIVE 1.7.5.3, caustics added.
- **80LV-14** https://80.lv/articles/a-demo-of-fluidninja-live-1-4-for-ue4-ue5 : LIVE 1.4 feature list, buffers as render targets, price then.
- **80LV-TUT** https://80.lv/articles/new-tutorials-on-fluidninja-live-for-ue4 : early LIVE tutorials, price then.
- **80LV-DEPTH** https://80.lv/articles/adding-depth-and-realism-to-2d-fluids-in-unreal : density and velocity flipbooks, velocity blending, ray marching, sizes and costs.
- **80LV-NIAGARA** https://80.lv/articles/tutorial-driving-niagara-with-flowmaps-and-baked-fluidsim-data : particles driven by flowmaps and baked velocity flipbooks.
- **ITCH-17** https://kynolin.itch.io/fluidninja-live-17-demo : LIVE 1.7 demo page, "discrete steps" and local solver plus global pattern generator.
- **ITCH-2** https://fluidninja.itch.io/fluidninja-live-2-demo : LIVE-2 playable demo page, minimum hardware.
- **FORUM-CHOOSE** https://forums.unrealengine.com/t/which-fluid-simulation-should-i-choose/1709509 : users compare FluidNinja, Fluid Flux, Oceanology.
- **FORUM-NIAGARA** https://forums.unrealengine.com/t/niagara-fluids-vs-fluid-ninja/562139 : users compare Niagara Fluids and FluidNinja.
- **FORUM-VFX** https://forums.unrealengine.com/t/fluidninja-vfx-tools/133339 : VFX Tools support thread, user questions and problems.
- **BLOG-VFX** https://delaneykreidlerfiea.blogspot.com/2025/01/fluidninja-vfx-tool.html : a student's walkthrough of VFX Tools with likes and gotchas.

Also read, little added:

- https://80.lv/articles/andras-ketzer-launches-fluidninja-live-1-8-5-5/ : LIVE 1.8.5.5, extra material output slot, floor snapping.
- https://80.lv/articles/fluidninja-live-gets-updated-volumetric-support-for-unreal-engine-5-3 : LIVE 1.9.53 generic volume function.
- https://80.lv/articles/real-time-fluid-simulations-set-up-in-unreal-engine-5 : a user project, sims attached to the character at 256 x 256.
- https://80.lv/articles/an-all-in-one-tutorial-on-fluidninja-live-1-7 : pointer to the two-hour LIVE 1.7 tutorial video.
- https://majorsmash.github.io/fnl-docs-v2/releases/ : lists only v2.0.0.56, no notes.
- https://majorsmash.github.io/fnl-docs-v2/support/ : Q&A page, empty at research time.

Could not be fetched or read:

- https://www.cgchannel.com/2026/09/andras-ketzer-releases-fluidninja-live-2-for-unreal-engine/ : HTTP 403. Only its title and date were seen in search results.
- LIVE-1 manual PDF: only third-party Scribd copies were found (for example https://www.scribd.com/document/714532416/Fluid-Ninja-Live-Manual), and their body text was not readable. LIVE-1 internals above therefore rest on the LIVE-2 manual's comparison chapter and on memory. _2026-12-03: the owned files have since been studied; see [research 13](13_fluidninja_source_study.md) §6 for LIVE-1 as it is._
- The author's YouTube videos, Discord server and Twitter/X posts: not readable with the tools used. Video links are listed in FAB-LIVE and M2.
- Fab licence tier details and review texts: not present in the fetched page content.
- https://forums.unrealengine.com/t/fluid-sim-not-working-with-water-system-on-ue-5-0-3-or-5-1-1/787459 : read, but it is about Epic's own Water plugin fluid sim, not FluidNinja.

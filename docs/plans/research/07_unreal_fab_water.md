# Research 07: Unreal Engine and Fab water systems

Researched 2026-12-02. Claims are marked (verified: URL) when a fetched page said it, or (unverified) when from memory or from search snippets only. Fab listing pages often show no "last update" or version field, so dates are patchy.

## Summary

- Unreal's built-in Water plugin is a spline-and-Gerstner system: GPU wave data, one shared quadtree mesh, Single Layer Water shading. It has no real flow sim. It is a rendering and buoyancy kit.
- The interesting interaction work is 2D shallow-water on a GPU grid (Niagara Fluids Shallow Water, Fluid Flux, Still Wakes the Deep, a new 2026 spline-river plugin). All of them solve height plus velocity, then derive foam, flow-advected detail and buoyancy from it.
- Every serious product splits water into three tiers: far or baked (waves, profiles, FFT), near and simulated (small grid around the player or the action), and fakes (ripple render targets, wet-surface materials).
- Gameplay needs a readback path (height and flow at a point). The better products offer a cheap GPU-material path and a deterministic CPU path.
- Small liquids (bottles, blood pools, puddles) are almost all shader or flipbook fakes. Real particle liquids (Niagara FLIP, Zibra) are cinematic, not gameplay.

## Comparison table

| Product | Technique | Scale | Interaction | Price | Last update |
|---|---|---|---|---|---|
| UE Water plugin | Gerstner waves, spline bodies, quadtree mesh, Single Layer Water | Ocean, lake, river | Buoyancy component, underwater post process | Free | Ships with 5.8; still flagged experimental by users (unverified) |
| Niagara Fluids | 2D/3D gas, 2D/3D FLIP, Shallow Water height field | Local volumes | Colliders, force fields, Niagara data interfaces | Free | Beta; 5.8 claims faster (creator claim) |
| Fluid Flux (Imaginary Blend) | 2D shallow water on captured heightfield, ripple solver, baked coastline | Local domain plus 10x10 km baked coast | Modifiers, ripple solver, readback, boats, swimming | about 322 EUR (Fab); 349.99 USD at 3.0 launch | 3.0 in Nov 2024; dev reply Mar 2026 |
| Waterline PRO | GPU FFT ocean, Gerstner, baked ocean, interactive wave sim | Infinite ocean, lakes, pools | Object wakes, 3 buoyancy modes | about 64 EUR | Not shown |
| EasyWaterscape | FFT ocean in Blueprint, 5 mesh LODs | Ocean, lake (beta) | Buoyancy BP, Niagara and material function | from 59.99 USD | July 2026 article |
| Water Dynamics (Fab, Oct 2026) | Depth-averaged shallow water along a spline, CPU | Rivers, lakes | Rocks split flow, pontoon buoyancy, impact events | not stated | Tested on 5.8.2 |
| Riverology | Spline river with flow from slope, width, obstacles; C++ core | Rivers, waterfalls | Eddies around obstacles, buoyancy, swimming | about 92 EUR | Not shown |
| UIWS | Scene-capture ripple sim in render targets | Any size body, 1024 targets | Shape-accurate ripples | not checked | UE4 era, 2020 |
| EasyRain, RainCraft, Universal Smart Weather, Cattus | Material functions for puddles, ripples, wetness; Niagara rain | World-wide | Mesh distance fields for splashes | not stated | RainCraft Sep 2026 |
| LiquidContainer, Fake Bottle Liquid | Inertial BP plus material optics | One object | Tilt, slosh | not stated | 2026 forum posts |
| Blood pool packs | Flipbook decals with motion vectors | Per decal | Blueprint spawn, grow, fade | not checked | Marketplace era |
| Zibra Liquids | Neural particle liquid (vendor claim) | Local volume | Colliders | 149.99 USD (old) | Listing says UE 5.0 to 5.2 |

## UE Water plugin

- What: spline-based rivers, lakes and oceans, with a Water Zone that drives the mesh. (verified: https://dev.epicgames.com/documentation/en-us/unreal-engine/water-system-in-unreal-engine)
- Mesh: each frame a quadtree builds visible tiles. LOD rings around the camera, each ring half the vertices, tiles morph so there is no popping. All bodies share one tile mesh, so rivers blend into lakes and oceans. Far distance uses a low-poly cap to the horizon. (verified: https://dev.epicgames.com/documentation/unreal-engine/water-meshing-system-and-surface-rendering-in-unreal-engine)
- Shading: Single Layer Water gives one-depth-layer translucency with scattering, absorption, reflection and refraction. Custom materials need a "used with water" flag. (verified: same page)
- Waves: GPU-driven Water Waves Asset. Only the Gerstner model ships. It depends only on time, so it is cheap and replay-friendly. The generator class can be replaced in C++ or Blueprint. (verified: https://dev.epicgames.com/documentation/unreal-engine/simulating-waves-using-the-water-waves-asset-in-unreal-engine)
- Underwater: a post-process material per body, only active near or below the surface, needs collision generation. Hard transitions between volumes with very different looks. (verified: water meshing page above)
- Buoyancy: a component that floats objects on the surface. Docs also mention fluid sim for footstep ripples and boat wakes, plus caustics examples. (verified: water system page)
- Info texture: I could not fetch a page about the water info texture. From memory it is a render target of per-pixel body ID, depth and flow used for underwater and shoreline logic. (unverified)
- 5.5 to 5.8 changes: no official Water-plugin changelog found. The 5.8 release notes (fetched partly) only mention higher-quality water rendering on the mobile renderer. (verified: https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-8-release-notes, partial read) The 5.8 post says it is the last planned major UE5 release before UE6 work. (from search snippet, unverified beyond that)
- "Water Advanced" or a river sim from a demo: I found only a forum question about a WaterAdvanced plugin with no answer. Not confirmed as real. (verified: https://forums.unrealengine.com/t/ue5-7p-and-wateradvanced-plugin/2659269)
- Limits: no flow simulation, no dynamic flooding, interaction needs an add-on. Scale/LOD: strong, the quadtree is the best reference.
- Worth borrowing: shared-mesh quadtree with morphing LODs; per-body underwater post process only near the surface.

## Niagara Fluids (built-in)

- Types: 2D gas, 3D gas, 2D FLIP (3D particles in a camera-aligned 2D domain for splashes), 3D FLIP (beaches, rivers, object interaction), and Shallow Water (a height field rendered as displacement). Status is Beta. (verified: https://dev.epicgames.com/documentation/unreal-engine/fluid-simulation-in-unreal-engine---overview)
- Technique: grid velocity solve with iterative pressure, FLIP particles sample velocity back from the grid. Data lives in Grid2D and Grid3D collection data interfaces. (verified: same page and search result)
- Interaction: shallow water suits pools, boat wakes and simple moving objects, little splash. (verified: same)
- Cost: 2D far cheaper than 3D; 3D FLIP expensive; smaller cells and more iterations cost more. Baking to textures is the suggested real-time route. (verified: same)
- 5.8: one creator reports about 1.3 million liquid particles per second and 40,000 per second foam, a force field replacing sphere colliders, and "up to 30% faster". Creator claim only. (verified: https://80.lv/articles/exploring-real-time-water-simulations-in-unreal-engine-5-8/)
- Limits: the shallow water template reportedly looks "black boxed" and hard to restyle, with translucency complaints in 5.5. (verified: https://forums.unrealengine.com/t/tutorial-shallow-water-simulation-with-niagara-fluids/1786912)
- Worth borrowing: the 2D FLIP idea (3D particles in a screen-aligned slab) for splashes; baking to textures.

## Still Wakes the Deep water (shipped-game reference)

- A 2D shallow water sim in Niagara. Walls and floor meshes are tagged and baked into a heightmap that marks where water can flow, giving reflecting boundaries. (verified: https://80.lv/articles/learn-how-still-wakes-the-deep-used-unreal-engine-5-to-create-water-mechanics)
- Capsule "pump" objects on the player's limbs inject velocity into the grid. (verified: same)
- GPU readback returns flow direction, strength and height at points, used for buoyancy and flow forces on props. (verified: same; Epic spotlight page returned 403, so I used the search summary of it)
- Rendering: Single Layer Water with the sim as input, plus a volumetric fog material reading a 2D array render target. (verified: 80.lv above)
- Latency of readback not discussed.
- Worth borrowing: limb-attached velocity injectors; bake level geometry to a boundary heightmap.

## Fluid Flux (Krystian Komisarek, Imaginary Blend)

Most relevant product. Details:

- What: real-time 2D shallow-water system for UE4 and UE5. Handles terrain slopes, any water depth, wet and dry tracking. (verified: https://80.lv/articles/fluid-flux-a-cool-water-simulation-system-for-unreal-engine/)
- Core: shallow water on a 2D grid projected onto a captured heightfield of the ground. Velocity-based advection drives foam, caustics and waves, so detail moves with the flow. (verified: https://www.fab.com/listings/196c70cd-1283-4249-bf6b-c3019d1cbe11)
- Domains: a simulation domain actor captures ground height (HeightMapComponent, shared with a coastline domain). 2.0 added friction, damping, overshoot correction for steep slopes, a velocity or acceleration clamp, and a default sim delta of 0.18 with a transport limit. (verified: https://imaginaryblend.com/2023/05/25/fluid-flux-2-0-release-notes/)
- Baked state: fluid state can be saved and loaded, and initial state loaded from a heightmap. Coastline domain bakes ground height and coast data (distance, direction, wave height, blend) into textures, up to 10x10 km, exportable as a state asset. (verified: 2.0 release notes and 80.lv above)
- Coastline and wave breaking: not simulated. Wave profile textures store mesh displacement over time and are blended with the pre-baked sim state. 2.0 added wave shadows and FFT-flipbook ocean displacement. (verified: https://80.lv/articles/highly-realistic-coastline-set-up-in-ue5-with-fluid-flux-2-0)
- Surface mesh: Niagara "infinite grid" of 128x128 tiles spawned around the camera, plus a simple distant mesh. (verified: 2.0 release notes)
- Interaction: a cheap ripple solver that follows the character; force and vortex modifiers; overlap-driven gameplay modifiers; boats and swimming with ragdoll-to-swim transition; Niagara effects for plants and bouncy surfaces. (verified: Fab listing and 2.0 notes)
- Readback: Niagara async readback gives height and flow to Blueprints. (verified: Fab listing)
- Look: caustics, wetness, waterline, underwater using Single Layer Water, 24 colour presets, painter brush for colour and wave size. (verified: 2.0 notes)
- 3.0 (Nov 2024): underwater glass tunnels and tubes, underwater light scattering, programmable surface decals (blood, oil, indicators), rain with Niagara droplets, buoyancy editor, curve-based waterline, Geometry Script mesh generator that bakes flow maps to vertex colour, motorboat. (verified: https://80.lv/articles/fluid-flux-3-0-arrives-with-a-glass-system-underwater-lighting-decals-rain-more and https://digitalproduction.com/2024/11/25/fluid-flux-3-0-new-tools-forfluid-dynamics-in-unreal-engine/)
- Audio: a dynamic analyzer places the sound source where the fluid moves. (verified: Fab listing)
- Limits: no open world, partial multiplayer, no mobile, VR forward only with limits, no integration with the Water plugin. (verified: Fab listing)
- Price: about 322 EUR on the Fab page; 349.99 USD at the 3.0 launch. (verified: Fab listing, digitalproduction)
- Support: last dev reply in the thread was March 2026. Works on 5.5 and 5.6 per June 2025 reply. Open user questions in 2026: viscosity, absorbing fluid, non-downward gravity, multi-mesh characters not splashing. (verified: https://forums.unrealengine.com/t/2420009)
- Not found: grid resolution numbers, performance figures, any "dynamic flooding" feature (the user-supplied topic list mentions it; I found no source for it beyond the sim itself).
- Worth borrowing: capture-ground-to-heightfield domain; advected foam and detail from the velocity field; baked state plus wave profiles for the far field; a velocity-injection modifier interface.

## Waterline PRO

- GPU FFT ocean (Phillips, JONSWAP, Pierson-Moskowitz, custom spectra), Gerstner, and baked oceans; up to four ocean systems at once; lake actors; shore rolling waves; post-process or volumetric underwater. (verified: https://www.fab.com/listings/0c1fc983-db84-4df3-b623-03db76d552c6)
- Interaction: wave sim creates foam, ripples and wakes from object shape, size and velocity; resolution, rate and range are tunable. (verified: same)
- Three buoyancy modes: rigid-body physics, deterministic non-physics CPU, and a light GPU material mode. Baked oceans run on headless servers. (verified: same)
- Price about 64 EUR. Limits: ocean deformers unfinished, FFT never loops, baked ocean mostly fixed. (verified: same)
- Worth borrowing: the deterministic CPU buoyancy path next to the physics one, and baked water for servers or replays.

## EasyWaterscape

- FFT ocean in one Blueprint actor, presets, CoastMaker, three buoyancy forms (BP component, Niagara system, material function), five mesh LODs, beta underwater and lake modes. From 59.99 USD, UE 5.7+. Weakest at shallow beach waves. (verified: https://digitalproduction.com/2026/07/14/easywaterscape-brings-fft-water-to-ue5/)
- Worth borrowing: buoyancy exposed in three cost tiers.

## Water Dynamics (2026 newcomer) and Riverology

- Water Dynamics: depth-averaged shallow-water solver along a spline channel, on the CPU, cost scales with grid resolution. Height and velocity drive detail, foam and buoyancy. Rocks split the current; submerged stones make water shallower; impact event for audio and Niagara. Windows only; no 3D volumes, no underwater, no replication. (verified: https://forums.unrealengine.com/t/timursibatov-water-dynamics-interactive-rivers-waterfalls-lakes/2840244)
- Riverology (Galidar): spline rivers where speed follows slope, width and obstacles, eddies, procedural waterfalls with mist, shore foam, World Partition, distance LOD, flow-linked audio. About 92 EUR. Targets mid-range GPUs. (verified: https://www.fab.com/listings/36933ae4-eb48-4395-951b-6357e0ff2c17)
- Oceanology: only seen as a companion name; no listing read. (unverified)
- Worth borrowing: a CPU solver is viable and trivially deterministic for gameplay water; gutter and canal flow along a spline is a good fit for streets.

## UIWS and ripple-target systems

- UIWS: a scene capture at surface height renders only custom depth near the player; a propagation sim runs on 1024x1024 height and normal targets; ripples follow object shapes. C++ version about 0.7 ms per body on high-end hardware (Blueprint version 7.5 ms). Caustics and foliage offsets reuse the same targets. UE4 era. (verified: https://80.lv/articles/unified-interactive-water-system-for-ue)
- Worth borrowing: depth capture instead of per-object logic; share the ripple target with caustics, decals and wetness.

## Rain, puddles and wetness

- EasyRain: Blueprint plus Niagara rain; a puddle material function with amount, falloff and breakup controls, ripples, optional Nanite displacement; a second function for leaks and droplets. Needs mesh distance fields for splash collision. (verified: https://forums.unrealengine.com/t/william-faucher-easyrain/2422456)
- RainCraft (Sep 2026): drop-in rain and storm actor, wet-surface materials applied automatically, live puddle ripples, lightning, networked weather state machine. Implementation not described. (verified: https://forums.unrealengine.com/t/released-raincraft-dynamic-rain-storms-reactive-wet-surfaces-for-ue5/2763920)
- Universal Smart Weather and Cattus Simple Rain: puddle masks that fill depressions and lower roughness, animated ripple and drip normal maps with intensity and speed controls, global wetness. (verified via search results only: https://forums.unrealengine.com/t/cattus-sp-simple-rain/2709603)
- Ultra Dynamic Weather: forum threads show users struggling with its puddles on custom materials; I read no official page. (unverified)
- Common technique: height or depression mask times a wetness scalar, driven from a global material parameter collection (a forum thread calls this much cheaper than per-material dynamic instances). (verified via search result: https://forums.unrealengine.com/t/dynamic-wetness-setup-for-entire-scene/1310186)
- Worth borrowing: one global wetness scalar plus per-surface depression mask; ripple normals gated by rain intensity.

## Small-scale liquids, blood and paint

- LiquidContainer: Blueprint inertial slosh plus material optics (absorption, refraction approximation), bubbles, foam, a baker for custom containers. No pouring. (verified: https://forums.unrealengine.com/t/mofengheihei-liquidcontainer/2844758)
- Fake Bottle Liquid: 10 bottles, level, foam, bubbles, fake refraction, Nanite and Lumen friendly. (verified via search result: https://forums.unrealengine.com/t/sivakovd-fake-bottle-liquid/2736584)
- Blood pools: flipbook decals driven by motion vectors, grown and faded by a Blueprint actor. Droplet systems use instanced mesh decals. (verified via search results only; marketplace pages)
- Fluid Flux 3.0 surface decals can carry blood or oil on water. (verified: 80.lv 3.0 article)
- Worth borrowing: motion-vector flipbook for spreading pools; slosh as a damped spring on the fill-plane normal.

## Zibra and particle liquids

- Zibra Liquids for UE: marketed as AI-powered real-time liquid physics; listing shows UE 4.26 to 5.2, 149.99 USD per an old article. No evidence of 2026 updates. (verified via search results: https://docs.unrealengine.com/marketplace/ja/product/zibra-liquids)
- Newer Zibra work is VDB and geometry-sequence compression (ZibraVDB, ZibraGDS), aimed at cinematics; a JangaFX person called ZibraGDS too heavy for gameplay. (verified: https://80.lv/articles/real-time-high-fidelity-liquigen-simulation-in-ue5-with-zibragds-compression)
- "Neural SDF collision" is a vendor claim I could not confirm. (unverified)
- Worth borrowing: nothing technical for us; useful as the baked-flipbook route for hero splashes (play back precomputed sims).

## Fountains, hydrants, hoses

- Fab and Marketplace packs are Niagara particle systems (CPU and GPU), prebuilt fountain actors, sprinkler effects and tap-water VFX. No hydrant or hose product found. (verified via search results only: https://forums.unrealengine.com/t/water-fountain-on-fab/2660594)
- Worth borrowing: authored particle-and-ribbon jets plus a splash-decal and puddle-feed event on landing.

## Patterns across products

- Height plus velocity grid is the shared core. Everything visual (foam, caustics, detail normals, audio, buoyancy) reads it.
- A local domain follows or covers the action; far water is baked, profile-based or analytic.
- A baked or captured heightmap of the world gives boundaries and ground.
- Cheap interaction injectors: capsules on limbs, velocity-and-force modifiers, scene-capture depth ripples.
- A readback or query API, usually with GPU and CPU variants, and often a deterministic CPU option.
- Decals and surface effects ride on the water (foam, stains, rain).
- Underwater is a post process or volume, gated near the surface.
- Wetness is a global material scalar with a per-surface mask.
- Small liquids are faked in materials. Particle liquids stay cinematic.
- Most stay out of multiplayer and open world. Fluid Flux says so openly. Determinism is rarely stated.

## What transfers to Godot 4.7

- Shallow water grid: easy in RenderingDevice compute (height, flux or velocity, ping-pong textures). Surface reads it in a vertex or fragment shader. This is the highest-value port.
- Quadtree or ring mesh with morphing: doable in GDScript or C++ with a MultiMesh or custom mesh. Godot has no Single Layer Water; use screen-space refraction from the screen texture plus depth.
- Ripple render target: SubViewport with a depth-only camera over the skater. Direct port of the UIWS idea.
- Readback: RenderingDevice buffer readback is async and laggy. Replays need determinism, so gameplay water should be a CPU solver (as Water Dynamics does) and the GPU copy purely visual.
- Wetness: global shader parameters, one scalar plus a mask texture per surface. Easy.
- Niagara Fluids FLIP and Zibra have no Godot equivalent; skip.
- Boundary bake: render level geometry to a heightmap with an orthographic camera, as Still Wakes the Deep and Fluid Flux both do.

## Idea seeds

1. Two-tier water: a small deterministic CPU shallow-water grid (gutters, puddles, canal near the skater) drives gameplay; a GPU copy renders it. Replays reproduce because only the CPU grid matters.
2. Capture the street into a boundary heightmap at load (orthographic render), as Fluid Flux and Still Wakes do, so water pools in real curbs and gutters.
3. Limb and board "pumps": capsule velocity injectors on board, wheels and ragdoll bones, so a bail through a puddle throws a wave.
4. Advect foam and detail normals by the sim velocity, so splash trails stream with the flow.
5. Depth-only ripple camera around the skater, sharing one render target with caustics, wet decals and rain impacts.
6. One global wetness scalar plus per-surface depression masks; rain ramps it and puddles fill from the same height data.
7. Impact event API (OnWaterImpact style) carrying position, speed and body part, feeding audio, splash particles and the X-ray crash replay.
8. Hero splashes as baked flipbook or particle sims for big moments (hydrant burst, pool belly-flop), blended with the live grid, as coastlines blend baked state with profiles.
9. Spline-based gutter and canal flow (Water Dynamics, Riverology style) for streets: slope-driven speed, obstacles that divert it.
10. Blood and paint pooling as a decal layer on the water surface and as motion-vector spreading flipbooks on ground, with a grow-then-fade lifecycle.

## Sources

- https://dev.epicgames.com/documentation/en-us/unreal-engine/water-system-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/water-meshing-system-and-surface-rendering-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/simulating-waves-using-the-water-waves-asset-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/fluid-simulation-in-unreal-engine---overview
- https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-8-release-notes
- https://forums.unrealengine.com/t/ue5-7p-and-wateradvanced-plugin/2659269
- https://80.lv/articles/exploring-real-time-water-simulations-in-unreal-engine-5-8/
- https://80.lv/articles/learn-how-still-wakes-the-deep-used-unreal-engine-5-to-create-water-mechanics
- https://forums.unrealengine.com/t/tutorial-shallow-water-simulation-with-niagara-fluids/1786912
- https://www.fab.com/listings/196c70cd-1283-4249-bf6b-c3019d1cbe11
- https://80.lv/articles/fluid-flux-a-cool-water-simulation-system-for-unreal-engine/
- https://80.lv/articles/highly-realistic-coastline-set-up-in-ue5-with-fluid-flux-2-0
- https://80.lv/articles/fluid-flux-3-0-arrives-with-a-glass-system-underwater-lighting-decals-rain-more
- https://digitalproduction.com/2024/11/25/fluid-flux-3-0-new-tools-forfluid-dynamics-in-unreal-engine/
- https://imaginaryblend.com/2023/05/25/fluid-flux-2-0-release-notes/
- https://forums.unrealengine.com/t/2420009
- https://www.fab.com/listings/0c1fc983-db84-4df3-b623-03db76d552c6
- https://digitalproduction.com/2026/07/14/easywaterscape-brings-fft-water-to-ue5/
- https://forums.unrealengine.com/t/timursibatov-water-dynamics-interactive-rivers-waterfalls-lakes/2840244
- https://www.fab.com/listings/36933ae4-eb48-4395-951b-6357e0ff2c17
- https://80.lv/articles/unified-interactive-water-system-for-ue
- https://forums.unrealengine.com/t/william-faucher-easyrain/2422456
- https://forums.unrealengine.com/t/released-raincraft-dynamic-rain-storms-reactive-wet-surfaces-for-ue5/2763920
- https://forums.unrealengine.com/t/cattus-sp-simple-rain/2709603
- https://forums.unrealengine.com/t/dynamic-wetness-setup-for-entire-scene/1310186
- https://forums.unrealengine.com/t/mofengheihei-liquidcontainer/2844758
- https://forums.unrealengine.com/t/sivakovd-fake-bottle-liquid/2736584
- https://docs.unrealengine.com/marketplace/ja/product/zibra-liquids
- https://80.lv/articles/real-time-high-fidelity-liquigen-simulation-in-ue5-with-zibragds-compression
- https://forums.unrealengine.com/t/water-fountain-on-fab/2660594
- Not fetched (403): https://www.unrealengine.com/blog/making-waves-developing-realistic-water-mechanics-for-still-wakes-the-deep-in-ue5

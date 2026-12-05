# Research 08: Unity water systems

Survey date: 2026-12-02. Claims are marked (verified: URL) when read on a fetched page or taken from a search result snippet of that URL, or (unverified/from memory). Many Asset Store pages had empty descriptions when fetched, so feature lists come from vendor docs, changelogs and search snippets instead.

## Summary

- Unity ships one official water system, HDRP-only: FFT bands for ocean/river, pool type, decal-based deformers and foam, and a CPU/GPU height query. URP has no official water; Boat Attack is unmaintained.
- Nearly every serious product splits water into three layers: an analytic wave base (FFT/Gerstner), a local simulated layer (dynamic waves, shallow-water heightfield) and a cheap injected effect layer (decals, foam, ripples).
- The closest fits for a skate game are heightfield (2.5D shallow-water) tools: Fluid Frenzy, KWS2 dynamic zones and FluXY. All three are GPU-only, with CPU readback that lags a few frames. None promises determinism.
- Particle liquids (Obi, Zibra) are for hero splashes. They are costly, and a hero splash can be non-gameplay presentation.
- Puddle and wet-street products are cheap shader tricks (procedural masks, flipbook ripples, occlusion zones). They carry most of the visible "rainy city" value for the lowest cost.

## Comparison table

| Product | Technique | Scale | Interaction | Price | Last update seen |
|---|---|---|---|---|---|
| HDRP Water System | FFT bands (ocean/river), pool, decals for deform/foam | Ocean to pool; multiple surfaces | Script height queries, deformers, foam generators, currents | Free (HDRP only) | 3D deformation in 6.1 |
| Crest 4 / 5 | FFT + Gerstner spectrum, clipmap LOD data, dynamic waves sim | Ocean to river | Sphere interaction, CPU/GPU queries, buoyancy | Crest 5: EUR 220.81 list (EUR 110.40 sale seen) | 5.11.0, 2026-12-02 |
| Crest Shallow Water add-on | Shallow-water sim (next-gen) | Local shore/river regions | Flow, foam, waves interacting with terrain | EUR 73.60 list | 1.4.7, 2026-12-02 |
| KWS Water System (HDRP / URP) | Static flow/foam rendering | Rivers, ocean | Limited | EUR 72.68 (HDRP) | 1.5.11, 2025-08-18 |
| KWS2 dynamic water | Shallow-water heightfield in zones | Zone-sized, large environments | Effector component, terrain-aware flow | 159 USD (snippet) | 1.1.0d (snippet) |
| Stylized Water 3 + Dynamic Effects | Shader plus projected effect meshes, height prepass | Ocean to puddle | Ripple/wake meshes, GPU height query | Dynamic Effects EUR 18.40 list | Dyn. Effects 3.3.1, 2026-09-23 |
| Obi Fluid | Position-based particles (PBF) | Local, thousands of particles | Two-way with Obi rigid objects | EUR 55.20 | 7.2, 2026-08-26 |
| Zibra Liquid | GPU particle/grid liquid | Local | Rigid colliders | Not read | 1.5.2 deprecated; 2.1.5 current |
| Fluid Frenzy | 2.5D shallow water (Flux pipe + Flow) | Terrain-wide, tiled | Rigidbody coupling, modifiers, obstacles, readback | 69.99 USD (snippet) | 2.1.4, 2026-12-01 |
| FluXY | 2.5D Eulerian grid in texture space | Per-object containers | One-way rigidbody coupling | EUR 43.24 | 1.4.2, 2026-01-20 |
| Puddle/wet shaders | Procedural masks, flipbook ripples | Whole level | None (shader) | 5 to 20 USD | 2025 |
| R.A.M 3 | Spline river meshes plus flowmap painter | Rivers | Flowmap only | Not read | Unity 6 supported |

## HDRP Water System (engine built-in)

- **What:** Official water for HDRP only. Surface types are Pool, River and Ocean/Sea/Lake; river and ocean use multi-band simulation (verified: https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.4/manual/water-capabilities-of-the-water-system.html).
- **Technique:** Spectral band simulation driven by wind, swell and ripple settings plus current maps (verified, same page). The exact FFT detail page was not fetchable (404); FFT bands are from memory.
- **Features:** Foam from simulation, caustics with a band choice, underwater view, masks, decals, exclusion, currents, and a multiplayer page about synchronising the simulation (verified: https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/water.html, topic list only).
- **Deformers and foam:** A deformer is a GameObject that reshapes the surface, with a configurable cap on active deformers; foam generators come in disk, rectangle, texture and Shader Graph shapes (verified: search result for the 17.0 deformer and foam pages). Unity 6.1 added horizontal (3D) deformation, enabling rolling waves, with a cave sample (verified: https://digitalproduction.com/2025/04/28/unity-6-1-surfing-waves-and-shading-smarter.md).
- **Interaction:** Enable Script Interactions on the surface, then use `WaterSearchParameters` for height queries; a Burst example exists for many floaters (verified: search snippet of https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/water-scripting-in-the-water-system.html; the page itself returned 404 on fetch).
- **Limits:** No breaking shoreline waves, no side view or spherical bodies, no baked lighting, no motion vectors so TAA/DLSS blur, no MSAA, foam and caustics monochrome (verified: capabilities page above).
- **URP status:** No official URP water and no announced plan; Boat Attack is not maintained for current Unity, community forks exist for Render Graph (verified: https://discussions.unity.com/t/urp-water-attack-boat-demo/1619622, via search snippet).
- **Price:** Included with Unity.
- **Borrow:** Decal-style deformers and foam generators as small placed volumes writing into a shared texture, plus a documented "script interactions" opt-in per surface so the readback cost is paid only when needed.

## Crest (Wave Harmonic), versions 4 and 5

- **What:** The reference ocean framework. Crest 4 stays supported (Unity 6 support added free); Crest 5 is a re-architected package for all pipelines in one, with no assisted migration and regenerated GUIDs (verified: https://assetstore.unity.com/packages/tools/particles-effects/crest-water-5-oceans-rivers-lakes-268614 and search snippet of the Crest 4 reviews page). Crest 5 latest seen: 5.11.0 on 2026-12-02, EUR 220.81 list, seat licence (verified: the Crest 5 store page). Crest 4 docs latest: 4.23.0 (verified: https://crest.readthedocs.io/en/stable/about/history.html).
- **Wave core:** One "Animated Waves" simulation combines all waves so the shader samples a single result. A spectrum asset sets power per wavelength; wind speed, turbulence and chop are controls. ShapeFFT is the default; ShapeGerstner gives per-component control and suits shoreline waves (verified: https://crest.readthedocs.io/en/stable/user/waves.html).
- **Dynamic waves:** A multi-resolution simulation on top of FFT. Objects drive it through sphere interaction components. Stability depends on damping and a Courant setting. It is not suited beyond about 10 km from origin, so Shifting Origin exists (verified: same page).
- **LOD data:** Per-LOD data layers (animated waves, foam, flow, depth, shadows, dynamic waves) in clipmap-like cascades centred on the camera; this is from memory, the docs fetched gave only fragments. Sea-floor depth data attenuates waves, makes shoreline foam and shallow shading; it needs a depth cache (verified: search snippets of https://crest.readthedocs.io/en/4.17/user/water-appearance.html and the ocean-simulation page).
- **Inputs:** Spline mode and renderer mode feed the data layers; water exclusion via clip surfaces; water bodies for ocean, lake, river (verified: https://crest.readthedocs.io/en/stable/).
- **Queries:** Collision Source selects where CPU-side shape comes from (GPU compute shape queries, baked FFT, Gerstner), with a Max Query Count (verified: waves page). Velocity query jitter was reduced in 4.23 (verified: history page). Docs list pause support, network synchronisation and timelines (verified: docs index).
- **Underwater:** Renderer with portals and volumes (verified: docs index, headings only).
- **Shallow Water add-on:** Separate package, 272 MB, requires Crest 5, EUR 73.60 list, 1.4.7 on 2026-12-02. The store description was empty; keywords suggest shoreline, rapids and rivers. Crest says basic shallow behaviour (wave attenuation, shoreline foam) works without the add-on (verified: Asset Store pages, search snippet). The sim details are unverified.
- **Scale/LOD:** Camera-centred LODs; origin shifting for open worlds (verified: docs index).
- **Performance:** Not read. Quality parameters and a mobile guide exist (verified: docs index).
- **Limits:** Large asset, ocean-centric; dynamic waves are a local ripple solver, not fluid.
- **Borrow:** The "one combined surface texture sampled once" design, and CPU queries with selectable source (GPU readback, baked, or analytic) so gameplay never depends on one path.

## KWS Water System and KWS2 (kripto289)

- **Original KWS:** HDRP and URP versions; HDRP 1.5.11, EUR 72.68, latest 2025-08-18 (verified: https://assetstore.unity.com/packages/tools/particles-effects/kws-water-system-hdrp-rendering-205007). Rivers and ocean rendered with foam and shoreline; flow is not dynamically simulated (verified: search snippet of the same listing).
- **KWS2 dynamic water:** Pipelines: Built-in, URP, HDRP; Unity 2022.3 and newer. Official support is PC with DirectX and Vulkan; mobile, Metal, consoles, VR untested or unsupported (verified: https://kripto289.gitbook.io/kripto289-docs/).
- **Dynamic zone technique:** A placed zone runs a 2.5D heightfield: each cell stores height plus X/Z velocity. One continuous mesh over the zone, vertices displaced by the height. Water runs downhill from the scene depth, captured by a top-down orthographic camera at create/bake time (verified: https://kripto289.gitbook.io/kripto289-docs/manual/getting-started/dynamic-simulation).
- **Interaction:** `KWS_DynamicWavesSimulationEffector` injects data so water flows around objects. A flow source effector drives rivers and waterfalls. No simulation of vertical motion, so splashes are separate effects; the zone needs geometry to intersect (verified: same page).
- **Effects:** Dynamic foam, splashes, droplets, bioluminescent foam, wet surfaces, shoreline detection; lens effects, underwater transition, half-water line (verified: same page; https://80.lv/articles/create-realistic-interactive-water-with-this-real-time-tool-for-unity).
- **Scale/LOD:** Zones culled and updated by distance; GPU only (verified: dynamic-simulation page). Detail is limited by texture resolution per zone.
- **Performance:** Not measured in anything read. Vendor says best for low to mid wave heights (verified: search snippet).
- **Price:** 159 USD listing seen via search snippet (not re-verified on a store page).
- **Limits:** Caves and interiors need manual zone height; z-fighting near terrain.
- **Borrow:** Bake a top-down depth/height capture of the district once, then run the heightfield inside it. Streets and canals are mostly 2D, so this fits well.

## Stylized Water 2 and 3 (Staggart Creations) with extensions

- **What:** Art-directed water shader. SW3 released October 2024, rewritten for Render Graph (Unity 6 URP). It adds wave types, crest foam, decals, an 8x8 km ocean mesh component, waterfall prefabs (verified: https://discussions.unity.com/t/stylized-water-3-art-focused-water-shader/1542753).
- **Height prepass and query:** A height prepass lets other shaders read water height. A GPU height query system covers rivers and Dynamic Effects. No buoyancy samples ship; the query makes custom buoyancy possible (verified: same thread).
- **Dynamic Effects extension:** Effects are normal scene objects (meshes, particles, lines, trails) using a special shader that projects them onto the water, rendered by a render feature. Presets: ripple trail, impact ripple, rain drops, wind gust, waterfall impact (verified: search snippet of https://assetstore.unity.com/packages/vfx/shaders/dynamic-effects-for-stylized-water-3-extension-299321). EUR 18.40 list, 3.3.1 on 2026-09-23, URP only, needs Render Graph (verified: store page and snippet).
- **Underwater extension:** Box-collider trigger volumes define underwater areas; camera-following particle controller; ripples and shore waves affect the waterline (verified: thread and snippet).
- **Scale/LOD:** Mobile-scalable; planets and 2D not supported (verified: snippet).
- **Limits:** Not a simulation. Effects are decals in the water plane.
- **Borrow:** "Effects are ordinary game objects with a special shader" is a very low-friction authoring model. Trails on board and feet make wakes without a solver.

## Particle and voxel liquids

### Obi Fluid (Virtual Method)
- Version 7.2, 2026-08-26, EUR 55.20, Unity 6000.0.82 base (verified: https://assetstore.unity.com/packages/tools/physics/obi-fluid-63067).
- Position-based fluid particles with its own screen-space shader (refraction, absorption, scattering, triplanar); a custom shader is allowed (verified: search snippet of the reviews page). A user reported a 30 to 40 fps drop from the render feature in a heavy VR scene (verified: same snippet).
- Backends (Burst, compute) and diffuse-particle features are claimed in the brief but I could not confirm them: the Obi manual URLs returned 404 (unverified/from memory).
- Interaction: two-way with Obi objects; plain colliders are one-way (unverified/from memory).
- Borrow: Treat particle liquid as a short-lived hero effect (hydrant burst, fountain) with a hard particle budget.

### Zibra Liquid
- Version 1.5.2 is deprecated and cannot be bought; replacement is Zibra Liquid 2.1.5; Unity 6 listed as not fully supported (verified: https://assetstore.unity.com/packages/tools/physics/zibra-liquids-200718 and search snippet of the Zibra Liquid listing). Its core method (GPU, with an ML-based path in the 2021 article) is from memory.
- Not recommended as a reference beyond "GPU liquid with rigid colliders".

### Fluid Frenzy (Frenzy Byte)
- 2.5D shallow-water simulation, one height per texel. Solvers: Flux (pipe model) and Flow (heightfield with velocity); up to four fluid layers (verified: https://frenzybyte.github.io/fluidfrenzy/docs/index/ and https://frenzybyte.github.io/fluidfrenzy/docs/fluid_simulation_components).
- Features: erosion with sediment, lava with heat layer, mixing and solidifying into terrain, eight-layer terraforming, wetness layer, flow mapping, foam, ocean FFT, current particles, wet lens effect (verified: docs index and https://frenzybyte.github.io/fluidfrenzy/docs/fluid_rendering_components).
- Interaction: FluidRigidbody (buoyancy and advection), a Lite variant, Floater, Obstacle (a collider alone does not make fluid flow around it), modifiers for volume, source, force, path, waves, pressure, foam; ripple zone and impulse added in 2.0.9 (verified: docs and changelog https://frenzybyte.github.io/fluidfrenzy/changelog/index/).
- Readback: `Readback Height & Velocity` gives CPU gameplay data, a few frames behind the GPU; distance-to-fluid can be read too (verified: simulation components page). Determinism not addressed; multiplayer hooks are beta with a state-sync sample (verified: changelog 2.0.10).
- Scale/LOD: Tiles with neighbour edges and group id, pause when out of view or far, up to 32 tiles in one world renderer, GPULOD quadtree for big surfaces, Auto Unity Terrain merges terrains (verified: simulation and rendering pages, changelog 2.1.4).
- Baked surface playback: export a settled frame; no solver cost; no wakes after (verified: simulation components page).
- Limits: Speed capped at one texel per step; fluid cannot pass under and over an object. Needs compute for several features; Windows, Linux, Android, VR; macOS untested (verified: docs index).
- Price and version: 69.99 USD and 2.0.8 seen in snippet, now 2.1.4 on 2026-12-01 per changelog.
- Borrow: (1) Obstacles as explicit components, not auto from colliders. (2) A baked "frozen" mode for static water. (3) Modifier components (source, force, path, pressure) as the gameplay-facing API.

### FluXY (Virtual Method; Obi author)
- 2.5D GPU Eulerian grid solver run with fragment and vertex shaders; density and velocity textures output; 3D forces projected onto the 2D plane (verified: https://tiplaystudio.gitbook.io/tiplay-assets/fluxy-2.5d-fluid-simulator and https://gamefromscratch.com/fluxy-2-5d-fluid-simulator-for-unity-review/).
- Containers: flat rectangles or custom meshes in texture (UV) space; meshes need non-overlapping UVs with few seams (from a re-post site; weaker source). Can face the camera. Scene objects splat density and velocity into a container (verified: docs and review).
- Solver: Fast separable pressure solver, or a traditional one; pressure can double as a cheap wave sim (verified: docs).
- Controls: turbulence, pressure, buoyancy, surface tension, adhesion, wind; fluid can inherit container motion (verified: docs, review).
- Interaction: rigidbodies can drive the fluid or be driven by it, not both (verified: docs).
- Scale/LOD: Up to 16 containers atlased into one texture; resolution drops with Unity LOD groups (verified: docs).
- Limits: Not volumetric, no free surface, cannot do oceans or rivers (verified: docs). Version 1.4.2, 2026-01-20, EUR 43.24, all pipelines (verified: Asset Store page).
- Relation to FluidNinja: same idea (2D grid on a surface/billboard fed by splat inputs). FluXY is the nearest Unity analogue.
- Borrow: UV-space fluid on meshes: puddles, a fountain basin, a pool top. One atlas texture for many small sims is the key trick for city-scale counts.

### Fluvio and others
- Fluvio: very old SPH asset thread; no recent status found (verified: only a forum thread was in search results).
- Ethereal Fluids: raymarched volumetric fluid VFX, EUR 18.40, 1.0.1 on 2026-11-05, Unity 6000.3 (verified: https://assetstore.unity.com/packages/vfx/shaders/ethereal-fluids-real-time-3d-gpu-fluid-vfx-401970; technique inferred from keywords only).
- Box3D Unity integration (relevant: same physics engine family as ours): `Box3DWater` is a GPU position-based fluid with colliders mirrored to the GPU, sphere-impostor rendering into depth/thickness/foam buffers, bilateral blur, Beer-Lambert absorption, impulse coupling to dynamic bodies, with a budget of 128 dynamic bodies and 256 shapes, independent bodies not interacting (verified: https://raw.githubusercontent.com/Suvitruf/box3d-unity/dev/Documentation~/water.md). This is a third-party Unity wrapper; whether it matches a host's native physics is unknown.
- GPU SPH/FLIP newcomers 2025 to 2026: none clearly found beyond the above; open-source SPH demos exist (verified: search snippet).

## Puddle, rain and wetness systems

- **Unity Shader Graph weather sample:** Puddles subgraph (procedural puddles on up-facing surfaces), RainRipples subgraph, Wet subgraph (darker, more saturated base colour, higher smoothness); full Rain subgraph is costly, a lighter Rain Floor option drops drips (verified: https://docs.unity3d.com/Packages/com.unity.shadergraph@14.0/manual/Shader-Graph-Sample-Production-Ready-Weather.html, snippet).
- **Dynamic Rain Wetness:** Shader Graph subgraphs, falling and dripping, rain occlusion, terrain puddles, per-object coverage via occlusion zones (verified: search snippet of https://assetstore-fallback.unity.com/packages/tools/particles-effects/dynamic-rain-wetness-226176).
- **Enviro 3 UBER shader (4.99 USD):** dynamic puddles with waves and rain ripples, wetness with streaks; URP/HDRP (verified: snippet). Enviro and COZY weather suites drive wetness globally; UniStorm puddles were not verified.
- **Wet Stuff:** Decal-based wetness; deferred only, no URP/HDRP (verified: snippet).
- **Wet Shaders flood and puddles (12.49 USD):** HDRP ripples via flipbook of an atlas normal map (verified: snippet).
- **R.A.M 3:** Spline-built rivers with a flowmap painter; the 2019 version is for older Unity, Unity 6 users go to R.A.M 3 (verified: search snippet of https://assetstore.unity.com/packages/tools/terrain/r-a-m-2019-river-auto-material-2019-145937). Flowmap method itself is standard (from memory).
- **Liquid-in-bottle shaders:** Not researched in depth; commonly a shader that clips and wobbles a fill plane (unverified/from memory).
- **Interaction:** None; all are shader state with a global wetness float, plus zones that block rain (occlusion).
- **Borrow:** Global wetness scalar plus rain occlusion volume under awnings and bridges, and a flipbook ripple atlas for rain-on-puddle.

## Patterns across products

- **Three layers:** analytic base, local sim, effect injection. Crest, HDRP, Fluid Frenzy and SW3 each show this split.
- **Heightfield, not particles, for gameplay water.** KWS2, Fluid Frenzy, FluXY and Crest dynamic waves are all 2D grids. Particles appear only as VFX.
- **Placed volumes and decals feed shared textures** (HDRP deformers/foam, Crest inputs, KWS2 effectors, Fluid Frenzy modifiers).
- **Zones/tiles with distance pause or LOD**, and atlasing many small sims into one texture (FluXY).
- **Gameplay reads come from GPU readback with a lag of a few frames**, or from an analytic CPU twin (Crest). Nobody read promises bit-exact replays.
- **Obstacles are explicit.** Fluid Frenzy needs obstacle components; KWS2 uses an orthographic depth capture; FluXY needs splat inputs.
- **Baking** a settled sim for static water (Fluid Frenzy) and baked depth (KWS2, Crest depth cache).
- **Foam as its own advected layer** with generation threshold and dissipation (Fluid Frenzy, Crest).
- **Wet-surface state** is a separate cheap layer on top of everything.

## What transfers to Godot 4.7

- Compute heightfield sims map directly to RenderingDevice compute with ping-pong textures. Orthographic depth capture is a SubViewport or a compute pass over mesh depth. Fluid Frenzy's pipe model (Flux) is a small stencil and easy to port.
- UV-space sims (FluXY) need only a ShaderMaterial, a viewport texture or compute texture, and a shader reading the density texture. Atlasing many containers into one texture also works.
- Decal-style deformers: Godot has Decal nodes for albedo/normal, but not for vertex displacement. Use a global height texture sampled in the water vertex shader.
- Effects-as-objects (SW3): a dedicated render layer or SubViewport that draws trails and splash quads into a ripple texture works the same way.
- Crest-style dual path (GPU sim for visuals, analytic CPU function for gameplay) fits a deterministic game best: gameplay reads the CPU function only, never the GPU sim.
- GPU readback is not deterministic across drivers, and ours must be. Visual sims stay presentation-only; gameplay water (depth, current force, splash trigger) comes from deterministic zone data on the fixed tick.
- Particle liquids (Obi, Box3D water) in Godot would be a GDExtension or compute job; a PBF solver is not worth it for puddles and hydrants. The Box3D wrapper above hints at how a physics-engine fluid can couple through impulses, but would sit behind the Phys facade.
- Unity's Render Graph, URP and HDRP specifics do not matter; their ideas do.

## Idea seeds

1. Bake a top-down height/depth map of each district block once, then run a small heightfield sim in it only for streets with active water (KWS2 and Crest depth cache).
2. Run one atlas texture of small UV-space fluid containers for puddles, fountain basins and gutters, with LOD by camera distance (FluXY).
3. Make gameplay water analytic and deterministic: each puddle, stream or canal is a zone with a height function and a current vector, read only on the fixed tick (Crest dual path). The GPU sim only decorates it.
4. Feed splashes through a "ripple injection" texture: board wheels, feet and ragdoll bones write wake quads into it, with no per-object solver (SW3 Dynamic Effects and Crest sphere interactions).
5. Use explicit obstacle and source components (Fluid Frenzy) rather than scanning colliders; gameplay-facing modifiers: source, force, path, pressure.
6. Add a global wetness scalar plus rain-occlusion volumes under awnings and bridges, with a flipbook ripple atlas for rain on puddles (Enviro, Shader Graph weather sample).
7. Support a baked "frozen" mode for decorative water (Fluid Frenzy baked playback) so far blocks cost nothing.
8. Hydrant bursts and fountains: a capped-lifetime particle emitter, with a screen-space depth/thickness blur surface as a presentation-only effect (Obi, Box3D water). Hard-cap particles and keep outputs out of the score path.
9. Add an advected foam layer with generation threshold, dissipation and falloff controls, driven by velocity and impacts (Fluid Frenzy, Crest).
10. A GPU height query plus a lag-aware API that states "this value is N frames old" would keep replays safe; the lagging readback pattern is documented by Fluid Frenzy.

## Sources

- https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/water.html (topic index only)
- https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.4/manual/water-capabilities-of-the-water-system.html
- https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/water-scripting-in-the-water-system.html (404 on fetch; snippet only)
- https://digitalproduction.com/2025/04/28/unity-6-1-surfing-waves-and-shading-smarter.md
- https://discussions.unity.com/t/urp-water-attack-boat-demo/1619622 (snippet only)
- https://crest.readthedocs.io/en/stable/ , /user/waves.html , /about/history.html
- https://assetstore.unity.com/packages/tools/particles-effects/crest-water-5-oceans-rivers-lakes-268614
- https://assetstore.unity.com/packages/tools/particles-effects/crest-water-5-shallow-water-276971
- https://assetstore.unity.com/packages/tools/particles-effects/kws-water-system-hdrp-rendering-205007
- https://kripto289.gitbook.io/kripto289-docs/ and /manual/getting-started/dynamic-simulation
- https://80.lv/articles/create-realistic-interactive-water-with-this-real-time-tool-for-unity
- https://discussions.unity.com/t/stylized-water-3-art-focused-water-shader/1542753
- https://assetstore.unity.com/packages/vfx/shaders/dynamic-effects-for-stylized-water-3-extension-299321
- https://assetstore.unity.com/packages/tools/physics/obi-fluid-63067
- https://assetstore.unity.com/packages/tools/physics/zibra-liquids-200718
- https://frenzybyte.github.io/fluidfrenzy/docs/index/ , /docs/fluid_simulation_components , /docs/fluid_rendering_components , /changelog/index/
- https://assetstore.unity.com/packages/tools/physics/fluxy-2-5d-fluid-simulator-203795
- https://tiplaystudio.gitbook.io/tiplay-assets/fluxy-2.5d-fluid-simulator
- https://gamefromscratch.com/fluxy-2-5d-fluid-simulator-for-unity-review/
- https://assetstore.unity.com/packages/vfx/shaders/ethereal-fluids-real-time-3d-gpu-fluid-vfx-401970
- https://raw.githubusercontent.com/Suvitruf/box3d-unity/dev/Documentation~/water.md
- https://docs.unity3d.com/Packages/com.unity.shadergraph@14.0/manual/Shader-Graph-Sample-Production-Ready-Weather.html (snippet)
- https://assetstore.unity.com/packages/tools/terrain/r-a-m-2019-river-auto-material-2019-145937 (snippet)

Could not verify: Obi 7 backends and diffuse particles (manual 404), Crest LOD cascade internals and Shallow Water technique, HDRP FFT band details, KWS2 version and buoyancy API, Zibra current feature set, UniStorm puddles, COZY, Fluvio status, liquid-in-bottle products, any determinism claims.

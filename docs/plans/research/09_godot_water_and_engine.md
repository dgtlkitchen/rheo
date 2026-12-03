# Research 09: Godot water ecosystem and engine capabilities

Researched on 2026-12-02. Stable Godot is 4.7.2. Godot 4.8 is in beta.

1. Godot has many water **surfaces** (Gerstner and FFT oceans, river meshes, toon shaders) but almost no water **simulation**. Nothing like FluidNinja exists: no GPU 2D fluid field that drives surfaces, fog, foliage and particles together.
2. The two closest pieces are the official compute ripple demo (wave equation on the main RenderingDevice, shared through `Texture2DRD`) and a free 2026 shallow-water addon for beaches. Both prove the pattern we need.
3. Nobody covers city water: puddles that react, wet streets, gutter flow, hydrants, fountains. Existing puddle work is one post-process shader.
4. The engine gives us what we need: compute on the main device with zero-copy textures, CompositorEffect passes, stencil (4.5), decals with normal and roughness, global uniforms, GPU particle heightfield collision, fog shaders. The hard limits are around transparent water (no SSR on it, not in depth or normal buffers) and GPU readback (blocking or frames late).
5. Every buoyancy and interaction addon assumes Godot `RigidBody3D`. We need our own physics-agnostic input API, and GPU water can never feed deterministic gameplay.

How claims are marked: `(verified: KEY)` means I fetched and read the page; the key is listed under Sources. `(search summary: KEY)` means I only saw a search-result summary of the page. `(unverified)` means from memory. Repo dates, stars and licences come from the public GitHub API on 2026-12-02 `(verified: GH-API)`.

## A. Existing Godot work

### Overview table

| Project | Technique | Godot version | Last update | Licence | Verdict |
|---|---|---|---|---|---|
| Official "Compute Texture" demo | Wave-equation ripples in a compute shader on the main RD, `R32_SFLOAT`, `Texture2DRD` | Follows engine | Maintained by Godot | MIT (unverified) | **Start here.** The canonical pattern. |
| Realistic Shoreline & Ocean Waves (Reboot16) | Nonlinear shallow-water equations, finite-volume, 9 compute kernels, foam and wet-sand memory | 4.7+ Forward+ | 2026-07-05 | MIT code, CC0 assets, free | **Most relevant sim.** Study it. Tested on Windows/NVIDIA only. |
| GodotOceanWaves (2Retr0) | FFT ocean, Stockham FFT in compute, cascades, Jacobian foam, GPU particle spray | Not stated | Last commit 2024-09-27, push 2025-04-29 | MIT | Best open RD compute code. Open ocean, so wrong scale for us. |
| godot4-oceanfft (tessarakkt) | FFT ocean, CDLOD quadtree mesh, basic buoyancy, basic underwater | 4.3+ | Push 2025-11-19 | MIT | "Early work in progress". Reference only. |
| Waterways (Arnklit) | River mesh from Bezier curves, baked flow and foam maps, global height/flow maps, Buoyant node | `main` is Godot 3; branches `godot4_0`, `godot4_5_1` exist | `main` 2022-08; repo push 2025-12-17 | MIT | Best flow-map reference. Not a simulation. |
| Waterways .NET (Tshmofen) | C# port of Waterways | 4.2, .NET 8 | Push 2025-09-05 | MIT | Needs C#. Baking only in the Godot 3 original. Skip. |
| Realistic Water Shader (UnionBytes) | Classic water shader demo | README says 3.4.2; branch `4` fixed for 4.2 | 2026-04-15 (merge) | MIT per README | Old style. Low value. |
| Boujie Water Shader | Water shader plus infinite-ocean mesh tools | 4.1+ | Push 2026-04-16 | MIT | Simple and clean. Not interactive. |
| StayAtHomeDev Infinite Ocean / Water Shader V1 | Tutorial shaders | Early 4.x | Not checked | Pay what you want | Teaching material. Reported broken on newer versions. |
| Crigz ripple tutorial | Unity ripple sim ported to Godot (video) | Not stated | Article 2022-10-26 | n/a | Tutorial only. |
| godot-interactive-water (Namey5) | Height-field ripples, nested SubViewport ping-pong | 4.3 | 2025-02-06 | MIT | Shows the no-compute path and its limits. |
| DynamicWaterDemo (CaptainProton42) | GPU dynamic surface with object interaction | Godot 3 era (not stated) | 2022-06-14 | MIT | Good paper reference. Old. |
| 2D-Fluid-Simulation (Maaack) | Navier-Stokes on the GPU with shader passes | 3.4 | 2022-03-15 | None stated | Nearest FluidNinja analogue. Prototype, Godot 3. |
| FlameSim (software.twins) | CPU Eulerian solver, MAC grid, projection, C++23 GDExtension | 4.5 | 2026-09-14 | MIT | CPU, tiny grids. Shows GDExtension packaging. |
| FLIP water 2D (aklos) | CPU 2D FLIP/PIC GDExtension, domain follows a target | 4.2+ | Push 2026-11-18 | None stated | Good ideas: scrolling domain, rasterised colliders. |
| 3D SPH Fluid Simulation (deni10000) | GPU SPH in compute, spatial hash, 3D SDF collision, MultiMesh spheres | 4.6 | 2026-05-04 | MIT (asset page) | Only GPU particle liquid addon. No surface rendering. |
| MLS-MPM in Godot (Miotismon) | MLS-MPM in compute, 150k particles, screen-space fluid rendering via Compositor | Not stated | Push 2026-02-25 | MIT | Thesis demo. Only SSFR example found. |
| Godot Rapier Physics (Salva fluids) | Particle fluids coupled to Rapier bodies, `Fluid2D`/`Fluid3D` | 4.x | Push 2026-11-20 | MIT | Tied to Rapier as the physics server. Not usable with Box3D. |
| Rain puddles shader (shadecore_dev) | Full-screen post-process: depth normals, noise puddles, own SSR, procedural ripples | 4.x | 2025-06-11, updated 2026-11 | CC0 | Only puddle work found. Not interactive. |
| Swell (preview) | Gerstner or FFT ocean, shores, rivers, lakes, rain and puddles, underwater | 4.7.2+, tested on 4.8 beta | Preview 2026-11-08 | Not stated, "free" planned | Widest feature list. Not released. "Surface simulation, not fluid simulation". |
| OceanPro (Cornfield Labs) | FFT ocean, contact foam, GPU surface sampling, buoyancy | 4.7 | 2026-09-10 | Paid, $25 | Windows only. Ocean. Skip. |
| Ocean3D | One Gerstner function for shader and CPU | 4.7 | 2026 (v0.1.0) | Paid, $2, no redistribution | Idea: same function on both sides. |
| Stylized Water (TinyLanternDev) | Gerstner, caustics, own SSR, touch ripples, buoyancy, underwater, waterfall node | 4.7+ | 2026-11 (v1.1.1) | Paid, $14.99 | Good feature checklist for stylised water. |
| Stylized Water Shader (EmacE Art) | Toon water, foam collars, caustics | 4.7 | 2026-11-07 | Proprietary | Shader only. |
| Water Shader (artjosh) | Paintable water, 12 looks, wakes, terrain sculpt | 4.x | v3.3.0, 2026-11/12 | Paid, $3.99 | Shader and paint tool. |
| emilje/godot-water-shader | Gerstner, Jacobian foam, intersection foam, refraction | 4.x | Push 2026-11-25 | MIT | Fresh and simple. Works without compute. |
| Buoyancy addons (Hydro, WaterBox, FloatableBody, Bounded Buoyancy) | Forces on `RigidBody3D` | 3 and 4 | Hydro push 2024-12-12 | MIT (Hydro) | All assume Godot physics bodies. |

### Notes per project

**Official Compute Texture demo.** A compute shader fills a height texture; a material shader reads it and builds normals. It creates three `R32_SFLOAT` 512x512 textures on the main RenderingDevice with sampling, storage and copy-to usage bits. It rotates the three RIDs instead of copying. It runs all RD code through `RenderingServer.call_on_render_thread`, and points a `Texture2DRD` at the newest RID each frame. Dispatch is `(size - 1) / 8 + 1` groups per axis. (verified: E-computedemo, E-computedemo-src)

**Realistic Shoreline & Ocean Waves.** Solves the depth-averaged nonlinear shallow-water equations with a second-order central-upwind finite-volume scheme. It keeps water depth positive at the waterline and handles shocks in the surf. Nine GLSL compute kernels: solver step, boundaries, wave maker, foam, ground memory, bathymetry, diagnostics. State is exposed as zero-copy `Texture2DRD`. Grids: 608x608 at 5 cm for the beach, up to 2048x2048. Sand darkens when wet and dries over 45 seconds. Obstacles are part of the terrain height. Stated limits: no vertical spray (needs a particle layer), detail bound to cell size, tested only on Windows with NVIDIA. Claimed 60 fps for the beach on an RTX 4070 laptop with the solver under 5% of GPU. GDScript only, no GDExtension. (verified: E-shorewaves-itch, E-shorewaves-store)

**GodotOceanWaves (2Retr0).** FFT of a wave spectrum through a compute pipeline. Several cascades with their own tile sizes. Only one cascade updates per frame when the frame is fast; this spreads the cost. Foam comes from the displacement Jacobian and decays over time. Spray is `GPUParticles3D` with a custom particle shader, culled by foam amount. The author dropped an asynchronous design because of CPU-GPU texture transfers. No buoyancy or readback API. 3.4k stars. (verified: E-oceanwaves) A forum thread reports it does not open cleanly in 4.5+ and points to a fork. (search summary: E-forum-43to44)

**godot4-oceanfft (tessarakkt).** Tessendorf FFT in compute, quadtree CDLOD mesh, "basic" buoyancy, underwater and whitecaps. The to-do list still has splash particles, shoreline interaction and multiplayer sync. (verified: E-oceanfft)

**Waterways (Arnklit).** River meshes from curves. Baking raycasts against colliders, builds a distance field, then flow and foam maps. A `WaterSystem` node bakes global height and flow maps for other shaders. A `Buoyant` node floats `RigidBody` objects. The README names no Godot version. (verified: E-waterways) The Asset Library entry is for Godot 3.2, v0.2.1 from January 2021; the author paused Godot 4 work in 2023. (search summary: E-waterways-assetlib, E-waterways-issue20) Branches `godot4_0` and `godot4_5_1` exist and the repo was pushed in December 2025, so a 4.5 port is in progress on a branch. I did not read that branch. (verified: GH-API)

**Namey5 godot-interactive-water.** Height field in two channels (current and previous state). `ViewportTexture` cannot reference its own viewport, so the author nests SubViewports that reference each other. The simulation is tied to frame rate and resolution. (verified: E-interactive-water)

**DynamicWaterDemo.** GPU dynamic water surface with objects, after the Cords and Staadt paper on open water with interacting objects. (verified: E-dynamicwater)

**Maaack 2D-Fluid-Simulation.** Navier-Stokes in real time with Godot 3.4 shader passes, not compute. (search summary: E-maaack; dates verified: GH-API)

**FLIP water 2D (aklos).** CPU FLIP/PIC with `WorkerThreadPool`. The domain re-centres on a target in whole-cell steps; water stays fixed in world space and water leaving the domain is deleted. Colliders from Godot 2D physics are rasterised onto the grid every frame. A 240x140 grid with 26k particles costs about 4 ms on 16 threads. Ships Linux, Windows and macOS universal binaries. (verified: E-flip2d)

**FlameSim.** CPU projection solver on a staggered grid, C++23 GDExtension. Obstacles can change at runtime. The author advises grids of tens of cells per axis. (verified: E-flamesim)

**3D SPH Fluid Simulation.** Density, pressure, viscosity and integration in compute shaders. Neighbour search by spatial hashing with a GPU prefix sum. Collision against a 3D SDF texture. Particles drawn with MultiMesh. Claims 32k+ particles on mid-range GPUs without naming hardware. (verified: E-sph)

**MLS-MPM in Godot.** A bachelor thesis. Went from C# to compute shaders. 150k particles in real time. Renders with screen-space fluid rendering built on the Compositor. A sphere stirs the fluid. (verified: E-mlsmpm)

**Screen-space fluid rendering in general.** A July 2026 forum thread on Godot 4.7 asked how to get particle depth and additive thickness buffers. Nobody answered the CompositorEffect route. The thread settled on a two-pass material in an HDR SubViewport (depth in two channels, thickness in a third). SubViewports cannot follow several cameras at once. (verified: E-ssfr-thread)

**Godot Rapier Physics.** `Fluid2D` and `Fluid3D` nodes simulate particle fluids with elasticity, viscosity and surface tension effects. Renderers draw one MultiMesh instance per point; a shader renderer exists for 2D only. No performance numbers. The nodes are provided by the Rapier physics server. (verified: E-rapier-fluids)

**Rain puddles shader.** A spatial shader on a full-screen triangle. It rebuilds world position and normals from the depth texture, masks puddles with two noise layers on upward faces, ray-marches its own reflections, and adds procedural ripples. No raindrops, no interaction. (verified: E-puddles)

**Swell.** A solo developer preview. Ocean by Gerstner or FFT, a shore depth map that ray-tests the seabed or reads Terrain3D, rivers from paths, lake volumes, weather with rain and puddles, underwater fog, caustics. Objects query height with the same wave maths as the shader. Forward+ on Windows and Linux only. The author says most of the code was written by an AI assistant. No repository link yet. Release planned for late 2026 or early 2027. (verified: E-swell)

**Commercial products.** OceanPro, $25, Windows only, performance on other GPUs untested (verified: E-oceanpro). Ocean3D, $2, pure GDScript, deterministic wave function, AI-assisted (verified: E-ocean3d). Stylized Water by TinyLanternDev, $14.99, runs on all three renderers, CPU floater uses the same wave function as the shader (verified: E-stylized-itch, E-stylized-80lv). EmacE Art toon shader on the Godot Asset Store, proprietary licence (verified: E-emace). artjosh paintable water, $3.99 (verified: E-artjosh). The Godot Asset Store is in beta at store.godotengine.org and is run by the Godot Foundation. (verified: E-shorewaves-store)

**Buoyancy and underwater.** Buoyancy addons apply forces to `RigidBody3D`: Hydro, WaterBox, FloatableBody, Bounded Buoyancy. (search summary: E-buoyancy) A community waterline shader uses a full-screen quad and the same displacement texture as the water plane. (search summary: E-waterline)

**Terrain3D.** It has no water of its own. Its status page points to Waterways for rivers and to Realistic Water Shader or Infinite Ocean for lakes and oceans. (search summary: E-terrain3d; the page itself returned 404 when fetched)

**Compute helpers.** compute-shader-plus wraps compute shaders and their uniforms; MIT; pushed 2026-11-29. (verified: GH-API)

## B. Engine capabilities

### B1. RenderingDevice compute shaders

- Compute works only on RenderingDevice renderers (Forward+ and Mobile). Not in Compatibility, not in headless mode. (verified: D-compute, D-rd)
- Shaders are GLSL `#version 450` with a `#[compute]` header. (verified: D-compute)
- Texture usage bits include sampling, storage, storage-atomic, CPU-read, can-update, can-copy-from, can-copy-to. `texture_is_format_supported_for_usage()` checks a format at runtime. (verified: D-rd)
- `Texture2DRD` wraps an RD texture so materials can sample it. (verified: D-tex2drd) The official demo uses `R32_SFLOAT` storage textures this way on the main device. (verified: E-computedemo-src)
- `submit()` and `sync()` exist only on local devices. A local device has one frame of delay; the main device usually cycles three. (verified: D-rd)
- Textures from a local device cannot be drawn through `Texture2DRD`. Users create the texture on the main device instead, or share it with `texture_create_from_extension()`, which has caused crashes. (search summary: F-localrd)
- Readback: `buffer_get_data()` and `texture_get_data()` block the GPU until the data arrives. The async versions call back some frames later, set by the `frame_queue_size` project setting. Large downloads stay costly. `TEXTURE_USAGE_CPU_READ_BIT` makes texture readback faster. (verified: D-rd)
- `sync()` right after `submit()` stalls the CPU. The docs advise waiting two or three frames. Long dispatches can trigger a driver reset on Windows. (verified: D-compute)
- Local devices cannot be inspected with RenderDoc. (verified: D-compute)
- Barriers are inserted automatically; `barrier()` is deprecated and does nothing. (verified: D-rd)
- RD code on the main device should run through `RenderingServer.call_on_render_thread`. (verified: E-computedemo-src)
- Limits such as workgroup count and size are queried with `limit_get()`. (verified: D-rd)
- Since 4.7 there is also `DrawableTexture2D`: a texture you blit into with an optional custom blit shader, in RGBA8, RGBA16F or RGBA32F, with up to four targets per blit. The blit methods are marked experimental. (verified: D-drawable, R-47)

So for us: run the simulation on the main RenderingDevice from the render thread, share results as `Texture2DRD`, and never read results back for gameplay.

### B2. CompositorEffect and render-callback stages

- A `CompositorEffect` is attached through a `Compositor` on a WorldEnvironment or a Camera3D. Forward+ and Mobile only. (verified: D-compositor)
- Five stages: pre-opaque (after the depth prepass), post-opaque, post-sky, pre-transparent (after the back buffers are made), post-transparent (before built-in post-processing). (verified: D-compeffect)
- The callback gets `RenderSceneBuffersRD`. It gives colour, depth and velocity textures per view, the internal size before upscaling, MSAA state, and named cached textures. Effects can create and cache their own textures there. (verified: D-rsb)
- The docs example binds the colour buffer as an `rgba16f` storage image and reads and writes it in compute. So writing colour is supported. (verified: D-compositor)
- `needs_normal_roughness` makes the prepass output normal and roughness; read it with `get_texture("forward_clustered", "normal_roughness")` and decode it with a provided function. Forward+ only. `needs_separate_specular` and `needs_motion_vectors` also exist. (verified: D-compeffect)
- With MSAA, `access_resolved_color` and `access_resolved_depth` trigger a resolve first. (verified: D-compeffect)
- The class is marked experimental. The callback runs on the render thread. Only 3D pipeline stages are exposed. (verified: D-compeffect, D-compositor)
- Drawing geometry with custom raster pipelines inside a callback is possible in the API (`draw_list_begin`, `render_pipeline_create`), but I found no documented example and no official guidance. Culling would be ours to do. (verified for the API: D-rd; open question raised in E-ssfr-thread)
- The main renderer's stencil buffer cannot be copied to a custom texture in a compositor effect. (verified: D-spatial)

So for us: use compositor effects for underwater tint, screen-space liquid compositing and lens droplets; expect API changes.

### B3. Screen and depth texture, and what transparent water can read

- `hint_screen_texture` is copied once, after opaque geometry and before transparent geometry. Transparent objects are not in it. A material that uses it is treated as transparent. (verified: D-screen)
- `hint_depth_texture` gives non-linear depth; position is rebuilt with `INV_PROJECTION_MATRIX`. `hint_normal_roughness_texture` is Forward+ only and holds prepass objects. (verified: D-screen)
- Blur by sampling higher mip levels needs a mipmap filter on the uniform. (verified: D-screen)
- Built-in refraction is a screen-space effect and forces the material to be transparent. It cannot refract itself or other transparent materials; off-screen objects are missing; opaque objects in front bleed in. (verified: D-stdmat)
- Transparent materials cast no shadows, are not in the normal-roughness buffer, do not appear in screen-space reflections, and do not receive screen-space reflections. Reflection probes still work. (verified: D-stdmat, D-limits, D-env)
- Sorting is per object origin, back to front. There is no order-independent transparency. (verified: D-limits)
- `depth_draw_always` lets a transparent material write depth; `depth_prepass_alpha` is also available. (verified: D-spatial)
- SSR is Forward+ only and was overhauled in 4.6 with better roughness handling and half or full resolution. (verified: D-env, R-46)
- SSS is Forward+ only. (verified: D-stdmat)

So for us: keep wet streets and thin puddles opaque so they get SSR for free; reserve transparent water for deep bodies and give it probe or own ray-marched reflections.

### B4. Stencil

- Stencil support arrived in 4.5. (verified: R-45, D-stdmat)
- `BaseMaterial3D` has `stencil_mode` (disabled, outline, x-ray, custom), flags (read, write, write on depth fail), a compare function and a reference value. (verified: D-basemat)
- In shaders, `stencil_mode` takes read, write, write-if-depth-fail and compare options. The docs mark it experimental. (verified: D-spatial)
- Stencil can only be read in the transparent pass. Materials that write stencil are always drawn in the transparent pass. (verified: D-spatial, D-stdmat)
- Compositor effects cannot copy the stencil. (verified: D-spatial)

So for us: use stencil to cut water out of closed spaces (a submerged car cabin, a manhole) and to mask "inside water volume" for transparent passes; do not plan a post-process that reads it.

### B5. Decals

- A Decal has albedo, normal, ORM and emission textures. ORM is AO in red, roughness in green, metallic in blue. (verified: D-decals)
- Normal and ORM blend by the albedo texture's alpha, so an albedo map is required. Albedo mix can be 0 for normal/ORM-only decals. The docs name wet puddles as a use. (verified: D-decals)
- Decals cannot use custom shaders. (verified: D-decals)
- Forward+ shares a default budget of 512 clustered elements in view with lights and probes. Mobile allows 8 decals per mesh. No decals in Compatibility. (verified: D-decals)
- Cost follows screen coverage more than count. Normal fade and distance fade exist. (verified: D-decals)
- Decals apply to opaque and transparent surfaces. (verified: D-decals)
- Whether a `Texture2DRD` can be used as an animated decal texture is not documented. (unverified)

So for us: decals suit static puddles, splash marks and drying stains; animated ripples must come from the surface shader, not from decals.

### B6. Global shader uniforms

- Declared in Project Settings, used with `global uniform`. Shaders fail to compile if the global is missing. (verified: D-shading)
- `RenderingServer.global_shader_parameter_set()` is cheap and can be called often. Reading back is slow. (verified: D-shading)
- Available in canvas item, spatial, particles, sky and fog shaders. (verified: D-shading)
- Globals can be added and removed at runtime with a small cost. (verified: D-shading)
- Sampler types (2D, 3D) are allowed as globals. (unverified, from memory; the page read does not list types)

So for us: publish the sim textures and the sim window transform as globals so any game material, particle or fog shader can read them without wiring.

### B7. GPUParticles3D collision, attractors, sub-emitters, custom particle shaders

- Collision nodes: box, sphere, SDF, heightfield. They affect only `GPUParticles3D`. (verified: D-pcoll, D-pheight)
- The heightfield is built at runtime from meshes inside its box. Resolutions from 256 to 8192. It can follow the camera. Update modes: when moved, or always (costly). It cannot represent overhangs. The docs recommend it for rain. (verified: D-pheight)
- The SDF collider is baked in the editor and static. It handles overhangs and tunnels. Forward+ and Mobile. (verified: D-pcoll)
- Particle AABB must overlap the collider. Higher fixed FPS checks collisions more often. (verified: D-pcoll)
- Attractors: box, sphere, vector field. The vector field takes a `Texture3D`; colour encodes direction, grey is zero. (verified: D-pattr)
- Sub-emitters fire constantly, at end, or at collision. Chains are allowed; self-reference is not. The sub-emitter's `amount` caps live particles. (verified: D-psub)
- Particle shaders have `start()` and `process()`, keep state between frames, and expose `COLLIDED`, `COLLISION_NORMAL`, `COLLISION_DEPTH`, `ATTRACTOR_FORCE`, `CUSTOM`, six `USERDATA` slots and `emit_subparticle()`. (verified: D-pshader)
- Particle shaders can read global uniforms. (verified: D-shading) They can sample textures, as the built-in process material does. (unverified in the pages read)
- Mesh LOD and MultiMesh rules also apply to particles. (verified: D-lod)

So for us: splash and rain particles collide with the heightfield collider and sample our flow texture in a custom process shader; they stay cosmetic because nothing comes back to the CPU.

### B8. Fog volumes and volumetric fog shaders

- Volumetric fog is Forward+ only. (verified: D-volfog)
- `FogVolume` shapes: ellipsoid, cone, cylinder, box, world. Density can be negative to carve fog out. (verified: D-volfog)
- Froxel resolution is set by volume size and depth. Temporal reprojection smooths it but ghosts behind moving volumes. Thin volumes flicker. (verified: D-volfog)
- Fog shaders have one `fog()` function with `WORLD_POSITION`, `OBJECT_POSITION`, `UVW`, `SIZE`, `SDF`, and write `DENSITY`, `ALBEDO`, `EMISSION`. They run once per froxel touched by the volume's bounding box. (verified: D-fogshader)
- Fog shaders can use global uniforms. (verified: D-shading)

So for us: mist over fountains, hydrant spray and steaming wet streets can be fog volumes whose shader samples the sim density, kept small because cost follows the bounding box.

### B9. MultiMesh and mesh LOD

- A MultiMesh draws many instances in one call. Culling is all or nothing for the whole MultiMesh. Split by area to get culling. (verified: D-multimesh)
- `visible_instance_count` lets you allocate once and vary the drawn count. `RenderingServer.multimesh_set_buffer()` sets all instances from one array, ideal from C++. (verified: D-multimesh)
- Automatic mesh LOD is generated on import and picked by screen coverage. All instances of a MultiMesh or particle system share one LOD level. Per-node `lod_bias` and per-viewport threshold exist. (verified: D-lod)
- The LOD page says nothing about vertex-displaced meshes. (verified: D-lod)

So for us: water surface patches are our own tessellated meshes with our own LOD; MultiMesh is for droplets and debris, split into local groups.

### B10. SubViewport orthographic captures

- SubViewports have update modes (never, once, always, when parent visible) and clear modes. They can own a separate World3D. (verified: D-viewports)
- `use_hdr_2d` gives a 16-bit-per-channel framebuffer. (verified: D-viewport-class)
- `transparent_bg` disables SSR, SSS and depth of field in that viewport. (verified: D-viewport-class)
- A `ViewportTexture` cannot reference its own viewport, which forces nested viewports for feedback. (verified: E-interactive-water)
- The pages read do not show any way to get a SubViewport's depth buffer as a texture. (verified as absent in: D-viewports, D-viewport-class, first 100k characters) The usual workaround is a material that writes depth or height into colour. (unverified)
- A SubViewport follows one camera. (verified: E-ssfr-thread)

So for us: capture the ground height under the sim window with a top-down orthographic SubViewport and a height-to-colour override material, updated only when the window moves.

### B11. Shader instance uniforms

- `instance uniform` works in spatial and canvas item shaders. Values are set per `GeometryInstance3D` with `set_instance_shader_parameter()`. (verified: D-shading)
- Only scalars and vectors. No textures, no arrays. Practical limit of 16 per shader. `instance_index` avoids clashes. (verified: D-shading)
- Texture choice per instance needs a texture array plus an index. (verified: D-shading)

So for us: per-object wetness, submersion level and drip timers fit in instance uniforms without duplicating materials.

### B12. GDExtension packaging

- A `.gdextension` file has configuration, libraries, icons and dependencies sections. (verified: D-gdext)
- `[libraries]` maps feature tags (OS, build type, architecture) to a binary. Lines are matched top to bottom. Relative paths are recommended so the addon works from any folder. (verified: D-gdext)
- `compatibility_minimum` (4.1+) and `compatibility_maximum` (4.3+) gate engine versions. (verified: D-gdext)
- `reloadable` reloads after a rebuild, with godot-cpp since 4.2. It is meant for development. (verified: D-gdext)
- Hot reload still has open crash reports, some on macOS and some on 4.6. (search summary: F-hotreload)
- 4.5 added main-loop callbacks for extensions. 4.6 made the interface JSON-defined. 4.7 lists loaded extensions in Project Settings. (verified: R-45, R-46, R-47)
- Existing addons ship Linux, Windows and macOS universal binaries in the addon folder. (verified: E-flip2d)

So for us: keep the core in GDScript and GLSL so it installs with no binaries; add a C++ extension only for proven hot spots, with prebuilt libraries for the three desktop targets.

### B13. Metal and MoltenVK

- Forward+ and Mobile run on Vulkan, Direct3D 12 or Metal. (verified: D-renderers)
- Godot has a native Metal driver for Apple Silicon. Shaders go from GLSL to MSL through SPIRV-Cross. x86 Macs fall back to MoltenVK. (verified: D-arch)
- Since 4.7, Metal 4 is used when the OS supports it (macOS 26+), with Metal 3 as fallback. (verified: D-arch)
- Ray query and ray-tracing pipeline features are not available on macOS. (verified: D-rd)
- Direct3D 12 is the default for new Windows projects since 4.6. (verified: R-46)
- The shader baker (4.5) precompiles shaders at export; it cut load times a lot on Metal and D3D12. (verified: R-45)
- I found no official list of compute limits on Metal. (not confirmed)
- The 2026 compute water addons state Windows-only testing. (verified: E-shorewaves-itch, E-oceanpro, E-swell)

So for us: we target three back ends (Metal, D3D12, Vulkan); stick to plain float storage formats, check formats at runtime, and test on Metal from day one because nobody else does.

### B14. New in 4.5, 4.6 and 4.7 that touches water

- 4.5: stencil support, shader baker, specular occlusion from ambient light, bent normal maps. (verified: R-45)
- 4.6: SSR overhaul, octahedral maps for reflection and radiance probes, D3D12 default on Windows, Jolt default for new 3D projects. (verified: R-46)
- 4.7: `DrawableTexture2D`, `AreaLight3D`, clearcoat fixes, per-pass environment buffers, HDR output, scale and rotation for 3D particles, Metal 4. (verified: R-47, D-arch)
- 4.7 release page shows nothing on compositor, compute, decals, transparency or fog. (verified: R-47) I cannot confirm any 4.7 change to how transparent objects interact with SSR or the depth buffers.
- 4.7 stable date: 18 June 2026 according to a third-party blog only. (search summary: N-47date)
- 4.8 is at beta 4 (18 November 2026) with texture streaming and screen-space contact shadows. (search summary: N-48) Not read in detail.

So for us: build on 4.7 features, treat stencil shader modes, CompositorEffect and DrawableTexture2D as experimental, and re-check on 4.8.

## Gaps

What nobody has built for Godot yet, as far as I could find:

1. A GPU 2D fluid field (stable fluids or similar) that other systems consume. The only Navier-Stokes work is a Godot 3 prototype and a small CPU extension.
2. One simulation that drives several consumers at once: surface, particles, fog, foliage, decals. Every project feeds one water mesh.
3. City water: interactive puddles, wetness that builds and dries, gutter flow, drains, hydrants, fountains.
4. A camera-following simulation window in 3D with world-anchored content. Only the 2D FLIP addon scrolls its domain.
5. A physics-agnostic interaction API. All interaction and buoyancy code depends on Godot physics bodies.
6. Any statement about determinism, replays or networking of interactive water. Only analytic wave functions are called deterministic.
7. Jets and sprays that pool on the ground and then flow.
8. A packaged screen-space liquid renderer for particle fluids. The SPH addon draws spheres; the MLS-MPM thesis is a demo.
9. Compute water tested on Metal.
10. A shared ground-height capture used by both the water sim and particle collision.
11. Waterline and underwater handling for small bodies (pools, canals) using stencil.
12. Automatic flow-map baking that works in Godot 4 without C#.

## Idea seeds

1. **One fluid field, many consumers.** A small compute core on the main RD owns velocity, height and wetness textures. Surface, particle, fog and foliage modules only read those textures through globals.
2. **Scrolling sim window.** The grid follows the camera in whole-cell steps and shifts its contents, so water stays fixed in the world. Cells leaving the window are dropped or saved into a coarse "memory" map.
3. **Disturber list instead of physics bodies.** The game sends plain data each tick: capsules or spheres with position, radius and velocity for wheels, board and ragdoll bones. The plugin rasterises them into force and obstacle textures. No Godot physics types in the API.
4. **Wetness as an opaque surface feature.** Ship a `.gdshaderinc` that street materials call. It lowers roughness, darkens albedo and adds ripple normals from global textures. Wet streets then keep SSR, AO and decals.
5. **Puddle ripples from the official demo.** One `R32_SFLOAT` wave-equation texture per window, three textures rotated. Disturbers and raindrops inject height. Only puddle pixels use it.
6. **Low spots fill first.** Capture ground height top-down once per window shift. Puddle depth is rain level minus ground height, so puddles appear in real dips and grow with rain.
7. **Shallow-water mode for floods.** For hydrant bursts and gutters, run shallow-water equations over the captured height, as the shoreline addon does. Water runs downhill to drain cells that remove it.
8. **Wet memory.** Keep a slow texture of where water has been. Surfaces stay dark and glossy and dry over a set time. Crash splashes stamp into it.
9. **Sources from deterministic events.** Splash, jet and rain sources come from game events with tick stamps, not from GPU particle feedback. The same replay then gives the same sources.
10. **Particles read, never write.** Splash particles sample the flow and height textures in a custom process shader and collide with the heightfield collider. To let spray wet the ground, render the same emit events into the source texture, not the particles.
11. **Jets as analytic arcs.** A fountain or hydrant jet is a ballistic curve with a ribbon mesh and particles. Where the curve lands, it injects volume into the grid and spawns a small fog volume for mist.
12. **Fog from the field.** A fog shader samples sim density through globals for mist near spray and steam on wet warm streets. Keep volumes small and few.
13. **Analytic volumes for gameplay.** Pools and canals are authored boxes with a level. The game's own sim uses them for drag and "in water" state. The plugin only draws them and adds ripples.
14. **Waterline without stencil reads.** A post-transparent compositor effect computes the waterline from the list of analytic water planes and the depth buffer. Stencil only hides water inside closed objects.
15. **Two sim back ends.** Compare the compute path against `DrawableTexture2D` blits with a custom shader. The blit path may avoid render-thread code and may be simpler to maintain.
16. **Staggered updates.** Update one field per frame when the frame is fast, as the FFT ocean staggers its cascades. Expose grid size and update rate as quality tiers.
17. **Field drives the street.** Leaves, litter, steam and hanging banners sample the same velocity texture in their vertex shaders. One splash then moves the things around it.
18. **Metal-first test scene.** A tiny scene that runs every kernel and checks formats with `texture_is_format_supported_for_usage()` on Metal, D3D12 and Vulkan at start-up.
19. **Liquid blobs later.** For a hydrant burst close to the camera, a small GPU particle liquid with a two-pass depth and thickness render is possible. Treat it as a separate, optional module.
20. **Instance wetness.** Board, wheels and character get a per-instance wetness value that rises on contact with wet cells and decays. It drives drips and darker materials without new materials.

## Sources

Ecosystem:

- E-computedemo: https://github.com/godotengine/godot-demo-projects/tree/master/compute/texture
- E-computedemo-src: https://raw.githubusercontent.com/godotengine/godot-demo-projects/master/compute/texture/water_plane/water_plane.gd
- E-shorewaves-itch: https://reboot16.itch.io/godot-rsw
- E-shorewaves-store: https://store.godotengine.org/asset/reboot16/waves/
- E-oceanwaves: https://github.com/2Retr0/GodotOceanWaves
- E-forum-43to44: https://forum.godotengine.org/t/godot-4-3-water-shader-to-4-4/137925 (search summary only)
- E-oceanfft: https://github.com/tessarakkt/godot4-oceanfft
- E-waterways: https://github.com/Arnklit/Waterways and https://raw.githubusercontent.com/Arnklit/Waterways/main/README.md
- E-waterways-assetlib: https://godotengine.org/asset-library/asset/805 (search summary only)
- E-waterways-issue20: https://www.github.com/Arnklit/Waterways/issues/20 (search summary only)
- Waterways .NET: https://godotengine.org/asset-library/asset/2607 (search summary only)
- E-realistic-water: https://github.com/godot-extended-libraries/godot-realistic-water
- Boujie Water Shader: https://godotengine.org/asset-library/asset/2070 (search summary only)
- StayAtHomeDev: https://stayathomedev.itch.io/infinite-ocean and https://stayathomedev.itch.io/godot-water-shader-v1 (search summary only)
- E-crigz: https://80.lv/articles/tutorial-porting-a-water-ripple-shader-from-unity-to-godot
- E-interactive-water: https://github.com/Namey5/godot-interactive-water
- E-dynamicwater: https://github.com/CaptainProton42/DynamicWaterDemo
- E-maaack: https://github.com/Maaack/2D-Fluid-Simulation (search summary only)
- E-flamesim: https://godotengine.org/asset-library/asset/5463
- E-flip2d: https://github.com/aklos/godot-flip-water-simulation
- E-sph: https://www.godotengine.org/asset-library/asset/5116
- E-mlsmpm: https://miotismon.github.io/projects/mls-mpm-godot/
- E-ssfr-thread: https://forum.godotengine.org/t/how-to-approach-custom-render-passes/141772
- E-rapier-fluids: https://godot.rapier.rs/docs/documentation/fluids
- E-puddles: https://godotshaders.com/shader/rain-puddles-with-ripples-and-reflection/
- E-swell: https://forum.godotengine.org/t/swell-a-free-water-system-for-godot-4-7-2-some-4-8-features/146916
- E-oceanpro: https://forum.godotengine.org/t/oceanpro-1-0-gpu-fft-ocean-system-for-godot-4-7/144004
- E-ocean3d: https://ocean3d.itch.io/ocean3d
- E-stylized-itch: https://tinylanterndev.itch.io/stylized-water
- E-stylized-80lv: https://80.lv/articles/create-beautiful-stylized-water-easily-with-this-godot-tool/
- E-emace: https://store.godotengine.org/asset/emace-art/stylized-water-shader/
- E-artjosh: https://artjo.itch.io/godot-water-shader-ocean-lake-river-toon-and-muddy-water
- emilje water shader: https://github.com/emilje/godot-water-shader
- Endless Ocean demo: https://forum.godotengine.org/t/endless-ocean-with-buoyancy-all-renderes-supported/144369
- E-buoyancy: https://github.com/godot-extended-libraries/hydro , https://godotengine.org/asset-library/asset/2345 , https://store.godotengine.org/asset/valeriex/bounded-buoyancy/ (search summary only)
- E-waterline: https://mcspider.codeberg.page/godot-waterline-shader.html (search summary only)
- E-terrain3d: https://terrain3d.readthedocs.io/en/latest/docs/project_status.html (search summary only; fetch returned 404)
- Other small projects seen: https://godotengine.org/asset-library/asset/2951 (2D physics-ball water), https://github.com/AstroStucky/EasyFluidSim (metaballs), https://godotengine.org/asset-library/asset/5211 (CPU particle system, not a fluid)
- GH-API: https://api.github.com/repos/OWNER/REPO for each repository named above, read on 2026-12-02

Engine documentation (4.7 unless noted):

- D-compute: https://docs.godotengine.org/en/4.7/tutorials/shaders/compute_shaders.html
- D-rd: https://docs.godotengine.org/en/4.7/classes/class_renderingdevice.html
- D-tex2drd: https://docs.godotengine.org/en/4.7/classes/class_texture2drd.html
- D-compositor: https://docs.godotengine.org/en/4.7/tutorials/rendering/compositor.html
- D-compeffect: https://docs.godotengine.org/en/4.7/classes/class_compositoreffect.html
- D-rsb: https://docs.godotengine.org/en/4.7/classes/class_renderscenebuffersrd.html
- D-screen: https://docs.godotengine.org/en/4.7/tutorials/shaders/screen-reading_shaders.html
- D-spatial: https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/spatial_shader.html
- D-limits: https://docs.godotengine.org/en/4.7/tutorials/3d/3d_rendering_limitations.html
- D-stdmat: https://docs.godotengine.org/en/4.7/tutorials/3d/standard_material_3d.html
- D-basemat: https://docs.godotengine.org/en/4.7/classes/class_basematerial3d.html (first 100k characters read)
- D-env: https://docs.godotengine.org/en/4.7/tutorials/3d/environment_and_post_processing.html
- D-decals: https://docs.godotengine.org/en/4.7/tutorials/3d/using_decals.html
- D-shading: https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/shading_language.html
- D-pcoll: https://docs.godotengine.org/en/4.7/tutorials/3d/particles/collision.html
- D-pheight: https://docs.godotengine.org/en/4.7/classes/class_gpuparticlescollisionheightfield3d.html
- D-pattr: https://docs.godotengine.org/en/4.7/tutorials/3d/particles/attractors.html
- D-psub: https://docs.godotengine.org/en/4.7/tutorials/3d/particles/subemitters.html
- D-pshader: https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/particle_shader.html
- D-volfog: https://docs.godotengine.org/en/4.7/tutorials/3d/volumetric_fog.html
- D-fogshader: https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/fog_shader.html
- D-multimesh: https://docs.godotengine.org/en/4.7/tutorials/performance/using_multimesh.html
- D-lod: https://docs.godotengine.org/en/4.7/tutorials/3d/mesh_lod.html
- D-viewports: https://docs.godotengine.org/en/4.7/tutorials/rendering/viewports.html
- D-viewport-class: https://docs.godotengine.org/en/4.7/classes/class_viewport.html (first 100k characters read)
- D-drawable: https://docs.godotengine.org/en/4.7/classes/class_drawabletexture2d.html
- D-gdext: https://docs.godotengine.org/en/stable/engine_details/engine_api/gdextension/gdextension_file.html (stable = 4.7; the old 4.7 tutorial URL returns 404)
- D-arch: https://docs.godotengine.org/en/4.7/engine_details/architecture/internal_rendering_architecture.html
- D-renderers: https://docs.godotengine.org/en/4.7/tutorials/rendering/renderers.html
- R-45: https://godotengine.org/releases/4.5/ (first 100k characters read)
- R-46: https://godotengine.org/releases/4.6/
- R-47: https://godotengine.org/releases/4.7/
- N-47date: https://ziva.sh/blogs/godot-4-7 (search summary only)
- N-48: https://godotengine.org/article/dev-snapshot-godot-4-8-beta-4/ (search summary only)
- F-localrd: https://forum.godotengine.org/t/how-to-draw-texture-rid-from-local-renderingdevice-on-screen/116655 and https://forum.godotengine.org/t/compute-shader-crashing-godot/133264 (search summary only)
- F-hotreload: https://forum.godotengine.org/t/gdextension-crash-on-editor-exit-after-hot-reload-callablecustomextension-calls-freed-function-pointer/132894 and https://github.com/godotengine/godot-cpp/issues/1432 (search summary only)

Not confirmed, stated plainly:

- Whether global uniforms accept sampler types (from memory: yes).
- Whether a SubViewport's depth buffer can be read directly (nothing found in the pages read).
- Whether particle shaders can sample textures (not stated on the page read; the built-in process material does).
- Whether `Texture2DRD` works as a decal texture.
- Any Metal-specific compute limit.
- Any 4.7 change to transparency, SSR on transparent surfaces, compositor stages or decals.
- The texture name for the separate specular buffer in a compositor effect.
- The state of the Waterways `godot4_5_1` branch.
- YouTube devlogs (StayAtHomeDev, Crigz) were not watched; only their itch pages and one article were seen.

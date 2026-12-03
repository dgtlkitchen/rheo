# Research 14: Unreal Engine volumetric clouds, a clean-room design study

A study of how Unreal Engine 5 renders volumetric clouds. It was made on 2026-12-03 for the cloud cost probe (WT-081) and the clouds (WT-005), and it was asked for by the user. The goal is a design for Godot that keeps Unreal's ideas and structure but costs less. It is not a port.

**Inspiration.** Rheo's cloud renderer is inspired by Unreal Engine's volumetric cloud renderer, whose source was studied for this note. Its pass structure (shadow map, reduced-resolution trace, reconstruction, composite), its density model and its lighting are the model Rheo follows. Rheo takes the ideas, never the code.

**This is the reader half of a two-person clean room.** One session read Unreal's source and the public talks, then wrote this note in its own words. The WT-081 and WT-005 implementers build from this note alone. They never open Unreal's code (see "Clean room" below).

## Sources and method

- **Source read.** The Unreal Engine `release` branch from the user's licensed GitHub access, version 5.8.4. A shallow, sparse clone at `~/Repos/UnrealEngine`, outside both repositories, holds only the cloud files (Provenance, at the end). Nothing in it was compiled or run. No Unreal editor was opened.
- **Public material.** Epic's Volumetric Cloud documentation, Hillaire's SIGGRAPH 2016 and 2020 course talks, Schneider's Nubis talks (2015, 2017, 2022, 2023), and later public work. These were read through a fetch agent that summarises (section 6). With the user's approval, the Nubis 2017, 2022 and 2023 decks and the Frostbite 2016 course notes were then downloaded outside both repositories and read in full, as extracted text, by two reading agents. The Red Dead Redemption 2 deck was downloaded after a second approval and read in full by this session. Re-check a number at its source before a design depends on it.
- **What this note holds.** Ideas only: what is computed, at which resolution, in which pass, why, and roughly what it costs. It holds no code, no pseudo-code taken from the source, no shader text, no constants or tuned defaults, no console-variable names, and no function, type or file-internal names. Where Unreal offers numbered modes, they are described by what they do, not by number. Where an idea is also public, the public source is cited.
- **Evidence tags.**

| Tag | Meaning |
|---|---|
| **[src]** | Seen in the Unreal 5.8.4 source on 2026-12-03 (as a concept, in our words) |
| **[pub-n]** | From public source n in section 6 |
| **[API]**, **[M1]**, **[R05]**, ... | As in the technical spec (§1 tags) |
| **[unverified]** | Our reading or from memory; a task checks it before relying on it |
| **[estimate]** | Our guess at a gain; the probe measures it |

## 1. Unreal's cloud pipeline, as concepts

### 1.1 The frame, pass by pass

Per view and per frame, in this order [src]:

1. **Setup on the CPU.** The cloud layer is a spherical shell around the planet centre, given by a bottom altitude and a thickness. The CPU also sets tracing limits, step budgets, the projection of the cloud shadow map and the projection of a top-down sky-occlusion map.
2. **Cloud shadow maps.** One per atmospheric light (sun and moon, at most two). Each is followed by an optional spatial blur. An experimental temporal filter exists and is off by default.
3. **Sky-occlusion map.** A top-down map that says how much the clouds hide the sky from the ground. It is filtered by integrating over a cone of the hemisphere above each texel.
4. **Empty-space pre-pass.** Experimental and off by default (§1.4).
5. **The view trace.** A compute pass at reduced resolution. It writes scattered light plus transmittance, and depth data: the cloud's front depth and the scene depth.
6. **Reconstruction.** Builds a persistent buffer from the new trace and the previous frame (§1.6).
7. **Composite.** Lays that buffer over the scene with a depth-aware upsample, and applies height fog and aerial perspective late (§1.7).
8. **Captures.** Reflection and sky-light captures run their own trace at the capture's resolution, with smaller sample counts and no reconstruction (§1.10).

A pixel-shader path exists beside the compute path, for hardware that lacks typed storage-image loads and for multisampled captures [src].

### 1.2 How density is defined

- **A material, not a fixed function.** Density comes from a node graph that artists write. The tracer evaluates it at every sample. Per sample the graph returns:
  - extinction, albedo and emission;
  - optionally an ambient-occlusion override and phase parameters;
  - multiple-scattering factors;
  - a *conservative density* (below). [src], [pub-1]
- **The height profile lives in the material.** The engine hands the graph the sample's altitude inside the layer, normalised from bottom to top, plus the absolute altitude. A typical material:
  - multiplies a 2D weather or coverage map by height gradients per cloud type;
  - then erodes the result with tiling 3D noise. [pub-1], [pub-2]
- **Samples outside the shell are dropped before the graph runs.** This happens, for instance, when tracing continues below the layer. So a graph that forgets to fade at the layer bounds still looks right [src].
- **Conservative density.** The graph can return a cheap value first, such as the weather map times the profile, that is zero wherever the full density is certainly zero. When it is zero:
  - the tracer skips the expensive part of the graph and moves on;
  - it can also multiply the step length on such empty samples, which is faster but can band. [src], [pub-1]
  - Light samples and ground-bounce samples honour it too [src].
- **A grey material option** collapses the three colour channels of extinction and albedo to one, so the tracer carries scalars instead of colours [src].

### 1.3 Ray set-up and depth

- **Intersecting the shell.** The ray is intersected with the bottom and top spheres. The cases are: the viewer below the layer, inside it, or above it. The near and far points inside the layer follow from those cases [src].
- **Limits** [src], [pub-1]:
  - a maximum distance to the layer's entry point, beyond which nothing is traced;
  - a start distance from the camera, for a camera inside the layer;
  - a maximum traced length inside the layer. It is measured either from the entry point or from the viewer; the second keeps the far top of the layer from being clipped when the length is shortened for speed.
- **Scene depth ends the ray.** If geometry is in front of the layer's entry point, the pixel is not traced at all. Otherwise the ray stops at the geometry [src].
- **Two depths per low-resolution pixel** (only in the default reconstruction, §1.6). The tracer reads the nearest and the farthest scene depth inside the full-resolution footprint of each low-resolution pixel. It traces once, to the far depth, and also keeps a second result: only the part of the ray in front of the near depth. Reconstruction uses both to repair edges where thin geometry (trees, poles) crosses the sky [src].

### 1.4 Empty-space skipping

Three mechanisms exist. The first works whenever the material provides a conservative density, the third is on by default, and the second is off [src]:

1. **Conservative density per sample** (§1.2), used when the material provides it. It skips the graph, not the step, unless the step multiplier is raised.
2. **An optional empty-space pre-pass.** It is experimental.
   - A compute pass covers a coarse grid of screen tiles. Each tile has a column of depth slices over a fixed distance.
   - In each cell (tile × slice) a separate, very cheap output of the cloud material is evaluated at the centre, and optionally also at the corners.
   - A reduction in shared memory along the column finds the first non-empty slice. Its distance becomes a per-tile start distance.
   - The view trace then jumps directly to that distance.
   - With the pre-pass on, the variable step multiplier is turned off, so samples stay aligned and the coarse tiles do not show.
3. **Early exit.** The ray stops once the transmittance of all channels falls below a threshold. Our reading of the trade: faster in thick cover, at the price of a little light that would have come through from behind [src], [pub-1].

### 1.5 Primary and light sampling

- **Step count follows traced length.** The number of steps grows in proportion to the length traced inside the layer, up to a distance beyond which the maximum count is spread evenly. There is also:
  - a minimum count, so short segments still get a few samples;
  - an absolute cap on the count, which bounds the worst-case length of a wave. [src]
- **Steps are uniform** along the segment, with no growth with distance. The start is jittered by a blue-noise value per full-resolution pixel that changes over a short cycle of frames. The temporal passes turn that jitter into resolution [src], [pub-1].
- **Quality scales.** There are separate multipliers for the main view, the reflection view, shadow rays in the main view and shadow rays in reflections. Each has its own absolute maximum [src].
- **Light (self-shadow) sampling has two options** [src]:
  - *Sample the cloud shadow map.* One texture read gives the optical depth toward the light (§1.8). This is cheap.
  - *March toward the light.* A fixed number of samples over a set shadow distance, spaced unevenly: dense near the sample, sparse far away. The march stops when it leaves the layer. Light samples are not jittered.
- **Optional opaque shadowing.** Clouds can receive the shadow of terrain and mountains by reading the sun's regular shadow maps at each sample [src].
- **Per-sample atmosphere transmittance.** Optionally, the sunlight reaching each sample is dimmed by the atmosphere's transmittance from that sample. Otherwise one transmittance is used for the whole view. Per sample costs more; it is needed for views from space [src].

### 1.6 Tracing at reduced resolution and rebuilding the full image

- **Three resolutions.** The trace buffer is the smallest. The reconstruction buffer is the persistent one. The composite writes at full resolution [src], [pub-1].
- **The default variant.** The trace runs at a quarter of the view resolution in each axis and rebuilds a half-resolution buffer. Each frame, one pixel of every 2×2 block of that buffer receives a new trace, in a fixed ordered pattern over four frames. The other three are carried over from history. [src], [pub-1]
- **Other variants** [src], [pub-1]:
  - a half-resolution trace that is upsampled with no reconstruction and no cycle;
  - a quarter-resolution trace that rebuilds a *full*-resolution buffer with a one-in-sixteen (4×4) cycle. It cannot intersect opaque geometry: it only gets an on/off depth test at composite;
  - a full-resolution cinematic trace.
- **Reprojection uses one depth.** The previous screen position of each pixel comes from the camera's previous-frame matrices, applied at the cloud's *front depth*, which treats the cloud as a single surface. The motion-vector buffer is not used. Cloud motion of its own (wind) is not reprojected at all [src].
- **Reconstruction selects; it does not blend.** For each reconstruction pixel the pass takes exactly one of three values [src]:
  1. the freshly traced sample, if this pixel's turn came up this frame;
  2. else the history, sampled bilinearly at the reprojected position, if that is on screen;
  3. else the current low-resolution trace, sampled bilinearly.
  - There is no exponential accumulation. The noise left by the jittered start and by the rotating pattern is cleaned up downstream by the engine's TAA or temporal upscaler.
- **Disocclusion** works only near the camera; beyond a set distance everything is treated as one far layer. Near geometry, the new sample wins when [src]:
  - the near and far scene depths of the footprint differ a lot and this pixel belongs to the near part;
  - the history's scene depth is much nearer than the new one (something moved away);
  - the history's scene depth is much farther (something moved in front).
  - Reprojected history whose near depth disagrees strongly with the new one is also rejected.
- **Further options, off by default** [src]:
  - a neighbourhood clamp of history to the new samples;
  - a minimum cloud distance before reprojection is trusted, which helps when flying through clouds.
- **Resets.** A camera cut, a first use or a resolution change resets history [src].

### 1.7 Composite over the scene

- **Upsampling choices** [src]:
  - plain bilinear;
  - bilinear with a sub-pixel jitter for TAA to resolve;
  - nearest with a depth test;
  - jitter plus keep-the-closest;
  - and the default, a **bilateral upsample**. It reads the four nearest low-resolution samples, drops each whose cloud front depth lies behind the pixel's opaque depth, and averages the rest.
- **Late fog.** Height fog and local fog volumes are applied at the composite, at the cloud's front depth. They are not baked into the reconstructed buffer, so fog does not inherit the reconstruction's latency, and fog lighting computed later in the frame can still reach the clouds. The price is a heavier composite [src].
- **Near discard.** Pixels nearer than the tracing start distance are discarded, which also removes clouds leaking onto foreground meshes [src].
- **Water and holdout** have special paths (clouds seen through water; alpha holdout for compositing in film work) [src]. Rheo needs neither.

### 1.8 The cloud shadow map

- **Projection.** Orthographic, looking along the light. It is centred on the ground point below the camera and covers a configurable extent. It is snapped to a world grid and to its own texel grid, so it does not shimmer when the camera moves [src], [pub-1].
- **Per texel** the pass marches along the light through the layer with a fixed number of samples, and more when the light is low: rays are then longer and each texel covers more ground. It stores three numbers [src], [pub-2]:
  1. the depth along the light of the first sample that contains medium (the front);
  2. the mean extinction of the non-empty samples;
  3. the total optical depth through the layer.
- **Lookup.** The optical depth at a point is the mean extinction times the distance behind the front, capped by the total. Transmittance is its exponential. One bilinear fetch gives soft, depth-aware shadows inside and below the clouds [src], [pub-2].
- **Filtering.** A spatial blur, with a configurable number of passes. An experimental temporal mode traces a half-resolution checkerboard over four frames and accumulates. History is reset when the light turns more than a set angle [src].
- **Users** [src], [pub-1]:
  - the clouds themselves, as the cheap self-shadow option (§1.5);
  - opaque surfaces, through the directional light's shadowing;
  - translucent surfaces (an option, off by default);
  - the atmosphere: the sky and aerial-perspective passes darken in-scattered sunlight behind clouds, which gives crepuscular rays in the haze.
- **Sky-occlusion map.** The same three-number storage, traced straight down and then integrated over a cone of the hemisphere. It darkens sky light on the ground and in the atmosphere's multiple scattering [src].

### 1.9 Lighting

- **Phase function.** A blend of two Henyey–Greenstein lobes with their own anisotropies and a blend weight, for example a strong forward lobe plus a weaker back lobe. It is evaluated once per pixel or, at higher cost, per sample [src], [pub-2].
- **Multiple scattering.** An octave approximation after Wrenninge et al. (the "Oz" production paper; Hillaire 2020 brings it to real time) [src], [pub-2]:
  - On top of the single-scattering term, a few extra octaves are added. Each octave scales scattering, extinction and phase anisotropy by a factor below one, compounding per octave.
  - Lower extinction in the light term lets light reach deeper. Lower anisotropy makes the octave nearly isotropic.
  - Each octave reuses the same light optical depth, so the light march is not repeated.
  - The number of octaves is fixed per material at compile time. Epic's docs advise a single octave for games [pub-1].
- **Integration along the view ray.** Each step uses the analytic integral of constant in-scattered light over a segment of constant extinction (Hillaire 2015, Frostbite). This conserves energy at any step length. Emission is added as constant light per metre [src], [pub-3].
- **Ambient and sky light.**
  - One sky luminance per view. It comes from the atmosphere at the viewer's altitude, or from the sky light's low-order spherical harmonics when there is no atmosphere. In the second case the sky light already contains the clouds, so the clouds light themselves one capture late (our reading).
  - It is darkened toward the cloud base by a cheap gradient over normalised altitude, which artists can tune. The material can override this with its own ambient occlusion.
  - Sky light is added to the first octave only. [src]
- **Ground bounce** (optional). Sunlight reflected by a Lambertian ground of set albedo lights the cloud base from below. Its attenuation comes from a few samples marched downward, again denser near the sample [src], [pub-2].
- **Two atmospheric lights** (sun and moon) are compiled variants [src].
- **Local lights** are an experimental, expensive option for cinematics [src].

### 1.10 Aerial perspective, sky integration, reflections and sky light

- **Aerial perspective once per pixel.** During the march the tracer accumulates a mean depth, weighted by each step's contribution to opacity. After the march it reads the camera's aerial-perspective froxel volume *once*, at that depth, and lays it over the cloud in proportion to the cloud's coverage [src], [pub-2].
  - Per cloud, art controls can push the Rayleigh and Mie parts of that haze farther out.
  - An optional, more expensive pass traces aerial perspective per pixel instead of using the volume.
- **Atmosphere to clouds.** Sunlight reaching the clouds is the light's colour after atmospheric transmittance: per view by default, per sample as an option (§1.5) [src].
- **Clouds to atmosphere.** Through the shadow map and the sky-occlusion map (§1.8) [src].
- **Reflections and the real-time sky light.** Captures render clouds straight into each cube face. They use separate, much smaller view and shadow sample budgets, no reconstruction and their own exposure. The docs add that the real-time sky-light capture is spread over several frames. A per-cloud switch can keep clouds out of captures [src], [pub-1].

### 1.11 Scalability levers and what each trades

| Lever | Trades |
|---|---|
| Reconstruction variant (trace resolution and update cycle) | Cost against stability under motion and edge quality next to geometry |
| Upsampling mode | Edge sharpness against geometry, against cost and TAA dependence |
| View sample scale and absolute maximum | Detail and banding against cost; the main cost dial |
| Minimum count, cap and the distance at which the maximum count is reached | Near quality, wave length, far-field density of samples |
| Step multiplier on empty conservative samples | Speed in clear sky against banding |
| Transmittance early-exit threshold | Speed in overcast against light punching through |
| Tracing distances (start, maximum, entry limit) | Far coverage against cost |
| Shadow sample scale (view and reflection) | Self-shadow quality against cost |
| Shadow map: resolution, sample scale, low-sun factor, blur passes | Ground and self-shadow softness and precision against cost |
| Sky-occlusion map: resolution, samples, filter | Ground ambient realism against cost |
| Multiple-scattering octaves (material, compile time) | Bright, soft interiors against cost per sample |
| Per-sample atmosphere transmittance, second light, opaque shadows, local lights | Look features, each a compiled variant |
| Higher-quality aerial perspective, late fog | Fog correctness against composite cost |
| Empty-space pre-pass, async compute | Experimental speed-ups |

Unreal's shipped scalability profiles leave every cloud setting the same on all quality levels; each project tunes its own [src]. Epic's game advice (one octave, shadow map rather than marched shadows, quarter-resolution reconstruction) is in the docs [pub-1].

### 1.12 Published costs

The Unreal source has no costs in it. Published figures, all on other hardware, none on a Deck:

| What | Figure | Source |
|---|---|---|
| Real-time sky-light capture with clouds, sliced over 9 frames | about 0.6 ms per frame for sky and clouds, plus 0.8 ms for the specular convolution | [pub-1] |
| Horizon Zero Dawn: 1-in-16 update plus reprojection | about 20 ms down to about 2 ms, PS4 | [pub-4a] |
| Nubis 2017, one in-game scene with clouds on about half the screen, measured step by step on PS4: temporal reprojection alone, then adaptive steps and LOD, then light samples only where there is density, then no tracing below the horizon, then conservative depth culling | 22, 8.1, 3.34, 1.81, 1.2 ms | [pub-4b] |
| Nubis 2017: samples per view ray | about 54 to 96; light: 5 samples in a cone, each from a coarser noise mip | [pub-4b] |
| Frostbite 2016, Xbox One, worst case (horizon view, three fifths of the screen cloud), half-resolution trace, 16 samples, two scattering octaves | 0.91 ms at 720p, 1.60 ms at 1080p | [pub-3] |
| Nubis Evolved, PS4 operating point for far clouds | 960×540, 6 light samples, 60 to 90 view samples, a coarser noise mip; at most 4 ms | [pub-4c] |
| Nubis³, far-sky method from vertical profiles (platform not stated) | about 0.5 ms with part of the sky visible, about 2.2 ms with all of it | [pub-4d] |
| Nubis³, envelope clouds with a distance field | 4.2 down to 1.3 ms | [pub-4d] |
| Nubis³, voxel clouds seen from the ground, 960×540, PS5 | 10 ms, then 6.1 ms with the light grid, then 2.2 ms with adaptive steps and the distance field | [pub-4d] |
| Nubis³: the light voxel grid (256×256×32) | 0.1 to 0.2 ms, spread over 8 frames; about 40 % less render time | [pub-4d] |
| Nubis³: a distance field compressed so it never overestimates; a noise mip chosen by distance | 10 to 30 % faster than uncompressed; about 15 % | [pub-4d] |
| Red Dead Redemption 2, PS4, per pass: cloud and fog maps; cloud shadow map; far raymarch (clouds and far fog); its reconstruction | 0.04; 0.156; 1.31; 0.232 ms. The near fog volumes add 0.204, 0.33 and 0.34 ms. Several passes overlap on async compute | [pub-7] (the slide lists the labels and the figures in the same order; we read them as pairs) |
| Red Dead Redemption 2, PS4: sky irradiance probes; the camera's reflection cube map; water reflections at 512×256 | 0.22; 0.15; 0.19 ms, each with a simplified raymarch | [pub-7] |
| Toft et al.: 8 jittered steps, segment integration, TAA, quarter resolution | 2.4 ms at 1080p on a GTX 1080 (7.5 ms at half resolution) | [pub-5] |
| Ford: full, half and quarter resolution on an unnamed laptop | 6.0, 2.7 and 1.8 ms | [pub-6] |

The closest public matches to the Deck's budget are Red Dead Redemption 2's cloud work on PS4 (map, shadow map, far raymarch and reconstruction together come to about 1.7 ms, and the raymarch also carries far fog), Horizon Zero Dawn's 1.2 ms on PS4, a machine in the Deck's rough class [R05], and Frostbite's 0.91 ms at 720p on Xbox One. Horizon reached its figure with the same family of tricks that section 3 proposes, and its step-by-step chain shows where the time went: temporal reuse first, then adaptive steps, then light samples only in cloud, then culling of pixels that cannot show sky. Scaling Frostbite's figure by pixel count suggests about 1 ms for the march at 640×400 on the Deck [estimate; a Deck cost run decides].

Hillaire's 2020 talk frames the two shipped temporal schemes as a trade: one-in-sixteen (sharp, sixteen frames of lag) against a quarter-resolution trace plus TAA (reacts at once, blurrier) [pub-2]. Nubis Evolved dropped long temporal reuse for clouds near the camera, because a sixteen-frame cycle cannot resolve under fast camera motion, and used a separate, lower-resolution near pass instead [pub-4c].

## 2. What is generic and what is tied to Unreal, mapped onto Godot 4.7

### 2.1 Generic ideas that carry over unchanged

- Density as coverage map × height profile, eroded by tiling 3D noise.
- A cheap conservative bound that skips the expensive density.
- Step count that follows traced length, with a minimum and a cap; a jittered start.
- Light transmittance from a three-number shadow map (front depth, mean extinction, total), and the same map for ground shadows and sky occlusion.
- Energy-conserving segment integration; a two-lobe phase; octave multiple scattering.
- Aerial perspective once per pixel at the opacity-weighted depth.
- Reduced-resolution trace, a rotating update pattern, reprojection by front depth.
- Early exit on transmittance.

### 2.2 Unreal-specific parts Rheo drops

| Unreal part | Why Rheo drops it |
|---|---|
| A per-sample material graph with compile-time variants | Rheo keeps Unreal's flexibility but not its form: a style is GLSL written against a small interface and compiled into the passes (WX-29, 3.11). Rheo drops the graph editor, the many compiled variants and the generic per-sample inputs it does not need. A style that gives no conservative bound loses empty-space skipping |
| Planet scale, space views, per-sample atmosphere transmittance | The game is at street and rooftop level. A shell of large radius gives correct horizon curvature for almost nothing; per-view sun colour is enough [unverified that a flat slab looks wrong at the horizon; WT-005 checks] |
| Two-depth tracing, disocclusion rules, bilateral upsample | Rheo's clouds are composited by the sky shader, so geometry always hides them (spec §6). The trace never needs to stop at geometry |
| Water, holdout, multisampling, Lumen fog ordering, local lights | Not in Rheo's scope |
| The engine's TAA cleaning up reconstruction noise | The game's Low tier (the Deck, RQ-39) has no TAA (2.3) |

### 2.3 Godot 4.7 facts that shape the design

| Fact | Consequence for Rheo's clouds |
|---|---|
| CompositorEffect callbacks run on the render thread at five points and see colour, depth and velocity (E18) | Trace and reconstruct run in a CompositorEffect compute pass on the main device. Which callback runs *before* the sky draws is [unverified]; WT-081 checks. If none does, the sky samples the previous frame's result, one frame late |
| The sky shader samples the result by screen position through a global sampler (E8, spec §6) | Composite is one bilinear read in the sky shader. Geometry hides clouds for free. Clouds never draw in front of buildings, which is right at street level |
| **No TAA on the Deck or Low**: the game's tiers use FSR and SMAA; TAA is optional on High and Ultra only (game render spec §3). The spec does not say which FSR. SMAA beside it suggests the spatial FSR 1, but if it is the temporal FSR 2, the upscaler would accumulate the sky too [unverified] | Unreal's select-only reconstruction would leave visible noise and a crawling 4-frame pattern. **Rheo blends in its own reconstruction** (3.4), so its clouds do not depend on which upscaler or anti-aliasing a tier uses |
| A sky shader cannot read the previous frame [R05] | History lives in compute-pass textures, never in the sky shader |
| No `TIME` in Rheo shaders (E15) | World time and wind reach the passes as globals or push constants. Wind is one analytic function (WT-005), so the reconstruction can reproject cloud motion too (3.4) |
| Storage formats `R16G16B16A16_SFLOAT`, `R16G16_SFLOAT`, `R16_SFLOAT`, `R8_UNORM` work on Metal (E2) | Trace and history in half-float RGBA; depth and age in half-float RG |
| Kernels use 8×8 groups and under 16 KB of shared memory (E4) | The tile classification and reduction passes (3.1, 3.2) fit |
| Dependent dispatches are separated with `compute_list_add_barrier` (E14) | Shadow map, trace, reconstruct run as one compute list with barriers |
| GPU time comes from `capture_timestamp` on the main device (E11). On 4.7.2 Metal it reads 0 (E23) | Mac cost runs go through MoltenVK (TQ-26) and are labelled so. Each pass gets its own timestamp pair |
| The ambient-light (radiance) pass uses a cheap analytic version of the same map with a stepped refresh (spec §6, WI-128) | Unreal's "captures trace with small budgets" maps to Godot's cubemap pass with an analytic, unmarched version |
| Godot's sky fog is not depth-based [R05] | Haze over clouds is applied in the compute pass at the opacity-weighted depth, as Unreal does (1.10) |
| Async compute: `compute_list_begin()` takes no arguments, and the class lists no queue choice or async-compute method; only one compute list may be open at a time [Godot 4.7 class docs, read 2026-12-03 through a fetch agent; part of the page not read verbatim] | Treat async compute as unavailable (3.7) |
| Indirect dispatch: `compute_list_dispatch_indirect(compute_list, buffer, offset)` exists, with a storage buffer made with the dispatch-indirect usage flag [same source] | The trace can launch only the sky tiles found by a classification pass (3.1) |
| Subgroup operations: the `Limit` enum has no subgroup size or subgroup-operation entries [same source]. GLSL subgroup extensions should compile through glslang, but support cannot be queried from script [unverified] | Subgroups would need a probe of our own per back end; deferred (3.7) |

## 3. Higher-performance ideas beyond Unreal

Rheo's constraints apply throughout:

- the Deck runs the Low tier with a 1.8 ms cloud share (TQ-02);
- clouds are ray-marched on every tier, with no 2D fallback (WX-20). Far clouds stay marched, with fewer steps. High cirrus is not a flat 2D layer, as Nubis and Red Dead Redemption 2 use [pub-4], [pub-7]; it is a thin, marched layer driven by the same field (3.10);
- the cloud map is a pure function of seed and time, from baked looping maps and flow-advected detail noise (FQ-04, WT-065).

Gains are [estimate] until the probe runs. They are ranked by expected value for the Deck.

### 3.1 Skip low-resolution pixels that geometry covers (tile classification)

- **Idea.** Unreal traces a pixel and then stops at the scene depth. Because Rheo composites behind geometry, any trace pixel whose whole full-resolution footprint is geometry contributes nothing. A small pass reduces the depth buffer to one "any sky?" bit per trace pixel, or per 8×8 tile, and the trace skips the rest. With an indirect dispatch over sky tiles only, empty groups are not even launched (`compute_list_dispatch_indirect`, 2.3).
- **Expected gain.** Proportional to the share of the screen that is not sky. At street level in a city the sky is a narrow strip [R05], so the cut could be a factor of two to five in the street views that set the worst case [estimate].
- **Risk.**
  - A pixel that becomes sky next frame (a building edge moving) has no history. The reconstruction treats it as invalid and fills it from the current low-resolution trace (1.6, case 3), so the footprint test must be conservative: dilate by one trace pixel.
  - The classification pass costs a depth read per full-resolution pixel. Use a min/max depth mip, or the depth buffer at half resolution.
- **Measure.** The trace's ms with the skip on and off, at street level and on a rooftop, plus the share of trace pixels skipped.

### 3.2 Conservative density from the cloud map, and coarse empty-space skipping baked with the loops

- **Idea, part one (free).** Rheo's density is already map × profile × noise. The map × profile product is a conservative bound: where it is zero, skip the 3D noise reads. This is Unreal's conservative density, built in instead of authored [src].
- **Idea, part two (min/max mips).** The WT-065 bake writes, for every loop frame, a mip chain of the coverage map's maximum, and optionally its minimum. A ray then marches in 2D across the coarsest empty tiles, like a hierarchical DDA, and drops to fine steps only near clouds.
  - When the shader blends two loop frames, it takes the maximum of the two frames' bounds so the bound stays conservative.
  - Flow-advected detail noise can only remove density, never add it outside the base coverage, so it needs no padding [unverified: true only if the noise erodes, which the density function must guarantee].
  - The minimum mip lets the march know it is fully inside a cloud and use the cheaper interior path.
- **Distance-field alternative.** Bake a 2D distance to the nearest non-empty coverage texel per loop frame. One fetch gives a safe jump length in the horizontal plane; with the layer's height bounds it gives a safe 3D jump. Blending two frames takes the minimum distance.
  - This is a 2D version of the distance fields of Nubis³, which cut one of its scenes from 4.2 to 1.3 ms [pub-4d].
  - Guerrilla's far-sky clouds could not evolve, because there was no budget to rebuild such fields every frame [pub-4d]. Rheo's loops are baked, so the fields are baked with them: that blocker does not apply to us.
  - If the field is compressed, round distances *down*, so a jump never overshoots a cloud (Nubis³ does the same [pub-4d]).
- **Expected gain.** Large in clear and broken skies, where most steps hit nothing; near zero in overcast [estimate]. The mip chain adds about a third to the map's memory; the distance field adds one 8- or 16-bit channel per frame.
- **Risk.**
  - Uneven step counts make waves diverge; group-level skipping (3.7) helps.
  - Banding where steps change length; keep the jitter.
  - Bake size; check against the 16 MB per family target (spec §6).
- **Measure.** A heat map of samples per pixel, and ms in clear, broken and overcast, with skipping off, map-bound only, mips, and distance field.

### 3.3 Light transmittance without a light march

- **Idea.** Unreal already offers the shadow-map option (1.5, 1.8). Make it Rheo's default on every tier, and add one short local light sample on the detail noise for crisp self-shadow at cloud edges.
  - Optionally, replace the shadow map with a coarse world-space light volume: a few altitude slices of light transmittance over the cloud-map footprint. It costs more memory but follows the curved shell better.
  - Either one updates at a fraction of the frame rate, because the sun moves slowly. Only a few rows or slices are refreshed per frame, except during a time-lapse (EX-101).
  - Precedent: Red Dead Redemption 2 shipped exactly this mix on PS4. A cloud shadow map gives the long-range light, and cloud samples take *one* extra density sample toward the sun or moon for fine self-shadow; its distance is a weather setting, tuned for large, small or flat clouds. The shadow map refreshes one texel in every 4×4 block per frame, because the sun moves slowly [pub-7].
  - Precedent: Nubis³ replaced its light march with a 256×256×32 light grid updated over 8 frames, for 0.1 to 0.2 ms, and cut render time by about 40 % [pub-4d].
- **Expected gain.** It removes 4 to 6 density evaluations per primary sample that carries medium. In overcast that is most of the trace's arithmetic, so it could halve the trace or better [estimate].
- **Risk.**
  - Softer, less detailed self-shadow.
  - A shadow map centred on the camera must reach the far clouds near the horizon: size it to the tracing distance, not to the ground near the player.
  - Rotating the light invalidates an accumulated shadow map: reset or shorten it.
- **Measure.** The probe sweep with 0 marched light steps plus the shadow map, against 4 and 6 marched steps. The image test is a sunset view, where self-shadow matters most.
- **Baked transmittance.** Anything that depends on the sun cannot be baked, because the sun moves all day. What does *not* depend on the sun can be baked into every WT-065 loop frame at no run-time cost:
  - the vertical optical depth of each map column;
  - the altitude of the first medium seen from above.
  - Together they give the top-down sky-occlusion map (1.8) for free, and a good approximation of the shadow map when the sun is high. The shader blends them between loop frames like the map itself.
  - *Expected gain:* it removes the sky-occlusion pass, and the shadow-map pass around midday [estimate].
  - *Risk:* the approximation drifts as the sun gets lower, so it needs a blend toward the live shadow map by sun angle; there is one more channel per frame in the bake.
  - *Measure:* compare against the live map at three sun heights, and record the memory per family.

### 3.4 Better reconstruction: blend, clamp, and reproject cloud motion

- **Idea.** Keep Unreal's structure: low-resolution trace, a rotating update pattern, reprojection by front depth. Change three things.
  1. **Blend.** Mix the new sample into history with a weight, instead of replacing it. Frostbite 2016 did this, with jitter, an exponential moving average and reprojection [pub-3].
     - Red Dead Redemption 2 is the closest shipped model: a half-resolution target, one ray per 2×2 block per frame, history clamped to the colour range of the 3×3 neighbourhood, with neighbours of very different depth left out of that range. Where there is no history, it uses the nearest ray of the same depth [pub-7].
     - Its ray placement takes care at depth edges. Rheo needs less of this, because its clouds sit behind geometry (2.2). Clamp history to the colour and transmittance range of the new samples' neighbourhood. Keep a per-pixel age, so a fresh pixel converges quickly and an old one stays stable. This replaces the TAA that Unreal relies on (2.3).
  2. **Reproject cloud motion.** Reproject with the camera *and* with the cloud's own motion, which is known analytically: the wind (WT-005) plus the loop's baked flow (WT-065). Sample the flow at the front depth's position in the layer. Unreal reprojects the camera only (1.6). Nubis Evolved shows the method works: it rebuilds each pixel's world position from a stored cloud distance, moves it by that frame's wind or storm rotation, and only then looks up the history [pub-4c].
  3. **Shorten history when lighting changes fast.** In a day-in-one-minute run (EX-101) the sun moves quickly. Scale the history weight by the sun's angular speed and the size of the time step, and reset on seek, cut or time jump (spec §6).
- **Expected gain.** This is what allows a one-in-sixteen update at quarter resolution of the reconstruction buffer without crawling noise. The trace then shrinks to a sixteenth of the reconstruction's pixels per frame [estimate: the trace cost falls nearly in proportion; the reconstruct pass is then the larger fixed cost].
- **Risk.**
  - Ghosting and smearing at skate speed: WT-005's "no smearing" criterion.
  - Lag when the cover changes fast.
  - A slower start after a reset: about 16 frames for a one-in-sixteen cycle [R05].
  - The neighbourhood clamp also fights the rotating pattern: tune the clamp on the new samples only.
  - Guerrilla found a sixteen-frame cycle too slow for clouds near a fast camera [pub-4c]. Rheo's clouds are far sky seen from the street, which is the case the cycle was made for, but a fast rooftop pan is the test to watch.
- **Measure.**
  - ms of the reconstruct pass alone.
  - An image test against a reference traced every frame at full rate, on a pan and on a skate-speed dolly.
  - Frames to converge after a reset.

### 3.5 Early exit on transmittance

- **Idea.** Unreal stops the primary ray below a transmittance threshold (1.4). Do the same, and also stop the local light sample early.
- **Expected gain.** Moderate in overcast, small elsewhere [estimate].
- **Risk.** Light punching through thick clouds, and dark cores.
- **Measure.** ms in overcast with two thresholds, plus a sunset image test.

### 3.6 Cheaper samples

- **Single-channel extinction.** Like Unreal's grey material: Rheo's clouds are grey media.
- **Fewer octaves of detail noise with distance.** Use coarser mips far away; the shape noise alone at the horizon.
- **One multiple-scattering octave** on the Low tier, as Epic advises [pub-1]; more on High.
- **Small noise volumes in a compact format.** The Deck shares memory bandwidth between CPU and GPU, so texture traffic matters more than arithmetic [unverified for the Deck; TQ-05].
- **Expected gain.** Together, a modest constant factor per sample [estimate].
- **Measure.** One sweep row per noise size and format (section 4).

### 3.7 Wave and subgroup operations, async compute

- **Subgroups.** Use "any" and "all" votes so a whole wave leaves the loop or skips an empty stretch together, and a wave minimum for a shared jump length in 3.2. Expected gain: small to moderate, mostly by cutting divergence [estimate]. Risk: support differs across Vulkan, MoltenVK and Metal (2.3). Keep a plain path. Measure later, once 3.1 to 3.4 are in.
- **Async compute.** Not available (2.3). Even where it exists, running the trace early on another queue means fog and lighting computed later in the frame reach the clouds one step late, which is why Unreal pairs it with late fog (1.7). **Not recommended.**

### 3.8 Froxel or voxel cloud representations

- **Froxels.** A camera-space grid suits fog near the camera, not clouds kilometres away. It would also need volumetric fog, which is off on the Deck and Low (game render spec §3). **Rejected for the sky.**
- **Voxel clouds (Nubis Cubed).** Authoring and memory move from 2D to 3D [pub-4]. That conflicts with the baked 2D loops of FQ-04. **Rejected for v1.** The useful piece, a coarse light volume, is kept in 3.3.

### 3.9 Further Nubis-style ideas worth keeping

- **Adaptive step length from the distance field:** long steps in empty air, short ones inside clouds (3.2) [pub-4d].
- **A two-speed march without a distance field:** cheap, long steps until density is found; step back and switch to full samples; return to cheap steps after a run of empty samples [pub-4b].
- **Step length that grows with distance from the camera.** Guerrilla's far-sky method lets the step grow steadily with distance, so the far sky takes few samples; it calls this the main lever of that method [pub-4c], [pub-4d]. Unreal keeps steps uniform along each ray (1.5). This is worth a sweep row (4.2).
- **Light samples only where there is density,** at coarser noise mips: one of the largest steps in Horizon's cost chain (1.12) [pub-4b].
- **No tracing below the horizon.** Where no geometry covers the lower half of the screen, the trace still skips rays that point below the horizon [pub-4b]. It complements 3.1.
- **Cheap ambient and multiple scattering from the shape.** Ambient rises toward the cloud's surface and falls toward its core and base, as a function of the height profile and coverage, with no extra rays. A soft, depth-dependent brightening stands in for multiple scattering [pub-4c], [pub-4d]. It can replace extra octaves on the Low tier.
- **Cloud-type envelopes:** one height-profile curve per cloud type, chosen by the type channel of the map. This is the profile Unreal leaves to the material [pub-4], [pub-1].
- **Long, sparse light samples** plus one far sample, when the shadow map is off [pub-4a].
- **Step-halving refinement** (Red Dead Redemption 2). The march takes long steps. On hitting the base shape it halves the step and moves back, a fixed number of times, then continues with the short step until it leaves the cloud. The risk is jumping over thin clouds, so the long step is tuned against the cloud data [pub-7].
- **Height profiles blended across weather.** The height profile per weather comes from an atlas, and a small pass copies it into a one-row texture, so two weathers' profiles can blend during a transition [pub-7]. This fits Rheo's type channel and cover families.
- **Cheap distortion of the detail noise.** Two 2D displacement reads, in two planes, make a quasi-3D offset for the 3D noise lookup, together with the wind [pub-7]. It is an alternative to curl noise, and it is cheaper.
- **Back-scatter floor.** Two phase octaves with falling anisotropy, plus a floor that keeps back-scattered light from going too dark in dense clouds. It is not physical but is cheap [pub-7].
- **Ambient that reuses the light sample.** The sky's average ambient is darkened using the same extra density sample already taken toward the sun, so ambient occlusion needs no new reads [pub-7].
- **God rays at no extra march.** During the march, the light visibility of each sample is accumulated, weighted by its transmittance. After the march it scales the haze applied at the weighted depth, which gives light shafts under clouds for almost nothing [pub-7].
- **Cheap reflections.** Reflection cube maps and water reflections get a simplified march: no detail erosion, long steps, no refinement, low resolution, and a strong temporal blend. Each costs about 0.15 to 0.2 ms on PS4 [pub-7]. This maps onto Godot's radiance pass (2.3).
- **A caution on animating coverage.** Guerrilla animated only the noise detail of its art-directed skies, not the coverage, because moving coverage changes the large structure [pub-4b]. Rheo's loops do move coverage (FQ-04). WT-065's ten-minute watch test is where this shows.

### 3.10 Field-driven layers: cirrus, multi-layer skies and cross-section shapes

**Direction from the user (2026-12-03).** Once Rheo's clouds come from its own field simulation (FQ-04, WT-065), real cirrus clouds follow easily from the same field. The user showed four screenshots of FluidNinja LIVE-2 as examples:

- a mushroom cloud and a towering storm wall whose 3D shape comes from a 2D density field plus a vertical cross-section;
- two layers at once (volcano smoke and mist along a mountain side);
- a cyclone whose spiral comes from the field's flow.

How LIVE-2 does this was described in research 12 and 13: density used as a height field and marched as a thin slab, with detail noise moved by the flow. The notes below are our own design from those ideas. Nothing is taken from the product.

**The model.** A cloud *layer* is:

1. a 2D field from a baked loop (density, type, flow), as WT-065 already plans;
2. a vertical **cross-section**: for each map texel, the base and top altitude of its column follow from its density and type, using one profile curve per cloud type. Thin density gives a flat sheet near the layer's base altitude. Dense cores rise into towers, mushrooms or anvils. This is the height profile Unreal leaves to the material (1.2) and Red Dead Redemption 2 keeps in a lookup per weather [pub-7], driven here by the field itself;
3. detail noise moved by the loop's flow, which carves the edges.

**Several layers.**
- Each layer has its own altitude band, its own loop or map channel, and its own profile set. Red Dead Redemption 2 already packs two layers into one two-channel map [pub-7]; Unreal has one layer.
- The ray meets each layer's shell analytically. Layers are marched in order along the ray (from the street, the low layer first) and composited front to back into the same trace.
- The cloud shadow map (1.8) integrates all layers, so high clouds also shade the ground.

**Cirrus.**
- Cirrus is a thin, high layer whose loop is baked with strong shear and fast wind. That gives streaks and hooks instead of puffs, and its profile is a thin sheet.
- Because the layer is thin, a ray crosses it in a short segment, and the step count follows traced length (1.5). So cirrus costs a handful of samples per ray, far fewer than the cumulus layer [estimate]. Its light needs no march: thin ice cloud is nearly transparent, and the shadow map or a constant term is enough.
- This keeps WX-20 (marched on every tier, no 2D layer) and gives real parallax and light as the sun moves.

**A speed-up the cross-section brings.** Each column has a known base and top, so a mip chain of the *highest top* and *lowest base* per tile (baked with the loops) bounds the clouds in 3D, not just in plan. The march then works like a height-field ray march (relief mapping): it skips whole tiles whose column the ray passes over or under, and steps finely only where the ray is inside a column's slab. This is a stronger form of 3.2 [estimate: large in broken skies; the same in overcast].

**Risks.**
- A second layer adds a second segment to every ray that sees it. On the Low tier, the cirrus layer may need a lower step cap or a slower update.
- Tall cross-sections (mushrooms, storm walls) need a thick altitude band, which brings back long segments. Cap the band per tier.
- The bake grows by the base and top channels per frame. Check against the 16 MB per family target (spec §6).
- Layers that overlap in altitude must be composited in the right order along the ray.

**Measure.**
- The cost of the cirrus layer on its own, and of both layers together, at street level and on a rooftop.
- The column-bound skip against the plain map bound (3.2).
- The memory of the extra bake channels.

### 3.11 Styles: full custom shaders and a painted preset (WX-29, WX-30)

**Decided 2026-12-03** (interview 20, revision R2). Clouds must be able to look entirely different, for example in a Studio Ghibli-like anime style. A project can therefore replace the density and shading code completely, as Unreal's cloud material allows (1.2). Rheo ships two styles written against the same interface: the physically based one and a painted one.

**The interface.** A style is a small set of GLSL functions. Rheo compiles them into its compute passes: the trace, the shadow map, and the cheap version used for reflections and ambient light. The functions:

1. **Density** at a point. It receives the layer's map sample, its cross-section profile, the altitude in the layer, and accessors for the noise volumes and the loop's flow. It returns extinction.
2. **Conservative bound** (optional). A cheap value that is zero wherever the density is surely zero, as in Unreal (1.2). Rheo uses it for the per-sample skip. The baked column bounds (3.2, 3.10) stay valid only if the style never adds density outside the layer's map coverage and cross-section. The interface documents this rule. A style that breaks it, or gives no bound, has skipping turned off, and the budget view says so.
3. **Shading** of a sample. It receives the light transmittance (shadow map plus local samples), the ambient light, the view and sun angles, the altitude, the time of day and the overcast value. It returns the scattered light.
4. **Style constants:** profile curves per cloud type, noise choices, colour ramps by time of day (WX-19: authored at key times).

**What Rheo keeps** no matter the style: the passes, the reconstruction and history, the shadow map, skipping, step budgets per tier, time (no `TIME`, E15), and the reset rules.

**The painted style** [our design; to be tuned in WT-005 against EX-106]:

- **Shape.**
  - Low-frequency, billowy noise: rounded puffs, not fractal wisps.
  - A steep remap of density, so edges are crisp.
  - Little high-frequency erosion.
  - Fewer noise reads make it *cheaper* than the physically based style [estimate].
- **Light from ramps, not physics.**
  - The optical depth toward the sun indexes a colour ramp: a lit colour, a narrow warm band at the terminator, and a cool, often blue or violet shadow colour.
  - A rim light comes from a forward-scattering lobe, gated to thin edges.
  - Ambient light is a gradient by altitude: warm tops, cool bases.
  - No multiple-scattering octaves.
- **Texture.**
  - An optional brush-like variation in *shading*, never in density, so bounds stay valid.
  - It is fixed in world space or in the layer, so it does not swim.
- **Opacity.**
  - High extinction inside the clouds makes rays exit early, which is cheaper [estimate].
- **Risk: hard edges and temporal reuse.**
  - Crisp edges at reduced resolution show stair steps.
  - Reprojection errors are more visible on hard edges than on soft ones.
  - The painted style may need the half-resolution buffer with a 1-in-4 cycle, rather than 1-in-16. It may also need an edge-aware upsample in the sky composite.
  - Measure it in EX-106 against the physically based style.

**Custom shaders cost.**
- **Compile.** Style code is compiled at load through `RenderingDevice` (E1). That can hitch, and it is not covered by Godot's shader baker [unverified]. Built-in styles should ship precompiled; project styles compile once and are cached.
- **Budget.** A style is measured with the same timestamps and budget view as the built-in ones (E11).
- **Clean room.** The painted preset is our own. It has a generic name, and no studio or product name, image or palette enters Rheo.

### 3.12 Summary

| # | Idea | Expected gain on the Deck [estimate] | Risk | Phase |
|---|---|---|---|---|
| 3.1 | Skip trace pixels that geometry covers | High at street level | Disocclusion at edges | Probe and WT-005 |
| 3.2 | Map bound, min/max mips or distance field from the bake | High in clear and broken skies | Bake size, banding | Map bound in the probe; mips with WT-065 |
| 3.3 | Shadow map instead of a light march | High in overcast | Softer self-shadow | Probe |
| 3.3 | Baked column optical depth and top depth per loop frame | Removes the sky-occlusion pass; replaces the shadow map at high sun | Drift at low sun | With WT-065 |
| 3.4 | Blended reconstruction with flow reprojection, one-in-sixteen | Highest overall | Smearing, lag | Probe (basic) and WT-005 |
| 3.10 | Column bounds from the cross-section (base and top mips) | High in broken skies | Bake size | With WT-065 |
| 3.10 | A thin, marched cirrus layer from the same field | Low added cost because the layer is thin | Second segment per ray | WT-005 (layer support), WT-065 (cirrus loops) |
| 3.11 | Painted style: billowy shapes, ramps, early opacity | Cheaper per sample than physically based | Hard edges at low resolution | WT-005 (EX-106) |
| 3.5 | Early exit | Moderate in overcast | Punch-through | Probe |
| 3.6 | Cheaper samples and noise | Modest constant | Lost detail | Probe rows |
| 3.7 | Subgroups | Small to moderate | Portability | Later |
| 3.7 | Async compute | None (unavailable) | | No |
| 3.8 | Froxels, voxels | | Conflicts with FQ-04 and the tiers | No |

## 4. Recommendations for WT-081 and WT-005

### 4.1 The probe (WT-081): what to build

Keep the probe bare, as the task says. Its density, lighting and passes should still have the *structure* WT-005 will use, so the numbers carry over:

1. **Density.** One 2D coverage map × a height profile × one tiling 3D noise. Single-channel extinction. Skip the noise read wherever map × profile is zero (3.2, part one).
2. **Step count.** Proportional to traced length inside the layer, with a minimum and a cap. The swept "primary steps" value is the cap. Jitter the start with blue noise that rotates over frames.
3. **Light.** Beer's law with marched light steps, as planned, *plus* a variant that reads a three-number cloud shadow map (1.8) with 0 marched steps.
4. **Early exit** on transmittance.
5. **Skip trace pixels that geometry covers** (3.1), switchable.
6. **Reconstruction** with a blend and a neighbourhood clamp, camera reprojection only (3.4, part one). The 1-in-16 row needs it, because the Low tier has no TAA.
7. **Timestamps per pass:** shadow map, classification, trace, reconstruct, composite. At quarter scale with a one-in-sixteen update, the trace covers only about 4,000 rays per frame at 1280×800 (320×200 / 16), so fixed costs will dominate and must be seen separately.
8. **Check the callback order:** which CompositorEffect callback runs before the sky draws (2.3), and whether a changed global refreshes the sky's radiance (WT-081, Work).

### 4.2 The sweep: a base grid plus one-factor deltas

WT-081's grid is already 2 × 3 × 2 × 2 × 2 × 2 = 96 cells. Adding every new dimension as a full cross product is not worth the time. Recommended:

- **Base grid** (WT-081 as written): render scale 1/2 and 1/4; 32, 64 and 96 primary steps; 4 and 6 light steps; with and without the 1-in-16 update; empty-space skip on and off; flow-advected detail noise on and off.
- **Reference setting** for the deltas, a guess at WT-005's start: scale 1/2, 64 steps, shadow map with 0 marched light steps, 1-in-4 update (2×2), map-bound skip on, geometry skip on, flow noise on.
- **One-factor deltas** around the reference, each run alone:

| Delta | Values | Why |
|---|---|---|
| Camera | street level, rooftop | The sky's share of the screen sets the cost (3.1) |
| Cover | clear, broken, overcast | Empty-space skipping and early exit swing with cover (3.2, 3.5) |
| Sun | high, low (sunset) | Long light paths; shadow-map texel use (3.3) |
| Light method | shadow map + 0 steps, 4 steps, 6 steps, shadow map + 1 local step | The largest per-sample cost (3.3) |
| Update cycle | every frame, 1-in-4 (2×2), 1-in-16 (4×4) | Unreal's default cycle against the probe's planned one |
| Step rule | fixed count; count scaled with traced length, with a cap; step length growing with distance | Unreal scales the count with length (1.5); Nubis grows the step with distance (3.9) |
| Below-horizon skip | on, off | 3.9 |
| Second layer | none; a thin high layer with a fixed sheet profile | The cost of cirrus (3.10); the probe has no field yet, so a noise-driven stand-in is enough |
| Ambient and multiple scattering | one octave; shape-based approximation | 3.9 |
| Noise volume | two sizes, two formats | Bandwidth on the Deck (3.6) |
| Geometry skip | on, off | 3.1 |
| Early-exit threshold | two values | 3.5 |

- **Report:** p50 and p95 per pass and in total. Also the trace rays per frame, mean samples per ray (a debug counter), and the memory of every target and texture (WT-081, Work).

### 4.3 WT-005: recommended feature set per tier

The settings below are a starting hypothesis to confirm or replace with WT-081's table. The Low tier is the Deck (TQ-02, RQ-39).

| Feature | Low (Deck) | Medium | High, Ultra |
|---|---|---|---|
| Reconstruction buffer | 1/2 | 1/2 | 1/2 (Ultra: full) |
| Update cycle | 1-in-16 if 3.4 holds up, else 1-in-4 | 1-in-4 | 1-in-4 |
| Own temporal blend and clamp | yes | yes | yes, lighter when TAA is on |
| Flow-aware reprojection | yes | yes | yes |
| Step cap | from the probe | higher | higher |
| Light | shadow map + 0 or 1 local step | shadow map + 1 to 2 | shadow map + short march |
| Multiple-scattering octaves | 1 | 1 to 2 | 2 to 3 |
| Two-lobe phase | per pixel | per pixel | per pixel |
| Sky ambient | gradient by altitude | gradient | gradient + sky-occlusion map |
| Ground bounce | off | off | on |
| Layers | main layer + thin cirrus layer (lower step cap) | main + cirrus | main + cirrus (+ more where a scene needs them) |
| Cross-section profiles from the field (3.10) | yes | yes | yes |
| Map-bound skip | on | on | on |
| Min/max mips or distance field (with WT-065) | on | on | on |
| Geometry skip | on | on | on |
| Aerial perspective at the weighted depth | on | on | on |
| Shadow map refresh | amortised over frames | amortised | every frame |
| Detail noise octaves at distance | fewer | fewer | full |
| Style (3.11) | any; built-in physically based or painted | any | any |

**Shared outputs.** The cloud shadow map, with its front depth, mean extinction and total, is the natural input for WT-006's ground shadows. Its top-down counterpart is the natural input for sky occlusion of ambient light. One map then feeds sky, shadows and ambient, as WX-20 asks.

## 5. Not verified and open questions

- Which CompositorEffect callback runs before Godot's sky pass (2.3). WT-081 checks.
- Async compute, subgroups and indirect dispatch (2.3): read from the online 4.7 class docs, not from the 4.7.2 editor's ClassDB. Confirm in ClassDB (`api_describe_class`) before relying on them.
- Whether a flat slab looks wrong at the horizon from street level (2.2).
- Every gain in section 3 is an estimate. No Deck measurement exists (TQ-05).
- Whether 2D layers for very high clouds would need a WX-20 revision. They are not recommended here.
- Unreal's sky-light capture code was not in the sparse clone. Its frame slicing is taken from the docs [pub-1].

## 6. Public sources

Read on 2026-12-03. The docs, Hillaire 2020, Horizon 2015, Toft and Ford were read through a fetch agent that summarises. With the user's approval, the Nubis 2017, 2022 and 2023 decks and the Frostbite 2016 course notes were downloaded to a scratch folder outside both repositories and read in full as extracted text. The 2022 extraction has slide text but no speaker notes, and the 2023 notes recap the 2022 methods. The Red Dead Redemption 2 slides (a 232 MB PowerPoint file) were downloaded the same way, after a second approval, and their slide text and speaker notes were read in full.

1. **[pub-1]** Epic Games, Unreal Engine documentation: [Volumetric Cloud Component](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-cloud-component-in-unreal-engine) and [its properties](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-cloud-component-properties-in-unreal-engine).
2. **[pub-2]** S. Hillaire, "Physically Based and Scalable Atmospheres and Clouds in Unreal Engine", SIGGRAPH 2020 course *Physically Based Shading in Theory and Practice* ([slides and notes](https://blog.selfshadow.com/publications/s2020-shading-course/hillaire/s2020_pbs_hillaire_slides.pdf)). The source of the three-number shadow map (front depth, mean extinction, maximum optical depth) and of octave multiple scattering in Unreal. Its companion, Hillaire, "A Scalable and Production Ready Sky and Atmosphere Rendering Technique", EGSR 2020, refused the fetch.
3. **[pub-3]** S. Hillaire, "Physically Based Sky, Atmosphere and Cloud Rendering in Frostbite", SIGGRAPH 2016 ([course notes](https://media.contentapi.ea.com/content/dam/eacom/frostbite/files/s2016_pbs_frostbite_sky_clouds.pdf), read in full), and his 2015 "Physically Based and Unified Volumetric Rendering in Frostbite", the source of energy-conserving segment integration. Companion thesis: R. Högfeldt, *Convincing Cloud Rendering*, Chalmers, 2016.
4. Guerrilla Games, A. Schneider:
   - **[pub-4a]** with N. Vos, "The Real-time Volumetric Cloudscapes of Horizon Zero Dawn", SIGGRAPH 2015 Advances ([PDF](https://advances.realtimerendering.com/s2015/The%20Real-time%20Volumetric%20Cloudscapes%20of%20Horizon%20-%20Zero%20Dawn%20-%20ARTR.pdf));
   - **[pub-4b]** "Nubis: Authoring Real-Time Volumetric Cloudscapes with the Decima Engine", SIGGRAPH 2017 Advances, and "Nubis: real-time volumetric cloudscapes in a nutshell", Eurographics 2018;
   - **[pub-4c]** "Nubis, Evolved", SIGGRAPH 2022 Advances ([page](https://www.guerrilla-games.com/read/nubis-evolved));
   - **[pub-4d]** "Nubis³: Methods (and Madness) to Model and Render Immersive Real-Time Voxel-Based Clouds", SIGGRAPH 2023 Advances ([page](https://www.guerrilla-games.com/read/nubis-cubed)).
   - In the text, [pub-4] means the series.
5. **[pub-5]** A. Toft, H. Bowles, D. Zimmermann, "Optimisations for Real-Time Volumetric Cloudscapes", arXiv:1609.05344, 2016 ([arXiv](https://arxiv.org/abs/1609.05344)).
6. **[pub-6]** P. Ford, *Real-Time Rendering of Atmospheric Clouds*, MS thesis, University of Washington, 2024.
7. **[pub-7]** F. Bauer (Rockstar Games), "Creating the Atmospheric World of Red Dead Redemption 2: A Complete and Integrated Solution", SIGGRAPH 2019 Advances ([course page](https://advances.realtimerendering.com/s2019/index.htm)). Downloaded with the user's approval, and read in full on 2026-12-03 (slides and speaker notes). It confirms the RDR2 points that research 05 §2.4 took from a summary, and supersedes them:
   - one world cloud map with two channels for two layers;
   - a height lookup per weather;
   - a frustum voxel grid near the camera and a raymarch for the far field;
   - a half-resolution 2×2 reconstruction;
   - an exponential shadow map for clouds;
   - a 2D cirrus layer at high altitude, which WX-20 rules out for Rheo. Rheo marches a thin cirrus layer instead (3.10).

Two points from these sources disagree with Unreal's defaults, and Rheo should note them:

- **Dark cloud edges.** Schneider uses a non-physical "powder" term. Hillaire prefers octaves plus artist-lowered albedo near edges [pub-2], [pub-4a]. Both are approximations; for a stylised look either works, and the choice is a look decision for WT-005.
- **Shadow-map encoding.** Red Dead Redemption 2 stores cloud shadows as an exponential shadow map [pub-7]. Hillaire argues the three-number map keeps long-range shadows from going black [pub-2]. Rheo follows Hillaire (1.8).
- **Shadows.** Unreal's default self-shadow is a marched light ray; Epic's docs advise the shadow map for consoles of the PS4 generation [pub-1]. Rheo's recommendation (3.3) follows the docs, not the default.

## Clean room

- **Who read what.** This session read Unreal's source and wrote this note. The WT-081 and WT-005 implementers read this note and public material only. They never open `~/Repos/UnrealEngine`, which shares this machine, and they never ask the reader session to quote code.
- **What this note holds.** Concepts in our words. It holds no Unreal code, shader text, pseudo-code from source, constants, tuned defaults, console-variable names, or function, type or mode identifiers.
  - The numbers in it are Rheo's own targets (TQ-02), the task's resolutions and our arithmetic on them, published timings from talks, and dates.
  - Where an idea is public, the public source is cited.
- **Credit.** Unreal Engine's volumetric cloud renderer (Epic Games), studied in source, is the inspiration for Rheo's clouds. Credit it as an inspiration wherever Rheo's cloud design is described, for example in WT-005's notes and the plugin's cloud documentation. Never present its code as part of Rheo.
- **Licence.** Unreal Engine's source is available under Epic's EULA, which limits distribution of engine code. That is why this study stays at the level of concepts and nothing from the source enters Rheo, the game or `references/`. The decision that allows this study is TQ-27 ([interview 23](../../interviews/23_overcast_technical.md), revision R7).

## Provenance

Files read in Unreal Engine 5.8.4 (`release` branch), as pointers only:

- `Engine/Shaders/Private/VolumetricCloud.usf`
- `Engine/Shaders/Private/VolumetricCloudCommon.ush`
- `Engine/Shaders/Private/VolumetricCloudMaterialPixelCommon.ush`
- `Engine/Shaders/Private/VolumetricRenderTarget.usf`
- `Engine/Shaders/Private/SkyAtmosphere.usf` (cloud-related parts only)
- `Engine/Source/Runtime/Renderer/Private/VolumetricCloudRendering.cpp` and `.h`
- `Engine/Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp` and `.h`, `VolumetricRenderTargetViewStateData.h`
- `Engine/Source/Runtime/Engine/Classes/Components/VolumetricCloudComponent.h`
- `Engine/Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp`, `Engine/Source/Runtime/Engine/Private/VolumetricCloudProxy.cpp`
- `Engine/Config/BaseScalability.ini` (checked for cloud entries)

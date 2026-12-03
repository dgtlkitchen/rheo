# Research 01 · Unreal Engine and Fab weather systems

- Researched: 2026-12-02. How it was checked: I read the author's own online docs for Ultra Dynamic Sky (V10.0 and V8.6), its full update history text, the Fab listing pages, product docs, Epic's docs and forum threads. Pages were read through a summarising fetch tool, so small details can be off. Nothing was installed, run, bought or watched (no videos). Pages that would not open: Oceanology docs (404), the Sky Creator itch.io page (404), Epic's "Niagara in Fortnite" tech blog (403), one Reddit mirror (404), the body of the UE 5.7 release notes (came back empty).
- "Not verified" marks a claim I could not confirm from a page I opened.

## 1. Summary (10 lines at most)

1. Ultra Dynamic Sky (UDS) with Ultra Dynamic Weather (UDW) is the most complete product. V10.0 is from 2026-11-19, for UE 5.8. It is all Blueprint, materials and Niagara.
2. Its core idea is small: seven weather numbers (cloud, fog, wind, rain, snow, dust, thunder) plus three surface numbers (wetness, snow cover, dust cover). Everything else reads these.
3. Presets are data assets that hold those numbers. Many sources stack on top: transition, random schedule, manual override per value, regional volumes, moving storms.
4. Surfaces get wet or snowy through two shared material functions with per-surface presets. Since V10 an editor tool adds them to a material in one step.
5. "Indoors" is solved three ways across products: collision traces, hand-placed volumes and portals, and a top-down occlusion depth map around the camera.
6. Determinism is weak everywhere. UDS has a random seed for weather choice, lightning and particles, but its logic runs on tick with caching. No product offers "state from time and seed" as a pure function.
7. Scalability is exposed as: cloud technique per quality level, half-rate updates, cached and interpolated values, particle caps, and collision mode.
8. Sky Creator is the cleanest "bring your own time and weather controller" design. Infinity Weather has the best ground interaction. Weather Dynamics (Nov 2026) is the newest C++ one with a forecast API.
9. No product publishes frame-time numbers for handheld hardware. All Steam Deck cost claims are not verified.
10. Strongest ideas for us: tiny continuous state, seeded schedule with forecast, baked top-down occlusion map, shared shader include with surface presets, cheap cloud modes per preset.

## 2. Ultra Dynamic Sky / Ultra Dynamic Weather

### Facts

| Item | Value | Source |
|---|---|---|
| Author | Everett Gunther | Fab listing |
| Current version | 10.0 (hotfixes 10.0A, 10.0B), dated 2026-11-19, for UE 5.8 only | Update history |
| Previous version | 9.7, 2026-08-19, for UE 5.5 to 5.8 | Update history |
| Release pace | 6 releases in the last 12 months (9.3 to 10.0) | Update history |
| Price | 46.03 EUR without tax on the listing (seen 2026-12-02). "From $49.99" on a Fab category page (search snippet) | Fab |
| Licence | Fab standard licence. Fab has a Personal tier (under 100,000 USD revenue per year) and a Professional tier. The listing I opened showed no tier prices. Professional price: not verified | Fab listing, Epic forum post on Fab tiers |
| Rating | 4.9 of 5, about 1,300 ratings | Fab listing |
| AI flag | The listing says "Allows usage with AI: No" | Fab listing |
| Built with | Blueprint actors, material functions, Niagara, MetaSounds. No C++ module is mentioned anywhere in the docs | V10 docs, Technical Notes |
| World shape | Flat worlds with Z up only. No planets | Fab listing |
| Support | Email, Discord. In-editor docs with an online mirror | Fab listing |

### Features

**Sky (UDS)**

- One "Time of Day" number (0 to 2400, hundredths of an hour) drives sun, moon, stars, sky colour, fog and lights. Day length and night length are set apart, in minutes.
- Seven sky modes: Volumetric Clouds, Static Clouds, 2D Dynamic Clouds, No Clouds, Volumetric Aurora, Space, Voxel Clouds (hard cubes, added in 9.5 for stylized games).
- Two colour modes: Sky Atmosphere (engine scattering) or Simplified Color (lookup textures plus tint colours, cheaper).
- Any number of extra cloud layers (9.7). They are visual only. Shadows come from the main layer.
- Cloud coverage painting tool. Cloud profile and static cloud authoring tools. The static cloud tool bakes a texture from the volumetric clouds with several lighting angles.
- Cloud shadows in every mode. In 2D modes they are a scrolling pattern projected at the sun angle.
- Moon phases, real star map, sun and moon position from latitude, longitude and date (error about 0.03 degrees since 9.6). Custom calendars. Aurora (2D or volumetric). Space layer with planets and nebula. Lens flare. Light shafts.
- Fog density is a base value plus terms for cloud, fog and dust. Optional volumetric fog with a global noise material that also reads the weather mask.
- Sky Modifiers: small assets that push chosen sky values. They fade in and out, stack, can carry post-process settings, can be tied to a weather preset or to a time-of-day range.
- Interior Adjustments: fog and light change by how "inside" the camera is.
- Events: sunrise, sunset, hourly, every minute, custom times.

**Weather state (UDW)**

- State values: Cloud Coverage, Fog, Wind Intensity, Rain, Snow, Dust, Thunder and Lightning.
- Material state values: Material Wetness, Material Snow Coverage, Material Dust Coverage. These are stored apart because surfaces lag behind the sky.
- Presets are data assets (examples named in the docs: Rain, Partly Cloudy, Thunderstorm, Snow, Blizzard). The full list is not in the docs text; not verified.
- What sets the state, from broad to narrow:

| Source | What it does |
|---|---|
| Weather preset | The start state and editor preview |
| Change Weather | Blend to a preset over N seconds. Stays until the next call |
| Random Weather Variation | Picks presets on a schedule (see below) |
| Manual Weather State | Direct values. Each value can also override just that part of a preset |
| Weather Override Volume | Spline region with its own preset or random schedule. Has priority, transition width, height falloff, own temperature range, own wind direction |
| Radial Storm | Moving circle with one preset. Its clouds, fog and lightning are visible from outside (volumetric cloud mode only). Fade in, move over time, fade out |
| Above the clouds | Multipliers per value when the camera is above the cloud layer |

- Random Weather Variation: three timing modes (random interval, hourly, daily). Weighted probability maps, one per season. "Transition Length" is a fraction of the interval. Limiters stop repeats and big jumps in cloud cover (9.2 falls back to the unfiltered map if all are ruled out). Per-preset interval multipliers, for example shorter storms (8.0). 23 climate presets from real-world data fill the maps and temperature ranges (7.8).
- Forecast: an option precomputes several upcoming weather types. "Get Random Weather Forecast" reads them (8.0).
- Radial Storm Spawning (9.0): spawns one storm at a time and steers it over the player.
- Seasons: one float 0 to 4. From the date or set by hand. Used for probability maps, temperature, material tint, wind debris amount.
- Temperature: an output only. The docs say "temperature is a product of weather and never the other way around" (UDS V10 docs). It sums bias values, maps them into the season's min and max, adds slow random drift, then applies temperature volumes and an interior value.

**Weather effects**

- Rain, snow and dust particles spawn in a box around the camera. Settings: max count, max spawn distance, box height, world offset, and an offset along the camera's forward direction.
- Particle collision has three modes: line traces on one channel (CPU cost, some latency), global distance field on the GPU (cheaper, leaks through thin walls), or none.
- "Weather Particles Kill Sphere" removes particles in a sphere with no latency. Made for car interiors. Only one can be active.
- Lightning: visible bolts with light and thunder, plus "obscured" flashes inside clouds. Thunder delay per kilometre. Manual "Flash Lightning" call with location, target and seed. Bolts can strike actors that implement an interface (9.1).
- Wind: one direction and one intensity. Drives particles, cloud motion, foliage, debris, an engine wind source for cloth, optional physics force and camera shake. Gusts come from a noise stream (9.0).
- Rainbow: appears only with rain or fog, direct sun and a low sun.
- Screen droplets, screen frost, heat distortion (post process). Freezing breath particles below a set temperature.
- Post Process Wind Fog: screen-space moving fog. Since 9.6 it turns on only when volumetric fog is off. It is masked by a low-resolution volume texture of "how sheltered is this point", built from the global distance field.

**Material effects (reworked in V10)**

- Two master functions: "UDW Wet Effects" and "UDW Snow/Dust Effects". Features inside them are switched by material parameters: wetness, puddles, droplets, dripping, snow or dust cover, trails, depth.
- Presets for surface types: movable objects, static scenery, landscape or ground, characters, foliage.
- Snow depth by Nanite tessellation or by world position offset with parallax for trails.
- Ground Weather Interaction component (was "DLWE Interaction"): put one on a foot or wheel. It draws trails in snow and ripples in puddles into a render target that follows the player.
- Weather Mask Brush and Weather Mask Projection Box: mask wetness and snow in chosen places (for example under a roof). Painted into a mask render target. Masks can fade over time.
- Material State Target: a render target that lets distant regions show their own snow or wetness.
- Extra actors: Puddle Fluid Volume (a real water surface that fills and drains), Rain Drip Spline (drips along roof edges, optional icicles), Snow Pile Spline, Vehicle Window Weather (wipers push drops), dripping mesh particles.
- Foliage wind function with three layers (small, medium, large gusts). Water rain-ripple function.
- Helper nodes for custom shaders: Sample UDW Material State, Sample UDW Seasons, Sample UDW Wind.

**Sound**

- Wind, rain and thunder loops are on by default. Logic is in MetaSounds.
- Sound occlusion: periodic traces from the camera set volume and low-pass. Occlusion is per direction, so rain can sound louder from an open side.
- UDS Occlusion Volume forces "inside". UDS Occlusion Portal (doors, windows) lets sound back in when the path to it is clear.
- Environment Sound assets (9.0): your own ambient beds that get time, weather and wind inputs and the same occlusion.

**Game hooks**

- Getters for each state value, wind speed in real units, temperature, display name of the current weather.
- Event dispatchers with thresholds: started or finished raining, snowing, dust forming or clearing, getting cloudy, clouds clearing, getting foggy, fog clearing, display name changed, state change.
- Actor Weather Status component: tracks one actor's exposure, wetness, snow, dust, temperature and wind with traces. "Test Actor for Weather Exposure" gives a one-off 0 to 1 value.
- Save and load: one struct for sky and weather state ("Create UDS and UDW State for Saving", "Apply Saved UDS and UDW State").
- Multiplayer: time and date are replicated. Clients run time forward themselves and resync from time to time. Weather is replicated as "which preset, which transition, which random pick", not as raw values. Each client works out its own local state.
- Sequencer: keyframe time of day and the manual weather state. Lightning by event track with a seed.

**Not found in UDS:** hail, tornado, flooding, wet footprints on dry ground, and any numbers for frame cost. Not verified whether some exist under other names.

### How it is built and driven

- Two actors in the level: `Ultra Dynamic Sky` and `Ultra Dynamic Weather`. UDW finds UDS by itself. UDW cannot run without UDS.
- Helper actors and components: Weather Override Volume, Radial Storm, UDS Occlusion Volume, UDS Occlusion Portal, Temperature Volume, Weather Mask Brush, Weather Mask Projection Box, Puddle Fluid Volume, Rain Drip Spline, Snow Pile Spline, Ground Weather Interaction, Actor Weather Status, Material Snow Dust Reorient, Weather Particles Kill Sphere, Vehicle Window Weather, UDS Client Controller.
- Update structure (Technical Notes): a startup function, "Update Static Variables" (rare) and "Update Active Variables" (often). Values are cached and interpolated between cache updates. The cache period shortens when values change fast.
- UDW builds a **global** state each tick from preset, transition and random schedule. Then it builds a **local** state for the player's position from volumes, storms and cloud height. Effects read the local state.
- A "Material State Manager" object moves the surface values toward the weather over time. This can be switched off, then surfaces follow the weather at once.
- Values reach shaders through material parameter collections ("Ultra Dynamic Weather Parameters", "UDS_VolumetricClouds_MPC") and a few render targets (mask, trails, regional material state).
- Function libraries give global calls, so game code does not need a reference to the actors (8.0).
- Presets can carry custom logic: subclass the preset class and override "Custom Weather Behavior". It gets an alpha of how much this preset is active.

**Determinism notes (important for us)**

- Time of day is one settable, keyframable number. Sun, moon and sky colours follow it. That part is seekable.
- Clouds: "Cloud Phase" sets the exact formation when speed is 0. "Clouds Move With Time of Day" ties motion to time. "Randomize Cloud Formation On Run" exists and would have to be off.
- A random seed on UDW affects random weather choice and lightning placement (7.9). Since 9.0 it also controls the weather particles. The V10 docs text does not explain the seed, so what it guarantees is not verified.
- The surface state is integrated over time on tick. The docs tell Sequencer users to switch that off.
- Caching, half-rate tick and client resync make values depend on frame rate and timing. Bug fixes mention server and client drift in temperature randomness (9.4).
- So UDS can be driven deterministically by hand, but its own random mode is tick-driven, not a function of time.

### Authoring UX

- Drag in two actors and it works. This is the main reason people buy it (forum and Reddit opinions).
- Editor preview runs most runtime logic with the editor camera: occlusion, override volumes, droplets, lightning (8.0).
- UDS Configurator (V10): a custom panel. Properties sit in major and minor groups, are hidden when not relevant, and filter by Basic, Expanded or Advanced.
- Configuration assets: save all settings, load them, apply at runtime, or set one as a shared override for many levels. A button panel pins favourite configs.
- "Save a Weather Preset" button stores the current manual state as a preset.
- "Add UDW Material Effects": right-click one or many materials, pick a surface preset, done.
- Painters: cloud coverage painter, weather mask brush painter. Sky Modifier Editor.
- Tooltips on almost every setting. In-editor docs with search. 27 video guides (9.4).
- On-screen debug controls widget for time and weather. Works from clients too.
- Advice for changes: make child Blueprints and override functions, so updates do not wipe your edits.

### Performance and scalability

- No frame-time numbers are published. Steam Deck and console results: not verified.
- Cloud technique is the biggest GPU cost. Order from the docs: volumetric, then 2D dynamic, then static, then none.
- "Set Sky Mode With Scalability": a map from the engine's effects quality to a sky mode. Applies at launch and when quality changes.
- Simplified Color mode drops the sky atmosphere pass.
- Volumetric cloud levers: render mode, view and shadow sample scale, noise levels. Extra layers cost a lot.
- Half Rate Tick: UDS and UDW update on alternate frames above 45 fps (default).
- Max Property Cache Period: how stale cached values may get.
- Lights Update: directional lights move only now and then, so cached shadows are rebuilt less often.
- Sky light: a tinted cubemap mode avoids real-time capture.
- "Disable All Runtime Updating" for levels with fixed time and weather (8.3).
- Particles: max counts, time dilation, collision mode, CPU particle buffer length.
- Render target sizes for trails, masks and regional state are settings (9.3).
- Project Mode: Game, Cinematic (turns off the savings) or VR.
- Mobile: a Feature Level switch swaps volumetric modes for cheaper ones. Masks, trails and regional state work on mobile since 9.0.
- Dedicated servers skip visual updates and tick slower (8.6).

### Weaknesses

| Weakness | Evidence |
|---|---|
| Runtime changes lag or do nothing. Cached values take up to a second. "Static" values need a special function call | V10 docs, Common Issues |
| Default volumetric cloud mode smears when the camera moves fast | V10 docs, Common Issues |
| Trace collision for particles costs CPU and has latency. Distance field mode leaks through thin walls. Only one kill sphere | V10 docs |
| Sound goes quiet at the wrong time when occlusion traces hit the wrong surface | V10 docs, Common Issues |
| Every master material must get the weather functions. Before V10 users struggled, mostly with puddles on static meshes | Epic forum thread, 2023 to 2025 |
| Upgrade churn. V10 replaced four material functions, renamed the interaction system and removed spaces from property names, which breaks name-based references | Update history, 10.0 |
| V10 supports only UE 5.8 | Update history |
| Substrate report: sky rendered blank white on the newest version. No answer in the thread | Epic forum, 2025-10-19 |
| Flat worlds only | Fab listing |
| Regional weather is only "seen from outside" through the material state target and, for radial storms, in volumetric cloud mode | V10 docs |
| All Blueprint. Hard to diff and merge. A known look that players spot | Reddit thread (search snippet only, not opened) |
| Ambient light is slow to follow time changes with Lumen. Volumetric fog quality depends on engine scalability, not on UDS | V10 docs |
| No pure "state at time T" API. Random mode and surface state run on tick | My reading of docs and Technical Notes |

### Sources

- Fab listing: https://www.fab.com/listings/84fda27a-c79f-49c9-8458-82401fb37cfb (opened 2026-12-02)
- Author site with docs index: https://ultradynamicsky.com
- V10.0 docs: https://ultradynamicsky.com/Documentation/V10/10-0.html
- V8.6 docs: https://udswebsite.pages.dev/Documentation/V8/8-6.html
- Update history: https://ultradynamicsky.com/Notes/UpdateHistory.html (text from https://ultradynamicsky.com/Notes/changelog.txt)
- Forum, setup trouble: https://forums.unrealengine.com/t/is-there-any-one-else-out-there-have-difficulty-setting-up-ultra-dynamic-sky/1234582
- Forum, Substrate: https://forums.unrealengine.com/t/substrate-with-ultimate-dynamic-sky-8-6b/2666749
- Forum, Fab licence tiers: https://forums.unrealengine.com/t/quick-question-on-fab-license-pricing/2030125/2

## 3. Other systems (one sub-section each)

### 3.1 Sky Creator (Dmitry Karpukhin)

- URL: https://www.fab.com/listings/39b1579f-305c-47c5-809e-74fb7d5ec520 · Docs: https://dmkarpukhin.com/docs/sky-creator/
- Version 1.41.3. The docs list UE 4.26 to 5.8. No dates in the changelog. Thread opened 2021-04-27.
- Price: 138.13 EUR without tax on Fab (seen 2026-12-02). An itch.io "Lite" edition at 89.99 USD appears in search results only; not verified.
- It is a C++ plugin with one actor and "weather settings" structs. It builds on the engine's cloud and atmosphere components.
- A weather preset is one big asset: atmosphere, clouds by type (stratus, cumulus and so on), sky light, sun, moon, fog, stars, weather effects, material effects, wind, post process. 39 example presets.
- Blending is plain: "Lerp Weather Settings" and "Lerp Weather Presets" between two presets. No built-in scheduler.
- Unique: the actor does not own time or weather logic. You write a small controller that calls the lerp and time functions. Example controllers are included. This is the "bring your own manager" design.
- Occlusion: an "Occlusion Capture" around the camera with width, camera height, step distance, bias and blur (Vogel disk since 1.40). It masks particles, material effects and volumetric fog. Real-time update is called expensive. "Distant occlusion" is an extra switch.
- One material function `MF_SC_MaterialFX` with static switches for wetness, puddles, splatter, ripples, drops, streaks and snow. The docs advise separate parent materials per surface type.
- Other: lightning that samples cloud density, GPU cloud density query at a position, height cutoff for effects, rainbow, volumetric wind and mist, weather sounds, network replication.
- Complaints: early packaging errors, no localised weather, more work than UDS (forum thread, Reddit snippet).

### 3.2 Infinity Weather 2.0 (ImaginaryBlend, the Fluid Flux author)

- URL: https://www.fab.com/listings/51b3043f-2bfa-498b-b84a-749b27d49093 · Docs: https://imaginaryblend.com/2020/09/03/infinity-weather/
- Version 2.0, docs dated 2024-01-18. UE 4.23 to 5.3 listed in the docs. Newer engine support: not verified. Price 119.71 EUR without tax.
- Blueprint actors: a weather controller (fog, wind, precipitation, accumulation), precipitation actors, one precipitation occlusion actor, a displacement capture actor, fog volumes, a post-process component.
- Precipitation runs on the GPU in camera space with one mesh and one material. Up to 65,000 particles per emitter. Presets for rain, snow, dust, hail.
- Occlusion is a render target map. Only one per level. The Fab listing says the map is dynamic and can move.
- Unique: ground displacement. Actors expose simple shapes (sphere, capsule, box, wheel trail). A capture actor draws them top-down into a small texture, then into a persistent world texture. 1024 x 1024 covers about 150 x 150 m. Snow, mud, sand and grass materials read it.
- Footstep system with volumes, priorities and conditions (for example "only if displacement is above X").
- Materials read controller values through `MF_InfinityWeatherSurface`. Vertex colour red masks the effect per mesh.
- Clouds: 20 presets. A primary and a secondary preset blend by a circle with position, radius and softness.
- Limits from the docs: displacement is not replicated, no local weather controllers yet.
- Coupling with Fluid Flux: not verified. I found no page that describes it.

### 3.3 Weather Dynamics (Timur Sibatov)

- URL: https://www.fab.com/listings/06500f31-007e-4927-a778-84a1c633dcf9 · Thread: https://forums.unrealengine.com/t/timursibatov-weather-dynamics-dynamic-weather-snow-rain-storms-accumulation/2851892
- Posted 2026-11-07. UE 5.7 and 5.8, Windows only. 64.45 EUR without tax. No ratings yet. The listing says it was generated with AI.
- Full C++ source, two modules (runtime and editor), plus a Blueprint API.
- Weather only. No sky or time of day. It works beside any sky.
- Forecasts: lists of weighted presets with hold times and smooth transitions. The next state is known ahead, for UI.
- API: Transition To Preset, Start or Advance Forecast, Get Global Weather, Sample Surface (wetness, snow depth, leaf cover at a point), Trigger Lightning, Capture and Restore Accumulation. Events for weather changed, preset changed, lightning strike.
- Unique: real accumulation inside placed "heightfield domains". Snow depth, puddles, fallen leaves and deep-snow tracks are stored per cell. Outside the domains only materials react.
- Up to 60,000 GPU particles that follow the camera and hide under roofs and trees. How the hiding works is not stated.
- Editor tool "Weather Studio" with live preview. Four quality tiers plus a "Game" profile. Console commands.
- Server owns weather, forecast and lightning. Late joiners get the current snow and puddles.
- Not supported: mobile, VR, path tracing, landscape displacement.

### 3.4 SkyScape (alejocapo04)

- Thread: https://forums.unrealengine.com/t/skyscape-ultra-realistic-weather-dynamic-sky-for-ue5-docs-ai-assistant-fab/2662279
- Posted 2025-10-04. 19.99 USD. UE 5.0 to 5.6. Blueprint only. Version 1.11 in Dec 2025; 1.12 was previewed in Aug and Sep 2026.
- Preset selection modes: Random, Sequential, Weighted. Interval modes: Paused, Fixed Delay, Random Interval. Crossfades between presets.
- Forecast nodes since 1.11: ask for future weather and the time until each change.
- "Thermodynamics": temperature, humidity and vapour pressure values with getters.
- Save system with slots. Replicated core values. A "begin play API queue" so early calls are not lost.
- 1.12 preview: reads the exposed parameters of any custom cloud material by itself. An in-editor preset browser that installs community presets.
- No occlusion handling is mentioned. No performance numbers.

### 3.5 Easy Dynamic Weather System (Leartes Tools)

- URL: https://www.fab.com/listings/36db89c8-e56b-4e02-8bc6-53fdb3f1ee4f
- 27.62 EUR without tax. Separate packages for UE 5.5 to 5.8. Blueprint only, one actor.
- Seven presets (Clear, Cloudy, Foggy, Rain, Storm, Snow, Blizzard) that set every sub-system at once. How they blend is not stated.
- Rain, snow and hail as three separate particle systems. Placement mode "Follow Player" or "Map Based".
- Occlusion: a scene-capture mask that follows the player and keeps rain out of interiors.
- Editor "Control Panel" with "Run Setup" and "Solve All" buttons. Run Setup can change the landscape material, so the listing asks for a backup first.

### 3.6 Small recent packs

- **RainCraft** (2026-09-09, UE 5.8, 14.08 EUR): https://www.fab.com/listings/98fd2552-71b8-4dde-9aba-e2ee77e35acc. C++ with a Blueprint API. Three states (Clear, Rain, Storm) as a replicated state machine with time-based blending. Weather profiles as data assets. An "auto-configure" helper. Wet surfaces are claimed to need no per-material setup; how is not stated (not verified).
- **Universal Smart Weather** (5.51 EUR): https://www.fab.com/listings/bb8c7715-b845-4b1f-a81b-208d31848311. One enum of six states driven along a timeline. One parameter collection. One material function with base colour, roughness and normal in and out. A clear example of the smallest useful design. It has a "wet ground after rain" state as its own step.
- **Weather Wizard**: seen in search results (UE 5.8, dated 2026-06-18, "Niagara remake" planned). Not opened; not verified.

### 3.7 Dynamic Volumetric Sky (Natural Level)

- URL: https://www.fab.com/listings/42582516-7bd9-498c-8904-0bb871f846a3
- 18.41 EUR without tax. 4.5 of 5 from about 100 ratings. Older product (UE 4.26 era and later). Last update date not shown.
- A fully ray-marched sky and cloud volume, day and night cycle, moon phases, "weather simulation", environment material functions, wind, replication.
- The listing does not explain how weather is driven. Not suitable for VR. Details: not verified.

### 3.8 Epic's built-in pieces

- **Sky Atmosphere, Volumetric Cloud, Exponential Height Fog, Sky Light**: the base that UDS and Sky Creator wrap. Docs: https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-cloud-component-in-unreal-engine
  - Clouds are a volume material. "Conservative Density" lets a cheap test (for example a top-down 2D texture) skip the costly part where there is no cloud.
  - Three render target modes trade resolution and reprojection. Mode 0 traces at quarter resolution.
  - Sky light capture is spread over 9 frames.
  - Not supported on the mobile renderer.
- **Local Fog Volumes**: https://dev.epicgames.com/documentation/en-us/unreal-engine/local-fog-volumes-in-unreal-engine. Cheap fog spheres with radial and height density. Culled per screen tile, 32 per tile by default. Work without volumetric fog. Good model for "mist in this alley".
- **Day Sequence plugin** (Experimental): https://dev.epicgames.com/documentation/en-us/unreal-engine/day-sequence-time-of-day-plugin-for-unreal-engine. The day is a Sequencer timeline of exactly one day. A collection asset lists sub-sequences with conditions (tags tied to scalability). Modifier volumes inject sequences with a blend weight and policy (min, max, override). "Sequence Update Interval" trades smooth shadows for cost. This is the closest Epic design to a seekable sky. Fortnite's creator tools use a "Day Sequence device" with trigger volumes (UEFN docs).
- **Niagara Data Channels**: https://dev.epicgames.com/documentation/en-us/unreal-engine/niagara-data-channels-overview. Game code writes small events (position, type) into a channel. One shared particle system per region reads them and spawns all bursts. Used for impacts and footsteps in Epic's examples.
- **SunSky and Cesium SunSky**: sun position from place and date. Cesium says it ships no weather (Cesium forum). Low relevance.

### 3.9 UE 5.7 and 5.8 engine features that touch weather

- UE 5.7 came out 2025-11-12. UE 5.8 came out 2026-06-23 (Epic news, search snippets). The Epic docs pages I opened were labelled 5.9 by the fetch tool; not verified.
- 5.8 **Fog Screen Space Scattering** (Experimental): a screen-space pass that fakes multiple scattering in thick fog, smoke and dust. Works with height fog, volumetric fog and local fog volumes. Not with clouds.
- 5.8 **Lumen Lite** (Beta): a cheaper global illumination tier, described as the new default for handheld consoles at 60 fps.
- 5.8 **Substrate Toon Shading** (Experimental): ramp-based stylized shading.
- 5.8 **PCG**: GPU runtime scatter is now in the cost range of landscape grass.
- 5.7 **Substrate** production-ready. UDS V10 puts wetness on the base slab and snow as its own slab on top.
- 5.7 **Heterogeneous Volumes** in Beta, with shadow work. Use for weather: not verified.
- 5.7 **Nanite Foliage** (Experimental) with a "Dynamic Wind" plugin that moves tree bones.
- Source: https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-8-release-notes (first part read), search snippets for 5.7.

### 3.10 Epic samples and Fortnite

- Electric Dreams, Valley of the Ancient, City Sample: I found no documented weather tech in them. Not verified.
- Fortnite added tornadoes and lightning in update 19.01 (Chapter 3 Season 1, press reports; the date, about January 2022, is not verified). They spawn at random and are off in competitive modes. That is a telling design choice: random weather is kept out of ranked play. No technical write-up found.

### 3.11 Asked for but thin or not found

- **Good Sky**: no product with this name found.
- **Brushify weather**: nothing found.
- **Oceanology**: docs site returned 404. A search snippet says waves react to weather. Not verified.
- **Fluid Flux weather coupling**: not verified (see 3.2).
- **trueSKY**: the vendor's Unreal docs list UE up to 5.2. Current state: not verified.

## 4. Patterns across products

**How weather state is modelled**

- Two camps. Small continuous state (UDS: 7 + 3 floats) or one big preset struct that holds every render setting (Sky Creator).
- The small state scales better. Presets, volumes, storms and overrides all blend the same few numbers. Render settings are derived from them.
- Cheap packs use an enum of states. It breaks down as soon as you want "light rain while clearing".
- Surface state is kept apart from sky state in the better products. Wet ground outlasts the rain.
- Temperature and season are outputs or slow inputs, never a simulation.

**How transitions work**

- Always a linear or eased blend of the state values over a set time. Nobody simulates fronts.
- Schedulers pick the next preset by weights, with rules against repeats and big jumps.
- Forecast is now common (UDS 8.0, SkyScape 1.11, Weather Dynamics): pick the next few states early and expose them.
- Surfaces follow with their own slower timers (build-up time, dry time, caps).

**How materials get wet or snowy without per-material hand work**

- Standard answer: one shared material function at the end of each master material, fed by global parameters. Features switch off per surface type.
- V10 of UDS adds the two missing steps: presets per surface type and a tool that patches materials for you.
- Masks: world-space mask render target (UDS), vertex colour (Infinity Weather), slope tests for snow and puddles (all).
- Fully automatic wetness (post process or decals) is claimed by one small pack only, without detail. UDS removed its rain-drop decals in V10 in favour of material effects.
- Interaction (trails, ripples) is a camera-centred render target that actors draw simple shapes into.

**How occlusion (indoors, under a roof) is solved**

| Method | Used by | Good | Bad |
|---|---|---|---|
| Per-particle or camera traces | UDS (default), Actor Weather Status | No setup | CPU cost, latency, wrong hits |
| Global distance field | UDS option, wind fog mask | GPU, no setup | Needs distance fields, leaks through thin walls |
| Top-down depth capture around camera | Sky Creator, Infinity Weather, Easy Weather | One texture masks particles, wetness and fog | Capture cost, one layer only (no rain under a bridge and on it) |
| Hand-placed volumes, portals, mask brushes | UDS | Exact, cheap, predictable | Manual work |
| Kill sphere | UDS | Zero latency for vehicles | One at a time |

- Sound uses a separate "how inside am I" value, ideally per direction, with portals for doors.

**How scalability is exposed**

- Swap the cloud technique per quality level. This is the main lever.
- Update less often: half-rate tick, cached values with interpolation, lights that move in steps.
- Cap particle counts and spawn distance. Pick collision mode by tier.
- Fall back from volumetric fog to a screen-space fog effect.
- Named tiers plus a few raw settings. Nobody publishes cost per tier.

**What nobody does**

- State as a pure function of time and seed.
- Frame-exact replay of particles or trails.
- Published budgets for handheld hardware.

## 5. Idea candidates

| # | Idea (one line, phrased as something our plugin could do) | Seen in | Why it might fit us | Risk or cost |
|---|---|---|---|---|
| 1 | Model weather as a tiny struct of 0 to 1 values: cloud, fog, wind, rain, snow, dust, thunder | UDS | Easy to blend, replay and test. All visuals derive from it | Less direct art control than full presets |
| 2 | Keep a second "surface state" (wetness, snow cover, dust) apart from the sky state | UDS, Universal Smart Weather | Wet streets after rain look right and matter for skating feel | Must be computable from the schedule, not integrated per frame |
| 3 | Store presets as Resources that hold only the state values, with a "save current state as preset" button | UDS | Fast authoring. Small files. Stable ids | Needs an editor tool |
| 4 | Compute weather as a pure function of (seed, time): a seeded schedule of presets, hold times and blends | Gap in all products; UDS seed, Weather Dynamics forecast | Meets the replay rule. Seek to any time for free | We must design it. No product to copy |
| 5 | Offer a forecast call: the next N weather states and their start times | UDS 8.0, SkyScape 1.11, Weather Dynamics | Falls out of idea 4. Good for UI and for line planning | Small |
| 6 | Pick the next preset from weighted tables with limiters (no repeat, no big cloud jump) and per-preset length multipliers | UDS | Makes random weather feel natural. Short storms | Tuning time |
| 7 | Stack sources in a fixed order: preset, transition, schedule, per-value manual override, region, event | UDS | One clear rule for "who wins". Designers can pin one value | More API surface |
| 8 | Split global state (simulation side) from local state (per viewer, presentation side) | UDS replication design | Fits "no global player" and split screen | Two code paths |
| 9 | Let the plugin take time from outside. It never owns the clock | Sky Creator | Our day cycle and replay clock already exist | None |
| 10 | Bake a top-down occlusion height map of the district offline and use it for rain, splashes, wetness and fog | Sky Creator, Infinity Weather, Easy Weather (all live captures) | The city is static. One texture, no runtime capture, deterministic | One layer only. Bridges and arcades need a second layer or volumes |
| 11 | Add hand-placed dry zones (boxes, brushes) that draw into a mask texture | UDS weather masks | Fixes cases the height map gets wrong | Level design work |
| 12 | Provide one shared shader include for wet and snow with presets per surface type (ground, static, movable, character, foliage) | UDS V10 | One place to tune the look. Cheap variants for the Deck | Every material must include it |
| 13 | Ship an editor tool that adds the include to selected materials | UDS V10 | Removes the top complaint about UDS | Godot shader patching is fiddly |
| 14 | Feed all shaders through global shader parameters and offer helper functions (sample state, wind, season) | UDS, Sky Creator, Infinity Weather | Godot has global shader parameters. No per-material wiring | Global count limit; keep the set small |
| 15 | Spawn precipitation in a box around the camera, shifted forward by camera velocity | UDS (forward spawn offset) | At skate speed rain must not thin out ahead | Tuning per speed |
| 16 | Make particle collision a quality tier: none, height map, full | UDS (three modes) | Deck uses the height map. Desktop can do more | Three paths to test |
| 17 | Give particles and lightning an explicit seed and a time input | UDS 7.9, 8.0, 9.0 | Needed for replays and clips | GPU particles in Godot are not seekable by default |
| 18 | Split lightning into "bolt with light and thunder" and cheap "flash inside clouds" | UDS | Cheap storm mood. Bolts stay rare | Bright flashes need an accessibility switch |
| 19 | Delay thunder by distance | UDS, Easy Weather, Weather Dynamics | Cheap and convincing | None |
| 20 | Drive everything from one wind direction and intensity, with gusts from seeded noise over time | UDS 9.0, Infinity Weather | One source for rain slant, clouds, foliage, cloth, litter | Gust noise must be our own deterministic function |
| 21 | Map quality level to cloud technique: volumetric, 2D dynamic, static | UDS scalability map | Deck gets 2D or static. Desktop gets more | Looks must match across modes |
| 22 | Bake static cloud textures from the high-end clouds, with several light angles | UDS static clouds authoring tool | Cheap clouds that keep the art style | Tooling effort |
| 23 | Project 2D cloud shadows at the sun angle as a scrolling pattern | UDS | Moving shade on streets for almost no cost | Must tie to cloud cover and time |
| 24 | Use a screen-space "wind fog" effect when volumetric fog is off | UDS | Volumetric fog is too costly on the Deck | Needs an occlusion mask to stay out of interiors |
| 25 | Update lights and slow values in steps and interpolate between them | UDS cache, half-rate tick, lights update | Fewer shadow redraws | Steps must come from sim time, not frame count |
| 26 | Emit past-tense signals with thresholds: rain_started, rain_stopped, clouds_cleared, fog_formed | UDS dispatchers | Matches our signal naming. Lets gameplay and audio react | Thresholds need hysteresis |
| 27 | Give actors a small "weather status" (exposed, wet, snowy) from the occlusion map | UDS Actor Weather Status | Wet skater, wet board, dripping after a puddle | Per-actor shader parameters |
| 28 | Draw wheel and body trails into a camera-centred texture for puddle ripples and snow tracks | UDS, Infinity Weather | Board wheels cutting through puddles is a strong picture | Not seekable. Clips must replay from the start or accept a reset |
| 29 | Place puddle volumes by hand: a water plane that rises and falls with wetness | UDS Puddle Fluid Volume | Level designers choose where puddles are. Predictable for skating lines | Hand work per spot |
| 30 | Place drip lines along roof edges and awnings | UDS Rain Drip Spline | Dense city with many edges. Sells rain under cover | Hand work, or derive from the height map edges |
| 31 | Add screen droplets that depend on exposure and on facing into the rain | UDS | Strong speed feeling. Off under roofs | Can annoy. Needs a setting. Must not appear in clean clip modes |
| 32 | Show a rainbow only when rain or fog, direct sun and a low sun line up | UDS | Cheap reward moment after a shower | Rare by design |
| 33 | Layer "sky modifiers": small weighted overrides that fade, bound to a preset or a time range | UDS | Art-direct the AgX look per weather without new code | Needs a blend order |
| 34 | Compute a "how inside" value (ideally per direction) to low-pass rain and wind sound, with portals | UDS | Arcades, garages and tunnels sound right | Godot audio bus work |
| 35 | Add region volumes with priority, edge blend width and height falloff | UDS Weather Override Volume | A covered market or an underpass can differ from the street | May be more than one district needs |
| 36 | Script a "storm cell" that fades in, crosses the district and fades out | UDS Radial Storm | A set-piece event for a session | Seen-from-outside clouds are costly |
| 37 | Give the inspector three complexity levels and hide settings that do not apply | UDS Configurator V10 | Keeps a large plugin usable | Editor UI work |
| 38 | Save whole configurations as assets and apply them at runtime or as a shared override | UDS | Quality presets and per-level looks in one file | Version migration |
| 39 | Run the full preview in the editor with the editor camera | UDS 8.0, Weather Dynamics | Artists see occlusion and wetness without starting the game | Tool scripts must be safe in the editor |
| 40 | Route all splash and impact bursts through one shared particle system | Epic Niagara Data Channels | Thousands of drops and wheel splashes with one draw path | Needs a small event buffer |

## 6. Not verified / open questions

- Frame cost of any of these systems on Steam Deck class hardware. No source gives numbers.
- What exactly the UDW "Random Seed" guarantees. The V10 docs text does not describe it. Only the update history mentions it (7.9, 8.0, 9.0, 9.2).
- The full list of UDS weather presets and their values.
- Fab licence tier prices for UDS. The listing showed one EUR price and no tier table.
- Whether UDS has hail, tornado or flood features under other names.
- How Weather Dynamics hides rain under roofs and trees.
- How RainCraft makes surfaces wet without touching materials.
- Sky Creator's occlusion capture direction and resolution. The docs imply a camera above the scene.
- Infinity Weather support for UE 5.4 and later, and any link to Fluid Flux.
- Oceanology weather coupling, Brushify weather, "Good Sky", trueSKY's current state, Weather Wizard.
- Whether an engine version "5.9" exists. Epic docs pages were labelled so by the fetch tool, while Epic news snippets call 5.8 the last planned UE5 release.
- Weather tech in Electric Dreams, Valley of the Ancient, City Sample, Lyra and Fortnite. I found no technical source.
- Opinions from Reddit come from search snippets only. The thread itself did not open.
- Open question for us: can the surface state (wetness build-up and drying) be written as a closed form of the schedule, so it is seekable?
- Open question for us: do clips and replays need frame-exact rain drops, or only the same weather state and the same lightning times?

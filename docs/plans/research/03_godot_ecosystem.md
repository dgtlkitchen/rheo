# Research 03 · Godot ecosystem and engine building blocks

- Researched: 2026-12-02.
- How it was checked:
  - The earlier survey (`docs/plans/plugins/sky-weather/README.md`) was read first. This file does not repeat it.
  - Web pages were read through a fetch tool that returns a summary of each page. So details from web pages passed through a summariser. Nobody looked at screenshots or videos. Nothing here judges looks.
  - GitHub pages did not show commit dates. "Last update" is given only where a store or shader page showed a date.
  - **The folder `/Users/vexx/Repos/godot` is not an engine checkout.** It holds other Godot projects. It was not used.
  - Engine API facts were checked against the API dumps that ship with godot-cpp in this repo: `native/box3d-godot/godot/godot-cpp/gdextension/extension_api.json` (header says 4.7 stable) and `extension_api-4-3.json` to `-4-6.json`. These are called "API dump" below. They give class, property, method and enum names, not behaviour.
  - Two engine source files were read from GitHub at tag `4.7-stable` (through the same fetch tool): `servers/rendering/renderer_rd/environment/sky.cpp` and `servers/rendering/renderer_rd/storage_rd/material_storage.cpp`.
  - Could not be opened: the GDExtension overview page of the 4.7 docs (404), Asset Library entry 24047 (not found). The ProjectSettings doc page was read only in part.
  - **Nothing was run.** No addon was installed, no shader was compiled, no frame time was measured. One exception: `godot --version` was run once and printed `4.7.2.stable.official`. No project was opened.
  - No Steam Deck figure was found for anything in this file.

## 1. Summary (10 lines at most)

1. No Godot 4 addon does what we want. The complete "weather systems" are small, not deterministic and partly unfinished. The good work is in sky addons and in single shaders.
2. The best architecture to learn from is **Godot Skydome**: an autoload "server" with parameters set by name, a thin node, stepped light updates, shader includes, tests, and inputs for overcast and lightning.
3. The engine gives no weather, no global wind and no planar reflections. It gives strong building blocks: sky shaders, two kinds of fog, global shader uniforms, decals, GPU particles with height-field collision, the Compositor.
4. **Global shader uniforms are the backbone.** A plugin can register them (SimpleGrassTextured does). Setting a number is cheap. They work in spatial, particles, sky and fog shaders.
5. `StandardMaterial3D` cannot read global uniforms. Wetness on it needs decals, a second pass, a script that edits roughness, or conversion to a `ShaderMaterial` that uses our include.
6. Any change to a sky **material** uniform, to `TIME`, or to a sun value re-renders the sky's radiance map. A change to a **global** uniform does not (source read). This shapes the sky and lightning design.
7. GPU particles have fixed seeds and seeking since 4.4. But `amount_ratio` saves no GPU time, and the height field re-renders when the camera moves.
8. On Deck, Low and Medium there is no volumetric fog, no SSR and no normal-roughness tricks worth their cost. Every effect needs a cheap path built on depth fog, probes and plain shaders.
9. Most code we read uses `TIME`, the wall clock or unseeded random numbers (Sky3D, TCA, the puddle and lens shaders). Skydome's sky script does not. The Mahamaya sky shader's README says it does not.
10. Godot 4.8 (beta since October 2026) adds animated decals, a `Trail3D` node and contact shadows. None of it changes the design. One snow addon already needs 4.8.

## 2. Existing Godot addons and demos

### 2.1 Table

"Learn" means ideas. "Reuse" means code we could take under the licence. Nothing was tested on 4.7.2 by us.

| Name | What it does | How it is built | Licence | Version, date, Godot | Learn or reuse |
|---|---|---|---|---|---|
| [Sky3D](https://github.com/TokisanGames/Sky3D) | Day/night, sun, moon, stars, two cloud layers, fog. Small "Weather" group: wind speed and direction for clouds only. | GDScript. `Sky3D` extends `WorldEnvironment` and creates child nodes `TimeOfDay`, `SkyDome`, `SunLight`, `MoonLight`. Sky is a `ShaderMaterial`. Fog is a full-screen quad mesh, not `Environment` fog. | MIT (star map needs credit) | 2.1 on the store, 2026-05-20; repo says "2.2-dev". Godot 4.3+. All three renderers. | Learn: node split, manual tick mode, realistic sun and moon maths. Avoid: wall clock, `TIME`, forced ACES. Look was rejected. |
| [Godot Skydome](https://github.com/GamesNotDeveloped/godot-skydome) | Sky, sun, moon, stars, 2D clouds, rainbow, sun shafts, light and fog control, overcast and lightning inputs. | GDScript. Autoload `SkydomeServer` with RID-style calls. `Skydome` node. `SkydomeClouds` resource. Three `.gdshaderinc` files. Sun shafts as a `CompositorEffect` in GLSL. GUT tests. | MPL-2.0 | On the Asset Store. 29 commits. Godot version not re-checked (earlier survey: 4.6+). | **Most instructive.** See 2.2. Reuse is possible but MPL means changes to its files must be published. |
| [TCA Weather System](https://github.com/kS222138/TCA_Weather_System) | Claims rain, snow, fog, wind, wetness, seasons, forecast, quality presets. | GDScript nodes and resources. Editor plugin adds a menu item. Not an autoload. | MIT | 1.4.0. Godot 4.6+. 40 stars. | Learn: the list of signals and the resource model. Do not reuse code. See 2.2. |
| [GodotWeatherSystem](https://github.com/mlavik1/GodotWeatherSystem) (mlavik1) | Seasons, weighted random weather, day/night, clouds, rain, fog. | **C#.** One `WeatherController` node. Resources: Season, Weather, WeatherOccurrence, SkyColour, Precipitation. Volumetric fog. | MIT | 14 commits, 10 stars. Listed for 4.2. | Learn: clean data model. Rain strength is `amount_ratio` on a particle scene. |
| [Weather FX Free](https://store.godotengine.org/asset/heyheythere/weather-fx-free/) | 2D rain, snow, fog as screen shaders. Paid version adds lightning, cloud shadows, god rays and more. | GDScript, one shader per effect on one node. No textures, no particles. | CC BY 4.0 (credit needed) | 1.0.2, 2026-09-30. Godot 4.3 to 4.7. All renderers. | Learn: one-line API (`WeatherFX.add(self, "rain", {...})`), `fade_in()` and `stop()`, patterns fixed in the world while the effect follows the camera. 2D only. |
| [SimpleGrassTextured](https://github.com/IcterusGames/SimpleGrassTextured) | Grass plugin with wind and player interaction. | GDScript plugin. **Registers 10 global shader uniforms** (`sgt_wind_direction`, `sgt_wind_strength`, `sgt_wind_turbulence`, `sgt_wind_pattern`, `sgt_player_position` and more) and an autoload. | Not verified | Not verified | **Proof that a plugin can register global uniforms.** See 3.5. |
| [GodotGrass](https://github.com/2Retr0/GodotGrass) | Per-blade grass experiment. | `MultiMesh`, shader wind: a scrolling Perlin noise texture sampled at several scales, plus a fine warp for tip jitter. | MIT | 12 commits, 708 stars. | Learn: wind as a scrolling noise field with one strength value. |
| [Sunshine Clouds 2](https://store.godotengine.org/asset/bonkahe/sunshine-clouds/) | Volumetric clouds. Painted density and tint maps. Runtime "effectors" that add or remove clouds. Lights inside clouds. | Built on the Compositor. Resolution options with depth-aware upscaling. | MIT | 2.7, 2026-02-01. Store page updated 2026-06-09. Minimum 4.5. | Learn: weather map painted by hand, low-res render plus upscale. Too heavy for our Deck tier (not measured). |
| [Clouds for Little Planets](https://store.godotengine.org/asset/binarysemaphore/clouds-for-little-planets/) | Atmosphere and volumetric clouds for round and flat worlds. | Compositor. Quality and planet profiles are Resources, swapped at runtime. | MIT | 1.1, 2026-08-31. Godot 4.6 to 4.7. | Learn: quality profiles as resources. |
| [Simple Sky](https://store.godotengine.org/asset/shindev/simple-sky-volumetric-clouds/) (shindev) | Physical sky with volumetric clouds in one sky shader. | Sky shader. | MIT | 1.1.0, 2026-09-09. Minimum 4.7.2. | Author reports about 40 fps on a laptop MX450. That is a warning for the Deck. |
| [Mahamaya Sky Shader](https://github.com/MahamayaGames-5/Mahamaya-Sky-Shader) | Day/night sky, ray-marched clouds, moon phases, stars. | One sky shader. Time comes from a `normalised_time` uniform, not `TIME`. Clouds use the half-res pass. | CC BY 4.0 | 1 commit, 3 stars. | Learn: sky driven only by uniforms. |
| [Sky Shaders 3D Demo](https://store.godotengine.org/asset/godot-foundation/sky-shaders-3d-demo/) (Godot Foundation) | Official demo: physical sky plus volumetric clouds. Day/night by `AnimationPlayer`. | Sky shader converted from `PhysicalSkyMaterial`. | MIT | 2026-07-08. Godot 4.7. | The page itself warns that the cost stays "significant" when the sky updates each frame. |
| [Blanket](https://store.godotengine.org/asset/1hue/blanket/) | Snow layer as real geometry on up-facing faces. Depth can be animated at runtime. | Compute shaders build an extra mesh surface once at start. | MIT | 1.0.0, 2026-09-18. **Needs Godot 4.8.** Forward+ or Mobile. | Learn: snow as geometry. Not usable on 4.7. |
| [Rain puddles with ripples and reflections](https://godotshaders.com/shader/rain-puddles-with-ripples-and-reflection/) | Puddles on all flat surfaces as a post effect. | Spatial shader on a full-screen triangle. Rebuilds world position and normal from depth. Mask is world noise times "faces up". Ripples from a hashed grid and `TIME`. Reflections by a screen-space ray march. | CC0 | 2025-06-11. | Learn: the puddle mask and the hashed-grid ripples. The ray march is too costly for our low tiers. |
| [Rain Puddles V3](https://godotshaders.com/shader/rain-puddles-v1/) | Puddles inside a surface material. | Spatial shader. Mask from noise, a height map and normal Y above 0.95. Ripples from one data texture (R ring, GB normal, A time offset), four layers. Sets roughness 0, darkens albedo, screen-space reflections. Wind ripples from a scrolled normal map. | MIT | 2026-08-08, updated 2026-11-06. | Learn: ripple data texture with a per-texel time offset. Replace `TIME`. |
| [Raindrops on glass](https://godotshaders.com/shader/raindrops-on-glass/) | Drops running down the screen. | `canvas_item` shader. Two hashed grids, trails, refraction of the screen texture. Uses `TIME`. | CC0 | 2026-01-23. | Learn: lens drops need only a hash grid and one screen read. |
| [Compositor Lens Effects](https://github.com/ARez2/compositor-effect-lens-effects) | Lens flares and god rays. | `CompositorEffect` resource plus one GLSL file. Reuses a small base class from another project. | MIT | Godot 4.4+. 51 stars. | Learn: the shape of a small compositor addon. |
| [Wind VFX](https://store.godotengine.org/asset/vefects/wind-vfx/) (Vefects) | 15 wind effects: leaves, petals, dust, flow streaks, plus wind sound loops. | Particles, shaders, meshes. | Custom free EULA. No redistribution. | 1.0.4, 2026-11-24. Godot 4.7+. | Look reference for stylized wind. Cannot be shipped inside a plugin. |
| Storm & Wind 3D (itch.io, paid) | 54 lightning and storm effects. | Not verified. | Not verified | Not verified | Only seen in a search result. |
| [3D Particles Demo](https://godotengine.org/asset-library/asset/2745) (official) | Shows particle collision and sub-emitters. | Scenes. | MIT | Not verified | The safe reference for splash-on-collision. |
| Terrain3D | No weather coupling found. It has a painted "wetness" that is a roughness modifier ([issue 303](https://www.github.com/TokisanGames/Terrain3D/issues/303)). | n/a | MIT | n/a | We have no terrain plugin, so this does not matter much. |
| Snow trail write-ups ([2025-05-20 post](https://goeshard.pages.dev/2025/05/20/snow-deformation), [car tracks shader](https://godotshaders.com/?p=5740)) | Tracks in snow or sand. | A top-down orthographic camera renders particles into a texture. The ground shader reads it. | Mixed | 2025 and older | Learn: the mask technique. `DrawableTexture2D` (4.7) may replace the camera. See 3.9. |
| Foliage shaders on godotshaders ([Synty drop-in](https://godotshaders.com/shader/synty-core-drop-in-foliage-shader/), [TreeIt](https://godotshaders.com/shader/treeit-tree-shader/)) | Tree and plant sway. | They ask the user to create global uniforms such as `WindDirection`, `WindIntensity`, `GaleStrength` in the project settings. | Mixed | Mixed | This is the common pattern. Our plugin would own these names. |

Not found, after several searches: a 3D rain addon with collision or cover handling, a unified wind addon for foliage, cloth and particles, a 3D lightning system with a schedule, a snow build-up addon for 4.7, any weather addon written for deterministic replay.

### 2.2 Notes on the most instructive ones

**Sky3D: how the split works** (source: [Sky3D.gd](https://github.com/TokisanGames/Sky3D/blob/main/addons/sky_3d/src/Sky3D.gd), [TimeOfDay.gd](https://github.com/TokisanGames/Sky3D/blob/main/addons/sky_3d/src/TimeOfDay.gd), [SkyDome.gd](https://github.com/TokisanGames/Sky3D/blob/main/addons/sky_3d/src/SkyDome.gd), [SkyMaterial.gdshader](https://github.com/TokisanGames/Sky3D/blob/main/addons/sky_3d/shaders/SkyMaterial.gdshader))

- `Sky3D` is the facade. It extends `WorldEnvironment`. Most of its exported properties are aliases that forward to the child that owns the value.
- `TimeOfDay` owns the clock and the sun and moon maths. It has a simple mode (15 degrees per hour) and a realistic mode from orbital elements with latitude and longitude. It emits `time_changed`, `hour_changed`, `day_changed` and so on.
- `TimeOfDay` advances on a `Timer` (every 0.016 to 10 s) and measures real elapsed time with `Time.get_ticks_msec()`. It can also follow the system clock. Time can be set and paused.
- `SkyDome` owns the looks. It pushes values with `set_shader_parameter` inside setters. It rotates and colours the two lights. It creates the fog quad.
- Clouds live in the sky shader. Cumulus is ray-marched (default 10 steps). Cloud motion comes from position uniforms that the script advances. `SkyDome` can run in `_process`, in `_physics_process`, or in **Manual** mode where the host calls `process_tick(delta)`.
- The shader reads `TIME` once, for star twinkle. It uses `LIGHT0` and `LIGHT1` for sun and moon. It has no half-res pass and no cubemap-pass branch.
- `Sky3D` sets the tonemapper to ACES once when it creates an environment.
- No global shader uniforms anywhere.
- What we learn: the facade plus owner nodes is easy to use in the inspector. The manual tick mode is the hook a replay needs. The rest of the clock design does not fit us.

**Godot Skydome: the design closest to our needs** (source: [README](https://github.com/GamesNotDeveloped/godot-skydome/blob/main/README.md), [SkydomeSky.gd](https://github.com/GamesNotDeveloped/godot-skydome/blob/main/addons/gnd_skydome/SkydomeSky.gd))

- An autoload `SkydomeServer` owns skies by RID, like `RenderingServer` owns lights. Calls: `skydome_bind()`, `skydome_set_param(rid, name, value)`, `skydome_update_light(rid)`.
- The `Skydome` node only stores inspector values and applies them. Runtime values set through the server are not saved with the scene. A signal `param_changed` tells outside code to apply its values again.
- **Light update modes:** `CONTINUOUS`, `STEPPED` (rounded to `light_update_step_seconds`) and `MANUAL`. The stated reason: a turning light moves shadow texels, so shadows shimmer. Sky and light colour still update on every time change.
- **Weather inputs, not weather logic:** `weather_overcast` (0 to 1), `lightning_flash` (0 to 1), `rainbow_intensity`. The game or a weather system sets them. Overcast greys the sky, dims the light, cools the ambient light and tints the fog. The flash adds light, ambient and sky energy.
- Sky uniforms are pushed on change, with small thresholds (about 0.0001) to skip tiny changes.
- No `Time` singleton, no `randf`. Time arrives through `process(delta)`.
- Custom clouds: a `SkydomeClouds` resource returns shader code for a `clouds()` function. A define switches clouds to the half-res pass. The resource can also supply compositor effects, for example cloud shadows.
- If the compositor resource came from a file, it is duplicated before editing, so the file stays clean.
- One custom project setting: `gnd_skydome/sky/show_below_horizon`.
- It ships GUT tests that run headless.
- What we learn: a server with named parameters is a good match for replays and for editor preview. Weather as plain inputs keeps the sky reusable.

**TCA Weather System: do not copy** (source: [scripts folder](https://github.com/kS222138/TCA_Weather_System/tree/main/addons/TCA_Weather_System/scripts))

- The scripts folder holds two sets of files with two naming styles, for example `WeatherTransition.gd` and `weather_transition.gd`.
- `WeatherController.gd` uses the same resource model as mlavik1's C# project (Season, Weather, WeatherOccurrence, Precipitation). It picks weather with `randf()` and `randi()`. It frees and re-creates the particle node on each weather change. It sets `amount_ratio`, and moves the particles to the camera every frame.
- `wind_controller.gd` uses `randomize()`, a sine of `Time.get_ticks_msec()` as "turbulence", and a per-frame `lerp` that depends on frame rate. It publishes wind by a signal every frame and by calling `set_wind()` on listed nodes. No global uniforms.
- `WetnessController.gd` only computes a number (wet faster with rain, dry at a fixed speed). It applies nothing.
- `rain_particles.gd` creates no particles. It looks like an unfinished port.
- What we learn: its signal list (`weather_type_changed`, `rain_intensity_changed`, `wind_gust_triggered`) is a fair public API. Its README promises more than the code we read delivers.

## 3. Engine building blocks

### 3.1 Sky shaders and the `Sky` resource

- A sky shader has one function, `sky()`. It runs for the visible background, for the radiance map (ambient light and reflections) and for optional low-res passes. ([sky shader docs](https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/sky_shader.html))
- Render modes `use_half_res_pass` and `use_quarter_res_pass` let costly parts (clouds) render small. The full-res pass reads them back through `HALF_RES_COLOR` and `QUARTER_RES_COLOR`.
- `AT_CUBEMAP_PASS` tells the shader it is drawing the radiance map. A shader can do less work there.
- Up to four directional lights are visible as `LIGHT0` to `LIGHT3`.
- **What re-renders the radiance map** (docs, and `sky.cpp` at 4.7-stable): the shader uses `TIME`; the shader uses `POSITION` and the camera moved; a material uniform changed; the shader uses lights (or fog sun scatter is on) and a directional light's direction, energy, colour, size or enabled flag changed.
- **A global uniform does not.** `material_storage.cpp` only marks a buffer region dirty when a non-texture global is set. It queues no materials. `sky.cpp` has no check for globals. So a cloud scroll driven by a global time value moves the visible sky without re-rendering the radiance map. Read from source, not run.
- `Sky.process_mode` ([Sky docs](https://docs.godotengine.org/en/4.7/classes/class_sky.html)): `QUALITY` (slow, not for changing skies), `INCREMENTAL` (same quality, spread over `sky_reflections/roughness_layers` frames, default 8), `REALTIME` (fast filter, needs radiance size 256), `AUTOMATIC` (picks by what the shader uses).
- Since 4.6 the radiance map is an octahedral map. One draw fills it instead of six cube faces. ([4.6 release page](https://godotengine.org/releases/4.6/), and `sky.cpp` uses "octmap".)
- The visible sky is drawn for every sky pixel every frame, whatever the process mode.
- `RenderingServer.sky_bake_panorama` exists (API dump). Not tested.
- **Use for weather:** one sky `ShaderMaterial` with cloud cover, overcast and flash as inputs. Clouds in the half-res pass. Cloud scroll from a global time uniform. Radiance refresh on a budget (stepped sun, `INCREMENTAL`).
- **Limits:** every material-uniform change costs a radiance refresh. A sun that moves each frame dirties the radiance each frame. Ray-marched clouds are the main cost risk. In a dense city little sky is visible, so cheap 2D clouds are a fair start. No cost figure for the Deck was found.

### 3.2 `ProceduralSkyMaterial` and `PhysicalSkyMaterial`

- `ProceduralSkyMaterial`: gradient colours for sky and ground, sun disc settings, and a `sky_cover` texture with a tint (API dump). Up to four suns. ([environment docs](https://docs.godotengine.org/en/4.7/tutorials/3d/environment_and_post_processing.html))
- `PhysicalSkyMaterial`: Rayleigh and Mie values, turbidity, one sun, a `night_sky` texture. Slightly more costly.
- Both are sky shaders inside. Changing their properties is a material-uniform change, so the radiance rule of 3.1 applies.
- **Use for weather:** a fallback sky with no custom shader. Overcast by blending colours and the cover tint.
- **Limits:** no moving clouds (the cover texture is static), no stars or moon logic, no half-res pass, no hook for our global uniforms.

### 3.3 `Environment` fog (depth and height)

- Properties (API dump): `fog_mode` (exponential or depth), `fog_density`, `fog_light_color`, `fog_light_energy`, `fog_sun_scatter`, `fog_aerial_perspective`, `fog_sky_affect`, `fog_height`, `fog_height_density`, and for depth mode `fog_depth_curve`, `fog_depth_begin`, `fog_depth_end`.
- Depth fog depends on distance. Height fog depends on world height. Sun scatter tints fog towards the sun. Aerial perspective tints fog with the sky colour. ([environment docs](https://docs.godotengine.org/en/4.7/tutorials/3d/environment_and_post_processing.html))
- It is computed per pixel in each material. No extra pass. Materials can opt out with `fog_disabled`, and can write their own `FOG` value. ([spatial shader docs](https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/spatial_shader.html))
- Dense fog can show colour banding. A debanding setting exists.
- **Use for weather:** the fog for all quality tiers. Mist, rain haze, distance fade and the overcast tint all come from here.
- **Limits:** no light shafts, no local volumes, no shadows in the fog. With sun scatter above zero, a sun change also dirties the sky radiance (`sky.cpp`). Which renderers support depth mode was not checked.

### 3.4 Volumetric fog and `FogVolume`

- Forward+ only. ([volumetric fog docs](https://docs.godotengine.org/en/4.7/tutorials/3d/volumetric_fog.html))
- It fills a froxel grid. Defaults: `volume_size` 64, `volume_depth` 64, filter on (ProjectSettings docs).
- Finite range (`volumetric_fog_length`). The docs say to pair it with depth fog for far distances.
- Temporal reprojection smooths it at low cost. Moving volumes and lights then leave trails.
- `FogVolume` shapes: ellipsoid, cone, cylinder, box, world. Density can be negative to carve fog out. `FogMaterial` takes a 3D density texture. Custom fog shaders are allowed, and fog shaders can read global uniforms. ([shading language docs](https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/shading_language.html))
- Each light has a `light_volumetric_fog_energy`. The docs advise setting it to 0 on short-lived lights because of ghosting.
- **Use for weather:** an extra layer on High and Ultra: ground mist in alleys, steam, light shafts in rain.
- **Limits:** off on Deck, Low and Medium by our presets, so nothing may depend on it. A lightning flash would ghost through reprojection. Thin volumes flicker.

### 3.5 Global uniforms, per-instance uniforms, shader includes

- A shader declares `global uniform float name;`. It works in spatial, canvas, particles, sky and fog shaders. ([shading language docs](https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/shading_language.html))
- The global must exist in the project when the shader is saved, or the shader does not compile. Defaults written in shader code are ignored.
- Setting a value with `RenderingServer.global_shader_parameter_set` is cheap. The docs say it can be done as often as needed. Reading a value back is slow.
- Adding and removing globals at runtime is possible but costs more. Source: an add sets a flag that updates all materials that use the buffer.
- Texture globals cost more to change. Setting one queues every material that uses it for an update (`material_storage.cpp`).
- Buffer size setting: `rendering/limits/global_shader_variables/buffer_size`, default 65536.
- `global_shader_parameter_set_override` and a `ShaderGlobalsOverride` node exist (API dump). Not explored.
- **How a plugin registers globals** (verified in [SimpleGrassTextured's plugin.gd](https://github.com/IcterusGames/SimpleGrassTextured/blob/main/addons/simplegrasstextured/plugin.gd)): write `shader_globals/<name>` in `ProjectSettings` as a dictionary with `type` and `value`, and also call `RenderingServer.global_shader_parameter_add` so the running editor knows it. The engine loads all `shader_globals/` entries at start (`global_shader_parameters_load_settings`). On disable, that plugin sets the settings to `null`.
- **Per-instance uniforms:** `instance uniform`, set with `set_instance_shader_parameter`. Numbers and vectors only, no textures. About 16 per shader. Spatial and canvas shaders only.
- **Shader includes:** `.gdshaderinc` files and `#include`. Sky3D and Skydome both use them. The `ShaderInclude` class exists (API dump).
- **Use for weather:** one fixed set of globals (time, wind, rain, wetness, snow, flash, a cover map). One include that game materials call to get wetness, snow and wind. Per-instance uniforms for "this object is under a roof" or "how much this prop reacts to wind".
- **Limits:** the global names become public API, and so does the include path (`res://addons/<name>/...`). If the plugin is off, every shader that uses the globals fails to compile. `StandardMaterial3D` cannot use any of this. One float holds seconds well for hours, not for days; long clocks should be wrapped or split by the plugin.

### 3.6 Affecting `StandardMaterial3D` without converting it

There is no hook that injects code into `StandardMaterial3D` or `ORMMaterial3D`. The options:

| Option | How | Cost and limits |
|---|---|---|
| Decals | A `Decal` with `albedo_mix` 0 changes only normal and ORM (roughness, metallic). The [decal docs](https://docs.godotengine.org/en/4.7/tutorials/3d/using_decals.html) name puddles as a use. Fade with `modulate` or the fade properties. | Forward+ and Mobile. Cost follows screen coverage. Counts against the 512 clustered-element limit. No custom shader, no ripples. Fixed place, set by a level artist. 4.8 adds animated decals. |
| `material_overlay` or `next_pass` | A second material drawn on top of the first (API dump; [GeometryInstance3D docs](https://docs.godotengine.org/en/4.7/classes/class_geometryinstance3d.html)). It can be our shader with globals. | Every such mesh is drawn twice. The second draw is usually transparent, so it cannot read or change the base roughness. Good for a snow cap or a gloss layer, weak for true wetness. |
| Script edits materials | The plugin keeps a list of materials and changes `roughness` and albedo when wetness changes. | Works on `StandardMaterial3D`. The same value everywhere: no puddle mask, no dry spots under roofs. CPU work on each change, so only for slow changes. Edits shared resources. |
| Full-screen pass | A quad shader or a `CompositorEffect` darkens flat ground and adds fake reflections from depth. | Forward+ has no G-buffer. A post pass cannot change how a surface was lit. Transparent objects are missing from depth and normal buffers. |
| Convert to `ShaderMaterial` | The editor can convert a `StandardMaterial3D` to shader code. Our include is then added. | Best result. Costs material work in the game. A batch tool is possible but not verified. |
| Environment only | Change ambient, reflected light, fog, sun. | Global mood only. No surface detail. |

- **Use for weather:** conversion plus include for the big surfaces (road, pavement, walls). Decals for hand-placed puddles. Script edits as the fallback for everything else.
- **Limits:** no single method covers all materials. The plugin needs at least two.

### 3.7 `Compositor` and `CompositorEffect`

- A `Compositor` resource holds `CompositorEffect`s. It sits on a `WorldEnvironment` or a `Camera3D` (API dump). Forward+ and Mobile only. ([compositor docs](https://docs.godotengine.org/en/4.7/tutorials/rendering/compositor.html))
- Callback points: before opaque, after opaque, after sky, before transparent, after transparent. ([class docs](https://docs.godotengine.org/en/4.7/classes/class_compositoreffect.html))
- The callback runs on the render thread. It uses `RenderingDevice` directly, normally with GLSL compute shaders. Shared data needs a lock.
- Buffers: colour, depth and motion vectors through `RenderSceneBuffersRD` (API dump). `needs_normal_roughness` and `needs_separate_specular` are Forward+ only. The normal-roughness buffer needs a decode step.
- Effects work at the internal 3D resolution, before upscaling.
- The class is still marked experimental. Its properties and methods did not change from 4.4 to 4.7 (API dump diff).
- The main stencil buffer cannot be copied into a compositor effect. ([spatial shader docs](https://docs.godotengine.org/en/4.7/tutorials/shaders/shader_reference/spatial_shader.html))
- What changed nearby: 4.5 added stencil in materials. 4.6 rewrote SSR, added half-size SSR and moved glow before tonemapping. 4.7 gave each render pass its own environment buffer and added ray tracing calls to `RenderingDevice` (API dump; [4.6](https://godotengine.org/releases/4.6/) and [4.7](https://godotengine.org/releases/4.7/) pages).
- **Use for weather:** drops on the lens, a heat or rain distortion, sun shafts (Skydome does this), cloud shadows on the ground.
- **Limits:** GLSL, not Godot shader language, so no includes shared with materials and no global uniforms (values go in by push constant or buffer). Not on Compatibility. A full-screen pass on the Deck costs fill rate at 1280x800; not measured. A simpler path for lens drops is a `canvas_item` shader over the 3D view.

### 3.8 `GPUParticles3D`

Sources: [class docs](https://docs.godotengine.org/en/4.7/classes/class_gpuparticles3d.html), [collision docs](https://docs.godotengine.org/en/4.7/tutorials/3d/particles/collision.html), [height field docs](https://docs.godotengine.org/en/4.7/classes/class_gpuparticlescollisionheightfield3d.html), [turbulence](https://docs.godotengine.org/en/4.7/tutorials/3d/particles/turbulence.html), [attractors](https://docs.godotengine.org/en/4.7/tutorials/3d/particles/attractors.html), API dump.

- **Amount:** changing `amount` restarts the system. `amount_ratio` does not restart, but the docs state that lowering it gives no performance benefit.
- **Rate:** `fixed_fps` (default 30) with `interpolate` on. Collision is checked at that rate.
- **Seeding and seeking:** `use_fixed_seed` and `seed` since 4.4. `restart(keep_seed)`. `request_particles_process(process_time)` since 4.4; 4.7 added a second argument for time with emission off. The docs describe seeking: set `speed_scale` to 0 and request the time. `preprocess` is described as very costly at high values.
- **Space:** with `local_coords` off, particles stay in the world while the emitter follows the camera. The `visibility_aabb` must cover the particles and must overlap any collider.
- **Collision:** box, sphere, SDF (baked in the editor, static, Forward+ and Mobile) and height field.
- **Height field:** a top-down height map built at runtime from meshes on chosen layers. Resolution 256 to 8192. It updates when the node moves, or always. With `follow_camera_enabled` it updates whenever the camera moves. It cannot show overhangs: only the top surface counts. `RenderingServer.particles_collision_height_field_update` forces one update.
- **Collision modes** on the process material: rigid bounce, or hide on contact.
- **Sub-emitters:** another particle system fires at collision, at end, at start or at a constant rate. This is the standard splash.
- **`emit_particle()`** from script works on Forward+ and Mobile only.
- **Turbulence:** 3D noise on the GPU. The docs call the cost high and advise against it on mobile and web.
- **Attractors:** box, sphere and vector field. The vector field takes a 3D texture of directions.
- **Custom process shaders** are particles shaders, and particles shaders can read global uniforms.
- **Trails:** by mesh skinning with ribbon or tube meshes. 4.8 adds a separate `Trail3D` node. ([4.8 beta 1](https://godotengine.org/article/dev-snapshot-godot-4-8-beta-1/))
- Motion vectors for particles work only with draw order "index".
- **Use for weather:** rain and snow near the camera on the higher tiers, splashes by sub-emitter, leaves and litter in the wind.
- **Limits:**
  - Rain strength cannot be scaled down for free. The quality tier sets `amount`. Strength within a tier is `amount_ratio`.
  - With camera follow, the height map is re-rendered while we skate. That is an extra depth render of the city each frame. A fixed height field per block avoids it. Not measured.
  - A roof hides the ground below from the height map. Rain that spawns below roof height is "inside" the collider. Whether hide-on-contact then removes it cleanly was not tested.
  - Seeking a rain system for a replay means simulating up to one lifetime again. Same seed gives the same result on one machine by design; nothing found about results across GPU vendors.
  - Rain is transparent overdraw. See 3.16.
- **The alternative with no state:** rain as a mesh or `MultiMesh` of streak quads. The vertex shader computes each drop's place from a hash and the weather time, wrapped in a box around the camera. No simulation, exact seeking, all renderers. No engine collision; cover must come from our own height map (see section 5).

### 3.9 Decals, overlays, stencil, `DrawableTexture2D`

- **Decals:** see 3.6. The texture slots refuse `ViewportTexture` and `Texture2DRD` (type hints in the API dump). Whether a `DrawableTexture2D` works in a decal was not verified.
- **Overlays:** see 3.6.
- **Stencil (4.5+):** `BaseMaterial3D` has stencil modes outline, x-ray and custom, with read, write and compare flags (API dump). Shaders have `stencil_mode`. The docs mark it experimental. Stencil can only be read in the transparent pass.
- **`DrawableTexture2D` (new in 4.7):** a texture you draw into with `blit_rect` and `blit_rect_multi`. A blit runs a `texture_blit` shader (a new shader type; `BlitMaterial` is the default). Formats: RGBA8, RGBA8 sRGB, half float, float. Mipmaps on request. `setup` and the blit calls are marked experimental. ([class docs](https://docs.godotengine.org/en/4.7/classes/class_drawabletexture2d.html))
- **Use for weather:** decals for placed puddles and wet patches. A drawable texture as a moving mask around the camera: wheel tracks on wet ground or in snow, splash rings where something lands. Stencil to mark surfaces that an effect must skip.
- **Limits:** the drawable texture API may change. Which renderers support it is not stated. A mask that stores history (tracks) is state, so replays must rebuild it or accept a difference.

### 3.10 Wind

- **There is no global wind in the engine.**
- `Area3D` has `wind_force_magnitude`, `wind_attenuation_factor` and `wind_source_path`. The docs say they affect only `SoftBody3D`. ([Area3D docs](https://docs.godotengine.org/en/4.7/classes/class_area3d.html))
- Foliage: everyone moves vertices in the shader and feeds wind through global uniforms (SimpleGrassTextured, the godotshaders foliage shaders, the [Godot 4.0 article on global uniforms](https://godotengine.org/article/godot-40-gets-global-and-instance-shader-uniforms)).
- Particles: direction and gravity on the process material, a vector-field attractor, or a custom process shader that reads wind globals.
- Cloth: `SoftBody3D` with an `Area3D` wind, or a fake in the vertex shader.
- **Use for weather:** wind as one function of place and time: a base vector plus gusts from a scrolling noise texture. The same function in the shader include and in script, so sound and gameplay can ask for the wind at a point.
- **Limits:** shader wind is visual only. Anything physical (soft bodies, our Box3D sim) would need the value on the CPU and is outside this plugin. The script copy and the shader copy of the function must match by test.

### 3.11 Lightning

- No built-in effect. The parts: light energy, ambient energy, sky brightness, fog colour, a bolt mesh, sound.
- Skydome's model is one number, `lightning_flash`, that raises light, ambient and sky energy and tints fog.
- Cost traps: a changed light energy dirties the sky radiance if the sky uses lights (`sky.cpp`). A new shadowed `OmniLight3D` costs a shadow render. Volumetric fog ghosts with fast lights. Reflection probes in "once" mode do not see the flash.
- A cheap flash: a global uniform that the sky shader and the include read, plus `ambient_light_energy` or `background_energy_multiplier` on the environment. No new light. Whether a change to environment energy alone re-renders anything costly was not checked.
- **Use for weather:** a strike schedule computed from seed and time, so a replay shows the same strikes. Flash curve as a function of time since strike. Thunder delayed by distance.
- **Limits:** a flash that does not come from a real light casts no new shadows. A second unshadowed `DirectionalLight3D` gives direction, at the price of a sky refresh.

### 3.12 Audio

- `AudioStreamSynchronized`: up to 32 streams that start together. Volume per stream on the resource. ([class docs](https://docs.godotengine.org/en/4.7/classes/class_audiostreamsynchronized.html)) Whether volumes can change smoothly while playing is not verified.
- `AudioStreamInteractive`: clips plus a transition table (when to switch, where to enter, fade type). Switch with `switch_to_clip` on the playback object (API dump). It is designed for music with beats. ([class docs](https://docs.godotengine.org/en/4.7/classes/class_audiostreaminteractive.html))
- `AudioStreamPlaylist`: up to 64 streams, shuffle, loop, fade time (API dump).
- Buses with effects (reverb, filters). `Area3D` can override the bus of sounds inside it and send them to a reverb bus. ([Area3D docs](https://docs.godotengine.org/en/4.7/classes/class_area3d.html))
- No built-in sound occlusion.
- **Use for weather:** rain as layered loops (light, medium, heavy, on metal, on cloth) with volumes from rain strength. Wind loops from wind speed. Thunder from the strike schedule. An `Area3D` under bridges and awnings that routes rain to a muffled bus.
- **Limits:** the simplest sure thing is several `AudioStreamPlayer`s on one "Weather" bus with volume fades. The newer stream types are optional. Shuffle in a playlist is random and not seeded (not verified).

### 3.13 Reflections

- `ReflectionProbe`: update "once" (re-rendered when moved) or "always" (every frame, costly). Up to 4 blend at a point. Atlas defaults: 64 probes at 256 px. They count against the 512 clustered elements. ([reflection probe docs](https://docs.godotengine.org/en/4.7/tutorials/3d/global_illumination/reflection_probes.html), ProjectSettings docs)
- SSR: Forward+ only, opaque objects only, half size by default since 4.6.
- **No planar reflection exists.** No such class is in the 4.7 API dump.
- Sky reflections come from the radiance map of 3.1.
- **Use for weather:** a puddle is a patch with roughness near 0. It then reflects the block's probe and the sky. This works on every tier at no extra pass. SSR adds contact detail on High and Ultra for free.
- **Limits:** probe reflections are coarse and do not show moving things. When weather changes the light, probes go stale; the game's time-sliced probe update must be told. Screen-space reflections written inside a material (as the godotshaders puddles do) need the screen texture and a ray march, which is too costly for the low tiers.

### 3.14 Editor integration and distribution

- A plugin is a folder `addons/<name>/` with `plugin.cfg` (name, description, author, version, script) and a `@tool` script that extends `EditorPlugin`. ([making plugins docs](https://docs.godotengine.org/en/4.7/tutorials/plugins/editor/making_plugins.html))
- `_enable_plugin` and `_disable_plugin` are the place for `add_autoload_singleton` and `remove_autoload_singleton`.
- Nodes and resources register themselves with `class_name`. Presets are plain `Resource` scripts, editable in the inspector.
- Also available (API dump): `add_inspector_plugin`, `add_node_3d_gizmo_plugin`, `add_tool_menu_item`, `add_dock` with `EditorDock` (new in 4.6; 4.8 moves more of the editor to it).
- Custom project settings: `ProjectSettings.set_setting`, `set_initial_value`, `add_property_info`, `set_as_basic` (API dump).
- Global uniforms: see 3.5.
- Editor preview: `@tool` nodes run in the editor. Skydome and Sky3D both preview time there. Care is needed that preview values are not saved into scenes or resources (Skydome duplicates a compositor loaded from a file for this reason).
- **GDScript and shaders only:** no binaries, works on every platform and on web, easy to copy with rsync. Slower for heavy per-frame CPU work, which a weather plugin has little of.
- **GDExtension:** one binary per platform and architecture, listed in a `.gdextension` file with a minimum Godot version. The store requires every listed library to be present. Web export with extensions needs export templates built with extension support (forum and gist sources, not the official docs). Extensions built for an older 4.x usually load in a newer one, not the reverse (4.4 docs, found by search).
- **Publishing:** in 4.7 the Asset Store replaced the Asset Library in the editor. Rules ([submission docs](https://docs.godotengine.org/en/4.7/community/asset_store/submitting_to_asset_store.html)): source link (GitHub advised), no needed submodules, a LICENSE file that matches the listing, files under `addons/<name>/`, each version with a minimum and optional maximum Godot version, a 1 GB limit, mandatory disclosure of AI use, review before listing. Paid assets cannot be uploaded yet.
- Versioning: the docs suggest semantic versioning in `plugin.cfg`.
- **Use for weather:** an autoload for the state, `Resource` presets, a small dock to scrub time and weather in the editor, an inspector that previews a preset.
- **Limits:** an autoload added by a plugin exists only while the plugin is enabled. The global uniform names, the autoload name and the include path cannot change later without breaking games.

### 3.15 Determinism helpers

- `RandomNumberGenerator` has `seed` and `state` (API dump). Saving and restoring `state` resumes a sequence.
- A sequence is hard to seek. A hash of (seed, integer time step) gives the same value for any time directly. All the instructive shaders already use hash grids.
- `FastNoiseLite` has a seed. Its docs promise nothing about equal results across platforms. ([class docs](https://docs.godotengine.org/en/4.7/classes/class_fastnoiselite.html)) Noise baked into texture files that ship with the addon removes the question.
- `TIME` in shaders is engine time. It wraps after 3600 s by default (`rendering/limits/time/time_rollover_secs`), follows `time_scale` and ignores pause. The docs themselves point to a global uniform for a custom clock.
- GPU maths can differ a little between vendors. For visuals that is fine. The values that feed the shaders can be exact.
- Our own rule bans `randf`, `sin(`, `cos(` and friends under `game/sim/`. A weather plugin is presentation. If weather state ever feeds the sim, the timeline must come from the sim side.
- **Use for weather:** the plugin takes time and seed from outside and never reads a clock. Visual state is a pure function of (time, seed, timeline).
- **Limits:** things with memory break this: wetness that builds up, puddles that fill, tracks, snow depth, GPU particles. Each needs a closed formula over the timeline, or a rebuild step on seek.

### 3.16 Performance and renderers

- No Deck measurement of any weather effect was found. All cost notes below are from docs or are reasoning.
- **Overdraw:** transparent objects are sorted by node position and drawn after opaque ones. There is no order-independent transparency. ([rendering limits docs](https://docs.godotengine.org/en/4.7/tutorials/3d/3d_rendering_limitations.html))
- **No half-res transparency pass exists.** An old proposal asks for low-res particles ([godot-proposals 917](https://github.com/godotengine/godot-proposals/issues/917)); its state was not checked. Only the sky has half and quarter-res passes.
- Whole-view scaling exists (`scaling_3d`: bilinear, FSR, FSR2, and nearest since 4.7).
- AgX is described as the slowest tonemapper. Its white and contrast values are settable since 4.6.
- Screen-reading materials (`hint_screen_texture`, `hint_depth_texture`) are drawn in the transparent pass. The screen is copied once after the opaque pass. `hint_normal_roughness_texture` is Forward+ only. ([screen-reading docs](https://docs.godotengine.org/en/4.7/tutorials/shaders/screen-reading_shaders.html))
- Renderer support, for a reusable plugin:

| Feature | Forward+ | Mobile | Compatibility |
|---|---|---|---|
| Sky shaders, depth and height fog, global uniforms | yes | yes | yes (sky `SCREEN_UV` fixed in 4.8) |
| Volumetric fog, SSR, SDFGI, normal-roughness texture | yes | no | no |
| Decals | yes | yes, 8 per mesh | no (4.8 adds them) |
| Compositor | yes | yes | no |
| GPU particle SDF collision, `emit_particle` | yes | yes | no |
| Reflection probes per mesh | cluster limit 512 | 8 | 2 |

- **Use for weather:** each effect gets a cheap form (depth fog, mesh rain, probe puddles, hash ripples) and an optional rich form (volumetric fog, particle rain with collision, SSR).
- **Limits:** rain streaks close to the camera at 60 fps on the Deck are a fill-rate question that only a test on the device can answer.

### 3.17 What changed from 4.5 to 4.8, for weather

| Version | Change | Source |
|---|---|---|
| 4.4 | Particle fixed seed and `request_particles_process` | API dump |
| 4.5 | Stencil in materials. Depth fog settings on `RenderingServer`. SMAA. Bent normals. | API dump diff |
| 4.6 | SSR rewrite with half size. Octahedral radiance and probe maps. AgX white and contrast. Glow before tonemapping. `EditorDock`. | [4.6 page](https://godotengine.org/releases/4.6/), API dump diff |
| 4.7 | `DrawableTexture2D` and blit shaders. `AreaLight3D`. HDR output. Nearest scaling. 3D particle rotation and scale. Seek call gets a second argument. Asset Store in the editor. | [4.7 page](https://godotengine.org/releases/4.7/), API dump diff |
| 4.8 (beta 1 on 2026-10-15; beta 4 reported for 2026-11-18; no stable release found) | Fully animated decals. Decals in Compatibility. `Trail3D`. Screen-space contact shadows. Multi-bounce AO. Mip-level texture streaming. Non-volumetric fog in sky reflections. | [4.8 beta 1 post](https://godotengine.org/article/dev-snapshot-godot-4-8-beta-1/); beta 4 date from third-party news only |

## 4. Possible plugin architectures

No decision here. Three shapes, with honest trade-offs.

### Option A: one autoload, resource presets, global uniforms

- An autoload (for example `Weather`) holds the state: time, seed, current blend of presets, wind, wetness.
- It writes global uniforms and edits the `Environment`, the sun light and the sky material it was given.
- Presets and timelines are `Resource` files. Game shaders opt in through an include.
- Pure GDScript and shaders.

| Pros | Cons |
|---|---|
| One place to seek for a replay: set time and seed, everything follows. | An autoload is global. It conflicts with "no global the player" style rules if weather ever differs per viewport (split screen, 9:16 clip camera). |
| Works in every renderer and on web. No binaries. | The autoload exists only while the plugin is enabled, so games must guard against its absence. |
| Easy editor preview: the same autoload runs as a tool. | Global uniforms are per project, not per viewport. Two views cannot show two weathers. |
| Matches the proven pattern (SimpleGrassTextured, Skydome). | Uniform names and the include path become frozen API. |

### Option B: scene-tree nodes only

- A `WeatherRig` node in the level with children: sky driver, fog driver, rain emitter, wind source, audio. No autoload.
- Each node reads its values from the rig. Presets are still resources.

| Pros | Cons |
|---|---|
| Explicit and local. A level without weather has no weather code running. | Global uniforms are still global, so "local" is partly an illusion. |
| Familiar to Godot users (Sky3D works this way). Easy to inspect. | Other systems must find the rig (groups or paths). Replays need a known entry point anyway. |
| Different scenes can carry different setups. | More wiring per level. More ways to set it up wrong. |
| No plugin-enabled requirement for an autoload. | The plugin still has to register global uniforms in the project. |

### Option C: native core (GDExtension) with GDScript and shader modules

- A C++ core computes the timeline, wind field, strike schedule and wetness, and fills buffers or textures. GDScript nodes and shaders do the rest.

| Pros | Cons |
|---|---|
| Exact, fast, shared maths. The same core could serve a sim that needs weather values. | A binary per platform and architecture. Web export needs special templates. Store rules require all binaries. |
| Room for heavier work later: a wind texture each frame, many rain cover queries, compute-style baking. | The CPU work of weather is small. The cost is on the GPU, where C++ does not help. |
| The team already builds a GDExtension. | Slower iteration, harder for outside users to change, version coupling with Godot minor releases. |
| | A reusable plugin loses most of its audience if it needs native builds. |

### A mix that the findings suggest is possible

A plain GDScript object that holds state and has no node (a "weather state" you can create, seek and compare in tests), wrapped by an optional autoload (A) or a rig node (B). The game picks the wrapper. This is how Skydome separates `SkydomeSky` from its node and its server.

## 5. Idea candidates

| # | Idea | Built on | Why it might fit us | Risk or cost |
|---|---|---|---|---|
| 1 | The plugin never owns a clock. It takes `time` and `seed` from the game and has a manual tick. | Sky3D's Manual mode, Skydome's `process(delta)` | Replays seek by setting two values. | The editor preview needs its own small clock. |
| 2 | All visual state is a pure function of (time, seed, timeline). No hidden state. | Hash functions, resources | Any frame of a replay can be shown without playing up to it. | Wetness, snow depth and tracks need formulas instead of accumulation. |
| 3 | One fixed set of global uniforms: time, wind vector, gust, rain, wetness, snow, flash, cover map. | `shader_globals/`, `RenderingServer` | One cheap call per value per frame reaches every opted-in material. | Names are frozen API. Shaders break if the plugin is off. |
| 4 | A shader include with a few functions: wet surface, snow cover, wind sway, rain ripples. | `.gdshaderinc` | Game materials opt in with one line and one call. | Include path is frozen. Only `ShaderMaterial` can use it. |
| 5 | Rain as stateless streak quads: positions from a hash and the weather time, wrapped around the camera. | `MultiMesh` or one mesh, vertex shader | Exact seeking, no particle state, runs on every tier. | No engine collision. Overdraw close to the camera. Needs idea 6. |
| 6 | A baked top-down "open to the sky" height map per city block, sent as a global texture. | An orthographic depth render at build time | Hides rain under bridges and awnings and keeps covered ground dry. The city is static. | A bake step and one texture per block. Changing a texture global updates materials, so swap rarely. |
| 7 | Particle rain for High and Ultra: height-field collision, splashes by sub-emitter, fixed seed. | `GPUParticles3D`, height field, sub-emitters | Richer look where there is GPU time. | Seeking costs a re-simulation. Height map cost with camera follow. |
| 8 | A fixed height-field collider per block, updated once, instead of one that follows the camera. | `GPUParticlesCollisionHeightField3D`, update "when moved" | No per-frame height render while skating. | Resolution per metre drops over a large block. Not tested. |
| 9 | Rain strength by `amount_ratio`, particle budget by quality tier. | `amount`, `amount_ratio` | Smooth strength changes with no restart. | Light rain costs as much as heavy rain on the same tier. |
| 10 | Ground splashes and ripples without particles: hashed grid cells with a time phase, inside the wet-surface function. | Technique of the godotshaders puddles | Thousands of ripples for the price of a few shader lines. Seekable. | More fragment cost on the road material. |
| 11 | Puddles as low-roughness patches that reflect the block's probe and the sky. No SSR needed. | Roughness, reflection probes, sky radiance | Works on the Deck tier. Looks right at skate speed. | Coarse reflections. No moving objects in them. |
| 12 | Puddle mask from world noise, "faces up", and a painted channel (vertex colour or height map). | Rain Puddles V3 approach | Artists steer where water gathers. Stable in the world. | Needs a convention for the painted channel. |
| 13 | Hand-placed puddle decals that change only roughness and normal, faded by wetness. | `Decal` with `albedo_mix` 0 | Works on `StandardMaterial3D`. The docs name this use. | No ripples until 4.8. Counts against the cluster limit. |
| 14 | A material registry that fades roughness and darkens albedo on listed standard materials when wetness changes. | Script on materials | Covers props and vehicles without converting them. | Same wetness everywhere. Edits shared resources. |
| 15 | Clouds scroll by the global time value, so the radiance map is not redrawn each frame. | Source reading of `sky.cpp` and `material_storage.cpp` | Removes the biggest hidden sky cost. | Read, not run. Reflections of clouds lag until the next refresh. |
| 16 | The plugin decides when radiance refreshes: on a time budget, and when overcast or sun moved enough. | `INCREMENTAL` mode, thresholds like Skydome's | Predictable cost on the Deck. | Ambient light changes in small steps. |
| 17 | Stepped sun: the light turns in steps, colour and sky update smoothly. | Skydome's `STEPPED` mode | Less shadow shimmer and fewer radiance refreshes over a 40-minute day. | Visible jumps if steps are too big. |
| 18 | Clouds in the sky's half-res or quarter-res pass. | `use_half_res_pass` | Cuts cloud cost by 4 or 16. Little sky is visible in a street. | Soft cloud edges. |
| 19 | One "overcast" value that dims the sun, greys the ambient, softens shadows and tints the fog. | Skydome's overcast model | One slider gives a coherent rainy look. | Tuning against AgX. |
| 20 | Two fog layers from the same preset: depth and height fog on all tiers, volumetric fog and `FogVolume`s on High and Ultra. | `Environment` fog, volumetric fog | The low tiers never miss a feature. | Two looks to keep close. |
| 21 | Weather presets as resources where every field can be blended. A transition is a weight between two presets. | mlavik1's and TCA's resource model | Simple to author, simple to seek. | Fields that cannot blend (textures) need rules. |
| 22 | A weather timeline resource, generated from a seed before play starts, stored with the replay. | `RandomNumberGenerator` with seed | Random-feeling weather that is fully repeatable. | A timeline format to version. |
| 23 | A strike schedule from a hash of seed and time step; flash as a curve since the last strike. | Hash, Skydome's `lightning_flash` | The same lightning in every replay. | Needs care at step borders. |
| 24 | A flash that touches only a global uniform and environment energy, not a light. | 3.11 | No radiance refresh, no shadow render, no fog ghosting. | No new shadows from the flash. |
| 25 | Wind as one function of place and time, written once for shaders and once for script, checked by a test. | Scrolling baked noise, GodotGrass approach | Flags, trees, rain slant, litter and sound agree. | Two copies to keep equal. |
| 26 | Rain and snow lean with the wind; leaves and litter follow it. | Wind globals in a process shader or the streak shader | Makes wind visible in a city with few trees. | More vertex maths. |
| 27 | A wind-sway function for awnings, banners, cables and signs. | Include, per-instance uniforms for stiffness | Cheap life in a static district. | Per-asset tuning, vertex colours as weights. |
| 28 | Lens drops when rain is on and the camera faces into it. | `canvas_item` overlay or `CompositorEffect` | Strong "rain" signal for little cost. | Must be optional for clips. Seeded hash, not `TIME`. |
| 29 | Far rain as a few big scrolling sheets, near rain as streaks. | Mesh shaders | Depth without thousands of quads. | Sheets must fade near the camera. |
| 30 | Snow cover in the include: blend to snow on up-facing parts by a global snow value and noise. | Include | Reuses the wetness plumbing. | Only on converted materials. Geometry snow (Blanket) needs 4.8. |
| 31 | A camera-centred track mask for wheels on wet ground or snow. | `DrawableTexture2D` | A skate game leaves lines. | Experimental API. The mask is state; replays must redraw it. |
| 32 | Layered rain and wind loops with volumes from the weather values; muffled under cover by `Area3D` bus override. | Audio buses, `Area3D`, synchronized streams | Sound sells weather more cheaply than pixels. | Live volume change on synchronized streams not verified. |
| 33 | An editor dock to scrub time of day and weather, with no changes saved into scenes. | `EditorDock`, tool scripts | Artists light levels for all conditions. | Easy to dirty scenes by accident. |
| 34 | Quality tiers as resources (particle budget, cloud steps, fog type, ripples on or off). | Clouds for Little Planets profiles | Maps to our Deck, Low, Medium, High, Ultra presets. | One more thing to keep in sync with game settings. |
| 35 | A signal "lighting changed enough" for the game's time-sliced reflection probe update. | Signals, thresholds | Probes stay fresh without the plugin knowing about them. | Thresholds to tune. |
| 36 | A server-style API with parameters by name, plus thin nodes. | Skydome's `SkydomeServer` | Replays, tools and tests talk to one object. | Stringly typed calls need a checked name list. |
| 37 | Headless tests: same time and seed give the same uniform values; script wind equals shader wind. | GUT or GdUnit4, as Skydome ships | Guards the determinism promise in its own repo. | A reference implementation of the shader maths in script. |
| 38 | The plugin never sets the tonemapper or exposure mode. It only offers values. | Lesson from Sky3D (sets ACES) and TCA | We use AgX. | Presets must be tuned under AgX by us. |
| 39 | A rainbow input for the minutes after rain. | Skydome has `rainbow_intensity` | Small reward, fits a cartoony look. | Sky shader work. |
| 40 | Baked sky panoramas for a very cheap tier. | `RenderingServer.sky_bake_panorama` | A fallback if the sky shader is too costly on the Deck. | Not tested. Blending panoramas needs a shader anyway. |

## 6. Not verified / open questions

**Not verified**

- Any cost on the Steam Deck. Nothing was measured and no public figure was found.
- That a global-uniform cloud scroll really skips the radiance refresh. It was read from two source files, not run.
- That changing only `ambient_light_energy` or the background energy is cheap and does not refresh the radiance.
- That rain spawned below a roof is removed cleanly by hide-on-contact against a height field.
- That a fixed-seed particle system gives the same picture on different GPU vendors.
- Whether `DrawableTexture2D` works in a `Decal`, in the Mobile renderer, and how fast blits are.
- How the normal-roughness buffer is fetched inside a `CompositorEffect` (the texture name was not checked).
- Whether `AudioStreamSynchronized` volumes can be changed while playing. Whether playlist shuffle can be seeded.
- Whether depth fog mode works in all three renderers.
- The exact GDExtension rules (the docs page returned 404). Web export with extensions rests on a forum post and an old gist.
- Licence and current state of SimpleGrassTextured. Godot version of Godot Skydome (the earlier survey says 4.6+).
- Last commit dates of every GitHub repo in the table.
- Storm & Wind 3D, Day & Night Cycle (maetzemax), Time & Seasons, Runtime Procedural World Generation: seen in search results or listings only.
- The state of godot-proposals 917 (low-res particles).
- Whether 4.8 stable is out. The newest official post that could be read was beta 1.
- That the editor's "convert to ShaderMaterial" output can take our include without hand edits, and that a batch tool is practical.
- Looks. Nobody viewed a screenshot.

**Open questions for the design**

1. Is weather visual only, or will the sim read it later? This decides who owns the timeline and whether option C is ever needed.
2. Must rain itself be identical in a replay, or only the weather values (strength, wind, wetness, strikes)?
3. How do wetness and snow depth get a closed formula over the timeline?
4. Do clips and split views ever need a different weather than the main view? Global uniforms are per project.
5. Which game materials will be converted to `ShaderMaterial`, and which stay standard and take decals or the registry?
6. Who bakes the cover height map per block, and where does it live?
7. Which Godot version does the reusable plugin target as its minimum: 4.7, or 4.6 for a wider audience?
8. Does the plugin support the Mobile and Compatibility renderers, or Forward+ only at first?
9. Does the sky belong to this plugin or stay a separate choice (PLG-16), with the weather plugin only feeding it inputs as Skydome expects?

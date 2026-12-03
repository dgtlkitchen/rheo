# Research 02 · Unity weather systems

- Researched: 2026-12-02. How it was checked: I read publisher docs (COZY 3 and COZY 4 GitBooks, UniStorm GitBook), Unity Asset Store listing pages and their first review page, Unity forum threads, Unity docs and a few news articles. Nothing was downloaded, installed or run. The Asset Store description text did not load in any fetch (only price, version, date, pipelines and reviews did), the UniStorm Fandom wiki refused the fetch, and I found no public online manual for Enviro 3 or Weather Maker (both ship docs inside the package), so those two sections lean on forum posts, reviews and search snippets.
- Prices are in EUR without tax, as shown on 2026-12-02. Many were shown at 50% off (a store sale was running).
- "Not verified" means I could not confirm the claim from a source today. Some of those claims come from my memory of older versions.

## 1. Summary (10 lines at most)

1. The four big products all share one shape: a **singleton manager**, a set of **weather presets** (data assets), a **blend weight per preset**, and **effects that read the weight**.
2. **COZY** (stylized, modular) is the best match for us. COZY 4 (2026 rewrite, URP only) has the cleanest architecture: interface-driven modules, a generic state-machine module, FX profiles with `Play(weight)`, biomes with priority, a forecast graph with rules.
3. Weather state is **both** discrete and continuous everywhere: discrete presets on top, continuous parameters (cloud cover, fog, wetness, snow, wind, temperature) underneath. The presets are only authoring handles.
4. **Nobody documents determinism.** No product documents a seed or a function that evaluates the weather at a given time. All advance by frame delta and keep accumulators. Multiplayer sync is done by sending state packets, not by sharing a seed.
5. Materials react through **global shader properties** (wetness, snow, wind) plus optional special shaders or shader-graph nodes. One 2026 product (Downpour) makes surfaces wet with no material edits.
6. Indoors is handled three ways: trigger volumes that kill particles, "null zone" boxes that remove fog and rain, and (newest) a **top-down depth render** that blocks GPU particles under roofs.
7. Regional weather is always **volumes with a weight** (zones/biomes), blended by distance, sometimes with priority.
8. The most common complaints: setup pain per render pipeline, breakage on new Unity versions, too many settings, and lighting that needs heavy tuning.
9. The most loved traits: good presets out of the box, a clear editor UI, optional modules, and fast support.
10. For us the main gap to fill ourselves is a **pure, seekable, seeded evaluation** of the whole weather state.

## 2. COZY: Stylized Weather 3

| Item | Value |
|---|---|
| Publisher | Distant Lands |
| Version / last update | 3.6.23, 2026-09-04 |
| Price | €23 (listed as 50% off €46) |
| Pipelines | Built-in, URP, HDRP |
| Unity | 2022.3 LTS and newer (since 3.5.0) |
| Licence | Standard Unity Asset Store EULA, per seat ("Extension Asset") |
| Reviews | about 110 |
| Store | https://assetstore.unity.com/packages/tools/utilities/cozy-stylized-weather-3-271742 |
| Docs | https://distant-lands.gitbook.io/cozy-stylized-weather-documentation |

Important: **COZY 4 is out** (see 2.9). COZY 3 is now the legacy line. A publisher reply to a review (about November 2026) says COZY 3 gets free updates through 2026 and that the upgrade is paid but discounted.

### 2.1 What it is

The docs call it a "world manager", not only a sky. The sky is a **weather sphere** made of nested domes: sky dome, cloud dome, fog dome. Style comes mostly from the fog: a 5-stage gradient fog with stage borders at 2, 5, 10 and 30 fog units by default (docs, fog dome page, via search snippet).

Cloud styles are swappable: Desktop, Mobile, Soft, Painted Skies, Ghibli (desktop and mobile), Single Texture, Luxury. This is a quality ladder and a look ladder at the same time.

### 2.2 Module system

- One central component (`CozyWeather.instance`). Modules are added and removed in its Settings tab.
- No module is required. Removing modules saves CPU. (docs: modules page)
- The base package has 19 modules; 9 more are sold separately or in "COZY Pro". (docs: system perspective page)
- Access: `CozyWeather.instance.GetModule<T>()`, plus shortcuts like `.weatherModule`, `.climateModule`, `.timeModule`, `.windModule`.
- Fixed update phases every frame, in this order (docs: modules page):
  1. Frame Reset: put values back to defaults.
  2. Update Weather Weights: after all profile weights are computed.
  3. Update FX Weights: FX profiles update from the new weights.
  4. Propagate Variables: push values to modules and shaders.
  5. Cozy Update Loop: runs last, like LateUpdate.

Modules in the docs index (base and paid mixed):

| Module | What it does | Notes |
|---|---|---|
| Atmosphere | Sky, fog, light colours from an Atmosphere Profile (gradients over the day) | Has a biome version |
| Time | Time of day, day, year, speed, day length; `MeridiemTime` type; Perennial Profile (year layout, leap years, faster nights) | Not on biomes |
| System Time | Uses the real clock instead | Excludes Time module |
| Transit | Sun path by curve, day length by season, 7 named time blocks (dawn, morning, day, afternoon, evening, twilight, night) | Feeds Events and Blocks |
| Weather | Picks and blends Weather Profiles from a Forecast Profile | Has a biome version |
| Ambience | A second, lighter layer of profiles (fireflies and similar) with its own schedule, running next to weather | |
| Climate | Temperature and humidity over the year and the day; snow and wetness accumulation; local filters | Has a biome version |
| Wind | Wind amount, direction, speed, change speed; computed from the Wind FX in play | |
| Events | Time-of-day events, minute/hour/day/year ticks, weather changed, per-FX start/stop | Not synced by Link |
| Interactions | Maps inputs to material and global shader values (see 2.5) | |
| Reflections | Renders the sphere to a cubemap every 10 frames by default | Most costly module |
| Satellite | Moons and other bodies | |
| Save & Load | Saves current settings to JSON; slots since 3.2 | |
| Debug, Reports, Control Panel | Dev tools | Reports and Control Panel removed in 3.5.0 |
| Buto, MicroSplat, TVE | Bridges to other assets | |
| **Blocks** (paid) | Sky authoring by time blocks instead of gradients (see 2.6) | |
| **Plume** (paid) | Particle-based 3D clouds in cells and pooled chunks, cloud shadows, optional colliders | |
| **Habits** (paid) | Gregorian calendar with repeating events, routines, start/update/end callbacks | Replaces Time's calendar |
| **Link** (paid) | Multiplayer sync (see 2.7) | |
| **ReSound** (paid) | Adaptive music: DJ, Setlist, Track; tracks chosen by weather, biome, time with the same chance system | |
| **Radar** (paid) | Regional weather / weather map | Docs page says "coming soon"; not verified |
| **Eclipse** (paid) | Eclipses; links to Satellite, Atmosphere and Blocks | |
| Cataclysm, Cultivate, Horizon, Tide, Sunburn | Listed in the index; not read | not verified |

### 2.3 Weather profiles, forecast and "ecosystem"

A **Weather Profile** holds (docs: weather profile page):
- Min and max play time (in-game time).
- Likelihood (0 to 2; base chance).
- Forecast Modifier Method: "forecast next" (only these may follow), "don't forecast next" (anything but these), or "any".
- Chance Effectors (see below).
- A list of **FX Profiles**. FX profiles are shared assets, so one rain FX can serve many weathers.

A **Forecast Profile** is the list of weather profiles allowed in a place. The **ecosystem** is the runtime object that owns the current weather, the weights and the forecast (`weatherModule.ecosystem`).

Selection (docs: weather selection page):
1. A timer counts down the current profile.
2. At zero, build the candidate list from the Forecast Modifier Method.
3. Each candidate's chance = base likelihood × all its chance effectors.
4. Weighted random pick.
5. Timer is set to a random value between the new profile's min and max.

Modes: Forecast (automatic), Daily Forecast (changes only at midnight), Automatic (blends, but only changes when told), Manual (code only). A "forecast ahead" setting pre-schedules several weathers so the game can show what is coming.

**Weighted Random Chance (WRC)**, added in 3.4.0: a chance effector reads one variable, maps it through a curve and returns a multiplier. Variables: temperature, precipitation, year percentage, time, accumulated wetness, accumulated snow. A custom effector is a data asset that overrides `GetChance()` (0 to 1). ReSound tracks and Blocks colour blocks reuse the same chance system.

No seed is mentioned anywhere in these pages. How the random number is produced is not documented.

### 2.4 FX types

FX profiles are the bridge between a weather or ambience profile and the modules. Types in the docs index:

| FX type | Effect |
|---|---|
| Audio FX | Looping weather sound, volume by weight |
| Climate FX | Offsets temperature / humidity |
| Cloud FX | Sets cloud layer amounts (which ones apply depends on the cloud style) |
| Event FX | Fires start / stop events for game code |
| Filter FX | Saturation and value offset, colour multiply, separate sun and cloud filters on top of the current atmosphere |
| Multi FX | Groups several FX |
| Particle FX | Rain, snow, leaves and so on |
| Precipitation FX | Rain and snow amount fed into accumulation |
| Thunder FX | Strike prefab, min/max interval, min/max distance, chance to spawn inside the camera view, placement in view |
| Visual FX | Other visuals (post effects); not read in detail |
| Wind FX | Wind contribution |

Every FX profile has a **transition curve**: the weather weight (0 to 1) goes in, a remapped weight comes out. So rain particles can start late in a transition while clouds start early.

Design point worth copying: weather does **not replace** the time-of-day look. The Atmosphere Profile gives the base, and Filter FX tints it. This keeps weather × time-of-day from becoming a preset matrix.

One wording to note: the docs describe rain and snow amount as the amount accumulated "per frame" at full weight. If that is literal, accumulation depends on frame rate. Not verified in code.

### 2.5 Materials

- **Interactions module** with a Material Manager Profile. Each "modulated value" has a target (terrain layer colour, material colour, material value, global colour, global value) and an input (day percentage, year percentage, temperature, precipitation, snow amount, rain amount). A curve or gradient maps input to output. No code needed.
- Global snow example in the docs: map snow amount to a global float such as `CZY_SnowAmount`, which the project's shaders read.
- Global values exist for snow texture, scale and colour and for puddle scale.
- Docs advice: prefer global shader variables over per-material edits, because cost grows with the number of materials changed each frame.
- Transparent custom shaders need a fog function node and render queue 3002+ to receive the stylized fog.
- Bridges exist for MicroSplat (terrain), The Vegetation Engine, Crest, KWS and Stylized Water.

### 2.6 Blocks (time-block sky authoring)

- Up to seven **time blocks** per day (set in Transit).
- A **colour block** is a frozen snapshot of an atmosphere look, with a chance value.
- A **block profile** assigns one or more colour blocks to each time block. With several, one is picked by weighted random each day, so sunsets differ from day to day.
- COZY interpolates between blocks. Artists pick looks at key times and never touch gradients.

### 2.7 Other topics

| Topic | COZY 3 |
|---|---|
| Transitions | One transition time in seconds on the Weather module; per-FX remap curve |
| Indoors | (a) Trigger collider tagged "FX Block Zone": COZY particles entering are destroyed; fog is not removed. (b) "Fog Culling" material on a mesh that encloses the room (URP only). Audio indoors is not covered in the docs. |
| Regional | **Biomes**: the docs describe a biome as "an empty volume that has a weight" (biomes page). Global mode or local mode (weight by distance to a trigger collider). A biome carries its own module copies (atmosphere, weather, climate, ambience). Priority levels since 3.4.0. |
| Wind | `windAmount`, `WindDirection`, `windSpeed`, `windChangeSpeed`; a global multiplier; drives Unity's wind zone. Gusts not mentioned. |
| Networking | Link syncs time, weather and ambience for Mirror, Photon PUN, Netcode for GameObjects, FishNet (and PurrNet by a partner page). Events are not synced. |
| Save/load | JSON; `GetModule<CozySaveLoad>().Save()` / `.Load()`; slots since 3.2 |
| Events | `CozyWeather.Events.onDawn` and similar; Event FX `onCall` / `onEnd`; inspector hooks |
| Performance | CPU: Reflections is the heaviest, then Interactions. GPU: cloud style ladder (Single Texture lightest, then Luxury, then Mobile), simpler fog style, Mobile sky style. No numbers given. |
| API examples | `ecosystem.currentWeather`, `ecosystem.SetWeather(profile)`, `ecosystem.ForecastNewWeather(profile, duration)`, `ecosystem.weatherTimer`, `climateModule.currentTemperature`, `timeModule.currentTime = new MeridiemTime(6, 00)` |

### 2.8 Complaints and praise (first review page, read 2026-12-02)

- Lighting out of the box needs work: overexposed scenes, fully dark nights by default, fiddly ambient light.
- Blocks preview sometimes fails until the editor restarts.
- One reviewer finds the daytime weather effects lacking in realism (expected for a stylized product).
- Paid upgrade to COZY 4 upset one long-time buyer. Many paid add-on modules is a known pattern of this product.
- FAQ lists typical setup traps: pink materials (pipeline package not imported), grey fog everywhere (opaque texture off), low-res look (opaque downsampling), missing tag.
- Praise: support, presets, editor UI, easy setup, works in VR with URP.

### 2.9 COZY: Stylized Weather 4 (new, 2026)

| Item | Value |
|---|---|
| Version / last update | 4.1.0, 2026-12-02 |
| Price | €73.60 |
| Pipelines | URP only |
| Unity | 6.3 or newer (search snippet of store text); store "original version" field shows 6000.5.5 |
| Reviews | 76 |
| Store | https://assetstore.unity.com/packages/vfx/cozy-stylized-weather-4-389284 |
| Docs | https://distant-lands.gitbook.io/cozy-weather-4 (release notes: /release-notes) |

A full rewrite. It cannot be installed over COZY 3. What changed, from the release notes and docs:

**Rendering**
- A URP **Renderer Feature** replaces the nested spheres. Unused passes are culled.
- New raymarched volumetric clouds (steps, step size, LOD coefficient, per-camera TAA) next to the 2D cloud layers (cumulus, cumulonimbus, altocumulus, cirrus, contrails).
- Froxel volumetric fog, plus the stylized fog kept: 5-band gradient, two-tone fog (sun side / anti-sun side), height fog with 3D noise, sun and moon flares.
- Screen-space sun shafts.
- Most particles, including lightning, moved to **VFX Graph**.
- Stylized lighting options: sun and moon light quantization, minimum sun/moon angle, twinkling stars.

**Architecture (the part that matters to us)**
- **Interface-driven modules**: `ITimeModule`, `ICalendarModule`, `ICalendarEventsModule`, `IAtmosphereModule`, `IClimateModule`, `IPrecipitationModule`, `ISeasonModule`, `IWeatherModule`, `IWindModule`, `IAmbienceModule`. A game can replace a module with its own class that implements the interface.
- Module base class `CozyModule` with a `[CozyModule(name, icon, tooltip, category, biomeCompatible, priority)]` attribute. Dependencies are declared (`DependsOn<T>()`, up to 5). `CheckIfModuleCanBeAdded/Removed` return a warning text.
- Per-frame phases: `FrameReset` → `OnUpdateWeatherWeights` → `PropagateVariables` → `OnCozyUpdateLoop`.
- **`CozyStateMachineModule<T>`**: one generic base for anything that blends between timed profiles. Weather, Ambience and ReSound all use it. It owns `ProfileWeights` (final), `LocalProfileWeights` (per biome), `TransitionTime`, `TimeTillProfileChange`, `TimerSpeedMultiplier`, `GetNextProfile(last, conditions)`, `SetProfile`, `ChangeProfile`, and `OnProfileChange(old, new)`. Each profile gets `Play(weight)`.
- `IWeatherModule` exposes: `CurrentWeather` (highest weight), `CurrentLocalWeather`, `LocalWeatherWeights`, `CurrentForecast` (list of patterns), `WeatherTimer`, `WeatherTransitionTime`, change mode (including change daily at a set time), start weather, start forecast, `SetWeather(...)`, `QueueWeather(...)`, `OnWeatherChange`, and a `Parameters` block passed to the FX system.
- `ISaveable`: `Save()` returns a typed record of JSON strings, `Load(data)` restores. The host has `Save(slot)`, `Load(slot)`, `GetSaveString()`, `LoadFromString()` for third-party save systems.
- `ISkippable`: a module reacts when time is skipped (`SkipTime`). Details are not documented.
- Core per-frame functions are stated to be garbage-free.
- Data types: `MeridiemTime`, `MeridiemDate`, `MeridiemTimeDelta`, `MeridiemBlock`, `MeridiemEvent`.
- `ITimeModule`: `CurrentTime`, `ModifiedTime` (0 to 1 sun time that handlers can warp through `OnModifyTime`), `TimeMovementSpeed` (in-game minutes per real second), `DayAndTime`, `PauseTime`, `OnNewHour`, `OnNewMinute`.

**Weather model**
- Weather Profile: `MinTime`, `MaxTime`, `Chance`, `Tag` (flags: Sunny, Cloudy, Stormy, Rainy, Snowy, Windy, Fog, Chain), FX list, `GetChance(ConditionSnapshot)`, `Play(weight)`.
- **Forecast graph with rules**: each profile has rules on what may follow it: Force Include, Force Exclude, Modified Chance; applied to Any, By Profile or By Tag. The Forecast Window flags dead ends, headless profiles (never reachable), islands and self-repeats.
- **Lateral shifts**: when a condition becomes true (for example temperature drops), the weather shifts at once to a related profile (rain to snow) without resetting the forecast timing.
- **Climate**: four seasons that interpolate (instead of free curves), tracking temperature, humidity, pressure, UV index and air quality. Rain chance is split into light steady rain (stratiform) and heavy showers (convective).
- `IPrecipitationModule`: `AccumulatedSnow`, `AccumulatedRain`, and an accumulation speed for each.
- `IWindModule`: `Heading` (degrees), `HeadingVariance`, `WindStrength`, `WindSpeed` (m/s), `WindSpeedVariance`, change rates, `GustingPower`, `GustingFrequency`, `WindDirection` vector. A wind position is passed to shaders since 4.1.0.
- New FX types: Fog FX, Post Processing FX, Visual Effect Graph FX.

**World hooks**
- **Track Point**: an optional anchor object. FX (audio, particles, VFX) and biome weights follow it instead of the main camera. Good for isometric or third-person games. Only one per scene.
- **FX Blocking**: because VFX Graph particles cannot collide with physics, COZY renders a **top-down volume of the scene** at runtime and uses it to stop particles under cover. Can be switched off in Preferences. Resolution, range and cost are not documented.
- **Lightning attractors**: a component marks where lightning may strike and fires an event when hit. Without attractors, strikes land at random within a 500 m box around the camera and fire no event.
- **Biomes**: global or local (colliders or splines as children), weight 0 to 1, transition distance, priority so a small biome can sit inside a large one without a cut-out.
- Events moved into the modules; no-code listener components exist for time and weather hooks.

**Link in COZY 4** (docs: extensions/link)
- Syncs time of day, date, active weather profile name, active ambience profile name.
- The authority sends a small `CozyLinkState` packet on a timer (example 0.5 s). Clients apply it when out of sync, with a time tolerance.
- A transport interface (`ICozyLinkTransport`: `IsAuthority`, `IsConnected`, `Send`, `StateReceived`) with adapters for FishNet, Mirror, Netcode for GameObjects, Photon PUN and PurrNet.
- Limits stated by the docs: profile names must match on all peers; only the active profile is synced, **not the blended weights**; no seed is mentioned.

**Module changes**
- Habits and Plume are discontinued as products; their features are merged into the COZY 4 base.
- The Events module is retired. The Interactions module is deprecated for now, with a replacement planned.
- Extensions listed in the COZY 4 docs: Blocks, Eclipse, Horizon, Link, ReSound. Radar is not listed (status not verified).
- Integrations: Buto, Dynamic Stylized Water, Stylized Water 3, Stylized Grass 2, Pure Nature 2, MicroSplat, The Visual Engine, GigaLights, and **Zephyr** (Distant Lands' own shared wind field: base wind, gusts, flutter, local wind zones as sources or blockers, wind query at a world position; https://distant-lands.gitbook.io/zephyr).

**Known issues (FAQ)**: distant clouds shimmer with low step counts when the camera moves up or down; cloud TAA does not work in the editor scene view.

## 3. Enviro 3

| Item | Value |
|---|---|
| Publisher | Hendrik Haupt |
| Version / last update | 3.3.2b, 2026-03-26 |
| Price | €36.80 (listed as 50% off €73.60) |
| Pipelines | Built-in, URP, HDRP |
| Unity | 2020.3 and newer |
| Licence | Standard Unity Asset Store EULA, per seat |
| Reviews | 453 ratings |
| Store | https://assetstore.unity.com/packages/tools/particles-effects/enviro-3-sky-and-weather-236601 |
| Forum | https://discussions.unity.com/t/released-enviro-3-sky-and-weather-system/930064 (first post 2023-09-27) |

Docs are a PDF inside the package; I found no public online copy.

### What it does

- Written from scratch after Enviro 1/2, with modular design, workflow and ease of use as the stated goals (forum first post).
- Modules can be added or removed in the inspector; all features are optional (store text via search snippet).
- Sky with real sun, moon and star positions from date and latitude/longitude. Calendar.
- **Dual-layer volumetric clouds** plus cheap 2D clouds. The 3.3 update rewrote the volumetric clouds and broke older cloud settings (publisher reply to a review).
- Dual-layer exponential height fog and volumetric lighting.
- Aurora drawn in the sky shader.
- Seasons, temperature, wetness and snow simulation (80.lv, 2023-01-06).
- Preset-based weather with **biome zones**.
- **Effect removal zones** remove fog, rain and snow from places where they are not wanted (store text via search snippet).
- Lightning storms, particle effects, audio, an event system for game logic (80.lv). One search snippet of the store text lists lightning and audio as "planned"; the store text may be old. Reviews from 2026 mention ambient sounds and particles as present.
- Separate paid packs: Additional Weather Pack (20 types: overcast, mist, rain, snow, hail, sandstorm, lightning and others), Terrain Shader, UBER Shader, Shader Bundle, APV Manager.

### Architecture, as far as verified

- Singleton `EnviroManager.instance`, with one sub-object per module, for example `EnviroManager.instance.Time.Settings` (publisher post, 2025-09-30).
- A **configuration** asset decides which modules are active. The publisher's advice for a dedicated server is a configuration with only the time and weather modules. An empty configuration was also the workaround for a performance bug. So the module set is data, and a headless variant is possible.
- **Weather types** are presets. Each one holds override blocks for other modules; forum answers point users to "Weather Type → Fog" settings such as fog-to-sky colour blending.
- **Only one weather type plays at a time.** Zones can trigger a different type when the player enters (publisher, 2024-06-03). Snow only on mountain tops while it rains below is not supported beyond zones.
- Time events exist (`OnHourPassed` named by a user, 2024-05). Exact sunrise and sunset times are not exposed; the system tracks sun position mapped to 0..1.
- Materials: the Enviro Terrain Shader updates in real time (snow build-up, wet terrain, puddles). A user reports Enviro exposes dryness, wetness, snow level and wind values that they wired into The Visual Engine. So the model is global environment values plus optional own shaders.
- From memory, not verified today: module list is Time, Lighting, Reflections, Sky, Fog, Volumetric Clouds, Flat Clouds, Aurora, Lightning, Environment (seasons, temperature, wetness, snow, wind), Weather, Audio, Effects, Quality, Events; each module's settings are a saveable preset asset; zones hold a list of weather types with probabilities and a change interval; a Quality module holds per-level settings.

### Other topics

| Topic | Enviro 3 |
|---|---|
| Transitions | Blend between weather types over time (reviewers confirm time and weather blend together); details not verified |
| Forecast | None found |
| Indoors | Effect removal zones for fog, rain and snow |
| Networking | The old Enviro supported UNet, Mirror and Photon. For Enviro 3 I found no statement. The old `StartAsServer()` call is gone. Not verified. |
| Save/load | Not found |
| Performance | No numbers. Mobile and WebGL work but only on fast devices (publisher, 2024-01). |

### Complaints (forum 2024 to 2025, reviews read 2026-12-02)

- Needs a lot of tuning; fog too heavy at noon; bright halo around the sun in rain; fog invisible at some night hours until an ambient gradient is fixed.
- Pipeline and version trouble: black sky on Unity 6.4 URP, missing clouds, WebGL build broken by a small patch, obsolete-API errors on new Unity betas, compile failure when XR modules are off, HDRP VR problems.
- Sky reflections did not update with URP Forward+ (2024-04, no reply seen).
- A performance bug: frame rate roughly halved by constant scene searches for the manager (fixed later).
- Cloud speed and cloud morph speed are coupled.
- Flying through clouds in a storm needs scripting.
- HDRP water cannot receive Enviro's own fog without shader edits.
- Support moved to Discord and email; some users waited more than a week in 2025.
- Praise: looks good out of the box, little code needed, good value.

## 4. UniStorm

| Item | Value |
|---|---|
| Publisher | Black Horizon Studios |
| Version / last update | 5.5.0.0, 2026-11-19 |
| Price | €27.59 (listed as 50% off €55.19) |
| Pipelines | Built-in and URP. HDRP is a separate product ("UniStorm HDRP") |
| Unity | Listing shows 6000.0.21 |
| Licence | Standard Unity Asset Store EULA, per seat |
| Reviews | 493 ratings |
| Store | https://assetstore.unity.com/packages/tools/particles-effects/unistorm-volumetric-clouds-sky-modular-weather-and-cloud-shadows-2714 |
| Docs | https://bhs-2.gitbook.io/unistorm-hdrp-wiki (API pages), forum thread https://discussions.unity.com/t/466651 |

### What it does and what is unique

UniStorm is the oldest of the four (first forum post 2012). Its special trait is **procedural weather generation from simple climate inputs**:

- **Precipitation odds per month** on a line graph. Summer and winter can differ. A simpler mode uses sliders.
- Weather types are split into two groups: **precipitation** and **non-precipitation**. On each weather change the system first rolls "does it rain?" from the month's odds, then picks a random type from the matching group.
- Each weather type can have **conditions** (season, temperature). A type whose condition fails is skipped. A type can also be reserved for code or events only.
- Generation is **daily** (at a random hour) or **hourly**. A static mode exists.
- Seasons are computed to the day, with a hemisphere switch. Temperature is tracked and readable.
- About 30 built-in weather types as data assets (clear, cloudy, rain, snow, hail, thunder, fog, haze, aurora, fire rain, dust storm, lightning bugs and more), each with its own settings, particles and sounds.
- One global transition speed.
- **Lightning**: procedural bolts with random forks, angles, colours and intensity in set ranges. Strike odds for ground and for objects. Lightning can hit objects on a chosen layer; tagged objects can catch fire.
- Volumetric clouds with temporal reprojection and four quality levels; a 2D cloud option for weak hardware; screen-space cloud shadows that match cloud cover; cloud profiles (Clear, Fluffy, Soft, Balanced, Stylized).
- Global weather shading for rain and snow build-up (works with the CTS terrain shader).
- Sound manager with a generated audio mixer (Master, Ambience, Weather, Music) and time-of-day sounds and music.
- Settings export and import as "UniStorm Profiles", also at runtime.
- Example save system (time, date, weather, temperature) and built-in Photon PUN 2 sync of weather, time and date.

### API and events

- `ChangeWeatherWithTransition(type)`, `ChangeWeatherInstantly(type)`, `RandomWeather()`.
- `CurrentWeatherType.WeatherTypeName`, `GetWeatherForecastName()`, `GetWeatherForecastHour()`: a **one-step forecast** (next weather and the hour it starts).
- `ChangeWeatherEffectsState(bool)` and `ChangeWeatherSoundsState(bool)`: switch all weather particles or sounds off without touching their amounts. This is the typical indoor switch.
- `Temperature`, `CurrentSeason`.
- Events: `OnHourChangeEvent`, `OnDayChangeEvent`, `OnMonthChangeEvent`, `OnYearChangeEvent`, `OnWeatherChangeEvent`. No lightning strike event with a position in the docs I read.
- A search snippet of the old wiki mentions a "Weather Forecaster" example that builds a weekly forecast. Not verified.

### Gaps

- **Weather zones: not found.** No doc, forum page or search result I could open describes zones for UniStorm. It looks like one global weather state. Not verified either way.
- Seed or determinism: not mentioned.

### Complaints (reviews read 2026-12-02, mostly about 5.4.1)

- Broken on Unity 6 URP for many users in mid 2026: null reference in the cloud update, black sample scenes, empty sky. The publisher answered that 5.5.0 fixes these.
- One review title: not recommended for projects more complex than a single scene (clouds stopped when the manager was kept across scenes).
- Code called hard to follow; the asset put folders in the project root; no URP setup guide.
- Older forum pages: save/load of time failing, multi-camera example full of errors, audio source conflicts on the player.
- Praise: one team used the event hooks to build a server-authoritative multiplayer version; good in VR.

## 5. Weather Maker

| Item | Value |
|---|---|
| Publisher | Digital Ruby (Jeff Johnson) |
| Version / last update | 8.1.4, 2026-11-11 |
| Price | €22.54 (listed as 50% off €45.08) |
| Pipelines | Built-in and URP (URP support arrived with 8.x); no HDRP |
| Unity | 2019.4 to 6000.3 |
| Licence | Standard Unity Asset Store EULA, per seat; full C# and shader source |
| Reviews | 177 |
| Store | https://assetstore.unity.com/packages/tools/particles-effects/weather-maker-volumetric-clouds-and-weather-system-for-unity-60955 |
| Forum | https://discussions.unity.com/t/632539 (first post 2016-06-30) |

### What it does

The widest feature set of the four, in 2D and 3D: sky, volumetric clouds, weather, water, volumetric fog and lights, lightning, day/night, audio.

- **Weather profiles** and built-in automation. Storms, clouds, wind and rain blend from one profile to the next.
- **Weather zones**: a weather profile is attached to a collider. Entering the collider moves the weather to that zone's profile (store text via search snippet).
- **Null zones**: a box collider (with rotation and scale) that blocks precipitation, fog and so on in an area such as a building or cave (store text via search snippet). Null fog zones and a fog box prefab have existed since 2016.
- **Precipitation**: rain, snow, hail, sleet. Collision with the scene is optional. Wind moves particles and trees.
- **Lightning** comes from the publisher's separate Procedural Lightning asset, bundled.
- **Audio**: all effects fade in sound as well as in picture. **Sound zones** can sit in the scene or on the player. Sounds can be tied to time of day (sunrise, dusk, an hour range): crickets at night, birds in the morning. **Dampening prefabs** handle going indoors.
- **Networking**: Mirror built in; weather profiles, the weather manager and time of day sync automatically; can be switched off. A 2026 reviewer reports easy use with Fish-Networking.
- **Real weather**: OpenWeatherMap input since 5.6.4 (2019): an API key and a location set the weather profile from live data.
- **Performance profiles**: settings bundles for the different effects, with mobile and fast presets (store snippet and a review).
- Integrations named in the forum post: Vegetation Studio Pro, uMMORPG, AQUAS, UBER, RTP, CTS, WAPI, Aura 2.

### Architecture, as far as verified

- One prefab dropped in the scene. Any script field can be automated (forum first post).
- Heavy use of data assets: reviewers mention customization through scriptable objects, and a workflow of profiles that reference other profiles which takes time to learn.
- The cloud "weather map" is rendered through a command buffer (developer post, 2019-05).
- From memory, not verified today: a root script with one manager per domain (precipitation, clouds, sky, fog, wind, lightning, day/night, audio); a weather profile is a bundle of sub-profiles (cloud, precipitation, fog, wind, lightning, sound); a **profile group** lists profiles with weights plus ranges for transition time and hold time, and a weather zone plays a profile group as a scripted or random sequence; extension scripts bridge to third-party terrain and vegetation shaders.

### Complaints (reviews read 2026-12-02)

- Too complex: one reviewer counts hundreds of settings and a steep learning curve (they still liked the control).
- Cannot simply be added to an existing project: needs changes to render settings, skybox, sun and input; settings changed without notice; the old input system is required but not documented.
- Class design and docs called difficult; camera setup rules; grey snow, shadow and draw-order artifacts; FPS loss on old GPUs (fixed by the mobile and fast profiles).
- Demo did not run out of the box in URP without a material converter.
- One user got no reply from support; others praise fixes within a day.
- Older forum: a freeze from loading a cloud profile through `Resources.Load`, fog shadow artifacts, a second camera hiding the clouds.

## 6. Other products (one short sub-section each)

### 6.1 Azure[Sky] Dynamic Skybox
- Version 8.0.8, 2026-10-19, €32.20, Built-in and URP (no HDRP), needs Unity 2022.3.15+ for the 8.x line. https://assetstore.unity.com/packages/tools/particles-effects/azure-sky-dynamic-skybox-36050 ; forum https://discussions.unity.com/threads/azure-sky-dynamic-skybox.322773/
- **Unique: user-defined weather properties and an override (output) system.** The developer adds custom properties (float slider, colour, curve over the day, gradient over the day), grouped by category. They then appear in every weather preset. The sky controller blends them on weather change and writes the results into **any public field of any other component**, without code. Examples from listings: forest sound volume, terrain wetness.
- Global weather is a list of presets with automatic blended transitions. **Local weather zones** are listed on the controller in priority order.
- Events through a notification-centre class.
- Not aimed at mobile.

### 6.2 Expanse - Volumetric Skies, Clouds and Atmospheres
- Version 1.7.6, 2024-08-20 (no update for over two years), €36.79, HDRP only. https://assetstore.unity.com/packages/tools/particles-effects/expanse-volumetric-skies-clouds-and-atmospheres-in-hdrp-192456
- Physically based: up to 8 atmosphere layers, procedural volumetric clouds, a cheaper 2D cloud layer for cirrus, volumetric fog. Vendor claim: full sky under 0.7 ms on an RTX 2080 Ti. Leans hard on reprojection. Transparent objects need a special shader.
- It is a renderer, not a weather system. Little for our architecture.

### 6.3 Massive Clouds Atmos
- **Deprecated** on the Asset Store: no longer sold or supported. https://assetstore.unity.com/packages/tools/particles-effects/massive-clouds-atmos-volumetric-skybox-173160
- Was a screen-space volumetric sky that could be designed live per weather and time.

### 6.4 Tenkoku Dynamic Sky
- Version 1.2.2, last update 2020-05-22, now free. No URP/HDRP. Effectively abandoned. https://assetstore.unity.com/packages/tools/particles-effects/tenkoku-dynamic-sky-34435
- Historic interest only: accurate sun, moon and stars by date and place, with sliders for weather amounts (continuous parameters, no presets). The last point is from memory, not verified.

### 6.5 Altos (OccaSoftware, now part of Wayline)
- Version 7.18.0, 2026-08-17, €41.40, URP. https://assetstore.unity.com/packages/tools/particles-effects/altos-sky-and-clouds-for-urp-221227
- Three cloud layers (volumetric, high altitude, skybox), procedural sky, day/night, distance fog.
- **Unique: the weather map.** A 2D texture says where volumetric clouds may form. Since 1.11 (2022-11) it can be procedural and endless, with a pan velocity, a scale (how tightly clouds pack) and a value range that masks clouds out of some areas and forces them in others.
- Temperature or precipitation simulation: not found.

### 6.6 Sky Master ULTIMATE (ARTnGAME)
- Version 5.8.1, 2026-10-04, €63.48. The store table lists Built-in only; forum titles claim URP and HDRP versions (not verified). https://assetstore.unity.com/packages/tools/particles-effects/sky-master-ultimate-volumetric-skies-clouds-weather-25357
- A huge bundle: five cloud solutions for different budgets, ocean, real-time GI, weather effects. A forum post announces a **biomes system** that blends sky, weather, fog, water and lighting between areas (work in progress when posted; not verified as shipped).
- Lesson: breadth without a clean core. Not a model for architecture.

### 6.7 Atmospheric Height Fog (BOXOPHOBIC)
- Version 4.2.0, 2026-10-09, €18.40. https://assetstore.unity.com/packages/vfx/shaders/fullscreen-camera-effects/atmospheric-height-fog-optimized-fog-for-consoles-mobile-and-vr-143825
- A cheap analytic height fog with directional (sun) colour, noise, and fog **volumes that blend presets by distance**. Made for consoles, mobile and VR. Transparent materials need a shader function. (Feature details from memory; not verified today.)

### 6.8 "Stylized Weather" and Polyverse Wind
- **Stylized Weather System** (Unluck Software): version 1.0.2, 2026-04-22, €18.40, Built-in and URP, 4 reviews. A small particle pack (rain, snow, fog, wind) with a simple switcher. https://assetstore.unity.com/packages/vfx/particles/environment/stylized-weather-system-223439
- **Polyverse Wind** (BOXOPHOBIC): I could not open its listing. From memory: cheap vertex wind for low-poly assets driven by one global wind component and global shader values. Not verified.

### 6.9 The Vegetation Engine, now "The Visual Engine" (BOXOPHOBIC)
- Version 22.3.0, 2026-11-27, €41.40 (listed as 50% off €82.80), 171 reviews. https://assetstore.unity.com/packages/vfx/shaders/the-visual-engine-286827
- A shader framework for vegetation and props. Weather-relevant part: **"elements"**. An element is a mesh or particle placed in the world that paints an effect into the world instead of onto a material. Element kinds named in listings: colours/tinting, overlay (snow, sand, dust), wetness, cutout/alpha, motion interaction, motion direction, motion flow, wind power, size fade.
- Elements work with **layers**, so each material can choose which elements affect it.
- Also listed: seasons, local wind control, puddles, dynamic rain, advanced snow.
- How it works inside (elements rendered into top-down render textures around the camera, then sampled by all shaders): from memory, not verified.
- It has become the common target for weather assets: COZY, Enviro (by a user) and Drop-In Sky & Weather all feed wetness, snow and wind into it.

### 6.10 Rain Maker (Digital Ruby)
- Version 2.1.2, 2022-05-17, free, Built-in/URP/HDRP listed. https://assetstore.unity.com/packages/tools/particles-effects/rain-maker-2d-and-3d-rain-particle-system-for-unity-34938
- A small rain prefab that follows the camera: rain particles, mist, wind, looping sounds by intensity; one intensity slider. (Details from memory; not verified.) Shows the minimum useful rain feature: **one float in, everything else follows**.

### 6.11 Nature Renderer (Visual Design Cafe)
- The 2020 listing is deprecated and replaced by Nature Renderer 2021 and 2022. https://assetstore.unity.com/packages/tools/terrain/nature-renderer-6-perfect-details-on-your-unity-terrain-153552
- Wind: one **Global Wind** component sets wind for the scene. Settings: wind strength (mainly the gusts), wind speed, turbulence, and a gust noise texture (docs via search snippet). All its shaders read the same global wind.

### 6.12 New in 2025 and 2026

| Product | Date, price | Why it matters |
|---|---|---|
| **Downpour - Rain & Wet Surfaces** (JAMZEY), HDRP and URP, Unity 6 | Forum post 2026-11-25; price not seen. https://discussions.unity.com/t/1742703 | Makes a scene wet **without touching materials**; works on any shader. Porous surfaces darken and gloss up. Procedural or painted puddles with ripples. Drops slide on glass. Characters soak and dry under cover. **Shelter without colliders**: roofs and awnings keep things dry. Water flows down slopes and along gutters and curbs. Rain catches light from street lamps and neon. Five presets that blend. Editor shows a dry/wet preview, a forecast strip and **GPU cost per system**. How it is built is not explained. |
| **Drop-In Sky & Weather** (haVoila Studio), URP, Unity 6.3+ | 2026-10-25, $49.99; v1.4.0 on 2026-11-26. https://discussions.unity.com/t/1740029 | One object, no renderer feature. Fifteen presets that blend and a weather cycle. Rain and snow stop under roofs. Wet and snowy ground for Shader Graph. **A clock that can be driven from the network or a Timeline**, events, save and load. Vendor numbers at 1080p on an RTX 5080: whole sky about 0.85 ms (Low), 2.2 ms (Medium), 5.6 ms (High); main thread about 0.2 ms. Not for mobile. |
| SKYLOOM - Cloud and Weather System (MysticForge), URP | 1.0, 2026-11-05, €27.60 | Description did not load. |
| URP Dynamic Weather System; Weather VFX Pack; Time of Day & Weather System (URP); Weather & Climate System | 2026 listings | Small preset switchers. Not read. |
| Zephyr (Distant Lands) | Docs online; price and licence not seen | A shared wind field with wind zones as sources and blockers ("streets" is one of the examples). |

## 7. Unity's own tech

| Tech | What it offers | Use for us |
|---|---|---|
| **HDRP Volumetric Clouds** (Volume override) | Three control modes: Simple (presets Sparse, Cloudy, Overcast, Storm Clouds, or Custom curves), Advanced (one texture per cloud type plus a rain texture), Manual (own cloud map and LUT). **Cloud map channels: red = coverage, green = rain (darkens clouds), blue = cloud type.** LUT channels: coverage by height, erosion, ambient occlusion. Wind: global speed and direction that can follow the shared Visual Environment wind, with separate multipliers for cloud map, shape and erosion. Quality: primary steps (cost is linear), light steps, temporal accumulation with ghosting reduction. Cloud shadows have their own resolution, distance and opacity. Source: https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/volumetric-clouds-volume-override-reference.html | The cloud map channel layout and the "one global wind, per-layer multipliers" idea are easy to copy. |
| **Volume framework** | Every effect is a Volume override. Volumes blend by weight, priority and distance. Weather assets on HDRP mostly write into volume profiles. (General Unity knowledge.) | It is the same model as COZY biomes: weight, priority, blend distance. |
| **Visual Environment** (HDRP 17 / Unity 6) | Planet and wind settings moved to one shared place for fog, physically based sky and clouds. | One shared "world" block read by all sky modules. |
| **Physically Based Sky** | Optimised in Unity 6 so real-time sky updates are cheap (Unity blog). | Not our look; skip. |
| **Local Volumetric Fog** | Box volumes of fog with a 3D texture or a Shader Graph material, blended into the global froxel fog. (From memory; not verified today.) | Steam from manholes, mist in alleys as placed volumes. |
| **HDRP Water System** | Water decals are the recommended way to deform water from Unity 6. The water samples include a **Rain** sample that perturbs normals with a Shader Graph, and a Pool sample with ripples. Source: forum answers and HDRP sample docs. | Ripple approach for puddles. |
| **Shader Graph "production ready shaders" sample** (Unity 6, article 2024-07-09) | Rain and snow **sub-graphs that can be mixed per object type**: drops on top surfaces, drips down sides, puddles that build up on flat areas, rain ripples and wind ripples. Works in URP and HDRP. Source: Unity blog (activation.unity3d.com/blog/engine-platform/new-shader-graph-production-ready-shaders-in-unity-6). | A good breakdown of the wet-surface feature into small reusable shader pieces. |
| **VFX Graph** | GPU particles cannot hit physics colliders. Options are depth-buffer collision, signed distance fields, or a custom top-down depth map (what COZY 4 does). | Godot GPU particles have the same limit; same answers apply. |
| **Time Ghost** (Unity 6 HDRP demo, 2024-09) | Up to 12 million vegetation instances. A foliage control system for wind speed, variation and frequency. Plant health and age change the wind response (dry plants sway less). GPU-based vegetation collision. APV scenario blending for lighting changes. No weather system write-up found. | Wind response per material class. |
| **Fantasy Kingdom** (Unity 6 URP demo with Synty assets) | Shows GPU Resident Drawer, GPU occlusion culling, STP upscaling, APV, VFX Graph. No sky or weather breakdown found. | Stylized look reference only. |
| **URP** | Uses the same simple skybox as Built-in. No built-in volumetric clouds, volumetric fog or physical sky found for URP in 6.x docs. This is why the third-party market is strong on URP. | Godot Forward+ is closer to HDRP here: it already has volumetric fog and a sky shader. |
| **Unity 6.x additions** | I found no weather-specific engine feature in 6.1 to 6.5 notes. Not verified. | |

## 8. Patterns across products (include a comparison table of architectures)

### 8.1 What they all do

1. **One manager, global access.** A singleton that game code calls. COZY 4 softens it with interfaces.
2. **Presets on top, floats underneath.** A weather preset is a named bundle of target values. At runtime the truth is a set of blend weights and the continuous values they produce.
3. **A slow layer and a fast layer.** Fast: clouds, fog, particles, light, sound follow the weights within seconds. Slow: wetness, snow cover, temperature build up and decay over minutes. The slow layer is what makes weather feel real after the rain stops.
4. **Time of day and weather are separate axes.** Time gives the base look; weather tints or overrides parts of it (COZY Filter FX, Enviro weather overrides, Azure per-preset curves over the day).
5. **Global shader values** are the contract with materials: wetness, snow amount, wind direction and strength. Special shaders are optional extras, sold or bridged.
6. **Zones are volumes with weights.** Regional weather, indoor masks and audio dampening are all the same idea with different payloads.
7. **Events out, commands in.** Events: weather changed, hour/day passed, time-of-day block entered, lightning struck. Commands: set weather now, set with transition, queue next.
8. **Quality ladders.** Cloud technique is the main cost knob, from one texture to raymarching.
9. **Sync by state, not by seed.** Every network feature sends "time + active preset name". Nobody reproduces weather from a seed.

### 8.2 How they differ

| | COZY 3 / 4 | Enviro 3 | UniStorm | Weather Maker | Azure[Sky] |
|---|---|---|---|---|---|
| Core shape | Host + optional modules; 4 adds interfaces and a generic state-machine module | Manager + optional modules chosen by a configuration asset | One big system component with tabs | One prefab with many managers and many profile assets | Time controller + sky controller + weather controller |
| Weather unit | Weather Profile = duration, chance, tags, list of shared FX assets | Weather Type = override blocks per module | Weather Type asset = settings, particles, sounds; two groups (wet / dry) | Weather Profile = bundle of sub-profiles | Preset = values for built-in and user-defined properties |
| Runtime state | Weight per profile (dictionary); "current" = highest weight | One active type (blending during change) | One active type + global transition speed | Active profile, tweened fields | Blend between presets |
| What comes next | Weighted random with curve-driven chance effectors; rule graph in 4; lateral shifts | Zone probabilities (not verified) | Monthly rain odds → wet or dry group → conditions by season and temperature | Profile groups with weights and time ranges (not verified) | Preset list, automatic switching |
| Forecast | Queue of patterns; readable and editable; "forecast ahead" | None found | Next type and its hour; weekly example (not verified) | None found | None found |
| Second layer | Ambience module (own schedule) | none found | none | sound zones by time of day | none |
| Climate | Temperature, humidity; 4 adds pressure, UV, air quality, 4 seasons | Seasons, temperature, wetness, snow | Seasons, temperature, monthly odds | Not found | Not found |
| Materials | Curve-mapped global values; bridges | Global values + own terrain/uber shaders | Global rain/snow shading | Extension scripts to third-party shaders (not verified) | Any property of any component via override system |
| Regional | Biomes: global/local, weight, priority, blend distance, own module copies | Zones (one type at a time) + effect removal zones | None found | Weather zones on colliders + null zones | Local zones in priority order |
| Indoors | Tag volume kills particles; fog-cull material; 4: top-down render blocks VFX | Effect removal zones | API switches for effects and sounds | Null zones, sound dampening prefabs | Not found |
| Lightning | Thunder FX; 4: attractors with strike events | Lightning module | Procedural, hits objects by layer, can start fires | Bundled Procedural Lightning | Yes, basic |
| Network | Link: state packet over a transport interface | Not verified for v3 | Photon PUN 2 example | Mirror built in | Not found |
| Save | JSON; 4: `ISaveable` + save string | Not found | Example save system | Not found | Not found |
| Main complaint | Lighting tuning; many paid add-ons; paid rewrite | Tuning; pipeline and version breakage | Breaks on new Unity; code quality | Too many settings; invasive setup | Not read |

### 8.3 Which architecture users seem to like most, and why

Evidence is thin: the ten newest reviews per product plus forum threads. With that caveat:

- **COZY's shape gets the warmest feedback.** Reasons users give: it looks right quickly from presets, the editor UI is clear, setup is easy, modules can be left out. Its complaints are about lighting defaults and pricing, not about structure.
- **Weather Maker and UniStorm show the cost of the other shape.** A large system with every feature switched on draws three repeated complaints: too many settings, it cannot simply be added to an existing project, and the code is hard to follow.
- **Enviro 3 sits between.** Users like the result and the modularity, but spend their time tuning fog and fixing pipeline setup.
- Across all four, the thing that breaks trust is **renderer coupling**: each Unity or pipeline update breaks sky, cloud or fog passes. The simulation side (time, weather choice, climate) almost never appears in bug reports.

What this suggests for a plugin: keep the **simulation core** (time in, state out) free of rendering code, and keep each renderer piece a thin, replaceable consumer. COZY 4 moved in exactly this direction (interfaces for the simulation modules, one renderer feature for drawing), and Enviro's "server configuration with only time and weather modules" shows the same split.

### 8.4 The gap all of them leave: determinism

None of the products documents a seed, a seekable evaluation, or frame-rate independence of the slow layer:
- Weather choice uses random picks at timer end; the timer is advanced by frame delta.
- Wetness and snow are accumulators; COZY 3's docs even word the rate as per frame.
- Thunder strikes are random in time and place.
- Sync is by periodic state packets with a tolerance (COZY Link: active profile name only, weights not synced).

For replays we need the opposite: the forecast as a pure function of (seed, day index), and the slow layer either in closed form or integrated on the fixed tick and stored in the replay.

## 9. Idea candidates

| # | Idea (one line, phrased as something our plugin could do) | Seen in | Why it might fit us | Risk or cost |
|---|---|---|---|---|
| 1 | Run with zero modules; every feature (clouds, rain, wetness, audio, lightning) is an optional module node | COZY 3/4, Enviro 3 | Reusable plugin; Steam Deck preset can drop modules | Needs a clear module contract early |
| 2 | Split a headless simulation core (time in, weather state out) from all rendering consumers | COZY 4 interfaces, Enviro server configuration | Fits our sim/presentation split and replays; core is testable | More up-front design |
| 3 | Let the host game supply the clock through an interface instead of owning time | COZY 4 `ITimeModule`, Drop-In network/Timeline clock | Our day/night cycle and replay time already exist | Must define seek and pause semantics |
| 4 | Fixed evaluation phases each tick: reset → compute weights → resolve parameters → push to shaders → notify | COZY 3/4 | Makes module order explicit and debuggable | Small |
| 5 | Model the true state as a weight per weather profile; "current weather" is only the highest weight | COZY 4 | Transitions and zone blends become the same maths | Game code must not assume one active weather |
| 6 | Weather profile = duration range + chance + tags + list of shared effect resources | COZY | Small data assets; effects reused across weathers | Artists must learn two levels |
| 7 | Each effect resource implements one call, `play(weight)`, so custom effects are a subclass | COZY 4 FX profiles | Clean extension point for other games | Weight-only input may be too little for some effects |
| 8 | Per-effect remap curve from weather weight to effect weight (clouds first, rain later, puddles last) | COZY FX transition curve | Cheap way to get believable build-up and decay | More curves to author |
| 9 | Weather tints the time-of-day look (saturation, value, colour multiply) instead of replacing it | COZY Filter FX | Avoids a preset matrix of weather × time; good with AgX | Extreme looks (storm at noon) may need overrides |
| 10 | Generic "timed profile state machine" base reused for weather, ambience and music | COZY 4 `CozyStateMachineModule<T>` | One tested scheduler; one place to make seeded | Abstraction cost |
| 11 | A second, lighter ambience layer with its own schedule (steam, blowing litter, pollen, fireflies) | COZY Ambience | City life detail without new weather types | Extra particles on Deck |
| 12 | Forecast as a readable queue of (profile, start, duration) that the game can show and can append to | COZY, UniStorm | UI forecast; missions can force weather; trivial to derive from a seed | Queue edits must be recorded for replays |
| 13 | Transition rules per profile: must follow / must not follow / less likely, by profile or by tag | COZY 3 forecast modifier, COZY 4 rule graph | Stops silly jumps (clear → thunderstorm) | Rule authoring UI |
| 14 | An editor check that flags dead ends, unreachable profiles and self-loops in the forecast graph | COZY 4 Forecast Window | Cheap safety net for designers | Editor tooling time |
| 15 | Chance effectors: a curve over a climate variable multiplies a profile's base chance; custom effector as a resource | COZY WRC | Seasons and time of day shape weather with data only | Harder to predict outcomes; needs a preview |
| 16 | Two-step pick: first roll wet or dry from a per-season odds curve, then pick a type inside the group | UniStorm | Very easy for designers to reason about | Coarser than effectors |
| 17 | Lateral shift: swap to a sibling profile when a condition flips (rain ↔ snow) without resetting timers | COZY 4 | Clean handling of temperature edges | Only matters if we ship snow |
| 18 | Slow-state layer: wetness, puddle level and snow cover as separate values that lag behind the rain | COZY Climate, Enviro, TVE | Wet streets after rain are a big visual win at street level | Must be closed-form or fixed-tick for replays |
| 19 | Publish a small fixed set of global shader values (wetness, puddles, snow, wind vector, gust, rain intensity) as the material contract | All | Works with any shader; cheapest path on Deck | Names become a stable API; never rename |
| 20 | No-code mapping table: input (time, season, wetness, …) → curve or gradient → material or global parameter | COZY Interactions | Designers hook props to weather without scripts | Per-material edits cost CPU; prefer globals |
| 21 | Game-defined weather properties: declare a custom float/colour, author it per profile, get it blended | Azure[Sky] | Lets a game add "grip multiplier" or "crowd density" to weather | These are gameplay values: must come from the sim side, not from visuals |
| 22 | Zones as volumes with weight, priority and blend distance, carrying overrides for any module | COZY biomes, Azure, Weather Maker, HDRP volumes | One concept for districts, tunnels, plazas | Blend maths across many overlapping zones |
| 23 | Mask zones that remove rain, fog and wind inside boxes, and duck outdoor audio | Weather Maker null zones, Enviro effect removal zones | Simple, robust for shops, garages, underpasses | Manual placement in a dense city |
| 24 | A top-down depth capture around the anchor that stops GPU rain under roofs and awnings | COZY 4 FX Blocking, Downpour shelter, Drop-In | No per-building setup; also gives a "dry under cover" mask for wetness | One extra render; update rate and resolution to tune on Deck |
| 25 | An anchor ("track point") separate from the camera for particles, audio and zone weights | COZY 4 Track Point | Fits `player_id`, split screen, replay and clip cameras | Need one anchor per view, not one per scene as in COZY |
| 26 | Lightning attractors: placed points that can be struck and emit a strike event with position | COZY 4, UniStorm object strikes | Rooftop antennas, a gameplay hook for wipeouts | Strike timing must be seeded and sim-side if gameplay reads it |
| 27 | Bias random lightning to land inside the view some percent of the time | COZY 3 Thunder FX | More drama per strike; cheap | Purely cosmetic; keep off the sim |
| 28 | Wind model with heading + variance, speed + variance, gust power and frequency, exposed as one vector | COZY 4 `IWindModule`, Nature Renderer | One source for flags, trees, rain slant, litter, audio | Must be a function of time and seed |
| 29 | A shared wind field with local wind zones as sources and blockers, queryable at a world position | Zephyr, HDRP global wind | Street canyons and gusts around corners suit a city | Field cost; start with global + zones only |
| 30 | Time-block sky authoring: pick looks at dawn, day, dusk, night; engine blends; several variants per block picked by seeded chance | COZY Blocks | Artists avoid gradients; a different sunset each day | Seeded pick per day needed |
| 31 | Preset + per-setting override workflow for atmosphere looks, with a browser that previews them | COZY 4 | Fast look-dev | Editor UI work |
| 32 | Cloud layer driven by a weather map texture (coverage, rain, type channels) that pans with wind | HDRP clouds, Altos | Coverage ties directly to the weather weight; pan is a pure function of time | Volumetric clouds are costly; a 2D layered version first |
| 33 | Cloud technique ladder as a quality setting: single texture → layered 2D → raymarched | COZY styles, UniStorm, Weather Maker performance profiles | Deck gets 2D; desktop can go up | Looks must match across tiers |
| 34 | Cloud shadows on the ground that match the cloud layer (projected texture) | UniStorm, HDRP, Plume | Big sense of weather at street level for little cost | Must scroll in sync with the cloud layer |
| 35 | Wet surfaces as a screen-space pass over the G-buffer, so no material needs editing | Downpour | Whole city gets wet at once; plugin stays shader-agnostic | Forward+ in Godot has limited G-buffer access; needs a spike |
| 36 | Small mix-and-match shader includes for wetness: top drops, side drips, puddle fill, rain ripples, wind ripples | Unity Shader Graph sample | Pay only for what a material class needs | Each material must opt in |
| 37 | World-space painted masks ("elements") for puddles, snow-free spots and local wind, with layers | The Visual Engine | Art-directed puddles at skate spots | Extra render target; authoring tools |
| 38 | Events for game code: weather changed (old, new), time block entered, effect started/stopped, lightning struck; plus no-code listener nodes | COZY, UniStorm, Enviro | Clean query and reaction surface | Event order must be deterministic |
| 39 | Tags as flags on profiles (rainy, stormy, foggy, windy) for simple game queries | COZY 4 `WeatherTag` | "Is it raining?" without knowing profile names | Tags hide intensity; also expose floats |
| 40 | Save and load as a plain string per module, so the host save system owns the file | COZY 4 `ISaveable` | Fits any game; fits replays | With a pure function of time and seed, most state needs no saving at all |
| 41 | Module hook for time jumps (skip, seek, sleep) so slow state lands on the right value | COZY 4 `ISkippable` | Replay seeking needs exactly this | Each module must implement it honestly |
| 42 | Editor readouts: per-system GPU cost, dry/wet preview toggle, forecast strip, setup checks | Downpour, COZY 4 | Keeps the 14 ms budget visible; fewer setup mistakes | Tooling time |
| 43 | Adaptive ambience and music: tracks and loops chosen by weather, zone and time with the same chance rules; indoor dampening | ReSound, Weather Maker, UniStorm mixer | Rain on asphalt vs under an awning sells the city | Audio system dependency |
| 44 | One master "storm intensity" float that drives a minimal rain setup end to end | Rain Maker | A first vertical slice in days | Too simple long-term; keep as a debug control |

## 10. Not verified / open questions

- **Asset Store descriptions did not load.** Feature lists for Enviro 3, Weather Maker and UniStorm come from forum first posts (2012 to 2023), reviews and search snippets, and may be out of date.
- **Enviro 3 internals** (module list, zone probabilities, API names, global shader names, networking in v3, save/load): from memory or not found. The official manual is a PDF in the package.
- **Weather Maker internals** (manager list, profile groups as scripted sequences, extension scripts, how performance profiles are structured): from memory of older versions. The "weather manager scripted sequences" named in the brief could not be confirmed.
- **UniStorm weather zones**: I found no evidence that they exist. The weekly forecast example is from a search snippet only. Lightning "physics" is confirmed only as strikes on objects by layer and a fire effect by tag.
- **COZY Radar**: the docs page is a placeholder. What regional weather it computes is unknown. It is not listed among COZY 4 extensions.
- **COZY prices for add-on modules** and the content of "COZY Pro": not read.
- **COZY accumulation "per frame"**: taken from the wording of one docs line; whether it is really frame-rate dependent is unknown.
- **COZY 4 FX Blocking**: resolution, range, update rate and cost are not documented. The docs page looks unfinished. Whether it also masks fog or audio is unknown.
- **COZY 4 pages that returned no body**: Render Feature, Events, Inject a Shader, Build a Custom FX Profile.
- **Seeds and determinism**: absent from every page I read. Absence in docs is not proof; source code was not inspected.
- **Sky Master ULTIMATE** pipeline support and biomes system; **Polyverse Wind** listing; **Atmospheric Height Fog**, **Tenkoku**, **Rain Maker** and **The Visual Engine** feature details: partly from memory.
- **Unity 6.1 to 6.5**: no weather-specific engine additions found; I did not read every release note. Time Ghost and Fantasy Kingdom have no public sky or weather breakdown that I could find.
- **Performance numbers**: only vendor claims exist (Expanse, Drop-In Sky & Weather), all on high-end desktop GPUs. Nothing for Steam Deck class hardware.
- **Review sampling**: only the first page (about ten newest reviews) per product was read. Relative dates ("6 months ago") are relative to 2026-12-02.
- Open question for us: can the slow layer (wetness, puddles, snow) be written in closed form over the forecast, or must it be integrated on the fixed tick and carried in replays?
- Open question for us: is a top-down depth capture affordable on Steam Deck in a dense city, and can it double as the wetness shelter mask?

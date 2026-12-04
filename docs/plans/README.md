# Rheo plan

**Rheo** (named Overcast until revision R4, TQ-19): our own Godot plugin for the sky, the time of day and a full dynamic weather system. It is developed in its own repository (`~/Repos/godot-rheo`) and installed into `game/addons/rheo/`. Since interview 21 the same plugin also holds **water**: one shared fluid field with water surfaces, splashes, jets, spills and blood (AQ-09). The water plan was merged into this folder on 2026-12-03 (AQ-34). Since interview 22 the field also carries **gas and fire**, and the sky's clouds are baked with our own fluid solver.

- **Status:** concept agreed 2026-12-02. The repository exists since 2026-12-03 and holds these plans only; no commit yet. Interview 24 chose the stack (Rust on gdext), the licence (Apache-2.0) and the exact [repository layout](repository_layout.md) (WT-001).
- **Two repositories.** This plan and interviews 20 to 24 live in the plugin's repository (TQ-20). Paths such as `game/…`, `native/…` and `docs/plans/mbnb-v1/…` are in the game repository, `~/Repos/meat-bones-n-boards-game`. Game tasks say so in their `where` field.
- **Interview log:** [interviews/20_weather_system.md](../interviews/20_weather_system.md): 11 rounds and revisions R1 to R4, 36 decisions (`WX-01` to `WX-36`).
- **Water interview log:** [interviews/21_water_system.md](../interviews/21_water_system.md): 10 rounds, 38 decisions (`AQ-01` to `AQ-38`), agreed 2026-12-02.
- **Gas and fire interview log:** [interviews/22_fluid_field_gas.md](../interviews/22_fluid_field_gas.md): 5 rounds and two revisions, 18 decisions (`FQ-01` to `FQ-18`), agreed 2026-12-03; revision R2 on 2026-12-04.
- **Technical interview log:** [interviews/23_overcast_technical.md](../interviews/23_overcast_technical.md): 4 rounds and revisions R1 to R7, 27 decisions (`TQ-01` to `TQ-27`), agreed 2026-12-03. The engineering contract is the [technical spec](technical_spec.md).
- **Stack and layout interview log:** [interviews/24_stack_and_layout.md](../interviews/24_stack_and_layout.md): 16 rounds, 31 decisions (`RQ-01` to `RQ-31`), signed off 2026-12-03. The file-by-file layout is [repository_layout.md](repository_layout.md).
- **Examples:** the [examples catalogue](examples.md) lists every example scene (`EX-nnn`) and the task that builds it (TQ-22 to TQ-25).
- **This plan does not use the repo's task tooling.** No `WP-` ids, no `tools/plan/` scripts, no board, no dispatch table. Tasks here have `WT-` ids and their own short format.

## The concept in short

| Topic | Decision | ID |
|---|---|---|
| Scope | One plugin owns time of day, sun, moon, sky, clouds, fog and weather | WX-03 |
| Stages | **Stage 1** (time, sky, clouds, fog) ships in v1 and unblocks WP-8001. **Stage 2** (weather) is switched on after v1 | WX-02, WX-03 |
| Core idea | Weather is a pure function of a seed and a time: an integer-only core builds a timeline; nothing depends on frame rate. No store product does this | WX-10, WX-14 |
| World clock | Time of day and weather come from the game's saved clock (one time sync at multiplayer join) and a fixed seed, the same for every player in a session (WX-14 revised). Spells last 5 to 15 minutes; a mild spell may run across midnight and then lasts up to 30 (WX-36). Day 0 is 2027-06-01 on a real calendar, which gives the season (WX-31). No picker, no freeze | WX-07, WX-14, WX-15, WX-31, WX-36 |
| Physics | Weather always affects physics: grip, wind forces, lightning strikes, hazards. One adapter in `game/sim/weather/` reads the core | WX-01, WX-10 |
| Fairness | Leaderboards exist only for spots, and each spot has one authored condition | WX-05 |
| Model | Preset weights on top; a small state (cloud, fog, wind, rain, snow, dust, thunder) and a slow surface state underneath. Presets are modular table entries with schedule data and tags; temperature is in °C with a °F display setting; the forecast returns `RheoSpell`s | WX-17, WX-32 to WX-35 |
| Weather types | Clear, partly cloudy, overcast, rain, thunderstorm, fog, gale, snow and frost, heat wave, haze, smog and dust | WX-18 |
| Clouds | Ray-marched volumetric clouds on every preset, no 2D fallback; one cloud map feeds sky, shadows, fog, rain and ambient light | WX-20 |
| Cloud layers | Every layer, cirrus included, is ray-marched from the field with its own altitude band and cross-section profiles; no 2D layers | WX-28 |
| Cloud styles | A style is a full custom GLSL shader against Rheo's interface; Rheo ships a physically based and a painted, anime-style style (EX-106) | WX-29, WX-30 |
| Surfaces | A screen-space wetness pass is spiked first; a shader include, puddle decals and a material registry are the fallback | WX-21 |
| Cover | A baked top-down map, hand-placed volumes, and a live capture for moving cover | WX-22 |
| Rain and snow | Stateless streaks on every preset, engine particles on top for High and up | WX-23 |
| Shape | GDScript and shaders, Forward+ only; a plain state object wrapped by a rig node; the always-on `Rheo` singleton is the access point for game code | WX-12, WX-27, RQ-38 |

## Water in short

| Topic | Decision | ID |
|---|---|---|
| Scope | Harbour, the plaza fountain with timed jets, a new flood channel down to the harbour, puddles and wet streets; splashes and wakes, hydrant jets, the water tower spill, blood | AQ-01, AQ-02, AQ-22, AQ-23, AQ-35 |
| One plugin | Water is a set of modules in Rheo, with one shared field. This folder holds both plans | AQ-09, AQ-34 |
| Core idea | One fluid field in a window that follows the view, plus fixed containers in one atlas, read by many outputs: water, streets, particles, fog, litter. Three solver layers: ripples, velocity, and shallow-water flood patches | AQ-07, AQ-13, AQ-14, AQ-15 |
| Gameplay | Water shapes gameplay: floating, drag, currents, jets that launch, skip and skim, soft landings. Wet grip and puddle drag follow after v1 | AQ-03, AQ-05, AQ-18, AQ-20, AQ-37 |
| Determinism | Gameplay water is authored shapes plus spills baked offline, as game code fed by plugin data. The field only decorates and is never read back | AQ-06, AQ-17 |
| Fairness | Free roam is live. A ranked spot run starts from the spot's fixed water state | AQ-10 |
| Replays | Same events, same feel: the field steps on simulation time and is rebuilt from recorded events. A replay holds no field data | AQ-11 |
| Scoring | New specials: skip chain, big splash, carried, swept away, jet launch | AQ-19 |
| Look | Stylized with real depth; reflections from probes and the sky; caustics; an underwater view with a waterline | AQ-08, AQ-24, AQ-25, AQ-26 |
| Hero moments | Baked sequences plus ballistic particles; a slow-motion beat for a big splash | AQ-27, AQ-30 |
| Blood | Smears, a slow-motion pool at the X-ray, dye in water. On by default, with off and a colour swap | AQ-28, AQ-29 |
| Ground map | One baked top-down map of height and obstacles, shared with the cover map. No live capture for water | AQ-16 |
| Shape | GDScript and compute shaders, no native code; explicit authoring nodes and presets. Revised: the environment physics module is C++ (TQ-13); since interview 24 all CPU-side code is Rust (RQ-03) | AQ-31, RQ-03 |
| Low tier (the Deck) | The live field, smaller and at a lower rate, with fewer readers. Tiers are low, medium, high, very high and ultra | AQ-12, RQ-39 |
| Stage | All of water ships in v1, except wet ground, which waits for stage 2. Four spikes run first | AQ-32, AQ-33, AQ-37 |

## Gas, fire and the fluid sky in short

| Topic | Decision | ID |
|---|---|---|
| One field | The shared field carries gas as well as water, in upright containers that turn toward the view. Gas is drawn without volumetric fog, so it shows on the Deck | FQ-01 |
| Gas effects | Steam, crash dust, smoke and fire, all in v1 | FQ-01 |
| Sky | Cloud maps are simulated offline with our solver, looped, picked by seed and time, and ray-marched. The sky stays the same for everyone | FQ-02, FQ-04 |
| Gameplay | Fire and steam change gameplay as game code; smoke and dust are looks only. The GPU field is never read back | FQ-05 |
| Steam | Timed, learnable vents that push and launch | FQ-09 |
| Fire | Set pieces, crash fires and a burning ragdoll. It spreads over flammable objects and a coarse ground grid, capped, burns out, resets on retry; water puts it out | FQ-06, FQ-10, FQ-12, FQ-13, FQ-15 |
| Wind | Each spot has a fixed wind that steers fire spread; it does not push bodies | FQ-17 |
| Burns | One whole-body burn value with a few grades that adds score; bones unchanged. Body burning visuals on by default, with an off switch | FQ-08, FQ-11, FQ-14 |
| Proof and order | WT-031 also measures gas; the Deck fallback is decided on its numbers: gas cards capped, then water without refraction, then the filter pressure step. Fire is built last | FQ-03, FQ-07, FQ-18, FQ-16 |

## The technical foundation in short

The full contract is the [technical spec](technical_spec.md). Where it and a task disagree, the spec wins; an agreed decision wins over both.

| Topic | Decision | ID |
|---|---|---|
| Languages | All CPU-side code is Rust on the `godot` crate (gdext `=0.5.6`, `api-4-7`, edition 2024, toolchain 1.100.0); the GPU work is GLSL compute and Godot shaders; GDScript is thin glue and tests only. No C++. Game-only maths that needs floats goes into `native/mbnb/` | TQ-04, TQ-13, RQ-03, RQ-04, RQ-14 |
| Environment physics | Water volumes, jets and vents, spills and valves, and fire are plug-and-play rules in the plugin. An adapter uses only `PhysicsServer3D`, so they work with any Godot physics server. Games add their own rules through an extension API (events, queries, state, custom rules) | TQ-11, WT-084 to WT-088 |
| Rule maths | Integer rules in Rust (`rheo_sim::rules`), identical on every platform; clippy deny lists ban float maths in `rheo_sim`; physics-step determinism is the server's job. GDScript measured several times too slow. One implementation, no GDScript copy | TQ-12, TQ-13, TQ-15, RQ-16, WT-090, WT-089 |
| Our game's build | The game vendors Rheo's release libraries through Git LFS, pinned by SHA-256, and builds no Rust. Releases carry, for Windows, macOS and Linux, the release libraries plus editor-enabled ones in `bin/debug/` | RQ-05 (revises TQ-14), RQ-41, WT-091 |
| Architecture | A Cargo workspace: `rheo_sim` (pure, no `godot` dependency: core, data, rules), `rheo` (the cdylib with every runtime module), `rheo_editor` (feature `editor`), `rheo_itest`, `xtask`; a checked dependency rule. No `rules/` folder. The game's simulation may use `RheoCore` and the physics adapter's API | TQI-001, TQ-11, RQ-06, RQ-22, RQ-23 |
| Data | One container, `.ovcd`, with kinds `WVOL`, `FCON`, `SPIL`, `FIRE`, `SPOT`, `GRND`, a SHA-256 and provenance | TQI-003, WT-077 |
| GPU field | One frame driver, a shared kernel library, a format probe, gathered inputs (no float atomics), fixed steps with interpolation, view slots for play and clip export | TQI-005 to TQI-010, WT-078 |
| Solver | Red-black relaxation for pressure by default, with obstacle cells as walls; a warm-started filter step, half-resolution pressure, downhill flow and a cheap floater mode are measured in WT-031 and adopted per tier only where they pay | TQ-16, TQ-17, TQ-18 |
| Examples | An `examples/` project with one numbered, copyable scene per example, built with its module and run as image and cost tests; new families: open water, snow and sand, mud and lava, ground mist | TQ-22, TQ-23, TQ-25, WT-092 |
| Two frontiers | The game-side tasks move to the game's plan; this plan keeps the plugin and mirrors each game feature as an example (handover below) | TQ-24 |
| Floating things | Non-scoring things float and drift with the live field on the GPU; never read back, never in the simulation | TQ-01, WT-082 |
| Budgets | Deck GPU 6 ms for Rheo, split per module (clouds 1.8, sky 0.5, field 1.0, water 1.2, gas 0.9, splashes 0.6); 128 MB; 0.5 ms main-thread CPU | TQ-02, TQI-013 |
| Spot state | One `SPOT` file per spot, named in the replay header | TQI-015, WT-080 |
| Replays | A cosmetic event track lets scrubbing and seeking rebuild the field | TQ-09, WT-083 |
| Network | Fires, hydrants, valves and spills are the owner's world events; late joiners fast-forward | TQ-08 |
| Tests | cargo-nextest, proptest, insta, doctests; `rheo_itest` (Rust and GDScript tests) in headless Godot; GPU tests on a local device, with results recorded per machine (evidence protocol) | TQ-03, TQ-05, RQ-15, RQ-60, WT-079 |
| Layout | One Godot project at the repository root; every directory and file is listed in [repository_layout.md](repository_layout.md); tooling is `cargo xtask`; Git LFS from day one; generated noise and audio, no downloaded assets; licence Apache-2.0 | RQ-01, RQ-02, RQ-07 to RQ-12, RQ-31 |
| Editor | A main-screen "Rheo" studio, a bottom bake panel, inspector shortcuts and gizmos; time and weather are `RheoRig` properties saved as the authored start | RQ-24, RQ-25 |
| Platforms | Measured on the Apple Silicon Mac only; other back ends are built but read "not run: no machine". Linux correctness runs on software Vulkan in a manual CI run; push CI is Linux only, Windows and macOS by hand. Intel Macs best effort | TQ-05, TQ-07, TQ-21, TQ-30, RQ-67 |
| Clouds | A bare ray-march cost probe before WT-005 | TQ-06, WT-081 |

## Open risks

1. **Volumetric clouds on the Steam Deck (WX-20).** Stage 1 ships in v1, and v1 must hold 60 fps on the Deck with a GPU frame of 14 ms or less (render §3). Published figures on hardware of the Deck's class are about 1.2 ms (Horizon Zero Dawn, PS4) and about 1.7 ms (Red Dead Redemption 2's clouds, PS4), both after heavy optimisation ([research 14](research/14_unreal_volumetric_clouds.md) §1.12); nothing was measured on a Deck. There is no fallback by decision. WT-081 and WT-005 measure the cost early; if it does not fit, the question comes back to the user. Only a Mac exists to measure on, so this stays open until a Deck does (TQ-05).
2. **The screen-space wetness pass may not work under Forward+ (WX-21).** Research 03 expects that a post pass cannot change how a surface was lit. WT-013 decides.
3. **Weather physics changes the base skating feel.** No skate game ships it. WT-021 finds the limits before anything is built.
4. **No look spike (7.4).** The sky's look is first judged inside the real stage 1 (WT-004, WT-005), so rework there is possible.
5. **Every cost is unmeasured.** No product publishes Steam Deck numbers. WT-007 builds the cost table. Only Mac figures can be taken (TQ-05).
6. **All of water is in v1 (AQ-33).** 32 of the 34 water tasks are needed for v1, next to stage 1 with its volumetric clouds. Clouds and water share the Deck's 14 ms frame. WT-031 measures the field early; the sum is known only when WT-007 and WT-047 have their tables.
7. **Compute shaders on Metal and on the Deck are unproven for us (AQ-13).** The Godot compute water addons that exist report tests on Windows only (research 09). There is no fallback tier by decision. If WT-031 fails, the parked ideas AQI-018 and AQI-020 go back to the user. Since TQ-05, only Metal is measured; Vulkan, D3D12 and the Deck stay untested.
8. **Water physics changes the skating and the scores (AQ-03).** Five new specials, soft landings and the skip rules each need golden replays and a leaderboard epoch (WT-056). WT-033 finds the limits first.
9. **A baked spill must match its picture (AQ-06).** WT-034 proves the round trip before WT-040 and WT-054 are built.
10. **New world content is not in the world spec yet (AQ-22, AQ-23, AQ-35).** The flood channel, breakable hydrants and fountain jets are revisions that are written with their tasks (see "Pending game-plan revisions for water").
11. **v1 water leaves the ground dry (AQ-37).** A hydrant or the tower spill floods the street and drains away, but no wet street stays behind until stage 2. If that looks wrong in WT-059 or WT-060, the question comes back to the user.
12. **Some water research is thin.** Research 11 rests mostly on search summaries, and research 06 to 10 mark several product details as unverified. Each file says which claims were read at the source.
13. **v1 grew again (FQ-01, FQ-16).** Gas, a baked sky, steam vents and fire with spread and burns come on top of stage 1 and all of water. Fire is last in line and is the first thing that can slip.
14. **Clouds, water and gas share the Deck's 14 ms frame. The order of what gives way on Low is agreed (FQ-18), but no Deck has measured it.** On the M1 through MoltenVK, WT-031 measured field, water and gas at 2.4 to 4.8 ms against their 3.1 ms. Smoke cards are overdraw-bound and worst with a close camera. FluidNinja's own Deck fog demo is quoted at 45 FPS (research 12), though its engine and scene differ from ours. TQ-02 caps Rheo at 6 ms of the 14 ms, split per module.
15. **Free-spreading fire is new simulation (FQ-10, FQ-12).** It needs integer rules, caps, golden replays and an epoch.
16. **Burns reopen the signed-off injury model (FQ-08).** The revision to interview 03 is written in WT-073.
17. **Rheo's 6 ms leaves the game 8 ms on the Deck (TQ-02).** The game's own scene cost is not measured either.
18. **Rheo ships a Rust library (TQ-13, RQ-03).** Its repository needs a build and a release on three platforms; our game vendors the release libraries (RQ-05). The x86_64 builds need AVX2 (x86-64-v3, RQ-17). The library's own cost at the caps is unmeasured until WT-089.
19. **Mac only (TQ-05).** No other GPU is measured before v1; the user accepted the risk. One engine detail is unverified: whether work queued in `frame_pre_draw` is drawn in the same frame (WT-078). A changed global never refreshes the sky's radiance; a sky material uniform does (E24, WT-081). Mac per-pass timestamps are unreliable (E25).

## Assumption to confirm

Stage 1 varies **cloud cover and fog** in v1 (clear to overcast, haze) as sky moods with no rain and no physics. "No weather in v1" (A-04) is read as: no precipitation, no wetness, no physics effect. If v1 should have a fixed sky instead, WT-005 and WT-006 keep the cover constant.

## How this plan works

```
research/  ->  ideas/  ->  interview  ->  ACCEPTED.md or DISCARDED.md  ->  tasks/
```

1. **Research** collects what other weather systems and games do. Nothing was installed, bought or run.
2. **Ideas** are written from research results. Each idea has a stable id (`WI-nnn`), names its source and has a status.
3. **The interview** works through the ideas with the user. Every round is logged.
4. Each worked-through idea lands in [ACCEPTED.md](ACCEPTED.md) or [DISCARDED.md](DISCARDED.md), with the reason and the round that decided it.
5. **Tasks** are written from accepted ideas only. Each task names the ideas it builds, and each accepted idea names its tasks.

To change a decision, log a new round or a revision in its interview (20, 21, 22 or 23) first, then update the ledgers, the idea status and the tasks.

## Ids

| Prefix | Meaning | Lives in |
|---|---|---|
| `R0n` | A research file; `R01#4` is idea candidate 4 in research 01 | `research/` |
| `WI-nnn` | An idea | `ideas/` |
| `WX-nn` | An agreed decision | `docs/interviews/20_weather_system.md` |
| `AQI-nnn` | A water idea | `ideas/08` to `ideas/13` |
| `AQ-nn` | An agreed water decision | `docs/interviews/21_water_system.md` |
| `FQI-nnn` | A gas, fire or fluid-sky idea | `ideas/14` |
| `FQ-nn` | An agreed gas, fire or sky decision | `docs/interviews/22_fluid_field_gas.md` |
| `TQI-nnn` | A technical-foundation idea | `ideas/15` |
| `TQ-nn` | An agreed technical decision | `docs/interviews/23_overcast_technical.md` |
| `RQ-nn` | An agreed stack, dependency, asset or layout decision | `docs/interviews/24_stack_and_layout.md` |
| `WT-nnn` | A task; `WT-031` to `WT-064` are the water tasks, `WT-065` to `WT-076` the sky bake, gas and fire tasks, `WT-077` to `WT-091` the technical-foundation tasks, `WT-092` to `WT-096` the examples project and the families added in revision R5, `WT-097` the CI overhaul | `tasks/` |

Ids are never reused or renumbered. A task with `status: moved` is game work that now lives in the game plan as the `WP-` task its file names (TQ-24); its `WT` id is retired. Idea status values: `accepted` (with its tasks) · `accepted-later` (wanted, not in the first weather version) · `discarded` · `merged into WI-nnn`.

## Research

| File | Covers |
|---|---|
| [01_unreal_fab.md](research/01_unreal_fab.md) | Ultra Dynamic Sky and Weather in depth; Sky Creator, Infinity Weather, Weather Dynamics and others; Epic's own pieces |
| [02_unity_asset_store.md](research/02_unity_asset_store.md) | COZY 3 and 4, Enviro 3, UniStorm, Weather Maker and others; Unity's own tech |
| [03_godot_ecosystem.md](research/03_godot_ecosystem.md) | Godot addons, the engine features a plugin builds on and their limits, plugin shapes |
| [04_games_and_techniques.md](research/04_games_and_techniques.md) | Shipped games, skate games and weather, rendering techniques, simulation models, weather as gameplay, accessibility |
| [05_cloud_techniques.md](research/05_cloud_techniques.md) | Cloud techniques, with GTA 6 and Red Dead Redemption 2 as references (asked for in round 7) |
| [06_fluidninja.md](research/06_fluidninja.md) | Water. FluidNinja LIVE and VFX Tools in depth: the reference the user likes. Corrected 2026-12-03: objects do float on its water (TQ-01) |
| [07_unreal_fab_water.md](research/07_unreal_fab_water.md) | Water. Unreal's own water, Fluid Flux and other Fab products |
| [08_unity_water.md](research/08_unity_water.md) | Water. HDRP water, Crest, KWS, FluXY, Fluid Frenzy, Obi and others |
| [09_godot_water_and_engine.md](research/09_godot_water_and_engine.md) | Water. Godot water addons, and the engine features and limits a field plugin meets |
| [10_water_techniques_and_talks.md](research/10_water_techniques_and_talks.md) | Water. Simulation and rendering techniques, papers and shipped-game talks |
| [11_water_in_games_design.md](research/11_water_in_games_design.md) | Water. Water as gameplay and spectacle in skate, ragdoll and city games |
| [12_fluidninja_gas_and_performance.md](research/12_fluidninja_gas_and_performance.md) | Gas. Why FluidNinja is fast, its figures on mid-range cards, and which weather effects suit one field |
| [13_fluidninja_source_study.md](research/13_fluidninja_source_study.md) | Field. What the owned FluidNinja files show: the solver step, inputs, outputs, LIVE-1 and the bake tools, and what our plan keeps, changes and drops (techniques only, in our own words) |
| [14_unreal_volumetric_clouds.md](research/14_unreal_volumetric_clouds.md) | Clouds. A clean-room design study of Unreal Engine's cloud renderer (the inspiration for Rheo's clouds), the Nubis, Frostbite and RDR2 talks, faster ideas for the Deck, and settings for WT-081 and WT-005 |

The water research files were `R01` to `R06` in the former `docs/plans/water/` folder. They became `R06` to `R11` here, in the same order, and the water idea files were updated to match.

## Ideas

143 ideas: 122 accepted, 5 parked for later, 16 discarded or merged. Water adds 127 ideas (`AQI-`): 110 accepted, 12 parked for later, 5 discarded or merged. Gas and fire add 22 ideas (`FQI-`): 21 accepted, 1 parked. The technical foundation adds 40 ideas (`TQI-`): 38 accepted, 2 merged.

| File | Theme |
|---|---|
| [01_core_clock_schedule.md](ideas/01_core_clock_schedule.md) | State model, world clock, schedule, forecast, replays |
| [02_sky_atmosphere.md](ideas/02_sky_atmosphere.md) | Time of day, sky, clouds, fog, lightning visuals |
| [03_rain_snow_surfaces.md](ideas/03_rain_snow_surfaces.md) | Rain, snow, wet surfaces, puddles, cover |
| [04_wind_audio.md](ideas/04_wind_audio.md) | Wind and audio |
| [05_physics_gameplay.md](ideas/05_physics_gameplay.md) | Grip, wind forces, lightning strikes, hazards, spot conditions |
| [06_world_and_player.md](ideas/06_world_and_player.md) | Pedestrians, traffic, the skater, the phone, clips, options |
| [07_plugin_tooling.md](ideas/07_plugin_tooling.md) | Plugin shape, tools, quality tiers, tests |
| [08_water_field_core.md](ideas/08_water_field_core.md) | Water: the shared field, the follow window, inputs, time, tiers (AQI-001 to 025) |
| [09_water_gameplay.md](ideas/09_water_gameplay.md) | Water: deterministic volumes, jets, skip, wet grip, baked spills, events (AQI-101 to 129) |
| [10_water_surfaces_and_bodies.md](ideas/10_water_surfaces_and_bodies.md) | Water: the surface shader, harbour, channel, pool, fountain, puddles, underwater, new places (AQI-201 to 221) |
| [11_water_events_and_effects.md](ideas/11_water_events_and_effects.md) | Water: splashes, jets, flood patches, baking, trails, set pieces (AQI-301 to 323) |
| [12_blood_and_viscous.md](ideas/12_blood_and_viscous.md) | Blood smears, the slow-motion pool, dye in water, stains, settings (AQI-401 to 412) |
| [13_water_plugin_and_tooling.md](ideas/13_water_plugin_and_tooling.md) | Water: modules, presets, authoring nodes, debug, tests, spikes (AQI-501 to 517) |
| [14_gas_fire_fluid_sky.md](ideas/14_gas_fire_fluid_sky.md) | Gas containers, steam, dust, smoke, fire, the baked fluid sky (FQI-001 to 022) |
| [15_technical_foundation.md](ideas/15_technical_foundation.md) | Architecture, data, GPU field, environment physics, budgets and tests (TQI-001 to 040) |

## Tasks

`stage 1` tasks are needed for v1. `stage 2` and `game` tasks come after v1. `water` (the plugin's water part) and `water game` (game code and world content for water) tasks are needed for v1 too (AQ-33), and so are `gas`, `gas game`, `fire` and `fire game` (FQ-01, FQ-16). "Where" says which repository the work happens in.

| ID | Task | Stage | Where | Depends on |
|---|---|---|---|---|
| [WT-001](tasks/WT-001-repository-and-skeleton.md) | Repository and plugin skeleton | stage 1 | ~/Repos/godot-rheo | — |
| [WT-002](tasks/WT-002-deterministic-core.md) | Deterministic core: clock, state, presets, timeline | stage 1 | ~/Repos/godot-rheo | WT-001 |
| [WT-003](tasks/WT-003-determinism-tests.md) | Determinism test suite on every platform | stage 1 | ~/Repos/godot-rheo | WT-002 |
| [WT-004](tasks/WT-004-time-of-day-and-sky.md) | Time of day, sun, moon, stars and sky looks | stage 1 | ~/Repos/godot-rheo | WT-002, WT-092 |
| [WT-005](tasks/WT-005-volumetric-clouds.md) | Ray-marched volumetric clouds from one cloud map | stage 1 | ~/Repos/godot-rheo | WT-002, WT-004, WT-081, WT-092 |
| [WT-006](tasks/WT-006-cloud-shadows-and-fog.md) | Cloud shadows and base fog | stage 1 | ~/Repos/godot-rheo | WT-005, WT-092 |
| [WT-007](tasks/WT-007-quality-tiers.md) | Quality tiers and a cost read-out | stage 1 | ~/Repos/godot-rheo | WT-005, WT-006 |
| [WT-008](tasks/WT-008-editor-preview-and-debug.md) | Editor preview, debug panel and developer controls | stage 1 | ~/Repos/godot-rheo | WT-004, WT-005 |
| [WT-009](tasks/WT-009-vendor-into-the-game.md) | Bring stage 1 into the game — **moved to [WP-0040](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0040-vendor-into-the-game.md)** | stage 1 | ~/Repos/meat-bones-n-boards-game | WT-003, WT-006, WT-007, WT-008 |
| [WT-010](tasks/WT-010-weather-schedule.md) | Weather schedule, forecast and surface state | stage 2 | ~/Repos/godot-rheo | WT-002 |
| [WT-011](tasks/WT-011-weather-types.md) | The first set of weather types | stage 2 | ~/Repos/godot-rheo | WT-010, WT-005, WT-006, WT-092 |
| [WT-012](tasks/WT-012-cover.md) | Cover: baked map, volumes and live capture | stage 2 | ~/Repos/godot-rheo | WT-001, WT-092 |
| [WT-013](tasks/WT-013-wet-surface-spike.md) | Spike: wet surfaces as a screen-space pass | stage 2 | ~/Repos/godot-rheo | WT-012 |
| [WT-014](tasks/WT-014-wet-and-snowy-surfaces.md) | Wet and snowy surfaces, puddles and ripples | stage 2 | ~/Repos/godot-rheo | WT-013, WT-010, WT-092 |
| [WT-015](tasks/WT-015-precipitation.md) | Rain and snow in the air | stage 2 | ~/Repos/godot-rheo | WT-012, WT-010, WT-092 |
| [WT-016](tasks/WT-016-wind.md) | Wind: gusts, local zones and sway | stage 2 | ~/Repos/godot-rheo | WT-005, WT-010, WT-092 |
| [WT-017](tasks/WT-017-lightning-visuals.md) | Lightning visuals, thunder and the flash limiter | stage 2 | ~/Repos/godot-rheo | WT-005, WT-010, WT-092 |
| [WT-018](tasks/WT-018-weather-fog-and-inside-look.md) | Weather fog, local fog volumes and the inside look | stage 2 | ~/Repos/godot-rheo | WT-006, WT-012, WT-092 |
| [WT-019](tasks/WT-019-audio-values.md) | Audio values, events and a default player | stage 2 | ~/Repos/godot-rheo | WT-010, WT-012, WT-092 |
| [WT-020](tasks/WT-020-settings-and-mapping.md) | Settings levels and the no-code mapping table | stage 2 | ~/Repos/godot-rheo | WT-010 |
| [WT-021](tasks/WT-021-physics-spike.md) | Spike: how much wind and how little grip | game | ~/Repos/meat-bones-n-boards-game | WT-009 |
| [WT-022](tasks/WT-022-simulation-adapter.md) | Simulation adapter, spot conditions and replay data | game | ~/Repos/meat-bones-n-boards-game | WT-009, WT-010, WT-012, WT-080 |
| [WT-023](tasks/WT-023-grip-and-ice.md) | Wet grip, puddle slide, dry spots and frost | game | ~/Repos/meat-bones-n-boards-game | WT-021, WT-022 |
| [WT-024](tasks/WT-024-wind-forces.md) | Wind forces on ragdolls, air time and light props | game | ~/Repos/meat-bones-n-boards-game | WT-021, WT-022 |
| [WT-025](tasks/WT-025-lightning-strikes.md) | Lightning strikes as a scored event | game | ~/Repos/meat-bones-n-boards-game | WT-022, WT-017 |
| [WT-026](tasks/WT-026-world-hazards.md) | World hazards from weather | game | ~/Repos/meat-bones-n-boards-game | WT-023, WT-024 |
| [WT-027](tasks/WT-027-pedestrians-and-traffic.md) | Pedestrians and traffic react | game | ~/Repos/meat-bones-n-boards-game | WT-022 |
| [WT-028](tasks/WT-028-skater-and-set-dressing.md) | The skater and the set dressing react | game | ~/Repos/meat-bones-n-boards-game | WT-014, WT-016 |
| [WT-029](tasks/WT-029-phone-clips-and-score.md) | Forecast app, storm announcements, clips and guiding wind | game | ~/Repos/meat-bones-n-boards-game | WT-022 |
| [WT-030](tasks/WT-030-options-and-accessibility.md) | Weather options and accessibility | game | ~/Repos/meat-bones-n-boards-game | WT-015, WT-017 |
| [WT-031](tasks/WT-031-spike-shared-field.md) | Spike: the shared field on Metal and the Deck profile | water | ~/Repos/godot-rheo | WT-001, WT-079 |
| [WT-032](tasks/WT-032-spike-water-look.md) | Spike: the water look | water | ~/Repos/godot-rheo | WT-031 |
| [WT-033](tasks/WT-033-spike-water-physics.md) | Spike: how much jet, skip, current and drag — **moved to [WP-1031](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/physics/tasks/WP-1031-spike-water-physics.md)** | water game | ~/Repos/meat-bones-n-boards-game | — |
| [WT-034](tasks/WT-034-spike-bake-round-trip.md) | Spike: bake round trip from the field to the simulation | water | ~/Repos/godot-rheo | WT-031 |
| [WT-035](tasks/WT-035-field-core.md) | Field core: textures, follow window, containers, time and tiers | water | ~/Repos/godot-rheo | WT-001, WT-031, WT-078 |
| [WT-036](tasks/WT-036-field-inputs.md) | Field inputs: disturbers, sources and the event intake | water | ~/Repos/godot-rheo | WT-035, WT-092 |
| [WT-037](tasks/WT-037-solver-layers.md) | Solver layers: ripples, velocity, foam and flow detail | water | ~/Repos/godot-rheo | WT-035, WT-036, WT-078, WT-092 |
| [WT-038](tasks/WT-038-ground-map.md) | Ground map: baked height and obstacles per chunk | water | ~/Repos/godot-rheo | WT-001, WT-077 |
| [WT-039](tasks/WT-039-flood-patches.md) | Flood patches: shallow water, emitters, drains and spray | water | ~/Repos/godot-rheo | WT-037, WT-038, WT-078, WT-092 |
| [WT-040](tasks/WT-040-bake-tools.md) | Bake tools: spill bake, simulation data, sequence player, loop baker | water | ~/Repos/godot-rheo | WT-039, WT-034, WT-077, WT-092 |
| [WT-041](tasks/WT-041-water-surface.md) | Water surface shader and body presets | water | ~/Repos/godot-rheo | WT-032, WT-037, WT-092 |
| [WT-042](tasks/WT-042-underwater-view.md) | Underwater view, waterline and the stencil plan | water | ~/Repos/godot-rheo | WT-041, WT-092 |
| [WT-043](tasks/WT-043-splashes-wakes-jets.md) | Splash kit, wakes and jets | water | ~/Repos/godot-rheo | WT-037, WT-041, WT-092 |
| [WT-044](tasks/WT-044-street-readers.md) | Street readers: litter, plants, banners and mist | water | ~/Repos/godot-rheo | WT-037, WT-092 |
| [WT-045](tasks/WT-045-blood-and-stains.md) | Blood and stains | water | ~/Repos/godot-rheo | WT-037, WT-092 |
| [WT-046](tasks/WT-046-authoring-nodes.md) | Authoring nodes, presets and the editor preview | water | ~/Repos/godot-rheo | WT-035, WT-092 |
| [WT-047](tasks/WT-047-debug-budget-tests.md) | Debug views, budget view, benchmark and format test | water | ~/Repos/godot-rheo | WT-037, WT-079, WT-092 |
| [WT-048](tasks/WT-048-gallery-docs-names.md) | Gallery scene, docs, frozen names and the skill text | water | ~/Repos/godot-rheo | WT-041, WT-043, WT-045 |
| [WT-049](tasks/WT-049-water-into-the-game.md) | Bring the water modules into the game — **moved to [WP-0041](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0041-water-into-the-game.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-009, WT-041, WT-043, WT-047 |
| [WT-050](tasks/WT-050-water-volumes.md) | Water volumes, depth classes and currents in the simulation — **moved to [WP-4017](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4017-water-volumes.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-033, WT-034, WT-077, WT-085, WT-091 |
| [WT-051](tasks/WT-051-jets.md) | Jets as force volumes, their timing and the jet-launch special — **moved to [WP-4018](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4018-jets.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-086 |
| [WT-052](tasks/WT-052-skip-and-skim.md) | Skip and skim — **moved to [WP-2012](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/skate_input/tasks/WP-2012-skip-and-skim.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-084 |
| [WT-053](tasks/WT-053-splash-event.md) | The splash event, the big splash and soft landings — **moved to [WP-3013](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/injury_scoring/tasks/WP-3013-splash-event.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-085 |
| [WT-054](tasks/WT-054-baked-spills.md) | Baked spills in the simulation: swept away and carried — **moved to [WP-4019](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4019-baked-spills.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-040, WT-087 |
| [WT-055](tasks/WT-055-valves-and-spot-state.md) | Valves, drains and the water state of a spot — **moved to [WP-4020](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4020-valves-and-spot-state.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-080, WT-087 |
| [WT-056](tasks/WT-056-golden-replays-epoch.md) | Golden replays and the leaderboard epoch for water — **moved to [WP-5019](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5019-golden-replays-epoch.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-052, WT-053, WT-054, WT-055 |
| [WT-057](tasks/WT-057-flood-channel.md) | The flood channel — **moved to [WP-4021](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4021-flood-channel.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-041, WT-055 |
| [WT-058](tasks/WT-058-fountain-jets.md) | The plaza fountain with timed jets — **moved to [WP-4022](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4022-fountain-jets.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-043 |
| [WT-059](tasks/WT-059-breakable-hydrants.md) | Breakable hydrants — **moved to [WP-4023](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4023-breakable-hydrants.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-039, WT-043 |
| [WT-060](tasks/WT-060-water-tower-spill.md) | The water tower spill — **moved to [WP-4024](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4024-water-tower-spill.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-054, WT-040 |
| [WT-061](tasks/WT-061-water-moments.md) | Water moments: the slow-motion splash beat, sound and camera — **moved to [WP-7016](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/camera_ui/tasks/WP-7016-water-moments.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-053, WT-043 |
| [WT-062](tasks/WT-062-blood-in-the-game.md) | Blood in the game: bleed events, settings and the ratings check — **moved to [WP-8107](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/render/tasks/WP-8107-blood-in-the-game.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-045, WT-049 |
| [WT-063](tasks/WT-063-wet-ground-field.md) | Wet ground in the field: wet memory, trails and weather sources | stage 2 | ~/Repos/godot-rheo | WT-037, WT-038, WT-010, WT-014, WT-092 |
| [WT-064](tasks/WT-064-wet-ground-game.md) | Wet ground in the game: grip sources, puddle drag and wet bodies | game | ~/Repos/meat-bones-n-boards-game | WT-023, WT-050, WT-063 |
| [WT-065](tasks/WT-065-baked-fluid-sky.md) | Baked fluid sky: offline cloud simulation and loops | stage 1 | ~/Repos/godot-rheo | WT-005, WT-031, WT-078, WT-092 |
| [WT-066](tasks/WT-066-gas-containers.md) | Gas containers in the field core | gas | ~/Repos/godot-rheo | WT-035, WT-036, WT-078, WT-092 |
| [WT-067](tasks/WT-067-gas-renderer.md) | Smoke and steam renderer | gas | ~/Repos/godot-rheo | WT-066, WT-092 |
| [WT-068](tasks/WT-068-gas-presets-and-loops.md) | Gas presets: steam, dust, smoke, and baked loops | gas | ~/Repos/godot-rheo | WT-067, WT-040, WT-092 |
| [WT-069](tasks/WT-069-gas-into-the-game.md) | Gas in the game: vents, crash dust and smoke — **moved to [WP-0042](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0042-gas-into-the-game.md)** | gas game | ~/Repos/meat-bones-n-boards-game | WT-049, WT-068 |
| [WT-070](tasks/WT-070-steam-vents.md) | Timed steam vents in the simulation — **moved to [WP-4025](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4025-steam-vents.md)** | gas game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-069, WT-086 |
| [WT-071](tasks/WT-071-flames-and-sparks.md) | Flames and sparks | fire | ~/Repos/godot-rheo | WT-068, WT-065, WT-086, WT-092 |
| [WT-072](tasks/WT-072-fire-spread.md) | Fire spread in the simulation — **moved to [WP-4026](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4026-fire-spread.md)** | fire game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-055, WT-056, WT-065, WT-070, WT-080, WT-088 |
| [WT-073](tasks/WT-073-burn-injury.md) | The burn injury and its score — **moved to [WP-3014](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/injury_scoring/tasks/WP-3014-burn-injury.md)** | fire game | ~/Repos/meat-bones-n-boards-game | WT-072, WT-088 |
| [WT-074](tasks/WT-074-water-against-fire.md) | Water against fire — **moved to [WP-4027](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4027-water-against-fire.md)** | fire game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-054, WT-072, WT-088 |
| [WT-075](tasks/WT-075-fire-content.md) | Fire in the world: set pieces, crash fires, the burning ragdoll, the setting — **moved to [WP-4028](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4028-fire-content.md)** | fire game | ~/Repos/meat-bones-n-boards-game | WT-069, WT-071, WT-072, WT-073 |
| [WT-076](tasks/WT-076-fire-golden-replays-epoch.md) | Golden replays and the leaderboard epoch for fire — **moved to [WP-5020](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5020-fire-golden-replays-epoch.md)** | fire game | ~/Repos/meat-bones-n-boards-game | WT-073, WT-074, WT-075 |
| [WT-077](tasks/WT-077-data-container-format.md) | Data container format: .ovcd readers, writers and checks | water | ~/Repos/godot-rheo | WT-002 |
| [WT-078](tasks/WT-078-gpu-driver-and-kernels.md) | GPU frame driver, kernel library, format probe and view slots | water | ~/Repos/godot-rheo | WT-031, WT-079 |
| [WT-079](tasks/WT-079-gpu-test-bench.md) | GPU test bench and the evidence protocol | stage 1 | ~/Repos/godot-rheo | WT-001 |
| [WT-080](tasks/WT-080-spot-environment-state.md) | Spot environment state: one SPOT file, the loader and the replay header — **moved to [WP-5017](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5017-spot-environment-state.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-077, WT-084 |
| [WT-081](tasks/WT-081-cloud-cost-probe.md) | Cloud cost probe: a bare ray-march measured before WT-005 | stage 1 | ~/Repos/godot-rheo | WT-001 |
| [WT-082](tasks/WT-082-gpu-floaters.md) | GPU floaters: things that float and drift with the field | water | ~/Repos/godot-rheo | WT-078, WT-035, WT-038, WT-092 |
| [WT-083](tasks/WT-083-cosmetic-event-track.md) | Cosmetic event track in replays and the event bridge — **moved to [WP-5018](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5018-cosmetic-event-track.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-036 |
| [WT-084](tasks/WT-084-physics-adapter-and-extension-api.md) | Physics adapter and extension API: plug and play on any physics server | water | ~/Repos/godot-rheo | WT-090, WT-077, WT-092 |
| [WT-085](tasks/WT-085-water-volume-rules.md) | Water volume rules: buoyancy, drag, depth, currents and surface crossings | water | ~/Repos/godot-rheo | WT-084, WT-089, WT-092 |
| [WT-086](tasks/WT-086-force-cone-rules.md) | Force cone rules: jets and vents | water | ~/Repos/godot-rheo | WT-084, WT-092 |
| [WT-087](tasks/WT-087-spill-and-valve-rules.md) | Spill and valve rules: baked spills that carry bodies, valves that change levels | water | ~/Repos/godot-rheo | WT-084, WT-085, WT-034, WT-092 |
| [WT-088](tasks/WT-088-fire-rules.md) | Fire rules: spread, burn-out, exposure and putting fire out | fire | ~/Repos/godot-rheo | WT-084, WT-085, WT-086, WT-087, WT-092 |
| [WT-089](tasks/WT-089-rules-cost-probe.md) | Cost probe: the native module at the caps | water | ~/Repos/godot-rheo | WT-090 |
| [WT-090](tasks/WT-090-native-module-skeleton.md) | Native workspace: gdext build, determinism lints and CI on three platforms | water | ~/Repos/godot-rheo | WT-001 |
| [WT-091](tasks/WT-091-overcast-native-in-the-game.md) | Build Rheo's native module in the game — **moved to [WP-1032](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/physics/tasks/WP-1032-rheo-native-in-the-game.md)** | water game | ~/Repos/meat-bones-n-boards-game | WT-090, WT-009 |
| [WT-092](tasks/WT-092-examples-project.md) | The examples project: numbering, docs pages and test hooks | stage 1 | ~/Repos/godot-rheo | WT-001, WT-079 |
| [WT-093](tasks/WT-093-open-water.md) | Open water: lakes, sea and shore, rivers along curves, swamps | water | ~/Repos/godot-rheo | WT-037, WT-041, WT-043, WT-082 |
| [WT-094](tasks/WT-094-snow-and-sand.md) | Snow and sand: tracks, dents and kicked-up powder and dust | stage 2 | ~/Repos/godot-rheo | WT-014, WT-036, WT-063 |
| [WT-095](tasks/WT-095-thick-liquids.md) | Thick liquids: mud and lava | water | ~/Repos/godot-rheo | WT-045, WT-039 |
| [WT-096](tasks/WT-096-ground-mist.md) | Ground mist: a flat mist layer that bodies stir and part | gas | ~/Repos/godot-rheo | WT-035, WT-066, WT-067 |
| [WT-097](tasks/WT-097-ci-overhaul.md) | CI overhaul: split workflows, shared caches, an OS choice and a release dry run | water | ~/Repos/godot-rheo | WT-090, WT-079, WT-092 |

**Order for stage 1:** WT-001, then WT-002 with the cloud cost probe WT-081 and the GPU test bench WT-079 beside it, then WT-003 and WT-004 side by side, WT-005 (starting from WT-081's numbers), WT-006, WT-007 and WT-008, then WT-009, which unblocks WP-8001. WT-065 (the baked fluid sky, FQ-04) lands after that: it swaps the cloud map source of WT-005 and waits for the spike WT-031 and the kernel library WT-078, so WP-8001 does not wait for it. It is still needed for v1.

**Order for water:** the GPU test bench WT-079, then the spikes: WT-031, then WT-032 and WT-034; WT-033 runs on its own in the game repo. Then the frame driver and kernels (WT-078), and the data container WT-077 beside it. Then the field (WT-035, WT-036, WT-037) with the ground map (WT-038) beside it, flood patches and baking (WT-039, WT-040), the readers and tools (WT-041 to WT-048), and WT-049 brings it into the game. The plugin's environment physics comes next: the native module skeleton WT-090, its cost probe WT-089, the adapter WT-084, then the rules WT-085, WT-086 and WT-087; WT-091 builds the module in the game. The simulation tasks WT-050 to WT-056 use those rules and start after WT-033, WT-034 and WT-077, with the spot state WT-080 before WT-055; WT-082 (floaters) and WT-083 (the cosmetic event track) follow the field; the world tasks WT-057 to WT-062 follow them. WT-063 and WT-064 wait for stage 2.

**Order for gas and the sky:** WT-031 now measures gas too. WT-065 (baked sky) follows WT-005, WT-031 and WT-078. Gas runs WT-066 (on WT-078), WT-067, WT-068, then WT-069 and WT-070 in the game.

**Fire comes last (FQ-16):** WT-071 to WT-076 start after the water tasks and WT-065 to WT-070 are done; the plugin's fire rule WT-088 comes first, and WT-072 also needs the spot state WT-080.

**Technical foundation in one place (interview 23):** WT-079 (GPU test bench) and WT-081 (cloud cost probe) follow WT-001 right away. WT-005 starts from WT-081's numbers; WT-031 runs on WT-079. WT-078 (frame driver and kernels) builds on WT-031, and the field, solver, flood, gas and sky-bake tasks build on WT-078. WT-077 (`.ovcd`) follows WT-002 and comes before WT-038, WT-040, WT-050 and WT-080; WT-080 (spot state) comes before WT-022, WT-055 and WT-072. WT-083 follows WT-036; WT-082 (floaters) follows WT-078, WT-035 and WT-038. Revisions R1 and R2 add the plugin's physics as a C++ module: WT-090 (skeleton and CI) after WT-001, WT-089 (cost probe) and WT-084 (adapter and extension API) after WT-090, WT-085 to WT-088 (rules) after WT-084, and WT-091 (building it in the game) after WT-090 and WT-009. The game's water and fire tasks build on them. See the [technical spec](technical_spec.md) §15.1. WT-009, WT-050, WT-055, WT-072, WT-080, WT-083 and WT-091 named here are now game tasks ([below](#game-tasks-leaving-this-plan-tq-24)); the Rheo tasks they wait for are their gates.

**First steps the user has to take:** create the repository and its remote, and pick the plugin's licence (WT-001).

## Game tasks leaving this plan (TQ-24)

Revision R5 found that this plan mixed two frontiers by accident: the plugin, and the game that uses it. The 37 tasks below are game work. They move to the game's plan (`docs/plans/mbnb-v1/` in the game repository) as `WP-` tasks, created with the game's tools by its orchestrator. Their `WT` ids are then retired here, with the new `WP` id noted, and never reused.

**Status (2026-12-03):** the game's orchestrator created 26 of them as `WP-` tasks; their `WT` ids are retired (`status: moved`), and each file stays where it is, because its `WP` task links to it as its source. Do not work from a moved file. The other 11, WT-021 to WT-030 and WT-064, come after v1 and are **held**: their ids stay live here until the user decides where game work after 1.0 is planned (the game plan has no checkpoint after C4).

- **Plugin-side dependencies become gates.** A moved task waits for a named Rheo task (the "Waits for" column) or a Rheo release, not for a `depends_on` entry across repositories.
- **The game parts of the technical spec moved with them:** §2.2 (the game's layer table) into WP-0040, §8.3 (game-only rules and the tick order) into WP-4017, §8.4 (replays and epochs) into WP-5017 to WP-5020. Those sections are now pointers. Each pending game-plan revision below is a work item in the `WP` task that owns it.
- **Mirrored examples.** Every game feature that uses a Rheo effect has a generic example in the [examples catalogue](examples.md), marked †, built by the plugin task that owns the effect.
- **The proposed game system** follows the game's system map. The orchestrator confirms the system, the checkpoint and the model when it creates the task.

| Task | Title | Proposed game system | Waits for (Rheo) | Mirrored example | Game task |
|---|---|---|---|---|---|
| WT-009 | [Bring stage 1 into the game](tasks/WT-009-vendor-into-the-game.md) | infra | WT-003, WT-006, WT-007, WT-008 | — | [WP-0040](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0040-vendor-into-the-game.md) |
| WT-021 | [Spike: how much wind and how little grip](tasks/WT-021-physics-spike.md) | physics | — | — | held (after v1) |
| WT-022 | [Simulation adapter, spot conditions and replay data](tasks/WT-022-simulation-adapter.md) | world | WT-010, WT-012 | — | held (after v1) |
| WT-023 | [Wet grip, puddle slide, dry spots and frost](tasks/WT-023-grip-and-ice.md) | skate_input | — | EX-206 | held (after v1) |
| WT-024 | [Wind forces on ragdolls, air time and light props](tasks/WT-024-wind-forces.md) | physics | — | EX-204 | held (after v1) |
| WT-025 | [Lightning strikes as a scored event](tasks/WT-025-lightning-strikes.md) | injury_scoring | WT-017 | — | held (after v1) |
| WT-026 | [World hazards from weather](tasks/WT-026-world-hazards.md) | world | — | — | held (after v1) |
| WT-027 | [Pedestrians and traffic react](tasks/WT-027-pedestrians-and-traffic.md) | world | — | — | held (after v1) |
| WT-028 | [The skater and the set dressing react](tasks/WT-028-skater-and-set-dressing.md) | render | WT-014, WT-016 | — | held (after v1) |
| WT-029 | [Forecast app, storm announcements, clips and guiding wind](tasks/WT-029-phone-clips-and-score.md) | camera_ui | — | — | held (after v1) |
| WT-030 | [Weather options and accessibility](tasks/WT-030-options-and-accessibility.md) | camera_ui | WT-015, WT-017 | — | held (after v1) |
| WT-033 | [Spike: how much jet, skip, current and drag](tasks/WT-033-spike-water-physics.md) | physics | — | — | [WP-1031](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/physics/tasks/WP-1031-spike-water-physics.md) |
| WT-049 | [Bring the water modules into the game](tasks/WT-049-water-into-the-game.md) | infra | WT-041, WT-043, WT-047 | — | [WP-0041](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0041-water-into-the-game.md) |
| WT-050 | [Water volumes, depth classes and currents in the simulation](tasks/WT-050-water-volumes.md) | world | WT-034, WT-077, WT-085 | EX-411 | [WP-4017](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4017-water-volumes.md) |
| WT-051 | [Jets as force volumes, their timing and the jet-launch special](tasks/WT-051-jets.md) | world | WT-086 | — | [WP-4018](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4018-jets.md) |
| WT-052 | [Skip and skim](tasks/WT-052-skip-and-skim.md) | skate_input | WT-084 | EX-411 | [WP-2012](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/skate_input/tasks/WP-2012-skip-and-skim.md) |
| WT-053 | [The splash event, the big splash and soft landings](tasks/WT-053-splash-event.md) | injury_scoring | WT-085 | — | [WP-3013](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/injury_scoring/tasks/WP-3013-splash-event.md) |
| WT-054 | [Baked spills in the simulation: swept away and carried](tasks/WT-054-baked-spills.md) | world | WT-040, WT-087 | EX-408 | [WP-4019](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4019-baked-spills.md) |
| WT-055 | [Valves, drains and the water state of a spot](tasks/WT-055-valves-and-spot-state.md) | world | WT-087 | — | [WP-4020](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4020-valves-and-spot-state.md) |
| WT-056 | [Golden replays and the leaderboard epoch for water](tasks/WT-056-golden-replays-epoch.md) | replay_clips | — | — | [WP-5019](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5019-golden-replays-epoch.md) |
| WT-057 | [The flood channel](tasks/WT-057-flood-channel.md) | world | WT-041 | EX-407 | [WP-4021](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4021-flood-channel.md) |
| WT-058 | [The plaza fountain with timed jets](tasks/WT-058-fountain-jets.md) | world | WT-043 | EX-405 | [WP-4022](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4022-fountain-jets.md) |
| WT-059 | [Breakable hydrants](tasks/WT-059-breakable-hydrants.md) | world | WT-039, WT-043 | EX-406 | [WP-4023](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4023-breakable-hydrants.md) |
| WT-060 | [The water tower spill](tasks/WT-060-water-tower-spill.md) | world | WT-040 | EX-408 | [WP-4024](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4024-water-tower-spill.md) |
| WT-061 | [Water moments: the slow-motion splash beat, sound and camera](tasks/WT-061-water-moments.md) | camera_ui | WT-043 | — | [WP-7016](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/camera_ui/tasks/WP-7016-water-moments.md) |
| WT-062 | [Blood in the game: bleed events, settings and the ratings check](tasks/WT-062-blood-in-the-game.md) | render | WT-045 | EX-501 | [WP-8107](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/render/tasks/WP-8107-blood-in-the-game.md) |
| WT-064 | [Wet ground in the game: grip sources, puddle drag and wet bodies](tasks/WT-064-wet-ground-game.md) | skate_input | WT-063 | EX-403 | held (after v1) |
| WT-069 | [Gas in the game: vents, crash dust and smoke](tasks/WT-069-gas-into-the-game.md) | infra | WT-068 | — | [WP-0042](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0042-gas-into-the-game.md) |
| WT-070 | [Timed steam vents in the simulation](tasks/WT-070-steam-vents.md) | world | WT-086 | EX-801, EX-304 | [WP-4025](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4025-steam-vents.md) |
| WT-072 | [Fire spread in the simulation](tasks/WT-072-fire-spread.md) | world | WT-065, WT-088 | EX-902 | [WP-4026](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4026-fire-spread.md) |
| WT-073 | [The burn injury and its score](tasks/WT-073-burn-injury.md) | injury_scoring | WT-088 | — | [WP-3014](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/injury_scoring/tasks/WP-3014-burn-injury.md) |
| WT-074 | [Water against fire](tasks/WT-074-water-against-fire.md) | world | WT-088 | EX-416 | [WP-4027](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4027-water-against-fire.md) |
| WT-075 | [Fire in the world: set pieces, crash fires, the burning ragdoll, the setting](tasks/WT-075-fire-content.md) | world | WT-071 | EX-903 | [WP-4028](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4028-fire-content.md) |
| WT-076 | [Golden replays and the leaderboard epoch for fire](tasks/WT-076-fire-golden-replays-epoch.md) | replay_clips | — | — | [WP-5020](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5020-fire-golden-replays-epoch.md) |
| WT-080 | [Spot environment state: one SPOT file, the loader and the replay header](tasks/WT-080-spot-environment-state.md) | replay_clips | WT-077, WT-084 | — | [WP-5017](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5017-spot-environment-state.md) |
| WT-083 | [Cosmetic event track in replays and the event bridge](tasks/WT-083-cosmetic-event-track.md) | replay_clips | WT-036 | — | [WP-5018](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5018-cosmetic-event-track.md) |
| WT-091 | [Build Rheo's native module in the game](tasks/WT-091-overcast-native-in-the-game.md) | physics | WT-090 | — | [WP-1032](../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/physics/tasks/WP-1032-rheo-native-in-the-game.md) |

## Pending game-plan revisions for water

Water changes rules in the game plan. By decision (AQ-36) none of them is written into a spec yet: each is written into its spec and its owning interview when the task that needs it starts. Since the handover (TQ-24) each revision is a work item of the game task named in the last column; the game's orchestrator keeps them, and this list is kept only as the record.

| Revision | Spec and owning interview | Owned by (game task) |
|---|---|---|
| Water volumes beyond the harbour; depth classes; currents | world §4.4 (W-08), physics spec, WP-1016; interviews 05 and 06 | WP-4017 |
| A flood channel from the district down to the harbour | world §2 and §3; interview 05 | WP-4021 |
| Hydrants as breakable props | world §4; interview 05 | WP-4023 |
| The plaza fountain gets timed, launching jets | world §3 (S05); interview 05 | WP-4022 |
| Five specials: `skip_chain`, `big_splash`, `carried`, `swept_away`, `jet_launch` | world §5; interviews 05 and 03 | WP-4018, WP-2012, WP-3013, WP-4019 |
| Soft landing in deep water | injury rules; interview 03 | WP-3013 |
| A slow-motion beat for a big splash | core spec (L-05); interview 02 | WP-7016 |
| Board skim and the skip nudge | skate input spec; interview 04 | WP-2012 |
| The water state of a spot; valve events in a replay | world §3, replay format; interviews 05 and 07 | WP-4020 |
| `.ovcd` data lives under `res://rheo_data/` (not `content/data/...`) and loads through `RheoData` (RQ-55, RQ-57) | infra §1.1; interview 24 R5 | WP-0040, WP-5017 |
| Blood settings and the ratings check | settings UI, store page (WP-0103); interviews 11 and 13 | WP-8107 |
| A leaderboard epoch for the water rules | physics §6, online spec; interviews 06 and 07 | WP-5019 |
| Water in the C3 content list | milestones; interview 13 | WP-0041 |
| `game/addons/README.md`, the AGENTS.md entry, the layer lint rule | infra | WP-0041 |
| After v1: wet grip from water, puddle depth, wet bodies, splashed pedestrians | physics, skate input and world specs | WT-064 (held, after v1) |

What the game plan says about water today, and so what holds until those revisions: the harbour is a Box3D sensor volume with deterministic drag and buoyancy (world §4.4, WP-1016, C3); a wipeout ends 1.5 s after the pelvis goes under (L-04); `special:splashdown` and `special:fountain` are the only water scores (world §5); the X-ray owns stencil `ref = 1` (render §4.2); a shader that uses `TIME` cannot be restored in a replay (render §2).

## Pending game-plan revisions for gas and fire

Handled like the water list (AQ-36): each is written with the task that needs it.

| Revision | Spec and owning interview | Owned by (game task) |
|---|---|---|
| Timed steam vents as force volumes and world pieces | world and physics specs; interviews 05 and 06 | WP-4025 |
| Fire spread, flammable tags, fuel and grass areas, the fire state and fixed wind of a spot | world and physics specs; interviews 05 and 06 | WP-4026 |
| Fire state in a free-roam lobby: who owns it and how it reaches other players | online spec; interview 07 | WP-4026 |
| The burn injury and its score | injury and scoring spec; interview 03 | WP-3014 |
| The burning-body setting and the ratings check | settings UI, store page; interviews 11 and 13 | WP-4028 |
| A leaderboard epoch for fire and burns | physics §6, online spec; interviews 06 and 07 | WP-5020 |
| Gas, the baked sky and fire in the C3 content list | milestones; interview 13 | WP-0042 |

## Pending game-plan revisions from interview 23

Handled like the water list (AQ-36): each is written with the task that needs it.

| Revision | Spec and owning interview | Owned by (game task) |
|---|---|---|
| A layer row for `addons/rheo/`: `game/sim/` may use its `core/`, `data/`, `rules/` and the physics adapter's API; the determinism lint covers `core/`, `data/` and `rules/` | infra §1.1; interviews 12 and 17 | WP-0040 |
| Rule 1 allows integer simulation maths in GDScript when inputs are quantised and outputs are integers (for the game-only rules) | physics §6.1; interview 06 | WP-4017 (W2; was WT-084) |
| A second native library: Rheo's module, built from vendored source in the native CI | physics §2, infra §1; interviews 06 and 12 | WP-1032 |
| Buoyancy and drag come from the plugin's water volume rules, not `native/mbnb/buoyancy.*` | WP-1016, world §4.4; interviews 05 and 06 | WP-4017 |
| `*.ovcd` in the export presets as non-resource files | infra; interview 12 | WP-0040 |
| The plugin's physics step and its place in the tick | physics §3; interview 06 | WP-4017 |
| A CPU budget for Rheo's native module (0.5 ms per frame) inside the 4.5 ms physics budget | physics §8; interview 06 | WP-4017 |
| The `SPOT` file named in the replay header; a cosmetic event track beside the transform track | replay format (WP-5001, WP-5002); interview 07 | WP-5017, WP-5018 |
| Fires, hydrants, valves and spills as the owner's world events in a lobby | online §4; interview 07 | WP-4020, WP-4026 |
| The epoch rule: an epoch only after public leaderboards exist | physics §6, online spec; interviews 06 and 07 | WP-5019 |
| The plugin is named Rheo and lives in `~/Repos/godot-rheo` (TQ-19, TQ-20): WP-8001 and PLG-16 now say Rheo; the render spec's sky and weather rows still say Overcast | render §2; interview 14 | WP-0040 |

## Pending game-plan revisions from interview 24

| Revision | Spec and owning interview | Owned by (game task) |
|---|---|---|
| Rheo's library is no longer built from vendored source: the game vendors Rheo's release libraries into `game/addons/rheo/bin/` through Git LFS, pinned by SHA-256, and its native CI builds no Rust (RQ-05). Replaces the row "A second native library" above | physics §2, infra §1; interviews 06 and 12 | WP-1032 (was WT-091) |
| Vendoring: the tree hash in `addons/rheo/VERSION` covers `addons/rheo/` with its libraries; `native/` is not vendored; the determinism lint no longer covers `addons/rheo/core/`, `data/` or `rules/` (they are Rust inside the library, checked in Rheo's CI) | infra §1.1; interviews 12 and 17 | WP-0040 |
| The game's quality presets map to Rheo's tiers `low`, `medium`, `high`, `very_high`, `ultra`; the Deck preset uses `low` (RQ-39) | render §3; interview 12 | WP-0040 |
| Game code reaches Rheo through the always-on `Rheo` singleton; Rheo data lives in `res://rheo_data/` unless `rheo/data/folder` says otherwise (RQ-36, RQ-38) | infra; interview 12 | WP-0040 |
| The vendored package also carries editor-enabled libraries in `game/addons/rheo/bin/debug/`, pinned by the package's SHA-256 list, so the plugin loads in the game's editor (RQ-41) | infra §1; interview 12 | WP-1032 |
| Free roam keeps a saved, possibly faster game clock instead of the player's UTC clock; the multiplayer host sends one world-ms start time at join (WX-14 revised) | world and network specs; interviews 20 and 12 | WP-0040 |
| World time has a real calendar: day 0 is 2027-06-01, one game day per calendar day, seasons by month (WX-31). Temperatures are shown in °C or °F by the setting `rheo/general/temperature_unit` (WX-32) | world spec; the phone forecast (WX-13) | WP-0040 |
| Rheo needs Godot 4.7 or newer (`compatibility_minimum` 4.7) and a CPU with AVX2 on x86_64 (RQ-04, RQ-17) | render §3, platforms; interview 12 | WP-0040 |

## What changed in the game plan

Edited by hand on 2026-12-02, as the user chose in 11.4, without the plan scripts. The task-doc lint and the board check were run afterwards and pass.

| File | Change | Logged as |
|---|---|---|
| `interviews/08_art_and_rendering.md` | Revision R1: no time picker and no freeze; world clock; the plugin's sky with volumetric clouds | 08 R1 |
| `interviews/14_plugins.md` | Revision R9: the sky is our own plugin; PLG-16 superseded | 14 R9 |
| `plans/mbnb-v1/render/spec.md` | §2 sky row, cycle and weather lines; §3 clouds line | 08 R1 |
| `plans/mbnb-v1/render/tasks/WP-8001-day-night-cycle.md` | Prerequisite is WT-009; W1 builds on the plugin; W2 drops picker and freeze. Still `blocked` | 08 R1, 14 R9 |
| `plans/plugins/sky-weather/tasks/PLG-16-visual-bakeoff.md` | Marked superseded, `status: blocked` | 14 R9 |
| `plans/plugins/README.md`, `plans/plugins/sky-weather/README.md` | The decision and the new prerequisite | 14 R9 |
| `interviews/README.md` | Row 20 | — |

**Not edited, left as follow-ups:**

- WP-8001's title still says "picker, freeze". Renaming it touches the render README, `program/orchestrator.md` and the board.
- `program/final_look.md` and `camera_ui` texts that mention the sandbox time picker.
- The layer lint needs a boundary rule for `addons/rheo/` (part of WT-009), and infra spec §1.1 a line for it.
- When stage 2 goes live in the game: A-04 ("no weather in v1" ends), the physics spec (weather inputs, an epoch bump), the replay format (weather header), the online spec (spot conditions, weather modifiers), the audio spec and WP-8104 (weather values).
- `AGENTS.md` gets an Rheo entry with the skill (WT-009).

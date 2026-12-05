# Rheo plan

**Rheo** (named Overcast until revision R4, TQ-19): our own Godot plugin for the sky, the time of day and a full dynamic weather system. It is developed in its own repository (`godot-rheo`) and installed into `game/addons/rheo/`. Since interview 21 the same plugin also holds **water**: one shared fluid field with water surfaces, splashes, jets, spills and blood (AQ-09). The water plan was merged into this folder on 2026-12-03 (AQ-34). Since interview 22 the field also carries **gas and fire**, and the sky's clouds are baked with our own fluid solver.

- **Status:** concept agreed 2026-12-02. The repository exists since 2026-12-03 and holds these plans only; no commit yet. Interview 24 chose the stack (Rust on gdext), the licence (Apache-2.0) and the exact [repository layout](repository_layout.md) (WT-001).
- **Two repositories.** This plan and interviews 20 to 24 live in the plugin's repository (TQ-20). Paths such as `game/…`, `native/…` and `docs/plans/host/…` are in the game repository, `[host game]`. Game tasks say so in their `where` field.
- **Interview log:** [interviews/20_weather_system.md](../interviews/20_weather_system.md): 11 rounds and revisions R1 to R7, 41 decisions (`WX-01` to `WX-41`).
- **Water interview log:** [interviews/21_water_system.md](../interviews/21_water_system.md): 10 rounds, 38 decisions (`AQ-01` to `AQ-38`), agreed 2026-12-02.
- **Gas and fire interview log:** [interviews/22_fluid_field_gas.md](../interviews/22_fluid_field_gas.md): 5 rounds and two revisions, 18 decisions (`FQ-01` to `FQ-18`), agreed 2026-12-03; revision R2 on 2026-12-04.
- **Technical interview log:** [interviews/23_overcast_technical.md](../interviews/23_overcast_technical.md): 4 rounds and revisions R1 to R11, 33 decisions (`TQ-01` to `TQ-33`), agreed 2026-12-03 and 2026-12-04. The engineering contract is the [technical spec](technical_spec.md).
- **Stack and layout interview log:** [interviews/24_stack_and_layout.md](../interviews/24_stack_and_layout.md): 16 rounds, signed off 2026-12-03, and revisions R1 to R13 since; decisions `RQ-01` to `RQ-84`. The file-by-file layout is [repository_layout.md](repository_layout.md).
- **Examples:** the [examples catalogue](examples.md) lists every example scene (`EX-nnn`) and the task that builds it (TQ-22 to TQ-25).
- **This plan does not use the repo's task tooling.** No `WP-` ids, no `tools/plan/` scripts, no board, no dispatch table. Tasks here have `WT-` ids and their own short format.

## The concept in short

| Topic | Decision | ID |
|---|---|---|
| Scope | One plugin owns time of day, sun, moon, sky, clouds, fog and weather | WX-03 |
| Stages | **Stage 1** (time, sky, clouds, fog) ships in v1 and unblocks host-task. **Stage 2** (weather) is switched on after v1 | WX-02, WX-03 |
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
| Languages | All CPU-side code is Rust on the `godot` crate (gdext `=0.5.6`, `api-4-7`, edition 2024, toolchain 1.100.0); the GPU work is GLSL compute and Godot shaders; GDScript is thin glue and tests only. No C++. Game-only maths that needs floats goes into `native/host/` | TQ-04, TQ-13, RQ-03, RQ-04, RQ-14 |
| Environment physics | Water volumes, jets and vents, spills and valves, and fire are plug-and-play rules in the plugin. An adapter uses only `PhysicsServer3D`, so they work with any Godot physics server. Games add their own rules through an extension API (events, queries, state, custom rules) | TQ-11, WT-084 to WT-088 |
| Rule maths | Integer rules in Rust (`rheo_sim::rules`), identical on every platform; clippy deny lists ban float maths in `rheo_sim`; physics-step determinism is the server's job. GDScript measured several times too slow. One implementation, no GDScript copy | TQ-12, TQ-13, TQ-15, RQ-16, WT-090, WT-089 |
| Our game's build | The game vendors Rheo's release libraries through Git LFS, pinned by SHA-256, and builds no Rust. Releases carry, for Windows, macOS and Linux, the release libraries plus editor-enabled ones in `bin/debug/` | RQ-05 (revises TQ-14), RQ-41, WT-091 |
| Architecture | A Cargo workspace: `rheo_sim` (pure, no `godot` dependency: core, data, rules), `rheo` (the cdylib with every runtime module), `rheo_editor` (feature `editor`), `rheo_itest`, `xtask`; a checked dependency rule. No `rules/` folder. The game's simulation may use `RheoCore` and the physics adapter's API | TQI-001, TQ-11, RQ-06, RQ-22, RQ-23 |
| Data | One container, `.ovcd`, with kinds `WVOL`, `FCON`, `SPIL`, `FIRE`, `SPOT`, `GRND`, a SHA-256 and provenance | TQI-003, WT-077 |
| GPU field | One frame driver, a shared kernel library, a format probe, gathered inputs (no float atomics), fixed steps with interpolation, view slots for play and clip export | TQI-005 to TQI-010, WT-078 |
| Solver | Red-black relaxation for pressure by default, with obstacle cells as walls; WT-031 measured the options: downhill flow and the folded shift are on every tier, velocity is staggered, the filter step is only the last fallback of Low (FQ-18), and half-resolution pressure and the cheap floater mode are not adopted | TQ-16, TQ-17, TQ-18, TQ-31 |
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
19. **Mac only (TQ-05).** No other GPU is measured before v1; the user accepted the risk. Work queued in `frame_pre_draw` is drawn in the same frame, under both thread models (E26, WT-078). A changed global never refreshes the sky's radiance; a sky material uniform does (E24, WT-081). Mac per-pass timestamps are unreliable (E25).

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
| [WT-001](tasks/WT-001-repository-and-skeleton.md) | Repository and plugin skeleton | stage 1 | godot-rheo | — |
| [WT-002](tasks/WT-002-deterministic-core.md) | Deterministic core: clock, state, presets, timeline | stage 1 | godot-rheo | WT-001 |
| [WT-003](tasks/WT-003-determinism-tests.md) | Determinism test suite on every platform | stage 1 | godot-rheo | WT-002 |
| [WT-004](tasks/WT-004-time-of-day-and-sky.md) | Time of day, sun, moon, stars and sky looks | stage 1 | godot-rheo | WT-002, WT-092 |
| [WT-005](tasks/WT-005-volumetric-clouds.md) | Ray-marched volumetric clouds from one cloud map | stage 1 | godot-rheo | WT-002, WT-004, WT-081, WT-092 |
| [WT-006](tasks/WT-006-cloud-shadows-and-fog.md) | Cloud shadows and base fog | stage 1 | godot-rheo | WT-005, WT-092 |
| [WT-007](tasks/WT-007-quality-tiers.md) | Quality tiers and a cost read-out | stage 1 | godot-rheo | WT-005, WT-006 |
| [WT-008](tasks/WT-008-editor-preview-and-debug.md) | Editor preview, debug panel and developer controls | stage 1 | godot-rheo | WT-004, WT-005 |
| [WT-009](tasks/WT-009-vendor-into-the-game.md) | Bring stage 1 into the game — **moved to [host-task]()** | stage 1 | [host game] | WT-003, WT-006, WT-007, WT-008 |
| [WT-010](tasks/WT-010-weather-schedule.md) | Weather schedule, forecast and surface state | stage 2 | godot-rheo | WT-002 |
| [WT-011](tasks/WT-011-weather-types.md) | The first set of weather types | stage 2 | godot-rheo | WT-010, WT-005, WT-006, WT-092 |
| [WT-012](tasks/WT-012-cover.md) | Cover: baked map, volumes and live capture | stage 2 | godot-rheo | WT-001, WT-092 |
| [WT-013](tasks/WT-013-wet-surface-spike.md) | Spike: wet surfaces as a screen-space pass | stage 2 | godot-rheo | WT-012 |
| [WT-014](tasks/WT-014-wet-and-snowy-surfaces.md) | Wet and snowy surfaces, puddles and ripples | stage 2 | godot-rheo | WT-013, WT-010, WT-092 |
| [WT-015](tasks/WT-015-precipitation.md) | Rain and snow in the air | stage 2 | godot-rheo | WT-012, WT-010, WT-092 |
| [WT-016](tasks/WT-016-wind.md) | Wind: gusts, local zones and sway | stage 2 | godot-rheo | WT-005, WT-010, WT-092 |
| [WT-017](tasks/WT-017-lightning-visuals.md) | Lightning visuals, thunder and the flash limiter | stage 2 | godot-rheo | WT-005, WT-010, WT-092 |
| [WT-018](tasks/WT-018-weather-fog-and-inside-look.md) | Weather fog, local fog volumes and the inside look | stage 2 | godot-rheo | WT-006, WT-012, WT-092 |
| [WT-019](tasks/WT-019-audio-values.md) | Audio values, events and a default player | stage 2 | godot-rheo | WT-010, WT-012, WT-092 |
| [WT-020](tasks/WT-020-settings-and-mapping.md) | Settings levels and the no-code mapping table | stage 2 | godot-rheo | WT-010 |
| [WT-021](tasks/WT-021-physics-spike.md) | Spike: how much wind and how little grip | game | [host game] | WT-009 |
| [WT-022](tasks/WT-022-simulation-adapter.md) | Simulation adapter, spot conditions and replay data | game | [host game] | WT-009, WT-010, WT-012, WT-080 |
| [WT-023](tasks/WT-023-grip-and-ice.md) | Wet grip, puddle slide, dry spots and frost | game | [host game] | WT-021, WT-022 |
| [WT-024](tasks/WT-024-wind-forces.md) | Wind forces on ragdolls, air time and light props | game | [host game] | WT-021, WT-022 |
| [WT-025](tasks/WT-025-lightning-strikes.md) | Lightning strikes as a scored event | game | [host game] | WT-022, WT-017 |
| [WT-026](tasks/WT-026-world-hazards.md) | World hazards from weather | game | [host game] | WT-023, WT-024 |
| [WT-027](tasks/WT-027-pedestrians-and-traffic.md) | Pedestrians and traffic react | game | [host game] | WT-022 |
| [WT-028](tasks/WT-028-skater-and-set-dressing.md) | The skater and the set dressing react | game | [host game] | WT-014, WT-016 |
| [WT-029](tasks/WT-029-phone-clips-and-score.md) | Forecast app, storm announcements, clips and guiding wind | game | [host game] | WT-022 |
| [WT-030](tasks/WT-030-options-and-accessibility.md) | Weather options and accessibility | game | [host game] | WT-015, WT-017 |
| [WT-031](tasks/WT-031-spike-shared-field.md) | Spike: the shared field on Metal and the Deck profile | water | godot-rheo | WT-001, WT-079 |
| [WT-032](tasks/WT-032-spike-water-look.md) | Spike: the water look | water | godot-rheo | WT-031 |
| [WT-033](tasks/WT-033-spike-water-physics.md) | Spike: how much jet, skip, current and drag — **moved to [host-task]()** | water game | [host game] | — |
| [WT-034](tasks/WT-034-spike-bake-round-trip.md) | Spike: bake round trip from the field to the simulation | water | godot-rheo | WT-031 |
| [WT-035](tasks/WT-035-field-core.md) | Field core: textures, follow window, containers, time and tiers | water | godot-rheo | WT-001, WT-031, WT-078 |
| [WT-036](tasks/WT-036-field-inputs.md) | Field inputs: disturbers, sources and the event intake | water | godot-rheo | WT-035, WT-092 |
| [WT-037](tasks/WT-037-solver-layers.md) | Solver layers: ripples, velocity, foam and flow detail | water | godot-rheo | WT-035, WT-036, WT-078, WT-092 |
| [WT-038](tasks/WT-038-ground-map.md) | Ground map: baked height and obstacles per chunk | water | godot-rheo | WT-001, WT-077 |
| [WT-039](tasks/WT-039-flood-patches.md) | Flood patches: shallow water, emitters, drains and spray | water | godot-rheo | WT-037, WT-038, WT-078, WT-092 |
| [WT-040](tasks/WT-040-bake-tools.md) | Bake tools: spill bake, simulation data, sequence player, loop baker | water | godot-rheo | WT-039, WT-034, WT-077, WT-092 |
| [WT-041](tasks/WT-041-water-surface.md) | Water surface shader and body presets | water | godot-rheo | WT-032, WT-037, WT-092 |
| [WT-042](tasks/WT-042-underwater-view.md) | Underwater view, waterline and the stencil plan | water | godot-rheo | WT-041, WT-092 |
| [WT-043](tasks/WT-043-splashes-wakes-jets.md) | Splash kit, wakes and jets | water | godot-rheo | WT-037, WT-041, WT-092 |
| [WT-044](tasks/WT-044-street-readers.md) | Street readers: litter, plants, banners and mist | water | godot-rheo | WT-037, WT-092 |
| [WT-045](tasks/WT-045-blood-and-stains.md) | Blood and stains | water | godot-rheo | WT-037, WT-092 |
| [WT-046](tasks/WT-046-authoring-nodes.md) | Authoring nodes, presets and the editor preview | water | godot-rheo | WT-035, WT-092 |
| [WT-047](tasks/WT-047-debug-budget-tests.md) | Debug views, budget view, benchmark and format test | water | godot-rheo | WT-037, WT-079, WT-092 |
| [WT-048](tasks/WT-048-gallery-docs-names.md) | Gallery scene, docs, frozen names and the skill text | water | godot-rheo | WT-041, WT-043, WT-045 |
| [WT-049](tasks/WT-049-water-into-the-game.md) | Bring the water modules into the game — **moved to [host-task]()** | water game | [host game] | WT-009, WT-041, WT-043, WT-047 |
| [WT-050](tasks/WT-050-water-volumes.md) | Water volumes, depth classes and currents in the simulation — **moved to [host-task]()** | water game | [host game] | WT-033, WT-034, WT-077, WT-085, WT-091 |
| [WT-051](tasks/WT-051-jets.md) | Jets as force volumes, their timing and the jet-launch special — **moved to [host-task]()** | water game | [host game] | WT-050, WT-086 |
| [WT-052](tasks/WT-052-skip-and-skim.md) | Skip and skim — **moved to [host-task]()** | water game | [host game] | WT-050, WT-084 |
| [WT-053](tasks/WT-053-splash-event.md) | The splash event, the big splash and soft landings — **moved to [host-task]()** | water game | [host game] | WT-050, WT-085 |
| [WT-054](tasks/WT-054-baked-spills.md) | Baked spills in the simulation: swept away and carried — **moved to [host-task]()** | water game | [host game] | WT-050, WT-040, WT-087 |
| [WT-055](tasks/WT-055-valves-and-spot-state.md) | Valves, drains and the water state of a spot — **moved to [host-task]()** | water game | [host game] | WT-050, WT-080, WT-087 |
| [WT-056](tasks/WT-056-golden-replays-epoch.md) | Golden replays and the leaderboard epoch for water — **moved to [host-task]()** | water game | [host game] | WT-051, WT-052, WT-053, WT-054, WT-055 |
| [WT-057](tasks/WT-057-flood-channel.md) | The flood channel — **moved to [host-task]()** | water game | [host game] | WT-050, WT-041, WT-055 |
| [WT-058](tasks/WT-058-fountain-jets.md) | The plaza fountain with timed jets — **moved to [host-task]()** | water game | [host game] | WT-051, WT-043 |
| [WT-059](tasks/WT-059-breakable-hydrants.md) | Breakable hydrants — **moved to [host-task]()** | water game | [host game] | WT-051, WT-039, WT-043 |
| [WT-060](tasks/WT-060-water-tower-spill.md) | The water tower spill — **moved to [host-task]()** | water game | [host game] | WT-054, WT-040 |
| [WT-061](tasks/WT-061-water-moments.md) | Water moments: the slow-motion splash beat, sound and camera — **moved to [host-task]()** | water game | [host game] | WT-053, WT-043 |
| [WT-062](tasks/WT-062-blood-in-the-game.md) | Blood in the game: bleed events, settings and the ratings check — **moved to [host-task]()** | water game | [host game] | WT-045, WT-049 |
| [WT-063](tasks/WT-063-wet-ground-field.md) | Wet ground in the field: wet memory, trails and weather sources | stage 2 | godot-rheo | WT-037, WT-038, WT-010, WT-014, WT-092 |
| [WT-064](tasks/WT-064-wet-ground-game.md) | Wet ground in the game: grip sources, puddle drag and wet bodies | game | [host game] | WT-023, WT-050, WT-063 |
| [WT-065](tasks/WT-065-baked-fluid-sky.md) | Baked fluid sky: offline cloud simulation and loops | stage 1 | godot-rheo | WT-005, WT-031, WT-078, WT-092 |
| [WT-066](tasks/WT-066-gas-containers.md) | Gas containers in the field core | gas | godot-rheo | WT-035, WT-036, WT-078, WT-092 |
| [WT-067](tasks/WT-067-gas-renderer.md) | Smoke and steam renderer | gas | godot-rheo | WT-066, WT-092 |
| [WT-068](tasks/WT-068-gas-presets-and-loops.md) | Gas presets: steam, dust, smoke, and baked loops | gas | godot-rheo | WT-067, WT-040, WT-092 |
| [WT-069](tasks/WT-069-gas-into-the-game.md) | Gas in the game: vents, crash dust and smoke — **moved to [host-task]()** | gas game | [host game] | WT-049, WT-068 |
| [WT-070](tasks/WT-070-steam-vents.md) | Timed steam vents in the simulation — **moved to [host-task]()** | gas game | [host game] | WT-051, WT-069, WT-086 |
| [WT-071](tasks/WT-071-flames-and-sparks.md) | Flames and sparks | fire | godot-rheo | WT-068, WT-065, WT-086, WT-092 |
| [WT-072](tasks/WT-072-fire-spread.md) | Fire spread in the simulation — **moved to [host-task]()** | fire game | [host game] | WT-050, WT-055, WT-056, WT-065, WT-070, WT-080, WT-088 |
| [WT-073](tasks/WT-073-burn-injury.md) | The burn injury and its score — **moved to [host-task]()** | fire game | [host game] | WT-072, WT-088 |
| [WT-074](tasks/WT-074-water-against-fire.md) | Water against fire — **moved to [host-task]()** | fire game | [host game] | WT-051, WT-054, WT-072, WT-088 |
| [WT-075](tasks/WT-075-fire-content.md) | Fire in the world: set pieces, crash fires, the burning ragdoll, the setting — **moved to [host-task]()** | fire game | [host game] | WT-069, WT-071, WT-072, WT-073 |
| [WT-076](tasks/WT-076-fire-golden-replays-epoch.md) | Golden replays and the leaderboard epoch for fire — **moved to [host-task]()** | fire game | [host game] | WT-073, WT-074, WT-075 |
| [WT-077](tasks/WT-077-data-container-format.md) | Data container format: .ovcd readers, writers and checks | water | godot-rheo | WT-002 |
| [WT-078](tasks/WT-078-gpu-driver-and-kernels.md) | GPU frame driver, kernel library, format probe and view slots | water | godot-rheo | WT-031, WT-079 |
| [WT-079](tasks/WT-079-gpu-test-bench.md) | GPU test bench and the evidence protocol | stage 1 | godot-rheo | WT-001 |
| [WT-080](tasks/WT-080-spot-environment-state.md) | Spot environment state: one SPOT file, the loader and the replay header — **moved to [host-task]()** | water game | [host game] | WT-077, WT-084 |
| [WT-081](tasks/WT-081-cloud-cost-probe.md) | Cloud cost probe: a bare ray-march measured before WT-005 | stage 1 | godot-rheo | WT-001 |
| [WT-082](tasks/WT-082-gpu-floaters.md) | GPU floaters: things that float and drift with the field | water | godot-rheo | WT-078, WT-035, WT-038, WT-092 |
| [WT-083](tasks/WT-083-cosmetic-event-track.md) | Cosmetic event track in replays and the event bridge — **moved to [host-task]()** | water game | [host game] | WT-036 |
| [WT-084](tasks/WT-084-physics-adapter-and-extension-api.md) | Physics adapter and extension API: plug and play on any physics server | water | godot-rheo | WT-090, WT-077, WT-092 |
| [WT-085](tasks/WT-085-water-volume-rules.md) | Water volume rules: buoyancy, drag, depth, currents and surface crossings | water | godot-rheo | WT-084, WT-089, WT-092 |
| [WT-086](tasks/WT-086-force-cone-rules.md) | Force cone rules: jets and vents | water | godot-rheo | WT-084, WT-092 |
| [WT-087](tasks/WT-087-spill-and-valve-rules.md) | Spill and valve rules: baked spills that carry bodies, valves that change levels | water | godot-rheo | WT-084, WT-085, WT-034, WT-092 |
| [WT-088](tasks/WT-088-fire-rules.md) | Fire rules: spread, burn-out, exposure and putting fire out | fire | godot-rheo | WT-084, WT-085, WT-086, WT-087, WT-092 |
| [WT-089](tasks/WT-089-rules-cost-probe.md) | Cost probe: the native module at the caps | water | godot-rheo | WT-090 |
| [WT-090](tasks/WT-090-native-module-skeleton.md) | Native workspace: gdext build, determinism lints and CI on three platforms | water | godot-rheo | WT-001 |
| [WT-091](tasks/WT-091-overcast-native-in-the-game.md) | Build Rheo's native module in the game — **moved to [host-task]()** | water game | [host game] | WT-090, WT-009 |
| [WT-092](tasks/WT-092-examples-project.md) | The examples project: numbering, docs pages and test hooks | stage 1 | godot-rheo | WT-001, WT-079 |
| [WT-093](tasks/WT-093-open-water.md) | Open water: lakes, sea and shore, rivers along curves, swamps | water | godot-rheo | WT-037, WT-041, WT-043, WT-082 |
| [WT-094](tasks/WT-094-snow-and-sand.md) | Snow and sand: tracks, dents and kicked-up powder and dust | stage 2 | godot-rheo | WT-014, WT-036, WT-063 |
| [WT-095](tasks/WT-095-thick-liquids.md) | Thick liquids: mud and lava | water | godot-rheo | WT-045, WT-039 |
| [WT-096](tasks/WT-096-ground-mist.md) | Ground mist: a flat mist layer that bodies stir and part | gas | godot-rheo | WT-035, WT-066, WT-067 |
| [WT-097](tasks/WT-097-ci-overhaul.md) | CI overhaul: split workflows, shared caches, an OS choice and a release dry run | water | godot-rheo | WT-090, WT-079, WT-092 |

**Order for stage 1:** WT-001, then WT-002 with the cloud cost probe WT-081 and the GPU test bench WT-079 beside it, then WT-003 and WT-004 side by side, WT-005 (starting from WT-081's numbers), WT-006, WT-007 and WT-008, then WT-009, which unblocks host-task. WT-065 (the baked fluid sky, FQ-04) lands after that: it swaps the cloud map source of WT-005 and waits for the spike WT-031 and the kernel library WT-078, so host-task does not wait for it. It is still needed for v1.

**Order for water:** the GPU test bench WT-079, then the spikes: WT-031, then WT-032 and WT-034; WT-033 runs on its own in the game repo. Then the frame driver and kernels (WT-078), and the data container WT-077 beside it. Then the field (WT-035, WT-036, WT-037) with the ground map (WT-038) beside it, flood patches and baking (WT-039, WT-040), the readers and tools (WT-041 to WT-048), and WT-049 brings it into the game. The plugin's environment physics comes next: the native module skeleton WT-090, its cost probe WT-089, the adapter WT-084, then the rules WT-085, WT-086 and WT-087; WT-091 builds the module in the game. The simulation tasks WT-050 to WT-056 use those rules and start after WT-033, WT-034 and WT-077, with the spot state WT-080 before WT-055; WT-082 (floaters) and WT-083 (the cosmetic event track) follow the field; the world tasks WT-057 to WT-062 follow them. WT-063 and WT-064 wait for stage 2.

**Order for gas and the sky:** WT-031 now measures gas too. WT-065 (baked sky) follows WT-005, WT-031 and WT-078. Gas runs WT-066 (on WT-078), WT-067, WT-068, then WT-069 and WT-070 in the game.

**Fire comes last (FQ-16):** WT-071 to WT-076 start after the water tasks and WT-065 to WT-070 are done; the plugin's fire rule WT-088 comes first, and WT-072 also needs the spot state WT-080.

**Technical foundation in one place (interview 23):** WT-079 (GPU test bench) and WT-081 (cloud cost probe) follow WT-001 right away. WT-005 starts from WT-081's numbers; WT-031 runs on WT-079. WT-078 (frame driver and kernels) builds on WT-031, and the field, solver, flood, gas and sky-bake tasks build on WT-078. WT-077 (`.ovcd`) follows WT-002 and comes before WT-038, WT-040, WT-050 and WT-080; WT-080 (spot state) comes before WT-022, WT-055 and WT-072. WT-083 follows WT-036; WT-082 (floaters) follows WT-078, WT-035 and WT-038. Revisions R1 and R2 add the plugin's physics as a C++ module: WT-090 (skeleton and CI) after WT-001, WT-089 (cost probe) and WT-084 (adapter and extension API) after WT-090, WT-085 to WT-088 (rules) after WT-084, and WT-091 (building it in the game) after WT-090 and WT-009. The game's water and fire tasks build on them. See the [technical spec](technical_spec.md) §15.1. WT-009, WT-050, WT-055, WT-072, WT-080, WT-083 and WT-091 named here are now game tasks ([below](#game-tasks-leaving-this-plan-tq-24)); the Rheo tasks they wait for are their gates.

**First steps the user has to take:** create the repository and its remote, and pick the plugin's licence (WT-001).

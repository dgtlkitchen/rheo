# Rheo technical spec

The engineering contract for Rheo: how the plugin is built, how the game uses it, and how the deterministic simulation side works. It turns the concept of interviews 20, 21 and 22 into rules, interfaces, formats and budgets that tasks can be checked against. It sits beside the [README](README.md), which holds the concept and the task table.

- **Status:** agreed 2026-12-03 (TQ-10), revised the same day by revisions R1 to R5 (TQ-11 to TQ-25); written from [interview 23](../interviews/23_overcast_technical.md) (`TQ-xx`); §6 revised 2026-12-03 by [interview 20](../interviews/20_weather_system.md) revision R2 (WX-28 to WX-30: cloud layers and styles); stack and layout revised by [interview 24](../interviews/24_stack_and_layout.md) (`RQ-xx`, signed off 2026-12-03): all CPU-side code is Rust on gdext, and the file layout is [repository_layout.md](repository_layout.md).
- **Order of authority:** an agreed decision (`WX-`, `AQ-`, `FQ-`, `TQ-`, `RQ-`) wins over this file. This file wins over a task's wording. A game-plan spec (`docs/plans/host/` in the game repository) wins for the game until its pending revision is written (README, "Pending game-plan revisions"). Tasks marked `moved` are game tasks now (TQ-24): where this file names one, the README's handover table gives its `WP` id.
- **Clean room.** On 2026-12-03 the owned FluidNinja files were studied for their techniques ([research 13](research/13_fluidninja_source_study.md), revision R3). Nothing here is taken from their code, shaders, kernel weights, constants, presets, assets, parameter names or buffer layouts, and nothing of theirs enters the game repository or the plugin's. The techniques named below are public (papers, books, talks) and are described in our own terms. The parts of their products with a ShareAlike licence header (a separable pressure function, the smoke ray-march modules) are never ported.
- **Clean room for Unreal (TQ-27).** Rheo's clouds are inspired by Unreal Engine's cloud renderer. Its source was studied in a reader/implementer split under Epic's EULA, and the result is [research 14](research/14_unreal_volumetric_clouds.md). Implementers build from research 14 and public material only, never from the Unreal checkout. No Unreal code, shader, constant, default, identifier or asset enters Rheo or the game. The same split covers Unreal's sky atmosphere, sky light and height fog, studied for WT-004 in [research 15](research/15_unreal_sky_light_fog.md) (TQ-32).

**Evidence tags used in this file:**

| Tag | Meaning |
|---|---|
| **[M1]** | Run by us on 2026-12-03 in Godot 4.7.2 (official) on an Apple M1, native Metal driver, Forward+ |
| **[API]** | Read from the ClassDB of the running 4.7.2 editor (`api_describe_class`): the name and signature exist; behaviour not run |
| **[R09]**, **[R03]**, ... | Taken from a research file; that file says whether it read the source |
| **[unverified]** | Our reading or from memory; a task must check it before relying on it |
| **[target]** | A budget or size we set; a task measures against it |

---

## 1. Engine facts the design rests on

| # | Fact | Evidence | Consequence |
|---|---|---|---|
| E1 | Compute runs on the native Metal driver. A wave-equation kernel compiled from GLSL at run time (`shader_compile_spirv_from_source`) ran on a local device and its result read back | [M1] | Compute on Apple Silicon is not a blocker. Vulkan, D3D12 and MoltenVK are not checked (TQ-05, TQ-07) |
| E2 | `R16_SFLOAT`, `R16G16_SFLOAT`, `R16G16B16A16_SFLOAT`, `R32_SFLOAT`, `R32G32_SFLOAT`, `R32G32B32A32_SFLOAT`, `R8_UNORM`, `R8G8B8A8_UNORM`, `R16_UNORM`, `R16G16_SNORM`, `B10G11R11_UFLOAT` are storage images, can be sampled and filtered linearly | [M1] | The format plan in §5.3 holds on Metal. Other back ends are probed at start-up |
| E3 | Only `R32_UINT` supports image atomics; no float format does | [M1] | No float atomic splats. Inputs are gathered (§5.8); counters use `uint` atomics |
| E4 | Limits on the M1: 32 KB compute shared memory, 1024 invocations per group, 2D textures up to 16384, 3D up to 2048, 8 bound uniform sets | [M1] | Kernels use 8×8 groups and less than 16 KB shared memory, so they stay portable |
| E5 | The main device runs `frame_delay` 2 (`frame_queue_size` 2) | [M1] | An asynchronous readback arrives about 2 frames late; nothing displayed may wait on one |
| E6 | `Texture2DRD`, `Texture3DRD`, `Texture2DArrayRD` and `TextureCubemapRD` exist; `RenderingServer.texture_rd_create` too | [API] | Field textures reach materials without a copy to the CPU |
| E7 | Textures made on a local device cannot be drawn through `Texture2DRD` | [R09], search summary | Everything displayed lives on the main device. Local devices are for offline bakes and kernel tests |
| E8 | Global shader parameters can be `sampler2D`, `sampler2DArray`, `sampler3D`, `samplerCube` and external samplers; the globals buffer is 65,536 bytes | [M1] | One include can read the field from any spatial, particle, sky or fog shader |
| E9 | `RenderingServer.call_on_render_thread`, `is_on_render_thread` and the signals `frame_pre_draw` and `frame_post_draw` exist | [API] | The GPU driver schedules its work once per frame from `frame_pre_draw` (§5.1) |
| E10 | The project's thread model is "Safe" (value 1 of "Unsafe, Safe, Separate") | [M1] | Code must still work under "Separate": nothing touches the main device outside the render thread |
| E11 | `RenderingDevice.capture_timestamp` and the timestamp readers exist | [API] | Every GPU cost in this plan comes from timestamps on the main device, not from wall clock. On Metal 4.7.2 they read 0 (E23), so until Godot 4.8 Mac costs are measured on Vulkan through MoltenVK (TQ-26). Per-pass pairs on the Mac are unreliable (E25) |
| E12 | `RenderingServer.multimesh_get_buffer_rd_rid` and `multimesh_get_command_buffer_rd_rid` exist | [API] | Compute can write floater transforms into a MultiMesh directly, with no readback (§5.10) |
| E13 | Godot started with `--headless`, and also with `--display-driver headless`, has no rendering device; a script run with a window has both a main and a local device | [M1] | GPU tests cannot run in hosted CI. They run on a machine with a GPU and a display (§12) |
| E14 | Automatic barriers: `RenderingDevice.barrier()` is deprecated and does nothing; `compute_list_add_barrier` exists | [R09], [API] | Dependent dispatches inside one compute list are separated with `compute_list_add_barrier` |
| E15 | `TIME` in shaders follows engine time and wraps at 3600 s (`time_rollover_secs` = 3600) | [M1], [R03] | No Rheo shader uses `TIME` (render §2). Time comes in through globals (§10) |
| E16 | GDScript `int`: `-7 / 2` is `-3` (truncates toward zero), `-7 % 2` is `-1`, `posmod(-7, 2)` is `1`, overflow wraps silently, `>>` on a negative value at run time is arithmetic, and a shift with a constant negative operand is a parse error | [M1] | Integer rules in §3 |
| E17 | Physics runs at 120 ticks per second with at most 3 steps per frame; the project's 3D engine setting is still `DEFAULT`, because host-task (the switch to the Box3D server) is `todo` | [M1], physics §4 | The simulation side builds on the Box3D server after host-task |
| E18 | CompositorEffect callbacks run on the render thread at five points (pre-opaque to post-transparent) and see colour, depth and velocity per view | [R09], [R03] | The cloud ray-march and the underwater view use them |
| E19 | Transparent materials are sorted per object, are not in the normal-roughness buffer and have no half-resolution pass | [R09], [R03] | Gas cards and water surfaces pay full-resolution overdraw (§7, §13) |
| E20 | This Godot build offers four 3D physics engines: `Box3D Physics` (ours), `Jolt Physics`, `GodotPhysics3D` and `Dummy`. `PhysicsServer3D` has `body_get_state`, `body_get_direct_state`, `body_apply_central_impulse` and `body_set_force_integration_callback` | [M1] (editor, 2026-12-03) | The plugin's physics adapter can be tested on Godot Physics and Jolt in its own repository, and on Box3D in the game (TQ-11) |
| E21 | On the Box3D server, forces applied outside a callback build up while a space is held, and an `Area3D` does not detect trimesh or height-map bodies | `native/box3d-godot/godot/src/server/README.md` | The adapter applies impulses once per step and tests volumes itself; it never relies on `Area3D` (§8.2) |
| E22 | In GDScript, a Q16 buoyancy-and-drag loop over 2,400 points takes 351 µs per tick, and reading three states and applying one impulse for 300 bodies through `PhysicsServer3D` takes 114 µs per tick: about 0.93 ms per frame, against a 0.2 ms target | [M1] (editor, best of 5, 2026-12-03) | The environment rules are native code (TQ-13) |
| E23 | Godot 4.7.2's Metal driver has no GPU timestamps: it stubs them out (`rendering_device_driver_metal.cpp`), so every `capture_timestamp` GPU time and `viewport_get_measured_render_time_gpu` read 0. Vulkan through MoltenVK on the same M1 gives real values (viewport 0.35 to 0.54 ms). The fix is in Godot's 4.8 milestone [unverified] | [M1] (WT-079) | Until 4.8, Mac cost runs default to `--driver vulkan` and are labelled MoltenVK; kernel and image tests stay on Metal (TQ-26) |
| E24 | A changed global shader parameter never refreshes the sky's radiance (reflections and ambient), in all four sky process modes including REALTIME. A changed sky material uniform always does. Whether a light change refreshes it is untested | [M1] (Metal and MoltenVK, 4.7.2, WT-081) | The stepped ambient refresh (WI-128) sets a sky material uniform, not a global (§6) |
| E25 | On MoltenVK, with frames uncapped (vsync off), `capture_timestamp` pairs recorded inside a `CompositorEffect` callback do not bracket the dispatches between them (a 256k-ray trace read 0.022 ms; 1.28 ms with vsync on; cause unknown). With vsync on, the M1 lowers its GPU clock and identical work reads 0.57 or 1.0 ms | [M1] (MoltenVK, 4.7.2, WT-081) | Per-pass costs on the Mac are unreliable either way. Cost runs use the viewport GPU time minus a baseline (about ±0.3 ms; it rests on Godot's own timestamps and is cross-checked only on GPU-bound frames above about 1 ms; baselines must match the frame count of the runs, WT-081), and must force full GPU load or report the clock state ([gpu_tests](../gpu_tests.md)) |
| E26 | `RenderingServer.frame_pre_draw` is emitted on the main thread under both thread models. Under "Safe", `call_on_render_thread` runs its callable at once; under "Separate" it runs it on a second thread, before the frame's draw. Either way, compute work queued from `frame_pre_draw` is drawn in the same frame: 60 of 60 frames, on Metal and MoltenVK, under both models | [M1] (WT-078, `gpu-test --suite driver`, also with `--render-thread separate`) | Readers blend with the fraction of the frame being drawn; no frame of lag is added (§5.1, §5.7). Under "Separate", gdext needs its `experimental-threads` feature to run Rust on the render thread (RQ-81) |
| E27 | A value stored into a half-float storage image is not rounded to nearest: the bits a half float cannot hold are dropped (rounded toward zero). Seen on every back end that ran: the M1 on Metal and through MoltenVK, and lavapipe | [M1], [lavapipe, Docker] (WT-078, the kernel tests measure it) | A half-float layer loses up to one step toward zero per store, a small extra damping. CPU references round the way the device does ([gpu_tests](../gpu_tests.md)) |
| E28 | Under "Separate", a `Texture2DRD` or `Texture2DArrayRD` takes its device texture on the render thread, later than the call. If its RID is asked for in between (a material is given the texture), it shows a placeholder for good. It also emits `changed` on the render thread, so a `Control` that shows it logs thread errors. `RenderingServer.global_shader_parameter_get_list` logs an error outside the editor | [M1] (Godot 4.7.2, WT-078) | `gpu::texture` asks for a wrapper's RID before it sets the device texture; readers take Rheo's textures through shader parameters; Rheo keeps its own record of the globals it added |
| E29 | The export shader baker does not cover `RDShaderFile` compute shaders. A pack exported with the baker on holds the same 80 baked entries with and without a compute kernel in the project, all of them the engine's own `*ShaderRD` shaders; the kernel is exported as its imported SPIR-V only. A headless export skips the baker (the packs with it on and off are identical), and a windowed export with the baker on stalls while its window is covered | [M1] (Godot 4.7.2, macOS preset, Metal, a scratch project, WT-078) | A kernel is turned into the back end's shader on the device at load. Rheo builds every pipeline at load (§5.1): 36 pipelines in about 30 to 70 ms on Metal, 10 to 17 ms through MoltenVK and 140 to 170 ms on lavapipe [M1, wall clock] |

Measured with a local device on the M1, wall clock around `submit` and `sync`, one wave-equation step on `rgba16f` [M1]:

| Grid | Per step |
|---|---|
| 256² | about 10 µs |
| 512² | about 56 µs |
| 1024² | about 565 µs |

These figures are **indicative only**. The 128² run was slower than 256², so fixed overhead dominates at small sizes, and a local device does not share the frame with rendering. Every budget figure in a task comes from `capture_timestamp` on the main device (E11).

## 2. Plugin architecture

### 2.1 Modules and the dependency rule

The exact tree, with every file, is [repository_layout.md](repository_layout.md) (RQ-31). In short (RQ-03, RQ-06, RQ-22, RQ-23):

- **`addons/rheo/`** holds no module code: `plugin.cfg`, a short `plugin.gd`, `rheo.gdextension`, `VERSION`, the built libraries in `bin/`, generated textures and audio, and `shaders/` (Godot shaders, `.gdshaderinc` readers and GLSL compute kernels in `shaders/compute/`). Shader file names carry no `rheo_` prefix; global parameter names do (RQ-10).
- **`native/crates/rheo_sim`**: pure Rust with no `godot` dependency. `core` (clock, calendar, timeline, state, presets, schedule, climate, surface, curves, sources, signals, values, ambience, forecast), `data` (the `.ovcd` container and kinds), `rules` (the environment physics of §8), plus `units`, `math`, `rng` and `hash`.
- **`native/crates/rheo`**: the cdylib. The runtime modules of the old GDScript tree are Rust modules: `gpu`, `field`, `sky`, `clouds`, `water`, `gas`, `floaters`, `fire` (was `fire_fx`), `weather`, `physics` (the adapter), `rig`, `authoring` and `debug`.
- **`native/crates/rheo_editor`**: editor-only classes, linked into the same library under the feature `editor` (RQ-24).
- **`native/crates/rheo_itest`** (tests in headless Godot, never shipped) and **`xtask`** (all tooling, RQ-27).

| Module | May reference |
|---|---|
| `rheo_sim` | `core`: nothing but `units`, `math`, `rng`, `hash`. `data`: `core` and the base. `rules`: `core`, `data` and the base. No `godot` crate, no engine time, no float maths |
| `rheo::gpu` | `rheo_sim` |
| `rheo::field`, `sky`, `clouds`, `water`, `gas`, `floaters`, `fire`, `weather` | `rheo_sim`, `gpu`, and `field` (the readers of the field) |
| `rheo::physics` | `rheo_sim` only, with `PhysicsServer3D` as the only engine server. `physics/quantise.rs` is the only place where floats meet integer rule state |
| `rheo::authoring` | `rheo_sim` and the module it configures |
| `rheo::rig`, `rheo::debug` | every runtime module |
| `rheo_editor` | everything |

- **Enforcement.** Cargo enforces that `rheo_sim` has no `godot` dependency. `cargo xtask check modules` fails on a `use` path that breaks the table inside `rheo`. In `rheo_sim`, clippy denies `float_arithmetic`, the `cast_*` lints, `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and `clippy.toml` lists `f32`/`f64` maths and transcendentals as disallowed methods and types (RQ-16). This replaces the GDScript banned-call list (`randf`, `sin(`, `Time.`, ...) of the earlier GDScript design.
- **No Box3D crate, no other GDExtension, no game code** in any crate.

### 2.2 How the game uses it

Moved to the game plan (TQ-24): the game's layer table, the layer rule for `addons/rheo/` and the determinism-lint change are work items of [host-task](), which copied this section. What stays here is the plugin's side: of the modules in §2.1, only `rheo_sim` (core, data, rules) and the `RheoPhysics` adapter are deterministic and headless, so a game's simulation may use only those (through `RheoCore` and `RheoPhysics`); the runtime modules, `rig/` and `editor/` belong to its presentation and tools.

### 2.3 Public API shape

Names below are working names. They are frozen in `frozen_names.toml` (RQ-12) when their task lands, and never renamed after that. Every class is a Rust gdext class in the `rheo` crate (RQ-03).

- **`RheoCore`** (`RefCounted`, `rheo/src/core_api.rs`, wrapping `rheo_sim::core`): `state_at(seed: int, day: int, time_of_day_ms: int) -> RheoState` (RQ-49; `RheoState` is a `RefCounted` snapshot with integer getters and `checksum()`, RQ-50), `time_of_day_at(seed: int, day: int, time_of_day_ms: int) -> RheoTimeOfDay` (WT-004; a `RefCounted` snapshot of sun and moon angles in turn16, moon phase, star rotation, the look key times with their seeded variants and the daylight, from `rheo_sim::core::sky_time`), `forecast(seed: int, day: int, time_of_day_ms: int, count: int) -> Array[RheoSpell]` (WX-33; `RheoSpell` is a `RefCounted` snapshot of one spell: preset, start, settled and end times, strength, peak values, rain class, temperature), `check_schedule()`, `ambience_ids()`, `ambience_at(...)`, `preset_ids()`, `preset(id)`, `is_valid_preset_id(id)` and the constant `DAY_MS` (WT-002, WT-010). `RheoState` also carries the surface state (`wetness_q16()`, `puddles_q16()`, `snow_cover_q16()`), the temperature in both units, `season()`, `rain_class()`, `current_preset()`, `next_preset()` and `preset_weight_q16(id)` (§2.3.2). Pure functions; no node, no signal.
- **`RheoRig`** (`Node3D`, `rheo::rig`): owns the module nodes. It is a tool class: seed, day, time of day, weather preset, cloud cover (`cloud_q16`), wind and tier are inspector properties (names frozen, RQ-62), update live in the editor and are saved as the scene's authored start; at run time `set_clock` overrides them (RQ-25). Its calls:
  - `set_clock(sim_tick: int, ticks_per_second: int, world_ms: int)` once per frame;
  - `set_view(slot: int, camera: Camera3D, lead_velocity: Vector3)` per view slot (§5.9);
  - `submit_disturbers(batch: RheoDisturbers)` once per simulation tick that moved anything;
  - `submit_events(batch: RheoEvents)` once per tick with events;
  - `seek(sim_tick: int, history: RheoHistory)` on a replay seek or a cut;
  - `set_tier(tier_id: StringName)`.
- **Batches are structures of arrays.** `RheoDisturbers` is one `PackedFloat32Array` of 16 floats per segment (start xyz, end xyz, radius, velocity xyz, strength, kind, flags, reserved) plus a `PackedInt32Array` of owner ids. `RheoEvents` is a `PackedInt32Array` of 8 integers per event (tick, kind, event id, owner id, size class, flags, two parameters) plus a `PackedFloat32Array` of 8 floats per event (position xyz, direction xyz, magnitude, radius). Each kind has a frozen `snake_case` id and an integer code; the table is versioned (§2.4).
- **`RheoPhysics`** (`Node`, `rheo::physics`): the environment physics and its extension API (§8.2).
- **`Rheo`** (`Object`, `rheo/src/rig/autoload.rs`): an always-on engine singleton, registered when the library loads, so game code names it bare (RQ-38). It holds no state. Now `version()`; WT-008 adds the active rig, `set_clock` and `set_tier` forwarded to it, and a relay of its signals.
- **Out:** signals for audio and camera cues (`audio_cue`, `camera_cue`) with a size class and a position, and `RheoSky`'s `light_changed` (for the game's reflection probes, WI-123) and `darkness_changed(dark)` (lamps and windows, WI-117; with hysteresis), raised once per sky step (WT-004). Besides those and the environment events of `RheoPhysics` (§8.2), nothing leaves the plugin, and nothing reads the field back for gameplay (AQ-06, FQ-05).

### 2.3.1 Project settings (RQ-35 to RQ-37)

- Keys live under `rheo/`, grouped by concern: `general`, `quality`, `data`, `accessibility`, `debug`. Each is basic or advanced. They are registered with initial values when the library loads and when the plugin is enabled, so `project.godot` holds only the values a project changed; disabling the plugin removes none.
- `rheo/quality/default_tier` (enum of the tier ids, default `medium`): the tier a new rig starts in until `set_tier`.
- `rheo/data/folder` (folder, default `res://rheo_data/`): where `.ovcd` data and bakes are loaded from. `rig` reads it and hands it to `physics`.
- `rheo/general/temperature_unit` (enum `celsius`, `fahrenheit`; default `celsius`): the unit a game shows temperatures in. Display only: the core computes in hundredths of a degree Celsius, and `RheoState` and `RheoSpell` offer both units (WX-32).
- `rheo/debug/` is reserved; WT-008 and WT-047 name its keys. They act only in debug builds.
- No setting changes what the simulation computes. Only `rig`, `debug`, `authoring` and the crate root read settings (§2.1, `cargo xtask check modules`).

### 2.3.2 The weather schedule (WT-010, WX-15, WX-17, WX-31 to WX-36)

All of it is `rheo_sim::core`, a pure function of the seed and world time, in integers (§3).

- **Calendar.** Day 0 is 2027-06-01 (Gregorian); one game day is one calendar day. The season follows the month. The start date and the hemisphere are configuration, and a host may pin the season (`schedule::Config`).
- **Presets are modular.** A preset is one table entry: state values, wind speed and schedule data (a chance per season, a spell length range, the weakest strength, tags, a temperature shift). Follow rules name tags, never presets. `PresetSet` holds the presets and rules and takes further presets under new stable ids.
- **Spells.** A day is cut into spells of 3 to 9 game hours (bad weather 3 to 6), each entered through a transition of 36 to 72 game minutes; at the game's rate that is 5 to 15 and 1 to 2 real minutes. Lengths are whole game minutes and add up to exactly one day.
- **No history.** Each day starts with an anchor spell drawn from (seed, day) alone. The rest is chained forward by weight from the season's chances, among the presets the rules allow: follow rules, no repeat, a cloud-cover step of at most 62 %, never two bad spells in a row and a pause of one mild spell after bad weather. The day's last spell is always a mild one that may come before the next day's anchor, so every rule, the pause included, also holds across midnight. A day depends on the seed, the day and the next day's anchor only, and days join without a jump.
- **Across midnight (WX-36).** When the next day's anchor has the preset the day ends on, the last spell takes the anchor's values and the anchor continues it with no transition: one spell of up to 18 game hours. A day's anchor never ends its day, so such a spell spans two days and no more. Only mild presets continue, and only when the spell before was not bad. About three midnights in ten are crossed this way; at the others a new spell starts at 00:00.
- **The check.** `schedule::check` proves for a preset set that the generator cannot stall: it reports spell lengths that cannot fill a day (or that reach a full day), presets with no chance, dead ends, and pairs with no mild bridge to a next-day anchor. `RheoCore.check_schedule()` returns its sentences; the editor shows them (WT-008).
- **Two layers.** On top a weight per preset (`Mix`): at most two presets have a weight, and the current weather is the one with the highest. Underneath the small state, blended from the two spells. Within a transition each part follows its own curve (`curves`): clouds lead and rain follows when weather builds, rain stops first and clouds leave last when it clears. A module maps a state value to its own strength through a `Curve` (WI-602).
- **Climate.** Temperature, in hundredths of a degree Celsius, is the month's mean, a seeded offset per day, a daily wave damped by cloud, and the presets' shift. Between 2 °C and −1 °C rain turns into snow, with no new schedule roll (WI-014).
- **Surface.** Wetness, puddle level and snow cover are stepped every 15 game minutes when the day's timeline is built, and stored as keyframes. Two chains are stepped, one that starts dry three days earlier and one that starts dry a day after it; a keyframe is their blend, shifting from the first to the second over the day. The day's last keyframe is then exactly the next day's first. The surface remembers everything since the start of the day before yesterday in full; snow cover fades when it is three to four days old, also in frost.
- **Sources.** The weather a module reads is built in a fixed order: the schedule, local modifiers, events, a spot or challenge condition, a developer override. Each later source may pin single values (`sources::Pins`). `Core` applies them in the `ApplyLocal` phase.
- **Signals.** `rain_started`, `rain_stopped`, `snow_started`, `snow_stopped`, `storm_started`, `storm_ended`, `fog_formed`, `fog_cleared`, each with an on and a lower off threshold, emitted in that order in the `EmitSignals` phase. A seek emits none. Rain strength has the classes `none`, `drizzle`, `light`, `moderate`, `heavy`, `storm`.
- **Forecast.** The next spells with start, settled and end times, strength, peak values and temperature; a spell that runs across midnight is one spell. It is exactly what then happens (a test walks every tick of one real hour).
- **Game values and ambience.** A game declares its own value with a default and a value per preset; it is blended by the preset weights (`values`). The ambience layer (`ambience`: steam, litter, pollen, fireflies) has its own PCG stream, a level per two-hour slot, and gates by time of day, rain, temperature and wind.

### 2.4 Versioning

- The plugin uses semantic versions. The game vendors an exact commit (WT-009). `addons/rheo/VERSION` holds the version, the commit and a hash of the vendored tree, `addons/rheo/` with its release libraries (RQ-05); `cargo xtask hash` writes it, and a game check recomputes it, so a hand edit in `game/addons/rheo/` fails CI.
- Each data kind (§4) has its own major and minor version. A reader accepts its own major only. A minor version adds fields at the end and never changes old ones.
- The event and disturber schemas carry a version. The cosmetic event track of a replay (TQ-09) stores that version, and a newer plugin reads every older one.
- Frozen names: folder, shader prefix `rheo_`, include paths, global parameter names, preset ids, event kinds, data kinds. The list is `frozen_names.toml` at the repository root, checked against the code by `cargo xtask check names` (RQ-12, WT-001, WT-048).

### 2.5 The native library (TQ-13, revised by RQ-03 to RQ-05, RQ-14 to RQ-21, RQ-41 to RQ-43, RQ-67 to RQ-73)

- **Language.** Rust, edition 2024, toolchain pinned to 1.100.0 in `rust-toolchain.toml`, on the `godot` crate (gdext) `=0.5.6` with the features `api-4-7`, `experimental-threads` (RQ-81: Rust code in `gpu/` and in a module's `CompositorEffect` runs on the render thread under the "Separate" thread model; RQ-83: pure Rust work may also run on scoped worker threads that call no engine API) and `experimental-godot-api` (RQ-82: binds Godot's experimental classes, among them `Compositor` and `CompositorEffect`). `compatibility_minimum` in `addons/rheo/rheo.gdextension` is 4.7. No C++ and no godot-cpp (RQ-03, RQ-04, RQ-14).
- **Build.** One Cargo workspace (§2.1); `cargo xtask build` builds `librheo` for the host into `addons/rheo/bin/`. Release profile: opt-level 3, fat LTO, codegen-units 1, `panic = "unwind"` so gdext can catch a panic, line tables for crash symbols. Targets: Windows x64, macOS universal (arm64 and x86_64), Linux x64; x86_64 builds use `target-cpu=x86-64-v3` (AVX2), so CPUs without it cannot load Rheo (RQ-17). The Steam Deck uses the Linux build.
- **Floats.** Rust has no fast-math flag and never fuses a multiply and an add unless the code calls `mul_add`, so the strict-float flag checks of the C++ plan fall away. The rules are integer anyway (§3); floats appear only in `physics/quantise.rs` and in presentation code (RQ-16).
- **Checks** in the plugin's CI, automatically on Linux (pushes to `main` and pull requests) and by hand on Windows and macOS through the `os` input of `rust.yml` and `godot.yml` (RQ-67): `rustfmt --check`, `clippy -D warnings` with the lints of RQ-16, cargo-deny (bans with the crate allow-list of RQ-07, licences and sources; advisories weekly, RQ-70), `cargo xtask check` (modules, frozen names, `references/`, the 600-line cap), cargo-nextest, doctests, gdtoolkit, and the headless Godot runs of `rheo_itest` (RQ-15, RQ-60). The crate allow-list is also checked by `cargo xtask check crates` (RQ-43). The steps are `cargo xtask ci` commands (RQ-72), and a pre-push hook runs the quick ones (RQ-73). A push that changes only documents nothing checks starts no build (RQ-68). The GPU tests on lavapipe run by hand (TQ-30). Fat-LTO release builds and release-profile tests are in the manually started `release.yml` (RQ-67).
- **Dependencies.** An allow-list, each addition logged: `godot`, `sha2`, `ruzstd`, `thiserror`, `bytemuck`, `smallvec`, `tracy-client` (feature `profiling`), `clap` (xtask only), `sha2` also in xtask for the tree hash; dev: `proptest`, `insta`, `divan`, `criterion` (RQ-07, RQ-20, RQ-21, RQ-27, RQ-32).
- **Releases.** `cargo xtask package` builds a release zip, attached to a GitHub Release by the manually started `release.yml` and zipped with the system `zip` tool (RQ-44), with `LICENSE` (Apache-2.0) and `NOTICE` and, for the three platforms, both the release libraries without editor code in `bin/release/` and optimised editor-enabled libraries in `bin/debug/`, so the plugin loads in a game's editor (RQ-02, RQ-41). `VERSION` covers `bin/release/` only; the package's SHA-256 list, `addons/rheo/SHA256SUMS` (kept out of the tree hash), pins both sets (RQ-47). A game's debug export may carry the editor-enabled library; release exports never do (RQ-48).
- **Our game (RQ-05, revises TQ-14).** The game vendors Rheo's release libraries into `game/addons/rheo/bin/` through Git LFS, pinned by SHA-256, like its other GDExtension addons. It builds no Rust and vendors no `native/`. host-task (was WT-091) changes accordingly.
- **One implementation (TQ-15).** There is no GDScript copy of the rules.

## 3. Integer rules (core, data, simulation side)

These hold in `rheo_sim` (core, data and rules, in Rust with `i64` and the unit newtypes of `units.rs`, RQ-18), and in the GDScript simulation code of the game. The rules follow physics §6.1 in addition. Where a rule below names GDScript behaviour (E16), Rust code states the operation instead: `div_euclid`/`rem_euclid` or our `floor_div`/`posmod`, and `wrapping_*` or `checked_*` calls, never a bare `as` cast (RQ-18).

1. **Units.** Length in millimetres (`int`), time in simulation ticks (120 per second) and world milliseconds, angles in 1/65536 of a turn, a direction for fire wind in eight steps (FQ-17), speeds in millimetres per tick, fractions in Q16 (65536 = 1.0); for bodies, mass in grams, proxy volume in mm³, linear impulses in g·mm per tick, angular velocity in 1/65536 turn per tick, angular impulses in g·mm²·(1/65536 turn) per tick and orientation as a Q16 3×3 basis (RQ-76, RQ-77).
2. **Floor division and modulo.** Grid indices, window snapping and cell lookup with negative world coordinates use `floor_div(a, b)` and `posmod(a, b)`. The plain `/` and `%` truncate toward zero (E16) and are banned on values that can be negative. The core ships `floor_div` with tests on both signs.
3. **Overflow.** GDScript `int` is 64-bit and wraps silently (E16); Rust panics on overflow in debug builds and wraps in release, so `rheo_sim` writes every operation that can overflow as `wrapping_*` or `checked_*`. A product of two Q16 values is computed in 64 bits and shifted back. Every helper states its input range; out-of-range input returns an error or clamps, and never panics (RQ-16, AGENTS.md).
4. **Shifts.** `>>` on a negative value is arithmetic (E16). A logical shift masks the result: `(x >> n) & ((1 << (64 - n)) - 1)`. In Rust, `rheo_sim::rng` (PCG) does its output rotation on `u64`/`u32`, where `>>` is logical, so no mask is needed there.
5. **Random numbers.** PCG streams seeded per system (physics §6.1 rule 5). Never `randf`, `randi` or `hash()`; `hash()` is not stable across engine versions.
6. **Order.** Iterate arrays by stable id. No dictionary iteration in state code.
7. **Checksums.** Stream checksums are FNV-1a 64 over little-endian integers. It is written with wrapping 64-bit multiplies (`wrapping_mul` in Rust, free in GDScript). File hashes are SHA-256 through the `sha2` crate in Rust and `HashingContext` in GDScript.
8. **No floats in state.** Floats appear only in presentation (shaders, the rig). The clippy deny lists of `rheo_sim` enforce this (§2.1).

## 4. Data formats

### 4.1 The container

Every file the simulation reads is an `.ovcd` file in one container format, written by Rheo's bakers and read by `data/`:

| Field | Size | Content |
|---|---|---|
| magic | 4 | `OVCD` |
| container version | 2 + 2 | major, minor |
| kind | 4 | four letters, below |
| kind version | 2 + 2 | major, minor |
| header size | 4 | bytes |
| payload size | 4 | bytes, after compression |
| compression | 1 | none or one zstd frame, read and written with `ruzstd` (pure Rust, RQ-21) |
| reserved | 7 | zero |
| header | variable | per kind: ids, grid sizes, units, the bake's provenance (tool version, parameter hash, date) |
| payload | variable | little-endian integers only |
| hash | 32 | SHA-256 over everything before it |

- The game adds every `.ovcd` hash to the content hash (physics §6.1 rule 8). A replay of a run with another file fails verification, as it should.
- `.ovcd` files are not Godot resources. The export presets must include `*.ovcd` as non-resource files (a work item of the game task host-task; `export_presets.cfg` is a hot file there). The layout in bytes is `rheo_sim::data` (WT-077, RQ-53 to RQ-56). A minor version appends: unit codes at the end of a kind's unit table, fields at the end of the header, of a fixed-size record (every record list carries its record size) and of the payload; a per-cell array or plain index list changes only with a major version. No decoded payload exceeds 32 MiB (interview 24 R5.7); a reader refuses a header that announces more before decoding.
- They live under `res://rheo_data/`, the default of `rheo/data/folder` (RQ-36, RQ-57), for example `res://rheo_data/spots/<spot_id>/`.

### 4.2 Kinds

| Kind | Holds | Reader | Task |
|---|---|---|---|
| `WVOL` | water volumes: shape, level, depth class, drag table, current vector or flow grid | native module: water volumes | WT-085, WT-050 |
| `FCON` | force cones for jets and vents: apex, axis (Q14 unit vector), length, half-angle as a Q16 tangent, strength table by distance, cycle in ticks | native module: force cones | WT-086, WT-051, WT-070 |
| `SPIL` | a baked spill: grid, cell size, origin, keyframe interval, then per keyframe the depth (u16 mm) and velocity (i16, 1/64 mm per tick) of the active rectangle; no foam or other look, which stays in the bake's picture textures (RQ-58) | native module: spills | WT-034, WT-040, WT-087, WT-054 |
| `FIRE` | flammable nodes (id, position, fuel, ignition threshold, burn ticks), neighbour lists baked by distance, a ground fuel grid (u8 per cell) | native module: fire | WT-088, WT-072 |
| `SPOT` | a spot's fixed environment: water levels, valve states, jet and vent phases, fire state, wind (direction in eight steps and strength), time of day | `game/sim/world/spots/` | WT-080 |
| `GRND` | ground height (u16 mm above the chunk base) and obstacle bits per chunk, with the cover height in stage 2 | `field/` (as a texture) and, from stage 2, the simulation | WT-038, WT-012 |

A spill's file size target is **4 MB or less** for 20 to 40 seconds [target]. WT-034 sets the grid, the keyframe rate and whether zstd is needed.

## 5. The GPU field

### 5.1 Devices, threads and the frame driver

- **Everything displayed runs on the main device** (E7). A local device is used for offline bakes (spills, gas loops, cloud loops) and for kernel tests with readback (E1).
- **One frame driver** in `gpu/` connects to `RenderingServer.frame_pre_draw`. Once per frame it records the field's work for that frame and runs it through `RenderingServer.call_on_render_thread` (E9). No module calls the main device anywhere else, except from its own `CompositorEffect` callback, which Godot runs on the render thread (RQ-81, RQ-82); this keeps the code correct under the "Separate" thread model (E10). Work queued in `frame_pre_draw` is drawn in the same frame, under both thread models (E26, WT-078). The driver is owned by the `RheoGpu` engine singleton; each module adds a render-thread half that records its passes, and a frame keeps a debug list of them. Under "Separate" the render thread is a second thread, so what crosses to it is plain data (RIDs, bytes, numbers) and gdext runs with `experimental-threads` (RQ-81).
- **Pipelines are made at load**, not on first use, so the first splash does not hitch. GLSL sources are `.glsl` files imported as `RDShaderFile`. The export shader baker does not cover them (E29), so each is built on the device at load; that took about 30 to 70 ms for all 36 pipelines on the M1's Metal driver (WT-078).
- **No readback in a frame's critical path.** `texture_get_data_async` is allowed only for tools and tests (WT-047).

### 5.2 Pass order in one field step

| # | Pass | Notes |
|---|---|---|
| 1 | Upload | Disturbers and events to storage buffers, parameters to a uniform buffer, with `buffer_update` |
| 2 | Shift | If the anchor crossed whole cells, the window's content moves by that integer offset (§5.5). The shift is folded into each layer's first read; only pressure is copied. Every texture that still holds the last step's state is read at the position plus the shift (TQ-31) |
| 3 | Inject | Events and disturbers gathered into ripple, velocity, dye, gas, flood and floater inputs (§5.8). For ripples, velocity and scalars the gather is folded into the layer's own pass (4, 5 and 6), after the layer's step, and the scalars' fade into the same pass, so each of these layers takes one pass per step; a separate inject kernel stays for layers without a pass of their own (WT-078) |
| 4 | Ripples | Wave step on the ripple layer |
| 5 | Velocity | Advect velocity, add forces (gas buoyancy), vorticity on the tiers that have it, divergence, pressure, projection |
| 6 | Scalars | Advect foam, dye, blood paint, gas density and temperature |
| 7 | Flood | Shallow-water substeps on the active patches |
| 8 | Floaters | Integrate the floaters (§5.10) |
| 9 | Containers | Passes 3 to 8 for every active tile of the container atlas, with per-tile parameters and an indirect dispatch |
| 10 | Publish | Copy the current state into the published textures; keep the previous state for interpolation; write the view-state texture (§5.9) |
| 11 | Timestamps | One pair of timestamps per module, read by the budget view, and only in a frame where the module records a pass. A pair per pass group inflates what it measures (WT-031) and is a debug mode (TQ-31) |

Passes 1 to 9 run only in a frame where the field clock advances (§5.7). Pass 10 and the interpolation factor update every frame.

### 5.3 Layers, formats and algorithms

| Layer | Format | Algorithm | Stability |
|---|---|---|---|
| Ripples | `R16G16_SFLOAT` (height, previous height) | Damped explicit wave equation on a 5-point stencil | Courant number c·Δt/Δx ≤ 0.5. The wave speed is clamped from Δt and Δx each step |
| Velocity | `R16G16_SFLOAT`, staggered: the x component on a cell's left face, the y component on its lower face (TQ-31) | Semi-Lagrangian advection; on High and up a MacCormack correction clamped to the neighbour range | Semi-Lagrangian is unconditionally stable; the clamp keeps MacCormack bounded |
| Pressure | `R32_SFLOAT`, plus divergence in `R32_SFLOAT` | **Default:** red-black successive over-relaxation, warm-started from the last step, with `GRND` obstacle cells as walls (§5.3.1): 8 iterations on Deck and Low, 12 on Medium, 16 on High and Very High, 24 on Ultra [target, WT-031]. **Fallback only (TQ-16, TQ-31):** a warm-started separable filter step, one horizontal and one vertical pass of a wide filter that we fit ourselves from the published Poisson filters [R13], applied to the residual (divergence minus the Laplacian of the last pressure) and added to the last pressure times a leak below one. The fit caps the gain so that one step removes at most the whole residual at every wavelength, and more than none: the projection runs in the same step, so pressure and velocity form a loop that settles in one step at exactly the whole residual, oscillates more and more up to four thirds of it, and grows beyond (WT-031 saw that) or at none. No tier uses it; it is the last fallback of the Low tier (FQ-18). Pressure on a half-resolution grid (TQ-18) is not adopted: it leaves 33 % of the divergence (WT-031) | Red and black passes are separate dispatches, so there is no write race |
| Foam, dye, blood paint | `R8G8B8A8_UNORM` | Advected by velocity, made at fast flow and impacts, faded by a fixed amount per step. A factor just below one rounds back to the same 8-bit value, so faint dye would never fade (TQ-31) | — |
| Flood patches | depth `R32_SFLOAT`, outflow to four neighbours `R32G32B32A32_SFLOAT`, ground from `GRND` | Virtual-pipe shallow water (Mei, Decaudin and Hu 2007) with the clamps of Chentanez and Müller 2010: depth ≥ 0, a wet-and-dry threshold of 1 mm, outflow scaled so a cell never goes below zero | Substeps n = ceil(Δt / Δt_max), Δt_max = 0.5·Δx / (u_max + √(g·h_max)), at most 4 per step; beyond that, speed is clamped and the overflow is counted in the budget view |
| Gas | density and temperature `R16G16_SFLOAT`, velocity `R16G16_SFLOAT`, pressure `R32_SFLOAT` | As velocity, plus buoyancy (up force from temperature minus a weight from density), dissipation per second, and vorticity confinement on High and up | As velocity |
| Thick-liquid pool (blood) | `R16_SFLOAT` height | Thin-film spreading: flux grows with the cube of height along the slope of height plus ground | Explicit; Δt ≤ Δx² / (4·D_max), substepped |

- **Why 32-bit for pressure and flood depth:** pressure needs the precision to converge, and flood water must conserve volume; half floats lose millimetres at metre depths. The other layers carry looks only, and half floats halve their bandwidth.
- **The edge (TQ-31).** The window's edge is open: pressure is 0 outside. The last column and row are outside cells, so every solved cell has its four faces stored. A container tile's edge is closed instead: it is a wall.
- **The cell mask (WT-078).** Only one kernel reads the walls: it packs what a pass needs to know about a cell and its neighbours into one texel of a cell mask (`R32_UINT`). Every other kernel reads the mask, so no two passes can disagree about where the walls are, and a pass reads one texel where it would read the walls of up to five cells. The mask is made again whenever the walls or the tiles change; in a follow window that is every step that shifts, because the obstacles stay fixed in the world. Each red or black half sweep visits only its own cells: its dispatch is half as wide.
- **Fallbacks.** At start-up `gpu/` checks every format with `texture_is_format_supported_for_usage` and `sampler_is_format_supported_for_filter`, and swaps a missing half-float format for its 32-bit twin. If a 32-bit format is missing, the module that needs it stays off and says so in the log and the debug panel. There is no solver-free tier (AQ-13; AQI-020 parked).

#### 5.3.1 Obstacles in the velocity and gas layers (TQ-17)

- **Walls.** A cell whose `GRND` obstacle bit is set is a wall cell. The relaxation step treats a wall face as closed: no flow passes through it, and flow slides along it (free slip). In the stencil, the pressure of a wall neighbour is replaced by the cell's own pressure, and divergence and projection set the normal velocity on a wall face to zero. Advection does not trace into wall cells.
- **Moving bodies** stay disturbers (§5.8). They push the flow; they are not walls.
- **On a tier that uses the filter step** (TQ-16), the filter reaches across walls. Walls there become damping masks: velocity and dye are scaled down in and next to wall cells. Fluid can leak through walls one or two cells thick. WT-031 shows the leak beside a kerb and a bench before a tier adopts the filter step.
- **Convergence test.** On the relaxation step, divergence after the step stays below a stated bound. The filter step only approximates the solve and, being warm-started, settles over several steps, so its bound applies after k steps of a still scene. Projection still runs in the same step on both methods (§5.2); we do not take over the studied product's one-step lag. WT-078 states both bounds.
- **Downhill flow (TQ-18; on every tier, TQ-31).** Where dye or foam lies on a slope, the `GRND` slope adds a small downhill force, so a spill in the window runs downhill without a flood patch. It is weighted by the local density, so it does not stir empty cells.

### 5.4 Grid sizes and rates per tier

| Tier | Window | Cell | Step rate | Containers (atlas) | Flood patches active | Floaters |
|---|---|---|---|---|---|---|
| Low (the Steam Deck) | 256² | 0.25 m | 30 Hz | 512² | 1 | 256 |
| Medium | 256² | 0.2 m | 60 Hz | 512² | 1 | 512 |
| High | 256² | 0.2 m | 60 Hz | 1024² | 2 | 1024 |
| Very High | 512² | 0.125 m | 60 Hz | 2048² | 3 | 2048 |
| Ultra | 512² | 0.1 m | 60 Hz | 2048² | 4 | 2048 |

The tier ids are `low`, `medium`, `high`, `very_high` and `ultra` (RQ-39). Low is the tier the Steam Deck runs, so every Deck budget of §5.11 is a Low budget. Tiers change only GPU and presentation costs, never what the simulation computes (RQ-37). All of these are **[target]** values. WT-031 sets the final ones from measurements (window size, cell size and whether the window must lead the anchor at 10 to 15 m/s). WT-031 also decided the options of TQ-16 and TQ-18 (TQ-31): red-black pressure, downhill flow and the folded shift on every tier; no filter step, no half-resolution pressure and no cheap floater mode on any tier.

### 5.5 The follow window

- The window's origin snaps to whole cells. When the anchor crosses cells, pass 2 copies the content by the integer offset, so marks stay fixed in the world. Cells that enter the window start empty. Nothing is resampled, so the shift adds no blur.
- The window leads the anchor along its velocity by up to a quarter of its width [target, WT-031].
- An 8-cell band at the edge fades the field out, and readers blend to their passive pattern there.

### 5.6 Fixed containers and the atlas

- Containers (basins, pools, hydrant patches, gas containers) are tiles of one atlas per layer set: 64², 128² or 256² tiles.
- Each tile has an activation distance, a pause when unseen, a lower rate when far, and a start from a saved snapshot (AQI-004, AQI-005).
- One indirect dispatch per pass covers all active tiles, with a tile table in a storage buffer. The number of active tiles per tier is a budget value. Every kernel reads the table at binding 0, and a follow window is a table with one tile, so the window and the containers run the same kernels. The table starts with two sets of dispatch arguments: one for every cell, one half as wide for the red-black half sweeps (WT-078).

### 5.7 Time

- **The field steps on simulation time** (AQ-11). Its clock is the simulation tick. One field step covers `step_ticks = 120 / rate` ticks: 2 at 60 Hz and 4 at 30 Hz.
- Each frame the driver runs the steps that the simulation ticks of that frame cover, **at most 4 per frame**. The remainder is carried to the next frame.
- **Interpolation.** Readers blend the previous and the current published state by the fraction of the next step that has passed. A state published in a frame is drawn in that frame (E26), so the fraction is the one of the frame being drawn. Slow motion (fewer ticks per second, physics §4) then plays smoothly with no change to the solver, and the field moves at the same speed in kind at every frame rate.
- **Hit-stop and pause** run no steps, and the fraction stays where it is.
- **Fast playback** (replays at 2× and more) hits the 4-step cap. Further steps are dropped, the field lags and looks calmer. This is accepted, because replays restore looks "in kind" (AQ-11).
- **Seek and camera cuts.** The field is cleared and rebuilt from the last W seconds of disturbers (from the transform track) and events (from the cosmetic event track, TQ-09). W is 2 s, and 1 s on the Deck [target]. The rebuild runs at most 30 steps per frame while the replay holds its first frame.

### 5.8 Inputs

- **Disturbers** are line segments from the last to the current position (AQI-007): up to 64 per frame, 32 on the Deck [target]. Every cell gathers from all segments; there is no scatter and no float atomic (E3). Above 64 a binning pass sorts segments into 8×8 tiles with `uint` atomics on a storage buffer [unverified on D3D12].
- **Events** are tick-stamped (splash, jet on and off, spill start, bleed, ignite, extinguish, valve). The plugin keeps a ring buffer that covers the seek window W. Splash shapes are seeded from a hash of the event id and its tick, so the same events give the same shapes (WT-043).
- Packing disturbers and events is CPU work on the main thread and counts toward the plugin's CPU budget (§5.11).

### 5.9 Readers and view slots

- One include, `addons/rheo/shaders/field.gdshaderinc` (RQ-10), samples the field with the window origin, the edge fade, the interpolation and the passive fallback.
- **Global shader parameters are process-wide** (E8), but more than one view can draw in the same frame. The clip export runs as a background queue (host-task) next to play. So the field and the clouds are published per **view slot**:
  - Textures are `sampler2DArray` globals with two layers per slot: the current and the previous state, for the blend of §5.7. A publish writes the older layer and flips which one is current, so nothing else is copied (WT-078).
  - Per-view scalars (window origin, cell size, time, sun and wind) are rows of a small `RGBA32F` view-state texture, also a global. Column 3 holds the direction towards the sun and column 4 towards the moon (xyz, w 2 once written: a missing texture reads Godot's default white, 1), every frame (WX-41). `RheoSky` starts the driver in a running game, so the sky's view state is live without other GPU modules.
  - Textures that are published together form a publish group (the field, the clouds, the gas). Each group steps at its own rate, so each has a column of the view state of its own, with the share of its next step that has passed and which of its two layers is current (WT-078).
  - A reader picks its slot from an instance uniform (`instance uniform int rheo_view_slot`). A sky material gets its slot as a material uniform per environment.
  - Two slots in v1: play and clip export. On the Deck the second slot exists only while an export runs [target].
- `StandardMaterial3D` cannot read globals [R03]. Every reader of the field is an Rheo shader or uses the include.

### 5.10 GPU floaters (TQ-01)

- Non-scoring things (balls, bottles, litter, leaves, debris bits) are floaters: a storage buffer with position, velocity, orientation, radius and density for each.
- A compute pass moves them: gravity, buoyancy from the field's water height (window, containers, flood patches, analytic water planes), drag toward the field's velocity, a spin from the curl of the flow, and collision with the ground map (`GRND`).
- The same pass writes their transforms into a MultiMesh buffer (E12), so no data comes back to the CPU. Floaters are seeded from events and authored spawn areas, so the same events give the same floaters in kind.
- Floaters may stir the field as weak disturbers that are gathered on the GPU. They never touch a physics body, a score or a replay.
- **Cheap mode (measured option, TQ-18).** On the Deck, a floater may take its height straight from the field's water height, with no vertical inertia, and keep only the drift and spin. WT-031 measures it against the buoyancy pass.
- Floaters that leave the window fade out by chance in a soft band at its edge instead of popping, and fall back to an analytic water plane where one exists.

### 5.11 Budgets

**GPU on the Deck (TQ-02), the worst agreed scene,** measured with timestamps (E11):

| Module | Deck share |
|---|---|
| Clouds (ray-march and composite) | 1.8 ms |
| Sky, ambient refresh (amortised), cloud shadows | 0.5 ms |
| Field simulation (window, containers, flood, gas, floaters) | 1.0 ms |
| Water surfaces | 1.2 ms |
| Gas cards | 0.9 ms |
| Splashes, floaters drawn, particles | 0.6 ms |
| **Rheo total** | **6.0 ms of 14 ms** |

Until a Deck or a Deck-profile machine exists, these figures are only targets (TQ-05). The M1 numbers are recorded beside them as relative numbers.

**GPU memory** [target]: Rheo 128 MB or less on the Low tier (the Deck). Rough shares: clouds 40 MB (noise and loops), field and atlas 24 MB, gas 8 MB, water textures and flipbooks 32 MB, spills and other baked playback 24 MB. Every module reports its allocation through `get_memory_usage` and its own counters in the budget view.

**CPU, main thread** [target]: Rheo 0.5 ms or less per frame at p95 on the Deck profile (rig, packing, events, globals, sky update), inside the 2.0 ms gameplay-script budget of physics §8. Until that machine exists, the proxy target is 0.2 ms on the M1.

**CPU, simulation** [target]: the native module (§8): its rules, its adapter and the disturber packing, take 0.5 ms or less per rendered frame (2 ticks) at p95 at their caps on the Deck profile, 0.2 ms on the M1 as a proxy. A GDScript version measured about 0.93 ms on the M1 for a small part of the work (E22), so the rules are native (TQ-13). It counts toward the 4.5 ms physics budget of physics §8. The cost probe WT-089 measures the native module at the caps before the rules are built.

## 6. Sky and clouds

- **The atmosphere (WX-37, WT-004).** A physically based sky (Rayleigh and Mie scattering, ozone, multiple scattering, ground albedo) is evaluated once per sky step into lookup tables, then graded by the authored key-time looks and their seeded variants (WI-102). Per step, one environment state drives the sky material's uniforms (one radiance refresh, E24), the lights' colours and energies and the fog. Every frame, from the exact world time, the sun and moon move: their lights' directions, the sky's discs (per-view state columns 3 and 4, which refresh no radiance), the lens flare and the light shafts (WX-41). Per-frame extras are tiered (WX-39). Concepts: [research 15](research/15_unreal_sky_light_fog.md).
- **The sun lens flare (WX-40, WT-004).** A second compositor effect after the transparent pass draws the sun's flare in linear colour before tonemapping: glare, starburst, a streak, ghosts along the line through the screen centre, a halo and lens dirt. A small pass measures how much of the sun's disc is open sky in the depth buffer, and the flare fades with it. Every part is a value of a `RheoLensFlare` resource. No `TIME` (E15): nothing in it moves except with the sun and the camera. Off on Low (WX-39).
- **The cloud map is a pure function of seed and time** (WX-10, WX-14, WX-20). The core gives cover, type and wind as integers. The loops of FQ-04 give shape and motion.
- **Layers (WX-28).** The sky holds one or more cloud layers, and every one is ray-marched. Each layer has its own altitude band, its own loop or map channel, and cross-section profiles: a column's base and top altitude follow from the field's density and the cloud type. Cirrus is a thin, high layer whose loops are baked with strong shear. There are no 2D cloud layers (WX-20). The ray marches the layers in order, and the cloud shadow map takes all of them into account ([research 14](research/14_unreal_volumetric_clouds.md) §3.10).
- **Styles (WX-29, WX-30).** A cloud style is GLSL written against an interface Rheo defines, and it is compiled into the compute passes (trace, shadow map, cheap ambient version). The interface has four parts:
  - density at a point;
  - an optional conservative bound;
  - shading of a sample from its light transmittance, ambient light, angles, altitude, time of day and overcast;
  - style constants: profiles, noise choices and colour ramps.

  A project may replace the style completely. Rheo keeps the passes, reconstruction, the shadow map, skipping, step budgets and time; style code never reads `TIME`. A style without a bound, or one that adds density outside its layer's coverage and cross-section, runs with skipping off, and the budget view reports it. Rheo ships two styles written against this interface: a physically based one and a painted, anime-style one (EX-106). Built-in styles ship precompiled. The compile cost of project styles at load is [unverified] (research 14 §3.11).
- **Choosing a loop.** The core picks the loop family from the cover class, and the loop and its phase from a PCG stream of seed and day. The frame index is `floor_div(world_ms, frame_ms)` modulo the frame count. The shader blends between two frames along the baked flow by the fractional part. Two machines with the same seed and time pick the same frames; GPU rounding only changes the blend in the last bits.
- **Baking a loop** (WT-065) runs our own 2D solver offline on a local device:
  - a top-down domain with periodic edges, so it tiles in space;
  - sources that repeat with the loop period;
  - a warm-up until the statistics settle;
  - one period recorded, and the end blended into the start along the flow, so the loop has no seam in time.
  - Output: density and type as a two-channel texture and a low-resolution flow texture, VRAM-compressed. Per layer (WX-28), the bake also stores cross-section data (column base and top) with tile mips for empty-space skipping. Target: 16 MB or less per family and 40 MB for all clouds on the Deck [target].
- **The ray-march** runs in a compute pass at reduced resolution, with temporal accumulation (E18). Rheo's reconstruction blends history itself, with a neighbourhood clamp and reprojection that follows the wind and the loop flow. It does not rely on TAA, which the Deck and Low tiers lack (research 14 §2.3, §3.4). The pass design is inspired by Unreal Engine's cloud renderer, studied in a clean room (research 14). The sky shader samples the result by screen position, so geometry hides it for free. The ambient-light pass uses a cheap analytic version of the same map, with a stepped refresh (WI-128) that sets a sky material uniform: a changed global shader parameter never refreshes the sky's radiance, and a changed sky material uniform always does (E24). The cloud shadow map refreshes in slices by default (8 slices; the user, 2026-12-03, WT-081): a full refresh of overcast costs about 1.89 ms on the M1, over the 1.8 ms share.
- **History** is reset on a seek, a cut and a large time jump. The first frames after a reset are noisy until accumulation refills (about 16 frames for a 1-in-16 update) [R05].
- **The cost probe (TQ-06, WT-081)** measures a bare ray-march at 800p, at several step counts and resolutions, before WT-005 starts. Research 14 §4 gives what it builds and its sweep.
- **Cloud shadows:** how they reach every material is open. A `DirectionalLight3D` projector is unverified [R05], and a global sampler needs our shaders everywhere. WT-006 decides.

## 7. Gas

- **Containers** are upright tiles in the atlas that turn toward the view around the vertical axis only, so buoyancy stays in the plane (FQ-01). Disturbers project onto the plane when they are within a depth band in front of or behind it.
- **The renderer** is a spatial shader on a camera-facing card. It ray-marches the 2D density as a thickness field and takes self-shadow from one light, with an unlit tier. There is no half-resolution transparent pass (E19), so cost is controlled by:
  - a cap on card size on screen;
  - a cap on march steps per pixel by tier;
  - a fade when the camera comes close;
  - a limit on overlapping cards.
- **Loops** for far and repeated plumes use the same bake path as clouds and spills (WT-068).

## 8. Environment physics (TQ-11, TQ-12)

Rheo holds the generic environment physics as plug-and-play rules that work with any Godot physics server (TQ-11). The rules are Rust in `rheo_sim::rules`, and the adapter is `rheo::physics` in the plugin's library (TQ-13, RQ-03, §2.5). Games add their own rules on top through an extension API. The plugin still never reads the GPU field back for gameplay (AQ-06, FQ-05); the rules work on their own integer state and baked data.

### 8.1 The rules

| Rule | Does | Data | Tasks |
|---|---|---|---|
| Water volumes | Planes and boxes with a level, depth classes, drag tables, currents (one vector or a baked flow grid); buoyancy from each body's proxy points; surface crossings with speed, angle, mass and the part under water | `WVOL` | WT-085 |
| Force cones | Jets and vents: cone test, strength by distance from a table, cycles in ticks | `FCON` | WT-086 |
| Spills | Depth and velocity at a body from a baked spill, by fixed-point bilinear sampling in space and linear sampling between keyframes; drag and carry | `SPIL` | WT-087 |
| Valves | Level changes of a volume over a fixed number of ticks | the environment state | WT-087 |
| Fire | Integer heat on flammable nodes and a ground grid, double-buffered, stepped every 6 ticks (20 Hz), neighbours from baked lists, wind as integer weights per direction, caps and burn-out; water from volumes, cones and spills puts it out; exposure per registered body per step | `FIRE` | WT-088 |

- **Integer only (TQ-12).** Every rule follows §3 in Rust with 64-bit integers: millimetres, ticks, Q16, floor division, PCG. Floats appear only where states are read and impulses written, in `physics/quantise.rs` only (§2.5). The same inputs give the same outputs on every platform. Whether the physics step itself is deterministic is the server's job; for our game that is Box3D.
- **Caps.** Every rule has a fixed maximum (volumes, cones, tracked bodies, proxy points per body, burning nodes, burning cells), set by the game, with a default. Over a cap, the extra items are ignored by a stable rule and counted.
- **Tests.** Each rule has nextest vectors, proptest properties and insta snapshots in `rheo_sim/tests/`, run in hosted CI on Linux on every push and on Windows and macOS by hand (RQ-67), and API tests in headless Godot through `rheo_itest` (§8.2, RQ-15, RQ-60).

### 8.2 The adapter and the extension API

`RheoPhysics` is the only part that touches a physics server, and it uses only `PhysicsServer3D` (E20). It is Rust in the `rheo` crate and is used from GDScript like any engine class.

- **Bodies.** A game registers a body by its RID with a stable id, an owner id and a proxy: up to 8 sample points with radius and volume in mm (WT-085 fixes the limits). Owner ids are opaque integers; the plugin never assumes a player, `player_id`, `the host world` or `the host time director`.
- **One step.** Per step: read each registered body's transform, velocities and mass through `body_get_state` and `body_get_param`, quantise them to mm, mm per tick, 1/65536 turn per tick, a Q16 basis and grams (RQ-76, RQ-77); run the rules in a fixed order (the stand-in `test_box` of RQ-75, valves, water volumes, force cones, spills, fire), then the custom rules; convert each body's result once to float impulses and apply at most one `body_apply_central_impulse` and one `body_apply_torque_impulse`. Impulses, not forces, so the result does not depend on how a server builds up forces across held ticks (E21).
- **Tick source.** By default the node steps once per physics tick from `_physics_process`. A game can switch that off and call `step(tick: int)` itself; our game calls it from the host time director before the server step.
- **No `Area3D`.** The rules test volumes and cones themselves on the quantised positions (E21).
- **Extension API:**
  - `RheoEnvEvents`: one batch per step, a `PackedInt32Array` of 8 integers per event (tick, kind, event id, body id, owner id, size class, two parameters), in the order the rules ran. Kinds v1 (RQ-78): `surface_crossed` 1, `ignited` 2, `extinguished` 3, `valve_changed` 4, `spill_started` 5, `burn_exposure` 6, `test_box` 7; codes from 65536 are the game's. The kind table is versioned (§2.4).
  - Queries in integers: depth, current and level at a point; whether a node or cell burns; a body's exposure.
  - Environment state: `get_state()` and `set_state()` as packed integers (levels, valve positions, cone phases, fire state, wind), so a game can store a spot's state (WT-080), reset a run, and fast-forward a late joiner (§9).
  - Custom rules: `register_rule(id: StringName, rule: Object)`. The rule is a GDScript object or a class from another GDExtension (such as host) with a `step` method. It is called once per step as `step(tick, states, proxies, events)` with the quantised states as packed arrays and the step's `RheoEnvEvents` batch so far (it may push its own events), and returns its impulses as a packed array. Rules run after the plugin's rules in order of registration. Heavy per-body work belongs in a native rule.
  - Disturbers: the module packs the field's disturber batch (§2.3) from the states it already read, so GDScript does not read every body again (E22). It returns the raw arrays; `rig` wraps them in `RheoDisturbers` (RQ-80).
  - Data: `load_data(folder, file)` decodes an `.ovcd` file and hands its kind to the rule that uses it (RQ-79).
- **Plug-and-play evidence.** The adapter's API tests run headless in the plugin repository on `GodotPhysics3D` and `Jolt Physics` (no GPU needed), with the libraries built in that CI run. The game runs the same tests on Box3D (WT-050). Only exact replays need Box3D.

### 8.3 Game-only rules

Moved to the game plan (TQ-24): the game-only rules, the tick order and the revision of physics §6.1 rule 1 are work items of [host-task]() (the rule-1 revision is its W2). The plugin's side is the extension API of §8.2: a game registers its own rules there, and they run in the same step as the plugin's rules.

### 8.4 Replays, golden tests and epochs

Moved to the game plan (TQ-24): the replay header additions, the cosmetic event track (TQ-09), golden replays and the epoch rule are work items of [host-task]() to [host-task]() ([host-task]() spot state and header, [host-task]() event track, [host-task]() and [host-task]() golden replays and epochs). The plugin's side is its event schema version and the `get_state()` and `set_state()` calls of §8.2.

## 9. Network readiness (TQ-08)

- Every environment object a player sets off (a fire, a broken hydrant, a valve, a spill, a broken tower) is that player's **world event** with its tick (O-10). The event carries the owner's `player_id`, never "the player".
- Every peer runs the same plugin rules on its own copy. Results are similar, not identical (V-14). A late joiner gets the active events and the environment state through `get_state()` and `set_state()` (§8.2).
- A player who joins later receives the events that are still active and fast-forwards them to the session tick. The caps keep that cheap.
- Remote players are pose proxies and are not simulated locally (O-10), so remote bodies do not burn or float in another player's world. Each player's burns and scores come from their own simulation.
- Spot battles run in each player's own world from the spot's fixed environment (O-12), so nothing about the environment is shared there.
- This is a revision of the online spec §4, a work item of the game tasks host-task (fire) and host-task (valves).

## 10. Time control

| Clock | Source | Used by |
|---|---|---|
| Simulation tick | the host time director (physics §4), handed to `RheoPhysics.step()` and the rig; the plugin's own default is the physics tick | the field, splashes, jets and vents, fire, floaters |
| World time | The game's saved clock and the fixed seed in free roam, synced once at multiplayer join (WX-14 as revised by WT-002); a spot's authored time in spot runs. Day 0 is 2027-06-01 and one game day is one calendar day (WX-31) | sky, clouds, weather |
| Real time | the wall clock | the flash limiter (WT-017), UI fades |

- **Time reaches shaders** as an integer day plus milliseconds within a loop period, split into two floats in the view-state texture, so precision does not drop after hours. Nothing uses `TIME` (E15).
- **Slow motion, hit-stop and pause** act on the simulation tick; the field follows by §5.7. The sky follows world time and is not slowed.
- **Seek:** the core and the sky jump at once; clouds reset their history (§6); the field rebuilds (§5.7).

## 11. Bake pipelines

| Bake | Runs on | Output | Task |
|---|---|---|---|
| Spill | local device, editor | picture textures and a `SPIL` file from one run, with the same hash | WT-034, WT-040 |
| Gas and water loops | local device, editor | density and velocity flipbooks | WT-040, WT-068 |
| Cloud loops | local device, editor | density, type and flow per family | WT-065 |
| Ground map | editor, top-down render of a chunk | `GRND` per chunk | WT-038 |
| Fire graph | editor, from tagged nodes | `FIRE` per area | WT-072 |

- A bake runs on one machine's GPU and is not identical elsewhere. That is fine: it is made once and shipped as data (WT-040).
- Every baked file records its provenance in its header: tool version, parameter hash, date, device name.
- A check flags a bake that is older than the scene or the preset it came from (WT-038).
- Game-ready textures go under `content/assets/`; `.ovcd` files under the owning simulation data folder (infra §1.1). Whether large bakes need Git LFS patterns (`.gitattributes` is a hot file) is decided in WT-040.

## 12. Debugging, profiling and testing

**Tools.**
- One pair of timestamps per module (TQ-31; E11; on the Mac through MoltenVK until Godot 4.8, E23, TQ-26) and CPU timers per module, shown in a budget view next to the targets of §5.11 (WT-047, WT-007).
- Wire boxes for the window, the tiles and the activation ranges.
- A viewer for every field texture.
- Counters for capacity overflow (disturbers, tiles, patches, floaters, particles).
- A late readback of the field for tools only (WT-047).

**Tests.**

| Kind | Runs | Where |
|---|---|---|
| Core and data: integer maths, timeline, checksums, `.ovcd` round trips | cargo-nextest (with proptest) | CI: Linux on push, Windows and macOS by hand (RQ-67) |
| `rheo_sim`: nextest vectors, proptest, insta snapshots, doctests; divan and criterion benches on demand. The adapter: API tests on `GodotPhysics3D` and `Jolt Physics` | headless (cargo-nextest; `rheo_itest` in headless Godot, once per physics engine, RQ-60) | the plugin's CI: Linux on push, Windows and macOS by hand |
| The same adapter tests on Box3D; golden replays | headless | the game's CI, every OS |
| Kernel tests: one kernel on a local device against a CPU reference with a stated tolerance; the pressure step also against a divergence bound (after one step for relaxation, after k still steps for the filter step, §5.3.1) | needs a GPU and a window (E13) | the Mac (TQ-03); Linux on software Vulkan for correctness, run by hand (TQ-21, TQ-30); other machines when they exist |
| Image tests: fixed scenes, fixed time, compared with a tolerance; every example of the [examples catalogue](examples.md) is one (TQ-22) | needs a GPU and a window | the Mac; Linux on software Vulkan, run by hand (TQ-21, TQ-30) |
| Cost runs: timestamps in fixed benchmark scenes | needs a GPU and a window | the Mac today; Deck figures unverified (TQ-05) |

**Evidence protocol (WT-079).** A GPU check that cannot run in CI records its result in the task file: machine, OS, driver, Godot version, plugin commit, the command, and the numbers. A "Done when" that needs a back end with no machine is ticked only with its row marked "not run: no machine (TQ-05)", and the open risk stays open.

## 13. Failure modes and responses

| Failure | Detection | Response |
|---|---|---|
| A format is missing on a back end | the start-up probe (§5.3) | 32-bit twin, or the module turns off and says so |
| A compute pipeline fails to build | `compute_pipeline_is_valid` at load | the module turns off and logs; the game runs without it |
| A GPU frame goes over budget | timestamps against §5.11 | the budget view warns; a tier change is the player's or the preset's choice. Nothing changes automatically. If Low does not fit on a Deck-class machine, its preset gives way in the order of FQ-18: gas cards capped at 8 march steps and unlit when they fill the screen, then water without refraction, then the filter pressure step |
| Flood patch instability (NaN, negative depth) | a debug check pass on the debug tier; clamps on all tiers | the clamps of §5.3; a patch with NaN is reset and counted |
| Too many disturbers or events | counters | the extra ones are dropped by a stable rule (lowest strength first) and counted |
| Seek with a missing event track (an old replay) | the replay's event schema version | rebuild from disturbers only |
| A bake older than its source | the provenance check | an editor warning; CI fails for shipped spots |
| Data hash mismatch | content hash | replay verification fails, as for any content change |
| Driver reset on long dispatches (Windows) [R09] | — | no dispatch over a few milliseconds; bakes split their work over frames |
| Overdraw from gas cards close to the camera | the cost read-out | the card size cap and the near fade (§7) |

## 14. Platforms

| Platform | Driver | Status |
|---|---|---|
| macOS arm64 | native Metal | the test machine (TQ-03); compute verified (E1) |
| macOS x64 | MoltenVK | best effort, untested (TQ-07) |
| Windows x64 | D3D12 by default, Vulkan | untested (TQ-05) |
| Linux x64 | Vulkan | correctness on software Vulkan (lavapipe) in a manual CI run (TQ-21, TQ-30); speed untested (TQ-05) |
| Steam Deck | Vulkan (RADV) | untested; the manual lavapipe run covers its code path, not its driver; all Deck budgets are targets (TQ-05, TQ-21) |

The native module (§2.5) is built for Windows x64, macOS universal (arm64 and x86_64) and Linux x64; the Deck runs the Linux build. Its CPU tests are headless and run automatically in CI on Linux, and on Windows and macOS through manual runs (RQ-67); only its cost runs follow TQ-05.

## 15. Order, risks and the gaps this analysis found

### 15.1 Order

1. WT-001, the skeleton.
2. Then side by side:
   - WT-081, the cloud cost probe (TQ-06);
   - WT-079, the GPU test bench;
   - WT-002, the core with the integer rules.
3. Then WT-031, the field spike, on WT-079.
4. WT-078, the kernel library and frame driver, builds on the spike's answers. WT-035, WT-037, WT-039, WT-066, WT-065 and the floaters (WT-082) build on it.
5. WT-077 (data formats) and WT-080 (spot environment state) come before the simulation tasks that read them. The native module skeleton WT-090 follows WT-001; the cost probe WT-089 follows WT-090; the adapter WT-084 follows WT-090 and WT-077; WT-091 builds the module in the game after WT-090 and WT-009; the rules WT-085 to WT-088 follow WT-084, and the game's water and fire tasks use them. WT-083 (the cosmetic event track in the game) follows the plugin's event intake (WT-036).
6. The stage 1 chain (WT-001 to WT-009) waits for one new task only: WT-005 starts from the numbers of the small probe WT-081 (TQ-06). No water task blocks it.
7. Fire still comes last (FQ-16).

### 15.2 Gaps and contradictions found, and how they are resolved

| # | Finding | Resolution |
|---|---|---|
| G1 | Physics §6.1 rule 1 puts float force maths in native code, but the water and gas game tasks did not say so | First native components in `host` (TQ-04); since revision R1, integer rules in the plugin (§8, TQ-11, TQ-12) and a pending revision of rule 1 |
| G2 | The game's determinism lint covers only `game/sim/`, while the weather core lives in `addons/` | The lint also covers `addons/rheo/core/` and `data/` (§2.1); a work item of the game task host-task. Superseded by G23 |
| G3 | No rule allowed `game/sim/` to reference the plugin | The layer rule, a work item of the game task host-task (§2.2) |
| G4 | Global shader parameters are process-wide, but play and the background clip export draw in the same frames | View slots (§5.9) |
| G5 | Replay scrubbing does not re-simulate, so the field had no events while scrubbing | Cosmetic event track, TQ-09 |
| G6 | No GPU or CPU budget was split for Rheo | TQ-02 and §5.11 |
| G7 | Headless Godot has no GPU; several "Done when" checks assumed CI on every back end | The evidence protocol (§12), TQ-05; WT-003, WT-031, WT-047 updated |
| G8 | Three tasks (WT-055, WT-072, WT-022) each defined part of a spot's fixed state | One `SPOT` format and WT-080 |
| G9 | The spikes' code is thrown away, but WT-065 needs a real solver to bake clouds, and the gas, flood and velocity layers share kernels | WT-078, a shared kernel library |
| G10 | GDScript integer division and shifts break grid maths on negative coordinates | §3 rules 2 and 4 |
| G11 | No data container, hash or versioning rule for baked simulation data | §4 and WT-077 |
| G12 | Float atomics are not available on Metal, so "splats" cannot be scatter-adds | Gather inputs (§5.8) |
| G13 | Research 06 said FluidNinja has no buoyancy, without qualification | Corrected; TQ-01 adds GPU floaters |
| G14 | Fire state in a lobby had no owner | TQ-08 |
| G15 | Epoch tasks assumed live leaderboards | An epoch only after public boards exist (§8.4; host-task, host-task) |
| G16 | `.ovcd` data is not a Godot resource and would be left out of exports | Export filter; a work item of the game task host-task |
| G17 | macOS x64 runs MoltenVK, not Metal, and no task named it | TQ-07 |
| G18 | Rules placed in `native/host/` would tie the plugin's features to one game and one physics server | Revision R1: plug-and-play rules in the plugin, an extension API (TQ-11) |
| G19 | Rule 1 does not say whether integer maths computed in GDScript counts as allowed | A pending revision of physics §6.1, written with WT-084; it now covers only the game-only rules |
| G20 | GDScript rules miss their CPU target several times over (E22) | Revision R2: a C++ module inside Rheo (TQ-13); since interview 24, Rust (RQ-03) |
| G21 | The spec did not say how obstacles enter the velocity layer, and the plan's pressure guesses about FluidNinja were unread | Revision R3 after the source study [R13]: walls in the solver (TQ-17, §5.3.1), a measured filter step (TQ-16) |
| G22 | The README listed a `rules/` module that §2.1 did not have; the C++ plan named the library `rheo_physics.gdextension` though the module grew | Interview 24: no `rules/` folder, rules in `rheo_sim::rules` (RQ-06); one library `rheo.gdextension` (RQ-12) |
| G23 | The game's determinism lint was to cover `addons/rheo/core/` and `data/`, which are now Rust inside a binary | The lint no longer applies to Rheo; its determinism is checked by the clippy deny lists and vectors in Rheo's CI (RQ-16); a work item change of host-task |

### 15.3 Risks after this analysis

- **Every non-Mac GPU figure is unverified (TQ-05).** Risks 1, 5, 7 and 14 in the README stay open until a Deck or another machine measures them.
- **The 6 ms share leaves the game 8 ms on the Deck** (TQ-02). The game's own scene costs are not measured either (AC-RND-04).
- **Answered by WT-078:** work queued in `frame_pre_draw` is drawn in the same frame, under both thread models (E26). Whether a changed global refreshes the sky's radiance is answered: it never does (E24, WT-081).
- **Rheo is a Rust library (TQ-13, RQ-03).** The plugin repository needs a three-platform Rust build and release job. Our game vendors the release libraries (RQ-05), so a Rheo change reaches the game only through a release. The x86-64-v3 baseline excludes CPUs without AVX2 (RQ-17).
- **The native module's own cost is unmeasured.** WT-089 measures it at the caps before the rules are built.
- **host-task still plans buoyancy in `native/host/`.** The pending revision replaces it with the plugin's water volumes (game task host-task).

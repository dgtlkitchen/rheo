# Rheo repository layout

The exact layout of the `godot-rheo` repository, with every directory and file agreed in [interview 24](../interviews/24_stack_and_layout.md) (`RQ-xx`). Each file below exists as a stub after scaffolding. A file that a later task fills in keeps its name. A new file is added here first.

- **Status:** signed off 2026-12-03 (RQ-31).
- **Conventions:** Rust modules use `foo.rs` + `foo/` (no `mod.rs`). Shader file names carry no `rheo_` prefix, but global shader parameter names do. Godot classes are `Rheo*`. Example scenes are `ex_nnn_<slug>.tscn`.

## Stack in one table

| Part | Choice | RQ |
|---|---|---|
| Engine | Godot 4.7.2 official, SHA-512 pinned in `.github/actions/setup-godot` | settled |
| CPU code | Rust, edition 2024, toolchain 1.100.0 (`rust-toolchain.toml`), `godot =0.5.6` with `api-4-7` | RQ-03, RQ-04, RQ-14 |
| GPU code | GLSL compute (`.glsl` imported as `RDShaderFile`, includes as `.glslinc`) and Godot shaders | RQ-10 |
| GDScript | `plugin.gd`, example scripts and tests only | RQ-03 |
| CPU baseline | x86-64-v3 on x86_64, default on arm64; macOS universal | RQ-17 |
| Release profile | opt-level 3, fat LTO, codegen-units 1, panic unwind, line tables | RQ-17 |
| Tooling | `cargo xtask` (clap) | RQ-07, RQ-27 |
| Tests | cargo-nextest, doctests, proptest, insta, divan, criterion, `rheo_itest` (Rust and GDScript tests) in headless Godot, windowed GPU tests | RQ-15, RQ-20, RQ-28, RQ-60 |
| Lints | rustfmt, clippy all+pedantic with deny lists, cargo-deny, gdtoolkit 4.3.3, xtask checks | RQ-16, RQ-18, RQ-27 |
| Binaries | Git LFS from day one; release libraries on GitHub Releases | RQ-09 |
| Licence | Apache-2.0 with NOTICE | RQ-02 |

## Allow-listed crates

| Crate | Version | Used in | Why |
|---|---|---|---|
| `godot` | =0.5.6, `api-4-7` | `rheo`, `rheo_editor`, `rheo_itest` | the bindings |
| `sha2` | 0.11 | `rheo_sim`, `xtask` | file hashes; the VERSION tree hash in `xtask` |
| `ruzstd` | 0.9 | `rheo_sim` | `.ovcd` compression, pure Rust |
| `thiserror` | 2 | all library crates | error enums |
| `bytemuck` | 1.25 | `rheo` | Pod buffers for RenderingDevice uploads |
| `smallvec` | 1.16 | `rheo_sim`, `rheo` | small lists in hot paths |
| `tracy-client` | 0.19 | `rheo` (feature `profiling`) | CPU zones |
| `clap` | 4 | `xtask` only | CLI |
| `proptest` | 1.12 | dev | property tests |
| `insta` | 1.49 | dev | snapshot tests |
| `divan` | 0.1 | dev | micro-benches |
| `criterion` | 0.8 | dev | statistical benches |

Dev tools installed outside Cargo: `cargo-nextest` 0.9.152, `cargo-deny` 0.22.3, gdtoolkit 4.3.3 (CI, and the pre-push hook when `.gd` files change).

## The tree

```
godot-rheo/
├── .cargo/config.toml              alias xtask = "run -p xtask --", target-cpu per target
├── .config/nextest.toml            default + ci profiles, JUnit output
├── .editorconfig
├── .gitattributes                  LFS patterns (RQ-09)
├── .gitignore                      + /target/, addons/rheo/bin/*, /.agent_locks/
├── .mcp.json                       godot_mcp client config (served while the editor is open)
├── .claude/
│   ├── settings.json               PostToolUse hook: rustfmt after every .rs edit
│   ├── hooks/rustfmt_on_edit.sh
│   ├── skills/rheo-rust/SKILL.md   gdext patterns, crate boundaries, gdext API lookup
│   ├── skills/rheo-sim/SKILL.md    determinism, units, data, vectors
│   ├── skills/rheo-gpu/SKILL.md    RenderingDevice, shaders, globals, GPU tests, evidence
│   ├── skills/rheo-verify/SKILL.md the exact check commands
│   ├── skills/godot-spike/SKILL.md spikes and cost probes: probe scene, one-window sweep, measuring
│   ├── skills/rheo-plan/SKILL.md   plan process, ids, revisions, task files
│   ├── skills/debug-draw/SKILL.md  Debug Draw 3D use and telemetry check
│   ├── skills/godot-mcp            symlink -> addons/godot_mcp/skills/godot-mcp
│   └── agents/rheo-scout.md  rheo-implementer.md  rheo-reviewer.md  rheo-gpu-bench.md
├── AGENTS.md                       shared rules for every agent and role (loaded by Claude Code; no CLAUDE.md)
├── .github/
│   ├── actions/setup-godot/action.yml      pinned Godot 4.7.2, DD3D telemetry opt-out, switches the godot_mcp addon off in the checkout
│   ├── actions/rust-cache/action.yml       restore/save of the Cargo registry, git and build folders (never target/ itself), keyed by entry name, OS image, arch, toolchain, lock and manifests; only main saves and deletes the superseded entries (actions/cache@v6, RQ-69)
│   ├── actions/rust-toolchain/action.yml   the pinned toolchain for CI, host target with clippy and rustfmt only; cached on Linux (only main saves)
│   ├── actions/lavapipe-tests/action.yml   kernel + image tests on Linux software Vulkan in docker/linux.Dockerfile, by hand only (TQ-30)
│   └── workflows/
│       ├── rust.yml                fmt, clippy (debug + release variant), nextest, doctests, xtask check, cargo-deny bans/licences/sources; saves the Linux cache (push and PR on Linux; by hand with `os`, RQ-67)
│       ├── godot.yml               build lib, rheo_itest headless on both physics engines; restores rust.yml's cache; by hand also `os` and `gpu` (lavapipe)
│       ├── lint.yml                gdlint/gdformat, nothing under references/ tracked
│       ├── deny.yml                weekly and by hand: cargo-deny advisories (RQ-70)
│       └── release.yml             manual only: build and test 3 platforms, package, draft GitHub Release; `dry_run` adds the lavapipe tests and creates nothing (RQ-41, RQ-44, RQ-67)
├── .githooks/pre-push              the versioned pre-push hook, installed by `cargo xtask hooks` (RQ-73)
├── Cargo.toml                      workspace: members, [workspace.package], [workspace.lints], profiles
├── Cargo.lock
├── rust-toolchain.toml             1.100.0, clippy, rustfmt, rust-src, rust-analyzer, 4 targets
├── rustfmt.toml
├── clippy.toml                     disallowed-methods / disallowed-types
├── deny.toml                       licences, advisories, bans (allow-list)
├── frozen_names.toml               classes, paths, globals, event kinds, data kinds (RQ-12)
├── project.godot                   the one root project (RQ-01)
├── icon.svg
├── LICENSE                         Apache-2.0
├── NOTICE
├── README.md
│
├── docker/
│   ├── linux.Dockerfile            Ubuntu 24.04 (linux/amd64) + Mesa lavapipe + Xvfb + Godot 4.7.2 + Rust 1.100.0: the Linux GPU test image (TQ-21, WT-079)
│   └── compose.yaml                `linux-gpu-test` service: runs `cargo xtask gpu-test --driver vulkan` under xvfb
│
├── addons/
│   ├── README.md                   pins of the dev addons, telemetry opt-out, MCP note
│   ├── rheo/                       shipped; covered by the VERSION tree hash
│   │   ├── plugin.cfg
│   │   ├── plugin.gd               enable/disable -> RheoEditorPlugin (RQ-29)
│   │   ├── rheo.gdextension        librheo per platform, compatibility_minimum 4.7
│   │   ├── VERSION                 version, commit, tree hash
│   │   ├── LICENSE
│   │   ├── NOTICE
│   │   ├── README.md
│   │   ├── bin/.gitkeep            build output (git-ignored): bin/debug/ (with editor tools), bin/release/ (without)
│   │   ├── icons/rheo_rig.svg
│   │   ├── textures/noise/.gitkeep generated by `cargo xtask gen noise`
│   │   ├── audio/.gitkeep          generated by `cargo xtask gen audio`
│   │   └── shaders/
│   │       ├── globals.gdshaderinc
│   │       ├── field.gdshaderinc
│   │       ├── view_slot.gdshaderinc
│   │       ├── sky.gdshader        the physical sky view under the authored grade; sun disc, Belt of Venus, night pack (stars, Milky Way, moon, airglow, city glow), weather tint (WT-004, WX-37)
│   │       ├── water_surface.gdshader
│   │       ├── gas_card.gdshader
│   │       ├── flame_card.gdshader
│   │       ├── precipitation.gdshader
│   │       ├── floater.gdshader
│   │       └── compute/
│   │           ├── include/common.glslinc  layout.glslinc  forces.glslinc  segments.glslinc   group size and blends; tile table, grid rules and cell mask; downhill force; disturber gather (WT-078)
│   │           ├── shift.glsl          inject.glsl        ripples.glsl
│   │           ├── advect.glsl         maccormack.glsl    divergence.glsl
│   │           ├── pressure_rb.glsl    pressure_filter.glsl project.glsl
│   │           ├── vorticity.glsl      scalars.glsl       flood_flux.glsl
│   │           ├── flood_depth.glsl    film.glsl          binning.glsl
│   │           ├── floaters.glsl       publish.glsl       fade.glsl          mask.glsl
│   │           ├── sky_fog.glsl        fog and light shafts after the opaque pass and the sky, run by RheoSkyEffect; versions mask, blur, composite (WT-004, WI-131, WI-132)
│   │           ├── lens_flare.glsl     the sun's lens flare after the transparent pass, run by RheoLensFlareEffect; versions visibility, draw (WT-004, WI-133)
│   │           └── cloud_raymarch.glsl cloud_accumulate.glsl
│   ├── debug_draw_3d/              dev only, telemetry opt-out required
│   └── godot_mcp/                  dev only, copied from godot-mcp
│
├── native/
│   ├── README.md
│   └── crates/
│       ├── rheo_sim/               pure: no godot dependency (RQ-06)
│       │   ├── Cargo.toml
│       │   ├── src/
│       │   │   ├── lib.rs
│       │   │   ├── units.rs            Mm, MmPerTick, Tick, WorldMs, Q16, Q14 (RQ-54), Turn16, Dir8, BodyId, OwnerId
│       │   │   ├── error.rs            SimError, DataProblem (WT-077)
│       │   │   ├── math.rs
│       │   │   ├── math/int.rs         floor_div, posmod, checked/wrapping helpers
│       │   │   ├── math/q16.rs
│       │   │   ├── math/ivec.rs
│       │   │   ├── math/trig.rs        integer sin/cos/atan2 over Turn16 (generated table)
│       │   │   ├── math/isqrt.rs
│       │   │   ├── rng.rs              PCG32 streams
│       │   │   ├── hash.rs
│       │   │   ├── hash/fnv.rs
│       │   │   ├── hash/sha256.rs
│       │   │   ├── core.rs
│       │   │   ├── core/clock.rs
│       │   │   ├── core/world_time.rs
│       │   │   ├── core/calendar.rs    dates and seasons; day 0 is 2027-06-01 (WX-31, WT-010)
│       │   │   ├── core/timeline.rs    DayTimeline, Weather: one day's spells, climate and surface keyframes
│       │   │   ├── core/state.rs       RheoState
│       │   │   ├── core/presets.rs     Preset, ScheduleData, Tags, FollowRule, PresetSet (WX-35)
│       │   │   ├── core/schedule.rs    Config, Spell, Mix, DaySchedule: the spell generator (WT-010)
│       │   │   ├── core/schedule/generate.rs  the anchor and the chain of spells after it
│       │   │   ├── core/schedule/rules.rs  what may follow what
│       │   │   ├── core/schedule/check.rs  dead ends, unreachable presets, spell lengths (WI-008)
│       │   │   ├── core/climate.rs     temperature, rain-to-snow shift (WI-014, WI-015)
│       │   │   ├── core/surface.rs     wetness, puddles, snow cover: the step (WI-002, WI-004)
│       │   │   ├── core/curves.rs      Curve; the order of change within a transition (WI-602)
│       │   │   ├── core/sources.rs     the fixed order of sources, pins (WI-010)
│       │   │   ├── core/signals.rs     signals with hysteresis, rain classes (WI-017, WI-018)
│       │   │   ├── core/sky_time.rs    sky clock: sun and moon paths, moon phase, stars, seeded looks (WT-004)
│       │   │   ├── core/values.rs      game-defined values (WI-019)
│       │   │   ├── core/ambience.rs    the ambience layer (WI-020)
│       │   │   ├── core/forecast.rs
│       │   │   ├── core/state_at.rs    state_at, weather_at, Core
│       │   │   ├── data.rs
│       │   │   ├── data/container.rs   OVCD front fields, versions, SHA-256 trailer, split/read/write (WT-077)
│       │   │   ├── data/reader.rs      bounds-checked little-endian reads, each naming its field
│       │   │   ├── data/writer.rs
│       │   │   ├── data/provenance.rs  tool version, parameter hash, YYYYMMDD date, device (RQ-56)
│       │   │   ├── data/compress.rs    none | zstd (ruzstd), bounded decode
│       │   │   ├── data/kind.rs        Kind, Version, Unit codes, KindCodec, Visit
│       │   │   ├── data/kinds.rs       shared field helpers, AnyKind
│       │   │   ├── data/kinds/wvol.rs  fcon.rs  spil.rs  fire.rs  spot.rs  grnd.rs
│       │   │   ├── rules.rs            Rule trait, RuleId and the fixed order (WT-084)
│       │   │   ├── rules/body.rs       QuantBody, Proxy, Basis16 (Q16 orientation, RQ-77), packed layouts
│       │   │   ├── rules/registry.rs   bodies by stable id; the cap keeps the lowest ids
│       │   │   ├── rules/step.rs       World: begin, finish, state, load (RQ-79)
│       │   │   ├── rules/impulse.rs
│       │   │   ├── rules/events.rs     EnvEvent, kind table v1 (RQ-78)
│       │   │   ├── rules/env_state.rs  packed state: header, core section, one section per rule
│       │   │   ├── rules/caps.rs
│       │   │   ├── rules/test_box.rs   the stand-in rule (RQ-75, WT-084)
│       │   │   ├── rules/water_volume.rs
│       │   │   ├── rules/force_cone.rs
│       │   │   ├── rules/spill.rs
│       │   │   ├── rules/valve.rs
│       │   │   ├── rules/fire.rs
│       │   │   ├── rules/fire/heat.rs  spread.rs  extinguish.rs  exposure.rs
│       │   │   └── rules/queries.rs
│       │   ├── tests/
│       │   │   ├── math_vectors.rs     rng_vectors.rs     container_roundtrip.rs
│       │   │   ├── rules_water_volume.rs  rules_force_cone.rs  rules_spill.rs
│       │   │   ├── rules_valve.rs      rules_fire.rs      determinism.rs
│       │   │   ├── rules_step.rs       one step: the fixed order, events, the event cap, state round trip (WT-084)
│       │   │   ├── hash_properties.rs  SHA-256 proptest and insta snapshot (WT-090)
│       │   │   ├── schedule_year.rs    a simulated year: shares per weather type, no forbidden jump; prints the table (WT-010)
│       │   │   ├── forecast_exact.rs   the forecast for the next hour against every tick (WT-010)
│       │   │   ├── vectors/math.rs  rng.rs   inline golden reference values, included by math_vectors.rs and rng_vectors.rs via #[path] (WT-002)
│       │   │   ├── container_hostile.rs  crafted .ovcd files that pass the hash: size cap, huge counts, longer records (WT-077)
│       │   │   ├── vectors/container.rs  golden .ovcd files and SHA-256s, included by container_roundtrip.rs and container_hostile.rs (WT-077)
│       │   │   ├── vectors/determinism.rs  golden weather checksums and tick-run digests every platform must match, included by determinism.rs (WT-003)
│       │   │   ├── sky_time_vectors.rs  vectors/sky_time.rs   golden sky clock checksums and a grid digest every platform must match (WT-004)
│       │   │   └── snapshots/hash_properties__known_digests.snap   insta snapshot, committed (CI writes none) (WT-090)
│       │   └── benches/
│       │       ├── rules_at_caps.rs    divan
│       │       ├── container_io.rs     criterion
│       │       └── rng_hash.rs         divan
│       │
│       ├── rheo/                   the cdylib (crate-type cdylib + rlib; features editor, profiling)
│       │   ├── Cargo.toml
│       │   └── src/
│       │       ├── lib.rs              crate docs, module list, links rheo_editor
│       │       ├── entry.rs            the gdext entry point (unsafe impl, allowed here only)
│       │       ├── prelude.rs
│       │       ├── error.rs            RheoError -> godot_error!/godot_warn!
│       │       ├── settings.rs         project settings
│       │       ├── globals.rs          rheo_* global shader parameters
│       │       ├── frozen.rs           frozen paths and names
│       │       ├── tier.rs
│       │       ├── profiling.rs        tracy zones (feature profiling)
│       │       ├── core_api.rs         RheoCore, RheoState (RefCounted snapshot), RheoSpell (forecast spell, WX-33)
│       │       ├── core_api/time_of_day.rs  RheoTimeOfDay (RefCounted sky clock snapshot, WT-004)
│       │       ├── gpu.rs
│       │       ├── gpu/driver.rs  device.rs  resource.rs  texture.rs  buffer.rs
│       │       ├── gpu/pipeline.rs  kernels.rs  dispatch.rs  probe.rs
│       │       ├── gpu/timestamps.rs  memory.rs  local.rs
│       │       ├── gpu/kernels/params.rs  filter_fit.rs  cache.rs   push constants per kernel; our fit of the pressure filter; prepared passes kept by a module (WT-078)
│       │       ├── gpu/view_slots.rs       view-state texture and published arrays, two layers per slot, one column per publish group (WT-078)
│       │       ├── gpu/walls.rs            the walls and the cell mask made from them, kept in step (WT-078)
│       │       ├── gpu/driver/passes.rs    the pass groups of spec §5.2 and the debug list (WT-078)
│       │       ├── gpu/api.rs              RheoGpu: the engine singleton that owns the frame driver, with its debug calls (WT-078)
│       │       ├── gpu/stand_in.rs  stand_in/strokes.rs  stand_in_api.rs   a stand-in field built from the kernel library and its RheoGpu calls, behind the feature `stand_in`: in the default library, never in a release library; until WT-035 (WT-078)
│       │       ├── field.rs            RheoField service
│       │       ├── field/config.rs  layers.rs  window.rs  clock.rs  step.rs
│       │       ├── field/ripples.rs  velocity.rs  pressure.rs  scalars.rs
│       │       ├── field/flood.rs  film.rs  obstacles.rs
│       │       ├── field/inputs.rs
│       │       ├── field/inputs/disturbers.rs  events.rs  binning.rs
│       │       ├── field/atlas.rs  publish.rs  view_slots.rs  rebuild.rs   (view_slots.rs: the field's use of gpu/view_slots.rs, WT-035)
│       │       ├── sky.rs              sky module list
│       │       ├── sky/node.rs         RheoSky (tool; steps, lights, signals; WT-004)
│       │       ├── sky/node/compositor.rs  how RheoSky puts its effects in the environment's compositor and feeds the flare
│       │       ├── sky/node/motion.rs      RheoSky's per-frame work: the sun and moon at the exact world time (WX-41), the next step's sky view built ahead, the view state
│       │       ├── sky/sun_moon.rs  stars.rs  atmosphere.rs  material.rs
│       │       ├── sky/ambient.rs  fog.rs  lights.rs
│       │       ├── sky/environment.rs  one environment state per sky step: sky view texture, light colours, fog colour (WX-37)
│       │       ├── sky/values.rs       the values one sky step gives the lights, the sky material and the fog (WT-004)
│       │       ├── sky/effect.rs       RheoSkyEffect (tool CompositorEffect): fog and light-shaft pass, fed by RheoSky (WI-131, WI-132)
│       │       ├── sky/effect/passes.rs  its render-thread side: pipelines, half-resolution shaft textures, mask, blur and composite passes
│       │       ├── sky/lens_flare.rs   RheoLensFlare (tool Resource): every value of the sun's lens flare, and its parameter block (WI-133)
│       │       ├── sky/lens_flare/effect.rs  RheoLensFlareEffect (tool CompositorEffect): sun visibility and the flare, after the transparent pass
│       │       ├── sky/lens_flare/occlusion.rs  how the flare answers a hidden sun: per-view easing slots and the easing step
│       │       ├── sky/physical.rs     physical atmosphere (WX-37): luts.rs  medium.rs  sky_view.rs  vec3.rs in sky/physical/
│       │       ├── clouds.rs           RheoClouds
│       │       ├── clouds/cloud_map.rs  loops.rs  raymarch.rs  accumulate.rs
│       │       ├── clouds/history.rs  shadows.rs  noise.rs  probe.rs
│       │       ├── water.rs            RheoWater
│       │       ├── water/surface.rs  bodies.rs  open_water.rs  river.rs
│       │       ├── water/underwater.rs  splash.rs  jets.rs  wakes.rs
│       │       ├── water/spill_play.rs  thick.rs
│       │       ├── gas.rs              RheoGas
│       │       ├── gas/containers.rs  cards.rs  loops.rs  presets.rs  mist.rs
│       │       ├── floaters.rs         RheoFloaters
│       │       ├── floaters/buffer.rs  spawn.rs  multimesh.rs  cheap_mode.rs
│       │       ├── fire.rs             RheoFire (drawing only; rules in rheo_sim)
│       │       ├── fire/flames.rs  sparks.rs  ground_fire.rs  scorch.rs
│       │       ├── weather.rs          RheoWeather (stage 2)
│       │       ├── weather/precipitation.rs  cover.rs  wind.rs  wetness.rs
│       │       ├── weather/frost.rs  lightning.rs  audio.rs  tracks.rs
│       │       ├── physics.rs          RheoPhysics (WT-084)
│       │       ├── physics/bodies.rs  quantise.rs  step.rs  apply.rs
│       │       ├── physics/env_events.rs (RheoEnvEvents)  queries.rs  state_io.rs
│       │       ├── physics/custom_rules.rs  disturbers.rs  data_load.rs (RheoData, RQ-55; RheoPhysics.load_data, RQ-79)
│       │       ├── rig.rs              RheoRig (tool class; seed, day, time, weather, cover, wind, tier saved as authored start)
│       │       ├── rig/node.rs  module.rs  children.rs  clock_input.rs  views.rs
│       │       ├── rig/batches.rs  history.rs  cues.rs  autoload.rs
│       │       ├── authoring.rs
│       │       ├── authoring/water_volume.rs  force_cone.rs  spill_source.rs
│       │       ├── authoring/valve.rs  gas_container.rs  fire_area.rs
│       │       ├── authoring/floater_area.rs  ground_chunk.rs  water_body.rs
│       │       ├── authoring/presets.rs
│       │       ├── debug.rs            RheoDebug
│       │       └── debug/budget_view.rs  field_viewer.rs  wire.rs  counters.rs  readback.rs
│       │
│       ├── rheo_editor/            linked into the cdylib under feature `editor`
│       │   ├── Cargo.toml
│       │   └── src/
│       │       ├── lib.rs
│       │       ├── plugin.rs           RheoEditorPlugin
│       │       ├── studio.rs           main-screen "Rheo" studio
│       │       ├── studio/sim_view.rs  controls.rs  takes.rs  bake_view.rs  budget.rs
│       │       ├── panel.rs            bottom panel: bakes, staleness, bake-all
│       │       ├── inspector.rs        bake / open-in-studio buttons, status, thumbnails
│       │       ├── gizmos.rs
│       │       ├── bake.rs             job queue, spread over frames
│       │       └── bake/spill.rs  loops.rs  ground.rs  fire_graph.rs  provenance.rs
│       │
│       └── rheo_itest/             Rust tests inside Godot, headless and windowed GPU (never shipped)
│           ├── Cargo.toml
│           ├── src/lib.rs  entry.rs  runner.rs  physics.rs  rig.rs  data_load.rs  gpu.rs
│           ├── src/gpu/kernels.rs  images.rs  cost.rs  report.rs   windowed GPU tests (WT-079)
│           ├── src/gpu/kernels/grid.rs  harness.rs                  CPU grid with the kernels' grid rules; RheoGpuLocal through the class API (WT-078)
│           ├── src/gpu/kernels/reference.rs  reference_flow.rs      a CPU reference per kernel, mirrored term by term (WT-078)
│           ├── src/gpu/kernels/tests_basic.rs  tests_flow.rs  tests_atlas.rs  tests_pressure.rs   kernel tests, atlas tiles, divergence bounds, wall-cell test (WT-078)
│           └── src/gpu/driver.rs  driver/passes.rs  driver/fallbacks.rs   frame-driver tests on the main device, both thread models (WT-078)
│
├── xtask/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs  godot.rs  build.rs  package.rs  test.rs  gpu_test.rs  locked.rs
│       ├── bench.rs  hash.rs  new_example.rs
│       ├── ci.rs + ci/             `cargo xtask ci`: CI steps, release loads, dispatch; audit.rs (run timings), skip_rules.rs (tests of paths-ignore) (RQ-72)
│       ├── hooks.rs                `cargo xtask hooks`: install the pre-push hook and run its checks (RQ-73)
│       ├── ovcd_dump.rs            `cargo xtask ovcd-dump <file>`: an .ovcd file as text (WT-077)
│       ├── catalogue.rs            the examples catalogue and its files (WT-092)
│       ├── check.rs
│       ├── check/modules.rs  names.rs  references.rs  file_size.rs  rust_text.rs  crates.rs  examples.rs
│       ├── check/paths.rs              no home-folder paths, no links out of the repository (RQ-85)
│       ├── check/kernels.rs            every compute kernel's include stamp; `check stamp-kernels` rewrites them (WT-078)
│       ├── generate.rs             (`gen` is reserved in edition 2024)
│       └── generate/noise.rs  audio.rs  trig_table.rs  checker.rs
│
├── examples/                       scenes only; docs pages in docs/examples/ (RQ-11)
│   ├── main.tscn                   the examples menu, `run/main_scene` (WT-092, RQ-63)
│   ├── main.gd                     collapsible families, search, reopen after an engine restart
│   ├── _template/ex_template.tscn
│   ├── _template/ex_template.gd    title card, fixed camera path, navigation; start time and seed are the RheoRig's
│   ├── shared/checker.png          generated
│   ├── shared/placeholder_materials.tres
│   ├── shared/physics_engine.gd    selects the physics engine through the settings override (RQ-63)
│   ├── shared/example_index.gd     finds the example scenes and their titles
│   ├── shared/example_nav.gd       back, previous, next, quick jump in a running example
│   ├── shared/engine_picker.gd     the physics engine dropdown
│   ├── 100_sky/ex_101_day_in_one_minute.tscn   a day in one minute, time slider, a lamp on the darkness signal, a ring of pillars for light shafts (WT-004)
│   ├── 100_sky/ex_102_night_sky.tscn   moon, stars, the night look and a seek (WT-004)
│   ├── 100_sky/sky_example.gd          the sky examples' script: world time, slider, lamp, seek, look-review captures
│   ├── 200_weather/.gitkeep
│   ├── 300_fog/.gitkeep
│   ├── 400_water/.gitkeep
│   ├── 500_thick_liquids/.gitkeep
│   ├── 600_foliage_street/.gitkeep
│   ├── 700_snow_sand/.gitkeep
│   ├── 800_steam_smoke_dust/.gitkeep
│   ├── 900_fire/.gitkeep
│   ├── 1000_tools/ex_1005_your_own_rule.tscn  .gd   a custom rule through RheoPhysics (WT-084)
│   └── 1000_tools/updraft_rule.gd      EX-1005's rule: an integer updraft column
│
├── tests/
│   ├── itest/runner.tscn  runner.gd  rheo_itest.gdextension   headless tests: rheo_itest, then every test_*.gd (RQ-28, RQ-60)
│   │   itest/rheo_test.gd              base of a GDScript test file
│   │   itest/test_plugin_enable.gd  test_core_api.gd (RheoCore, RheoState, RheoSpell: WT-002, WT-010)  test_physics.gd (once per engine)
│   │   itest/test_examples.gd          the menu and every example (WT-092)
│   │   itest/test_sky.gd               RheoCore.time_of_day_at, RheoTimeOfDay, a seek in EX-102 (WT-004)
│   │   itest/physics_engine.gd         selects the engine of the next run (tests, CI)
│   └── gpu/runner.tscn  runner.gd          windowed GPU test runner (WT-079)
│       gpu/kernels/wave_step.glsl          test-only kernel for the bench
│       gpu/driver/driver_views.tscn  driver_views.gd    the driver tests' scene: two windows, one view slot each, and the stamp (WT-078)
│       gpu/driver/view.gdshader  stamp.gdshader         draws the stand-in field's dye for a slot; shows the stamp texture as it is
│       gpu/driver/stand_in_bench.tscn  stand_in_bench.gd   cost scene for `bench --scene`: the stand-in field steps in every frame (WT-078)
│       gpu/images/img_smoke.tscn           fixed synthetic image scene
│       gpu/reference/<test>.<backend>.png  LFS; one per test per back end, overwritten in place by `gpu-test --bless`
│       gpu/reference/.gdignore             Godot never imports the reference images
│       gpu/probes/cloud_probe/probe.tscn  probe.gd           cloud cost probe scene, settings from env RHEO_CLOUD_PROBE (WT-081)
│       gpu/probes/cloud_probe/probe_effect.gd                CompositorEffect: shadow map, classify, trace, reconstruct, timestamps
│       gpu/probes/cloud_probe/probe_sky.gdshader             sky shader that composites the clouds by screen position
│       gpu/probes/cloud_probe/noise.glsl  shadow.glsl  classify.glsl  trace.glsl  reconstruct.glsl
│       gpu/probes/cloud_probe/style.glslinc  common.glslinc  density/bound/shading in the WX-29 interface shape
│       gpu/probes/cloud_probe/sweep_table_a.txt              WT-081's table A as a list of runs, for sweep.tscn
│       gpu/probes/cloud_probe/radiance_check.tscn  radiance_check.gd   does a changed global refresh sky radiance? (spec §15.3)
│       gpu/probes/sweep.tscn  sweep.gd                       runs a list of probe settings in one process and one small window (WT-031)
│       gpu/probes/field_probe/probe.tscn  probe.gd           field spike scene, settings from env RHEO_FIELD_PROBE (WT-031)
│       gpu/probes/field_probe/sweep_cost.txt  sweep_checks.txt  sweep_captures.txt  sweep_metal_bound.txt   run lists for sweep.tscn
│       gpu/probes/field_probe/field_sim.gd                   the field's passes on the main device, in the order of spec §5.2
│       gpu/probes/field_probe/probe_effect.gd                CompositorEffect that runs the passes before the opaque pass
│       gpu/probes/field_probe/probe_world.gd                 the 1280×800 viewport, camera and readers
│       gpu/probes/field_probe/probe_diag.gd                  ground maps, floater seeds and the readback diagnostics
│       gpu/probes/field_probe/fit_filter.gd                  our own fit of the separable pressure filter (TQ-16)
│       gpu/probes/field_probe/common.glslinc  forces.glslinc parameters and helpers shared by the kernels
│       gpu/probes/field_probe/shift.glsl  inject.glsl  ripples.glsl  publish.glsl                 window, inputs, ripples, publish
│       gpu/probes/field_probe/advect.glsl  maccormack.glsl  vorticity.glsl  scalars.glsl          staggered velocity and scalars
│       gpu/probes/field_probe/divergence.glsl  pressure_rb.glsl  pressure_filter.glsl  project.glsl   both pressure methods
│       gpu/probes/field_probe/flood_flux.glsl  flood_depth.glsl  floaters.glsl                    shallow-water patch, GPU floaters
│       gpu/probes/field_probe/field_read.gdshaderinc         how a reader samples the published field (the shape of §5.9's include)
│       gpu/probes/field_probe/water.gdshader  water_plain.gdshader  wet_ground.gdshader  particles.gdshader  smoke_card.gdshader   readers and the gas card
│       gpu/probes/field_probe/captures/*.png  .gdignore      LFS; WT-031's before-and-after evidence images, never compared by a test
│
├── docs/
│   ├── rust_style.md               code rules of RQ-16, RQ-18, RQ-19
│   ├── gpu_tests.md                GPU tests and the evidence protocol (WT-079)
│   ├── examples/_template.md
│   ├── examples/EX-101.md  EX-102.md  EX-1005.md
│   ├── interviews/                 20 to 24
│   └── plans/                      plan, spec, tasks, research, ideas, this file
│       tasks/done/WT-*.md          the tasks with status done
│       research/15_unreal_sky_light_fog.md   clean-room study of Unreal's sky atmosphere, sky light and height fog (TQ-32), for WT-004
│
└── references/                     git-ignored, .gdignore (never committed)
```

---
id: WT-004
title: "Time of day, sun, moon, stars and sky looks"
status: in_progress
stage: stage 1
where: godot-rheo
depends_on: [WT-002, WT-092]
ideas: [WI-101, WI-102, WI-103, WI-111, WI-112, WI-116, WI-117, WI-122, WI-123, WI-129, WI-130, WI-131, WI-132]
---

# WT-004 · Time of day, sun, moon, stars and sky looks

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | godot-rheo | WT-002, WT-092 | WI-101, WI-102, WI-103, WI-111, WI-112, WI-116, WI-117, WI-122, WI-123, WI-129 to WI-132 |

## Goal

Draw the stylized sky and light for the whole day from one time value.

## Work

- [x] Sun and moon on stylized paths with a lowest angle; moon phases and a star field from the day index.
- [x] Sky looks authored at key times (dawn, day, dusk, night) with seeded variants per day; a tint layer that weather will use in stage 2.
- [x] Stepped light and sky updates taken from world time; a "light changed enough" signal and a darkness signal for the game's lamps and probes.
- [x] The plugin offers values only; it never sets the tonemapper or exposure. Looks are tuned under AgX.
- [x] A richer environment setup from [research 15](../research/15_unreal_sky_light_fog.md) (TQ-32, TQ-33): the sky's atmosphere, a stepped sky light (ambient and reflections, E24) and height and distance fog driven by the time of day; WT-006 and WT-018 build on it.
- [x] A physically based atmosphere per sky step (lookup tables), graded by the authored looks (WX-37).
- [ ] Night sky pack (WI-129), sun and horizon (WI-130), light shafts (WI-131), Rheo's own fog (WI-132), tiered (WX-38, WX-39).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-101, EX-102 ([catalogue](../examples.md)).
- [ ] Screenshots at morning, noon, golden hour and night in the demo scene, approved by the user.
- [x] Two days with different seeds show different sunsets; the same seed shows the same one.

## Evidence

Machine M1: Apple M1, macOS 27.3, Godot 4.7.2-stable, Rust 1.100.0. Commit `0533dd4 + uncommitted` (the shared working copy also held WT-078's, WT-084's and WT-003's uncommitted work). 2026-12-04.

| Machine | OS | GPU / driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|
| M1 | macOS 27.3 | Apple M1, Metal | 4.7.2-stable | `0533dd4 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --suite images --driver metal` | `img_ex_101` and `img_ex_102` mean diff 0.000 (max 0.5), 0.0000% over 8; 4 of 4 images pass |
| M1 | macOS 27.3 | Apple M1, Vulkan 1.2.334 (MoltenVK) | 4.7.2-stable | `0533dd4 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --suite images --driver vulkan` | same: 4 of 4 pass, 0.000 |
| Docker linux/amd64 on the M1 | Ubuntu 24.04 | llvmpipe, Vulkan 1.4.318 (lavapipe) | 4.7.2-stable | `0533dd4 + uncommitted` | `docker compose -f docker/compose.yaml run --rm -e RUSTFLAGS="-C target-cpu=x86-64" -e CARGO_TARGET_DIR=/cache/target/baseline linux-gpu-test --suite images --bless` | references blessed; Rust built for baseline x86-64, because Docker's amd64 emulation on the M1 sums this crate's x86-64-v3 (AVX2, FMA) build wrongly (straight-up optical depth 0.489 instead of 0.058). Not yet run on a native x86 machine (CI's manual `gpu` run) |
| M1 | macOS 27.3 | Apple M1, Metal | 4.7.2-stable | `0533dd4 + uncommitted` | look-review captures, `sky_example.gd --rheo-seed/--rheo-day/--rheo-time-ms/--rheo-capture` | round 4 (morning 06:40, noon 13:00, golden hour 19:38, dusk 20:20, night 23:30, into the sun) approved by the user ("Approve, bless"). Seeds 1, 2 and 3 at golden hour differ (round 1); seed 1 captured twice is byte-identical; `test_sky.gd` 5/5 (`test_seeds_give_different_sunsets`, `test_time_of_day_is_repeatable`) |
| Windows, Steam Deck, Intel Mac | — | D3D12, Vulkan, MoltenVK x86_64 | — | — | `cargo xtask gpu-test` | not run: no machine (TQ-05) |
| M1 | macOS 27.3 | Apple M1, MoltenVK | — | — | `cargo xtask bench` for the sky, radiance refresh and fog pass | not run: no cost item in this task; the Deck share (TQ-02) is still to be measured |

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-04 — In progress (Claude Opus 5.5). User Briefing approved as proposed: the sky clock is integer maths in `rheo_sim::core::sky_time` (PCG stream `SKY` = 6) behind `RheoCore.time_of_day_at` (spec §2.3), returning a `RheoTimeOfDay` snapshot; until WT-008's `set_clock`, `RheoRig` pushes its authored seed, day and time to a child `RheoSky` (`rig/node.rs`); example scenes author AgX in their own `Environment`, Rheo never writes tonemapper or exposure (WI-122); looks are built-in tables in `sky/atmosphere.rs` (a project look resource is a later follow-up); every sky value is a sky material uniform set only when a step changes (E24), `globals.rs` untouched; no cost figures recorded (no cost item).
- 2026-12-04 — Built: `rheo_sim::core::sky_time` (9 tests + doctest), `RheoCore.time_of_day_at` and `RheoTimeOfDay`, `RheoSky` (`sky/node.rs` and its parts), `sky.gdshader`, the rig push, EX-101 rebuilt, EX-102 new, `tests/itest/test_sky.gd` (5 pass). Look review round 1 sent to the user (morning 07:00, noon 13:00, golden hour 19:38 at about 6° sun, night 23:30, seeds 1/2/3 at golden hour). Seed 1 captured twice is byte-identical [M1, Metal]. Waiting for look feedback before blessing references.
- 2026-12-04 — Interview 23 revision R11 (TQ-32, TQ-33): the user asked for a richer environment from Unreal's sky light and height fog. A reader session studies Unreal's sky atmosphere, sky light and height fog and writes research 15 (TQ-27's split); this task grows to build them from it. Look round 2 tuned meanwhile.
- 2026-12-04 — Interview 20 revision R5 (WX-37 to WX-39, WI-129 to WI-132): the user found the research 15 scope too basic. The sky becomes a physical atmosphere per step under the authored grade, plus a night sky pack, sun and horizon effects, light shafts and Rheo's own fog, tiered for the Deck.
- 2026-12-04 — Built the physical atmosphere (WX-37): `sky/physical/` (Rayleigh, Mie, ozone, ground albedo, multiple scattering by the geometric series; transmittance 64×32 and multiple-scattering 32×32 tables rebuilt per day's aerosols, sky view 128×64 per step, on the CPU across cores; 4 unit tests), `sky/environment.rs`, the authored grade and night floor, seeded day aerosols in `rheo_sim::core::sky_time` (behaviour change of `SkyTime::checksum` only; WT-003's weather goldens unchanged), Godot fog driven per step (`sky/fog.rs`, until WI-132's pass), radiance INCREMENTAL, and in the shader the sun limb darkening and horizon flattening, the Belt of Venus, Milky Way, coloured stars, airglow, city skyglow, moon maria, halo and earthshine. Look round 3 sent. Light shafts (WI-131) and Rheo's fog pass (WI-132) wait on WT-078's driver API (asked).
- 2026-12-04 — Interview 24 revision R11 (RQ-82): the user approved gdext's `experimental-godot-api` feature, which binds `Compositor` and `CompositorEffect`; WT-078 answered that compositor passes use the `gpu` building blocks directly (no driver API).
- 2026-12-04 — Built Rheo's fog and light-shaft pass (WI-131, WI-132): `RheoSkyEffect` (`sky/effect.rs`, after the opaque pass, pipeline built at load on the render thread, step values shared through a mutex, 2 unit tests) and the kernel `shaders/compute/sky_fog.glsl`: two exponential height layers (haze and dawn mist) integrated along the view ray, a sun lobe, and a screen-space march towards the sun with jitter, weighted by the air in front of each surface. `RheoSky` attaches it to the `WorldEnvironment`'s compositor and turns Godot's fog off while it runs; without a rendering device (headless, Compatibility) it drives Godot's fog as before. New exports `fog_pass` and `shaft_quality` (Off, Low 12, Medium 24, High 48 steps). EX-101 gains a ring of pillars to show the shafts and a `--rheo-light-side` capture argument. Look round 4 captured [M1, Metal]. Not yet measured: the pass's cost (Deck share, TQ-02).
- 2026-12-04 — If the pass fails to build, or fails while drawing, `RheoSky` falls back to Godot's fog (`Link` state), and the shaft jitter is fixed per pixel (no TAA in the scenes). Checks: fmt, clippy (default and `--no-default-features`), nextest 255/255, doctests, `cargo xtask check`, gdformat/gdlint, build, headless import and itests (exit 0; test_sky 5/5) all pass. `gpu-test` [M1, Metal, commit 0533dd4 + uncommitted]: img_ex_101 fails against its old reference, as expected after the pillars and the pass (mean diff 55.7); img_ex_102 has no reference yet. Both wait for the user's look approval before blessing. The kernel failures in that run (inject, divergence, pressure, project) are in WT-078's uncommitted kernels.
- 2026-12-04 — Star twinkle follows world time (WI-129): `RheoSky` writes the world time to its view slot's `COLUMN_TIME` of `rheo_view_state` every frame through `RheoGpu.set_view_texel` (WT-078's column; the rig takes it over with WT-008), and `sky.gdshader` reads it with `rheo_view_texel` on screen only (never in the radiance pass). New exports `star_twinkle` (twinkles per game minute, default 6) and `view_slot`.
- 2026-12-04 — The user approved look round 4 and the blessing. Found while blessing: lavapipe in Docker on the M1 drew a grey sky because the container's amd64 emulation miscomputes the x86-64-v3 build of the CPU atmosphere (a baseline x86-64 build is correct); lavapipe references were blessed from a baseline build. Also changed: the sky view is uploaded as half floats times a gain (every back end filters them linearly), and the fog pass runs after the sky (`POST_SKY`), so shafts also brighten the sky around the sun, a small change after the approved round 4. References blessed for EX-101 and EX-102 on Metal, MoltenVK and lavapipe. Checks pass: fmt, clippy (both), nextest 255/255, doctests, `cargo xtask check`, gdformat/gdlint, build, import, itests (exit 0). Left unticked: the tiered item, because tiers are inspector settings (`radiance_size`, `shaft_quality`, `fog_pass`) not yet wired to the project tier (RQ-39), and its Deck cost is unmeasured. In review (Claude Opus 5.5).
- 2026-12-05 — Review (rheo-reviewer, Opus): changes needed. Fixed:
  - (1) EX-101 had been overwritten by an editor save after the bless (day 400, tier ultra, sky_brightness 56, star_twinkle 35, Ground hidden, the sky view and the effect baked in). The authored values are restored and the baked state stripped (263 KB → 10 KB), as the user chose.
  - (2) The atmosphere's worker threads: the user chose to revise RQ-81, so interview 24 R12 adds RQ-83 (scoped worker threads that call no engine API). `par_rows` falls back to the calling thread when the OS refuses a thread.
  - (3) The sky shader's hash was a widely published third-party function. It is replaced by Rheo's own lattice hash on PCG's 32-bit step (the family of rheo_sim's PCG32), also used for the shafts' jitter in place of a published gradient noise. The stars and the Milky Way changed.
  - (4) A change to any inspector value now refreshes the sky at once (`Knobs` in `Applied`), and `radiance_size` applies on every change. Its enum now uses Godot's ordinals 0 to 4.
  - (5) Editor saves keep per-step state out of the scene: on `EDITOR_PRE_SAVE` the sky view is cleared, the effect is taken out of the compositor and Godot's fog is restored; `EDITOR_POST_SAVE` puts them back. Not verified in a live editor.
  - (7) The first refresh waits until the end of the frame, so a rig hands over the time first and no false darkness signals fire.
  - (8) The effect reads MSAA-resolved colour and depth: a 4× MSAA capture matches the plain one [M1, Metal].
  - (9) Golden vectors: `rheo_sim/tests/sky_time_vectors.rs` with `vectors/sky_time.rs`.
  - Nits: the twinkle phase is worked out in integers per game hour, so it does not jump at midnight; the effect no longer calls `set_enabled` on the render thread; a compositor saved as its own file is copied, not changed; leaving the tree restores Godot's fog; a kernel that fails to load is not retried; spec §2.5 and §5, the layout's `sky.gdshader` row and the README's interview summaries are updated.
  - `node.rs`'s per-step value functions moved to the new `sky/values.rs` (size cap).
  - Checks: fmt, clippy (both), nextest 259/259, `cargo xtask check` (7 ok) and itests (exit 0, test_sky 5/5) pass. The itests ran with the examples' physics override (Jolt, set from the examples menu) moved aside, and it was put back afterwards.
  - Look round 5 captured [M1, Metal]: seeds 1, 2 and 3 at golden hour show three distinct sunsets, and twinkle frames 2 s apart differ while a repeat is byte-identical. The references must be re-blessed after the user approves round 5.
- 2026-12-05 — The user found no light rays in round 5. They were never visible as rays: every open-sky sample on the way to the sun counted the same, so the shafts were only a glow. The march is reworked (`sky_fog.glsl`). Open sky counts by how near it is to the sun (a source of 0.1 screen heights). The march covers only the last 0.3 screen heights before the sun (`shaft_reach`), where occluders can cut the source, so its samples are dense there. It sweeps a narrow cone towards the sun by a golden-ratio sequence, which gives beams soft edges without grain. The light thins with distance and fades past 0.8 screen heights. Shaft strength is doubled (`fog.rs`). Rays show only where something stands in front of the sun's glow: in EX-101 with `--rheo-light-side=5` the centre pillar casts a dark beam upwards. Morning and noon are unchanged [M1, Metal]. Checks pass: clippy (both), nextest 259/259, `cargo xtask check` (7 ok), build, import, itests (54 passed, 0 failures, with the Jolt override moved aside and put back).
- 2026-12-05 — The user asked for long god rays like a reference screenshot (light streaming through gaps in a hazy scene). The shafts are rebuilt as three kernel versions in `sky_fog.glsl`, run by the new `sky/effect/passes.rs`:
  - mask: open sky near the sun at half resolution (a source of 0.22 screen heights plus a hot core);
  - blur: three radial blur passes towards the sun, finest first, reaching 2 screen heights;
  - composite: the fog, then the shafts.
  The two half-resolution textures are the viewport's own (`RenderSceneBuffersRD.create_texture`). `shaft_quality` now sets the taps per blur pass: Low 5, Medium 6, High 8. Shaft light builds up over 25 m of air in front of a surface (was 120 m). Strength is `0.3 + (0.6 + 0.5·aerosols)·golden`. `shaft_decay` is gone.
  - Captures [M1, Metal]: in EX-101 with `--rheo-light-side=5` the centre pillar casts a beam to the top of the screen. In a scratch scene with a slatted frame in front of the sun (in user data, not in the repository), rays fan out across the sky.
  - Correction to (8) above: with MSAA, a `POST_SKY` pass's writes were wiped, because Godot resolves the colour again after the transparent pass. The 4× capture had matched only because the pass then drew almost nothing visible. `RheoSkyEffect::follow_msaa` now moves the pass after the transparent pass while the viewport uses MSAA (an inspector value, so a change applies at once). A 4× capture now shows the beam.
  - EX-101 was saved again by the open editor at 02:40 with the baked sky view and a baked `RheoSkyEffect` in its compositor. The pre-save hook (5) therefore does not work in a live editor yet. Left for the user, who has the scene open with unsaved changes.
  - Checks pass: fmt, clippy (both), nextest 259/259, `cargo xtask check` (7 ok), build, import, itests (54 passed, 0 failures, Jolt override moved aside and put back).

---
id: WT-084
title: "Physics adapter and extension API: plug and play on any physics server"
status: done
stage: water
where: godot-rheo
depends_on: [WT-090, WT-077, WT-092]
ideas: [TQI-025, TQI-026, TQI-028, TQI-029]
---

# WT-084 · Physics adapter and extension API: plug and play on any physics server

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | godot-rheo | WT-090, WT-077, WT-092 | TQI-025, TQI-026, TQI-028, TQI-029 |

## Goal

Give the plugin one physics adapter that works with any Godot physics server, and an extension API that games build their own rules on (TQ-11, TQ-13, technical spec §8.2).

## Work

- [x] `RheoPhysics` (`Node`, Rust in `rheo::physics` of the workspace of WT-090, RQ-23). It registers bodies by RID with a stable id, an opaque owner id and a proxy of up to 8 sample points (radius and volume in mm). It uses only `PhysicsServer3D`: no `Area3D`, no Box3D header, no game code.
- [x] One step: read states, quantise them (mm, mm per tick, 1/65536 turn), run the plugin's rules in a fixed order, then the custom rules, and apply one impulse per body (spec E21).
- [x] Tick source: by default once per physics tick; a game can switch that off and call `step(tick: int)` itself.
- [x] `RheoEnvEvents`: one batch per step, 8 integers per event, in a stable order, with a versioned kind table (spec §2.4).
- [x] Integer queries (depth, current and level at a point; burning; exposure), and `get_state()` and `set_state()` as packed integers.
- [x] `register_rule(id, rule)`: a GDScript object or a class from another GDExtension with a `step` method, called once per step with packed arrays.
- [x] Pack the field's disturber batch (spec §2.3) from the states already read.
- [x] `.ovcd` data is read by `rheo_sim::data` (WT-077) and loaded through `physics/data_load.rs`.
- Moved out (TQ-24): the game-plan revision of physics §6.1 rule 1 for the game-only rules (integer simulation maths in GDScript when inputs are quantised and outputs are integers) is W2 of the game task [host-task](), not work of this task.

## Done when

- [x] Its examples run in the examples project (WT-092) and pass their image tests: EX-1005 ([catalogue](../examples.md)).
- [x] API tests run headless in the plugin's CI on `GodotPhysics3D` and `Jolt Physics` (spec E20): a body in a test volume gets the expected integer impulse, and the event batch is identical on both.
- [x] A held space stepped by hand gets exactly one impulse per step.
- [x] A GDScript custom rule runs after the plugin's rules and sees the same quantised states.
- [x] `get_state()` then `set_state()` on a fresh node gives the same next step.
- [x] nextest vectors for quantising (`physics/quantise.rs`, the only float boundary) and for the fixed order, plus `rheo_itest` API tests in headless Godot (RQ-15, RQ-28).

## Evidence

Built on decisions RQ-75 to RQ-80 (interview 24 R9). The plugin's rule slots for valves, water volumes, force cones, spills and fire run nothing until WT-085 to WT-088; the stand-in `test_box` (RQ-75) is the rule the tests below exercise. The queries answer "nothing here" and `load_data` refuses every kind with the task that will use it, until those tasks land.

**Headless API tests** [M1], macOS 27.3, Godot 4.7.2.stable.official.ed1daf0bf, working copy on `ff3cbd4` + uncommitted, 2026-12-04:

| Engine | Command | Result |
|---|---|---|
| `GodotPhysics3D` (DEFAULT) | `cargo xtask locked godot -- godot --headless --path . res://tests/itest/runner.tscn` (every test file) | 0 failures: 8 `rheo_itest::physics_*` and 14 `test_physics.gd` tests pass, with every other itest; `test_examples.gd::test_every_example_runs` loads EX-1005 |
| `Jolt Physics` | the rheo-verify Jolt line (`physics_engine.gd -- "Jolt Physics"`, `runner.tscn -- --physics-engine="Jolt Physics" --only=test_physics,test_examples`, restore) | 0 failures: the same 22 physics tests and the 7 `test_examples.gd` tests (EX-1005 among the examples run) pass; the default engine restored |

What the tests prove (`native/crates/rheo_itest/src/physics.rs`, `tests/itest/test_physics.gd`):
- `physics_test_box_gives_the_integer_impulse`: a 1 kg body in the test volume gets exactly `[id, 0, 120000, 0, 0, 0, 0]` (g·mm per tick), leaves with 14.4 m/s, and the next step reads it back as 120 mm per tick, 1000 g and the identity basis in Q16, on both engines.
- `physics_event_batch_is_engine_independent`: four steps of a scripted path give the same 72 integers, a hard-coded list, on both engines.
- `physics_held_space_one_impulse_per_step`: in a held space (`space_set_active(false)`), five `step()` calls give exactly five impulses (72 m/s), one body each.
- `test_custom_rules_run_after_the_plugin_rules_and_see_the_same_states`: two GDScript rules run in registration order after `test_box` (its event is already in the batch they receive), see exactly `get_quantised_states()`, and their events and impulses join the step's batch and the body's one impulse. `physics_native_custom_rule_runs_after` does the same for a class from another GDExtension (`rheo_itest`).
- `physics_state_round_trip_same_next_step`: `get_state()` from one node, `set_state()` on a fresh node; the next step gives the same events and states on both. `physics_broken_state_is_refused`: a broken state is refused and changes nothing.
- After the review: a rule may call back into the node (states, rule list, queries, registering and unregistering rules, effective next step); a step from inside a step is refused and the body still gets one impulse; a failing rule adds neither impulses nor the events it pushed; a freed rule and a freed body are unregistered and reported; a RID is registered under one id only; `set_caps` drops the highest ids and the last events.
- Also: auto step exactly once per physics tick with the `stepped` signal, queries, game-only event kinds, disturber packing, `load_data` (a missing file is an error; a valid `WVOL` is refused naming `water_volume` and WT-085).

**CI** on `44539e8` (contains WT-084's `8fb06ef`), pushed 2026-12-05, Linux (`ubuntu-latest`): `godot` [run 47520711944](https://github.com/dgtlkitchen/rheo/actions/runs/47520711944) success. Its step "rheo_itest" (default engine) and step "rheo_itest on Jolt Physics" each ran the 8 `rheo_itest::physics_*` and 14 `test_physics.gd` tests, all passed, `itest: 0 failures` on both, the default engine restored after the Jolt run. The tests compare the body's velocity change and the whole event batch (`events.ints()`) with fixed integer values, so passing on both engines means both got the same impulse and the same batch. `rust` [run 47520711910](https://github.com/dgtlkitchen/rheo/actions/runs/47520711910) and `lint` [run 47520711907](https://github.com/dgtlkitchen/rheo/actions/runs/47520711907) success.

**nextest** [M1]: `cargo nextest run --workspace --no-tests=pass` 252 of 252 pass (after the review), among them `physics::quantise` (7 vectors: rounding half away from zero, saturation, NaN, mm per tick, turn16 per tick, the Q16 basis, mass, impulses back to SI and an exact velocity round trip), `rheo_sim::rules_step` (7: the fixed order, body order of events and ids, custom output after the plugin rules, unsorted bodies, the event cap, state round trip, broken states) and the unit tests of `rules/*` and `physics/*`.

**EX-1005 image test** (WT-079 protocol):

| Machine | OS | Driver | Godot | Commit | Command | Result |
|---|---|---|---|---|---|---|
| M1 | macOS 27.3 | Metal | 4.7.2-stable | `ff3cbd4 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --suite images` | `img_ex_1005` PASS: mean abs diff 0.000 (max 0.5), 0.0000% over 8 (max 0.1%); reference blessed first, reviewed |
| M1 | macOS 27.3 | Vulkan (MoltenVK) | 4.7.2-stable | `ff3cbd4 + uncommitted` | `cargo xtask locked gpu -- cargo xtask gpu-test --suite images --driver vulkan` | `img_ex_1005` PASS: mean abs diff 0.000, 0.0000% over 8; reference blessed first |
| M1, Docker `rheo-linux-gpu-test:4.7.2` (linux/amd64) | Linux (container) | llvmpipe, Vulkan (lavapipe) | 4.7.2-stable | `ff3cbd4 + uncommitted` | `docker compose -f docker/compose.yaml run --rm linux-gpu-test` | `img_ex_1005` PASS: mean abs diff 0.000, 0.0000% over 8; reference blessed first with `--bless`, reviewed |

References re-blessed on 2026-12-05 (see the Log): the rows above hold for the new ones too, each again PASS at mean abs diff 0.000. Only `img_ex_1005.*.png` were added; the bless runs rewrite every reference of a back end, so the other references were copied back unchanged afterwards. In the same runs `img_ex_101` failed and `img_ex_102` had no reference: WT-004's sky work, in progress in the same working copy.

## Notes

- The plugin never assumes `the host time director`, `the host world` or `player_id`; our game hands them in (WT-050).

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Rewritten after revision R2 (TQ-13, TQ-15): the module was planned in C++ then; superseded by Rust (RQ-03, RQ-14).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — The physics §6.1 rule-1 revision moved to the game task host-task (W2) with the handover (TQ-24).
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-15, RQ-22, RQ-23, RQ-28).
- 2026-12-03 — Interview 24 R5: the C++ wording of TQ-13 is a leftover; the module is Rust in `rheo::physics` (RQ-03).
- 2026-12-04 — Started by the WT-084 task session (Claude Opus 5.5). User Briefing approved with every recommendation ("Yes, as recommended"), logged as interview 24 R9 (RQ-75 to RQ-80): the stand-in rule `test_box`, units for mass and impulse, a Q16 basis for orientation, the v1 event kind table, `load_data` and raw disturber arrays.
- 2026-12-04 — Built by the WT-084 task session (Claude Opus 5.5): `rheo_sim::rules` framework (body, registry, step, impulse, events, env_state, caps, queries, the stand-in `test_box`), new units `Mm3`, `Grams`, `GMmPerTick`, `TurnPerTick`, `AngImpulse` (RQ-76), the `RheoPhysics` adapter and `RheoEnvEvents`, nextest vectors, `rheo_itest` and GDScript API tests on both engines, EX-1005 with its docs page and Metal and MoltenVK references. Event kinds and the new units are listed under `[provisional]` in `frozen_names.toml`. Status: in_review; the CI run of the second Done-when waits for a commit.
- 2026-12-04 — `RheoPhysics` no longer carries WT-090's `tool` attribute: the node steps physics and must not run in the editor. The class name is unchanged. Rechecked after the review by the advisor: the full runner on the default engine and the Jolt line with `test_examples` pass with EX-1005 present.
- 2026-12-04 — Review by rheo-reviewer (Opus 5.5, high): changes needed, no blockers; every ticked box confirmed by its evidence. All findings fixed, nits included. Should-fix: custom rules run from a snapshot of the list, so a rule may call back into the node (register, unregister, `rule_ids`, queries; list changes take effect next step), a step started inside a step is refused (one impulse per body holds), and a freed rule is unregistered and reported instead of losing every rule after a panic; a failing rule's pushed events are taken back out of the batch; a body whose RID was freed is unregistered and reported instead of being quantised at the origin; a RID registered under a second id is refused. Nits: `last_error` clears at the start of each step and fallible call; the proxy offset check cannot overflow (`i64::MIN`); `load_data` reports a missing or broken file as an error (only "rule not built yet" warns); `step(tick)` documents that ticks are session-relative (32-bit in events); inside a rule `get_last_impulses` pairs this step's states with the plugin rules' impulses; `const` asserts tie every GDScript constant to `rheo_sim`; `set_caps(bodies, events, custom_rules)` (spec §8.1) with `Registry::set_cap`, and the dead `Counters::dropped_bodies` is gone; comments fixed; exact-half rounding vectors; `TestBox::read_state` refuses an off section with data; the EX-1005 page says when the rule pushes its event; the auto-step test counts exactly one step per physics tick. New tests: 7 in `test_physics.gd`, `physics_load_data_names_the_task`; `physics_load_data_waits_for_its_rule` became `physics_load_data_missing_file_is_an_error` (in `EXPECT_ERRORS`).
- 2026-12-04 — Checks [M1] after the review fixes: `cargo fmt --all --check` clean; clippy default and `--no-default-features` clean; nextest 252 of 252; doctests ok; `cargo xtask check` all ok; `cargo xtask build`; full itest runner 0 failures on the default engine; Jolt line (`test_physics`, `test_examples`) 0 failures, default engine restored. Image references unchanged (the scene did not change). Status stays in_review; the CI Done-when waits for a commit.
- 2026-12-05 — EX-1005's image references re-blessed (Metal, MoltenVK, lavapipe), reported by the WT-004 session: `img_ex_1005` failed at mean abs diff 2.413 (11.9% of pixels over 8) on Metal and MoltenVK. Two runs gave the same capture, the bodies sat at the same positions, and only the ground differed: Godot's detect-3D auto-reimport had changed the shared `examples/shared/checker.png.import` to VRAM compression with mipmaps (uncommitted, not WT-084's file; WT-004 commits it with its EX-101/102 references). The physics in the example did not change. All runs on default physics, with the user's Jolt choice in `rheo_examples_override.cfg` parked and put back. After the re-bless all three pass at mean abs diff 0.000 (Metal and MoltenVK on the M1, lavapipe in Docker); every other reference was copied back byte for byte (cmp-checked).
- 2026-12-05 — Committed by the WT-084 task session at the user's request (RQ-65), WT-084's files and hunks only. In `repository_layout.md` only WT-084's rows went in; WT-004's re-placed rows stay uncommitted with WT-004. `examples/shared/checker.png.import` was committed by WT-004. Status stays in_review until CI runs on both engines.
- 2026-12-05 — CI on `44539e8` passed: `godot`, `rust` and `lint` green; the physics API tests passed on the default engine and on Jolt (run 47520711944). Second Done-when ticked; status done (Opus 5.5). Left uncommitted: the user decides how this lands.

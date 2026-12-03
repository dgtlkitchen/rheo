---
id: WT-084
title: "Physics adapter and extension API: plug and play on any physics server"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-090, WT-077, WT-092]
ideas: [TQI-025, TQI-026, TQI-028, TQI-029]
---

# WT-084 · Physics adapter and extension API: plug and play on any physics server

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-090, WT-077, WT-092 | TQI-025, TQI-026, TQI-028, TQI-029 |

## Goal

Give the plugin one physics adapter that works with any Godot physics server, and an extension API that games build their own rules on (TQ-11, TQ-13, technical spec §8.2).

## Work

- [ ] `RheoPhysics` (`Node`, Rust in `rheo::physics` of the workspace of WT-090, RQ-23). It registers bodies by RID with a stable id, an opaque owner id and a proxy of up to 8 sample points (radius and volume in mm). It uses only `PhysicsServer3D`: no `Area3D`, no Box3D header, no game code.
- [ ] One step: read states, quantise them (mm, mm per tick, 1/65536 turn), run the plugin's rules in a fixed order, then the custom rules, and apply one impulse per body (spec E21).
- [ ] Tick source: by default once per physics tick; a game can switch that off and call `step(tick: int)` itself.
- [ ] `RheoEnvEvents`: one batch per step, 8 integers per event, in a stable order, with a versioned kind table (spec §2.4).
- [ ] Integer queries (depth, current and level at a point; burning; exposure), and `get_state()` and `set_state()` as packed integers.
- [ ] `register_rule(id, rule)`: a GDScript object or a class from another GDExtension with a `step` method, called once per step with packed arrays.
- [ ] Pack the field's disturber batch (spec §2.3) from the states already read.
- [ ] `.ovcd` data is read by `rheo_sim::data` (WT-077) and loaded through `physics/data_load.rs`.
- Moved out (TQ-24): the game-plan revision of physics §6.1 rule 1 for the game-only rules (integer simulation maths in GDScript when inputs are quantised and outputs are integers) is W2 of the game task [WP-4017](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4017-water-volumes.md), not work of this task.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-1005 ([catalogue](../examples.md)).
- [ ] API tests run headless in the plugin's CI on `GodotPhysics3D` and `Jolt Physics` (spec E20): a body in a test volume gets the expected integer impulse, and the event batch is identical on both.
- [ ] A held space stepped by hand gets exactly one impulse per step.
- [ ] A GDScript custom rule runs after the plugin's rules and sees the same quantised states.
- [ ] `get_state()` then `set_state()` on a fresh node gives the same next step.
- [ ] nextest vectors for quantising (`physics/quantise.rs`, the only float boundary) and for the fixed order, plus `rheo_itest` API tests in headless Godot (RQ-15, RQ-28).

## Notes

- The plugin never assumes `TimeDirector`, `SimWorld` or `player_id`; our game hands them in (WT-050).

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Rewritten after revision R2 (TQ-13, TQ-15): the module was planned in C++ then; superseded by Rust (RQ-03, RQ-14).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — The physics §6.1 rule-1 revision moved to the game task WP-4017 (W2) with the handover (TQ-24).
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-15, RQ-22, RQ-23, RQ-28).
- 2026-12-03 — Interview 24 R5: the C++ wording of TQ-13 is a leftover; the module is Rust in `rheo::physics` (RQ-03).

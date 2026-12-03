---
id: WT-002
title: "Deterministic core: clock, state, presets, timeline"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001]
ideas: [WI-001, WI-003, WI-005, WI-011, WI-012, WI-013, WI-023, WI-024, WI-025, WI-026, TQI-001, TQI-002]
---

# WT-002 · Deterministic core: clock, state, presets, timeline

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001 | WI-001, WI-003, WI-005, WI-011, WI-012, WI-013, WI-023, WI-024, WI-025, WI-026, TQI-001, TQI-002 |

## Goal

Build the headless core in Rust, `rheo_sim::core` with `units`, `math`, `rng` and `hash` ([repository_layout.md](../repository_layout.md), RQ-22): a seed and a time go in, a quantised state comes out. `RheoCore` (`rheo/src/core_api.rs`) exposes it to GDScript.

## Work

- [ ] A clock interface the host implements. A default UTC clock: day index and time of day for a set day length (40 minutes in the game).
- [ ] The state object: cloud, fog, wind, rain, snow, dust, thunder as quantised integers; wind as a small integer vector. No node, no engine time.
- [ ] Preset resources that hold state values, with stable ids and a "save current state as preset" action.
- [ ] The timeline generator: seeded PCG streams and integer maths only. It builds one day of keyframes from a seed and a day index; evaluation at any tick is a lookup and an integer blend.
- [ ] Fixed phases per tick, an anchor per view for local values, and a seek call every module must honour.
- [ ] Integer helpers in `rheo_sim::math`, `rng` and `hash` (technical spec §3): `floor_div`, `posmod`, Q16 multiply and divide with stated input ranges, an FNV-1a 64 checksum, and PCG32 on unsigned integers; unit newtypes in `units.rs` (RQ-18).
- [ ] Units in `frozen_names.toml`: mm, ticks, world ms, 1/65536 turn, Q16.

## Done when

- [ ] `state(seed, day, tick)` returns the same values on repeated calls and after any seek order.
- [ ] No float maths, no engine time and no `godot` dependency in `rheo_sim` (the clippy deny lists and Cargo prove it, RQ-16).
- [ ] nextest and proptest tests cover `floor_div` and `posmod` on negative values, the overflow edges of Q16 products, and PCG32 output against published reference values.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): integer rules.
- 2026-12-03 — Edits after interview 24 (RQ-16, RQ-18, RQ-22).

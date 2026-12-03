---
id: WT-085
title: "Water volume rules: buoyancy, drag, depth, currents and surface crossings"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-084, WT-089, WT-092]
ideas: [TQI-025, TQI-029]
---

# WT-085 · Water volume rules: buoyancy, drag, depth, currents and surface crossings

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-084, WT-089, WT-092 | TQI-025, TQI-029 |

## Goal

Build the generic water rules every game can use (TQ-11): bodies float, drag and drift in water volumes, and every surface crossing becomes an event.

## Work

- [ ] `WVOL` volumes through WT-077: planes and boxes with a level, depth classes, drag tables, and a current as one vector or a baked flow grid.
- [ ] Buoyancy and drag per proxy point in Q16, from the part under the surface; currents carry bodies.
- [ ] Depth classes as data, with defaults: wade (strong drag, no floating) and deep (buoyancy). A game sets its own classes.
- [ ] `surface_crossed` events with speed, angle, mass and the part under water; a cooldown per body.
- [ ] Caps for volumes, tracked bodies and proxy points, with counters.
- [ ] The rule is Rust in `rheo_sim::rules` (`water_volume.rs`, RQ-22), in 64-bit integers, with nextest vectors, proptest properties and insta snapshots run on all three CI platforms (RQ-15). Caps start from the probe WT-089.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-411 ([catalogue](../examples.md)).
- [ ] Unit vectors for each depth class, a current and a crossing, headless in the plugin's CI.
- [ ] A box floats at the same integer depth on `GodotPhysics3D` and `Jolt Physics` after 10 s (the physics step may differ; the rules' outputs for the same input do not).

## Notes

- Replaces the buoyancy that WP-1016 plans in `native/mbnb/` (a pending revision, WT-050).

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Revision R2 of interview 23 (TQ-13): the rule was planned in C++ then; superseded by Rust (RQ-03, RQ-14).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-15, RQ-22): the rule is Rust.
- 2026-12-03 — Interview 24 R5: the C++ wording is a leftover; the rule is Rust in `rheo_sim::rules` (RQ-03).

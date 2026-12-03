---
id: WT-086
title: "Force cone rules: jets and vents"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-084, WT-092]
ideas: [TQI-025, TQI-029]
---

# WT-086 · Force cone rules: jets and vents

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-084, WT-092 | TQI-025, TQI-029 |

## Goal

Build jets and vents as generic force cones (TQ-11).

## Work

- [ ] `FCON` cones through WT-077: apex, axis as a Q14 unit vector, length, half-angle as a Q16 tangent, strength table by distance, cycle in ticks.
- [ ] A cone test per proxy point and an impulse along the axis; cycles and phases in ticks, part of the environment state.
- [ ] Events when a cone starts and stops, for sound and the field.
- [ ] The rule is Rust in `rheo_sim::rules` (`force_cone.rs`, RQ-22), in 64-bit integers, with nextest vectors, proptest properties and insta snapshots run on all three CI platforms (RQ-15). Caps start from the probe WT-089.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-405, EX-801 ([catalogue](../examples.md)).
- [ ] Unit vectors on both sides of the cone edge and at the ends of a cycle.
- [ ] A body launched by a cone gets the same integer impulse on both test servers.

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Revision R2 of interview 23 (TQ-13): the rule was planned in C++ then; superseded by Rust (RQ-03, RQ-14).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-15, RQ-22): the rule is Rust.
- 2026-12-03 — Interview 24 R5: the C++ wording is a leftover; the rule is Rust in `rheo_sim::rules` (RQ-03).

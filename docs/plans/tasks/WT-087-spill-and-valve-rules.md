---
id: WT-087
title: "Spill and valve rules: baked spills that carry bodies, valves that change levels"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-084, WT-085, WT-034, WT-092]
ideas: [TQI-025, TQI-029]
---

# WT-087 · Spill and valve rules: baked spills that carry bodies, valves that change levels

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-084, WT-085, WT-034, WT-092 | TQI-025, TQI-029 |

## Goal

Let baked spills carry bodies and valves change water levels, as generic rules (TQ-11).

## Work

- [ ] The spill sampler: `SPIL` through WT-077, fixed-point bilinear in space and linear between keyframes; drag and carry from depth and velocity.
- [ ] `spill_started` events; spills start by an API call with a tick.
- [ ] Valves: a volume's level moves over a fixed number of ticks; `valve_changed` events; valve positions are part of the environment state.
- [ ] Start from the sampler prototype of the spike WT-034.
- [ ] The rule is Rust in `rheo_sim::rules` (`spill.rs` and `valve.rs`, RQ-22), in 64-bit integers, with nextest vectors, proptest properties and insta snapshots run on all three CI platforms (RQ-15). Caps start from the probe WT-089.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-408 ([catalogue](../examples.md)).
- [ ] Unit vectors for sampling between cells and keyframes, and for a valve's level over its ticks.
- [ ] A body is carried the same integer distance by the same spill in two runs.

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Revision R2 of interview 23 (TQ-13): the rule was planned in C++ then; superseded by Rust (RQ-03, RQ-14).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-15, RQ-22): the rule is Rust.
- 2026-12-03 — Interview 24 R5: the C++ wording is a leftover; the rule is Rust in `rheo_sim::rules` (RQ-03).

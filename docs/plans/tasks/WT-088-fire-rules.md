---
id: WT-088
title: "Fire rules: spread, burn-out, exposure and putting fire out"
status: todo
stage: fire
where: ~/Repos/godot-rheo
depends_on: [WT-084, WT-085, WT-086, WT-087, WT-092]
ideas: [TQI-024, TQI-025, TQI-029]
---

# WT-088 · Fire rules: spread, burn-out, exposure and putting fire out

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| fire | ~/Repos/godot-rheo | WT-084, WT-085, WT-086, WT-087, WT-092 | TQI-024, TQI-025, TQI-029 |

## Goal

Build fire spread as a generic, capped integer rule that water puts out (TQ-11, FQ-10, FQ-12, FQ-13).

## Work

- [ ] `FIRE` data through WT-077: flammable nodes (id, position, fuel, ignition threshold, burn ticks), baked neighbour lists, a ground fuel grid.
- [ ] Integer heat, double-buffered, stepped every 6 ticks (20 Hz), with wind as integer weights per direction in eight steps (TQI-024, FQ-17).
- [ ] Caps for burning nodes and cells, burn-out, and the fire state in `get_state()` and `set_state()`.
- [ ] Water from volumes, cones and spills in the same step puts nodes, cells and registered bodies out.
- [ ] `ignited`, `extinguished` and `burn_exposure` events; ignition by an API call with a tick.
- [ ] Measure the step cost at the caps and write it here.
- [ ] The rule is Rust in `rheo_sim::rules` (`fire.rs` and `fire/*.rs`, RQ-22), in 64-bit integers, with nextest vectors, proptest properties and insta snapshots run on all three CI platforms (RQ-15). Caps start from the probe WT-089.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-416, EX-902 ([catalogue](../examples.md)).
- [ ] Unit vectors: spread on a line of nodes with and against the wind, burn-out, a cap reached, a jet putting a node out.
- [ ] The same fire gives the same events in two runs and on both test servers.

## Notes

- Fire still comes last (FQ-16): this task starts after the water and gas tasks.

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Revision R2 of interview 23 (TQ-13): the rule was planned in C++ then; superseded by Rust (RQ-03, RQ-14).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-15, RQ-22): the rule is Rust.
- 2026-12-03 — Interview 24 R5: the C++ wording is a leftover; the rule is Rust in `rheo_sim::rules` (RQ-03).

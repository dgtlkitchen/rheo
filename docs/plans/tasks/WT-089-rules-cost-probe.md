---
id: WT-089
title: "Cost probe: the Rust rules at the caps"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-090]
ideas: [TQI-029, TQI-013]
---

# WT-089 · Cost probe: the Rust rules at the caps

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-090 | TQI-029, TQI-013 |

## Goal

Measure what the native module costs at its caps before the rules are built, and set the caps from it (TQ-13, technical spec §5.11).

## Work

- [ ] A throwaway Q16 buoyancy and drag rule in Rust (`rheo_sim` maths, `rheo::physics` adapter) over N bodies with 8 proxy points each, reading and writing through `PhysicsServer3D`.
- [ ] Sweep N: 64, 128, 256 and 512 bodies.
- [ ] Measure p50 and p95 per rendered frame (2 ticks) on the M1, headless (release profile, RQ-17), with a divan bench of the maths alone (RQ-20), against the 0.2 ms proxy target, and split the time between server calls and maths.
- [ ] Compare with the GDScript figures of spec E22.

## Done when

- [ ] A table of cost per N is written in this file, with the largest N that fits.
- [ ] Starting caps for WT-085 to WT-088 are written here.

## Notes

- The probe's code is not merged. Deck figures read "not run: no machine (TQ-05)".

## Log

- 2026-12-03 — Written after interview 23, revision R1 (TQ-11, TQ-12).
- 2026-12-03 — Rewritten after revision R2 (TQ-13, TQ-15): the module is C++.
- 2026-12-03 — Edits after interview 24 (RQ-03, RQ-17, RQ-20).

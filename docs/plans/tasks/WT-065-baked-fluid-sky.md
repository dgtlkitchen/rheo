---
id: WT-065
title: "Baked fluid sky: offline cloud simulation and loops"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-005, WT-031, WT-078, WT-092]
ideas: [FQI-009, TQI-021, WI-620]
---

# WT-065 · Baked fluid sky: offline cloud simulation and loops

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-005, WT-031, WT-078, WT-092 | FQI-009, TQI-021, WI-620 |

## Goal

Make the cloud map come from our own fluid solver, without giving up the shared, seekable sky.

## Work

- [ ] An editor bake tool: simulate cloud maps offline and record seamless loops (density, type and a low-resolution flow map), a small set per cover family.
- [ ] A run-time source for the cloud map of WT-005 that picks and blends loops as a pure function of seed and time, with velocity blending between frames.
- [ ] Cover, wind and the overcast value stay those of the deterministic core; the loops only give shape and motion.
- [ ] Measure loop memory and the added Deck cost.
- [ ] The bake runs on a local device with the kernels of WT-078 and follows the loop recipe of TQI-021.
- [ ] Loop choice in integers in `core/` (technical spec §6): the family from the cover class, the loop and its phase from PCG of seed and day, the frame index by floor division of world milliseconds.
- [ ] Targets: 16 MB per family and 40 MB for all clouds on the Low tier (the Deck).
- [ ] **Layer loops (WX-28):** bake loops per layer, including thin, high, sheared cirrus loops, and bake each frame's cross-section data (column base and top) with its tile mips for empty-space skipping (research 14 §3.10).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-105 ([catalogue](../examples.md)).
- [ ] Two machines given the same seed and time show the same sky, and a time jump lands on it.
- [ ] No visible repeat or pop in a ten-minute run from street level and from a rooftop.
- [ ] Cost and memory are written in this file.
- [ ] A headless test shows that the same seed and time give the same family, loop and frame index; the picture is checked on the Mac (TQ-05).
- [ ] EX-107 runs and passes its image test, with its cost and memory written in this file.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): kernel library, loop recipe, integer choice, memory.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — The Deck tier is now Low (RQ-39).
- 2026-12-03 — Interview 20 revision R2 (WX-28): cirrus and layer loops, cross-section bake data, EX-107. See research 14 §3.10.

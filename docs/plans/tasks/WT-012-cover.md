---
id: WT-012
title: "Cover: baked map, volumes and live capture"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-092]
ideas: [WI-202, WI-203, WI-204]
---

# WT-012 · Cover: baked map, volumes and live capture

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-001, WT-092 | WI-202, WI-203, WI-204 |

## Goal

Know what is under a roof, for visuals and for physics.

## Work

- [ ] A bake tool: a top-down cover height map of a static level, stored as a texture and as data a simulation can load.
- [ ] Cover volumes placed by hand for arcades, bridges and deep overhangs.
- [ ] A small live top-down capture around the view for moving cover. Visual only.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-202 ([catalogue](../examples.md)).
- [ ] In the demo scene, rain and wetness stop under a roof, a bridge and a moving bus.
- [ ] A query `is_covered(position)` gives the same answer from the texture and from the data file.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

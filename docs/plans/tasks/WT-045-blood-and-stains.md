---
id: WT-045
title: "Blood and stains"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-037, WT-092]
ideas: [AQI-401, AQI-404, AQI-405, AQI-406, AQI-407, AQI-411, AQI-412, TQI-007]
---

# WT-045 · Blood and stains

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-037, WT-092 | AQI-401, AQI-404, AQI-405, AQI-406, AQI-407, AQI-411, AQI-412, TQI-007 |

## Goal

Carry blood in the same field: smears, a slow-motion pool, dye in water.

## Work

- [ ] A paint channel: a bleed source under a sliding body paints a trail, and disturbers that cross it smear it further.
- [ ] A stain layer for the run: a coarse texture that keeps smears when the window moves on, cleared by one reset call.
- [ ] The slow-motion pool: a tiny thick-liquid grid seeded at a point. It spreads along the ground slope and around obstacles, then freezes into the stain layer.
- [ ] Dye in water: a bleed source inside a water body releases a cloud that the velocity layer carries.
- [ ] Washing: water from a flood patch or a body of water thins a stain. Rain joins in with WT-063.
- [ ] Plugin settings: on or off, and the colour. A per-instance stain value for body parts in the reader include.
- [ ] The slow-motion pool uses the thin-film kernel of WT-078 within its stability limit (technical spec §5.3).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-501 ([catalogue](../examples.md)).
- [ ] A dragged bleed source leaves a smear that a second disturber spreads.
- [ ] The pool spreads at 0.25× without stepping and stays as a stain afterwards.
- [ ] With the setting off, nothing of this module draws.

## Notes

- Mud, oil and paint as presets of the same solver are parked (AQI-408, AQI-410).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): thin-film kernel.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

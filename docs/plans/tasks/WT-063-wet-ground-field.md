---
id: WT-063
title: "Wet ground in the field: wet memory, trails and weather sources"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-037, WT-038, WT-010, WT-014, WT-092]
ideas: [AQI-021, AQI-022, AQI-207, AQI-208, AQI-313, AQI-314, AQI-322, AQI-411]
---

# WT-063 · Wet ground in the field: wet memory, trails and weather sources

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-037, WT-038, WT-010, WT-014, WT-092 | AQI-021, AQI-022, AQI-207, AQI-208, AQI-313, AQI-314, AQI-322, AQI-411 |

## Goal

Join the field to wet ground when the weather part goes live.

## Work

- [ ] A wetness channel that dries over time. Cells that leave the window are saved in a coarse district map (wet memory).
- [ ] Weather writes into the field: rain adds rings on every water surface and raises wetness, wind pushes the velocity layer. This replaces the separate ripple and trail textures of WT-014.
- [ ] Puddles: the puddles of WT-014 get wakes and rings from the field, and a tool proposes puddle places from the low spots of the ground map.
- [ ] The wet-surface route chosen in WT-013 reads field inputs: local wetness, ripple normals, trails.
- [ ] Wet trails: a wheel or shoe that leaves water carries a charge that fades with distance. Instance wetness on board, wheels and character.
- [ ] Rain washes stains.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-403 ([catalogue](../examples.md)).
- [ ] A board through a puddle leaves a wet line that fades.
- [ ] A street wetted by a splash is still wet when the view comes back.

## Notes

- After v1 by decision: wet ground waits for stage 2 (interview 21, 10.1).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

---
id: WT-043
title: "Splash kit, wakes and jets"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-037, WT-041, WT-092]
ideas: [AQI-301, AQI-302, AQI-303, AQI-305, AQI-306, AQI-316, AQI-315, AQI-323]
---

# WT-043 · Splash kit, wakes and jets

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-037, WT-041, WT-092 | AQI-301, AQI-302, AQI-303, AQI-305, AQI-306, AQI-316, AQI-315, AQI-323 |

## Goal

Draw what happens when something hits water or water shoots out.

## Work

- [ ] A splash kit driven by a splash event (position, speed, angle, size class): a crown, ballistic droplets and an impulse into the field.
- [ ] Every splash and spray burst is seeded from the event id and its tick.
- [ ] Particles sample flow and height from the field in their process shader. They never write to it.
- [ ] Wakes: a V shape and a foam trail from the line splats of a body moving in deep water.
- [ ] Jets as analytic arcs: a ribbon mesh and particles along a ballistic curve; the landing point stirs the field and makes mist.
- [ ] The hydrant preset in two layers: a baked column far away, ballistic particles near. The particle-liquid layer is parked (AQ-27).
- [ ] Signals for sound and camera that carry the size class and the angle (plop, slap, crash).
- [ ] Spray dies when it falls back below the water plane, and bubbles when they rise above it, with no collision test. Spray fades by chance in a soft band at the window edge.
- [ ] Spray pools are pre-spawned with looping lifetimes where that keeps the cost constant (research 13 §5).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-404, EX-405, EX-406 ([catalogue](../examples.md)).
- [ ] The same event list fed in twice gives the same splash shapes.
- [ ] A particle budget per tier is set and held.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Design notes from the source study (research 13), after revision R3 of interview 23.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

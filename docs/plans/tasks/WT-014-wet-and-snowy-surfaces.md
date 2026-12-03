---
id: WT-014
title: "Wet and snowy surfaces, puddles and ripples"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-013, WT-010, WT-092]
ideas: [WI-206, WI-207, WI-208, WI-211, WI-212, WI-214, WI-215, WI-224, WI-225, WI-226, WI-510, WI-219]
---

# WT-014 · Wet and snowy surfaces, puddles and ripples

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-013, WT-010, WT-092 | WI-206, WI-207, WI-208, WI-211, WI-212, WI-214, WI-215, WI-224, WI-225, WI-226, WI-510, WI-219 |

## Goal

Make the district wet and snowy, by the method WT-013 chose.

## Work

- [ ] The wet look with no new textures; global shader values as the contract.
- [ ] If the spike failed: the shared include in small pieces with settings per surface type, puddle decals, a registry for standard materials, and an editor tool that adds the include.
- [ ] Authored puddles that grow from the centre, one shared ripple texture, ripples and ground splashes from hashed cells, spray from wheels and bodies.
- [ ] Puddles reflect the reflection probe and the sky; screen-space reflections on High and up.
- [ ] Drip lines on roof edges, wall streaks, snow cover on up-facing surfaces.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-203, EX-206 ([catalogue](../examples.md)).
- [ ] A street in the demo scene goes dry, wet, flooded and dry again over a scripted timeline, on Deck and Ultra.
- [ ] Seeking to any time shows the same wetness and puddles as playing up to it.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra (RQ-39, RQ-40): screen-space reflections stay on High and up (High, Very High, Ultra).

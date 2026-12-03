---
id: WT-016
title: "Wind: gusts, local zones and sway"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-005, WT-010, WT-092]
ideas: [WI-301, WI-302, WI-303, WI-305, WI-311]
---

# WT-016 · Wind: gusts, local zones and sway

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-005, WT-010, WT-092 | WI-301, WI-302, WI-303, WI-305, WI-311 |

## Goal

Give the world one wind that everything reads.

## Work

- [ ] Gust fronts sampled by world position from one scrolling pattern.
- [ ] Authored local wind zones (rooftops, street canyons, sheltered yards), queryable at a position by script and by shaders.
- [ ] A sway function for awnings, banners, cables and signs; litter, leaves and rain slant show the wind before it acts.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-204 ([catalogue](../examples.md)).
- [ ] `wind_at(position, tick)` equals the shader's value at sample points (a test).
- [ ] A gust front can be seen crossing the demo plaza.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

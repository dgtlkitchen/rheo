---
id: WT-011
title: "The first set of weather types"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-010, WT-005, WT-006, WT-092]
ideas: [WI-221, WI-219, WI-103]
---

# WT-011 · The first set of weather types

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-010, WT-005, WT-006, WT-092 | WI-221, WI-219, WI-103 |

## Goal

Author the presets of the first weather version (WX-18).

## Work

- [ ] Presets: clear, partly cloudy, overcast, drizzle, light, moderate and heavy rain, thunderstorm, fog, gale, snow, frost, heat wave, haze, smog, dust.
- [ ] Each preset: state values, sky tint, cloud type, fog, schedule data, and the default game-defined values.
- [ ] Heat shimmer as one cheap screen effect.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-201 ([catalogue](../examples.md)).
- [ ] Each preset has a screenshot at noon and at night in the demo scene, approved by the user.
- [ ] Every preset id is in the frozen-names list.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

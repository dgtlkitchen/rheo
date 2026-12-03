---
id: WT-004
title: "Time of day, sun, moon, stars and sky looks"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-002, WT-092]
ideas: [WI-101, WI-102, WI-103, WI-111, WI-112, WI-116, WI-117, WI-122, WI-123]
---

# WT-004 · Time of day, sun, moon, stars and sky looks

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-002, WT-092 | WI-101, WI-102, WI-103, WI-111, WI-112, WI-116, WI-117, WI-122, WI-123 |

## Goal

Draw the stylized sky and light for the whole day from one time value.

## Work

- [ ] Sun and moon on stylized paths with a lowest angle; moon phases and a star field from the day index.
- [ ] Sky looks authored at key times (dawn, day, dusk, night) with seeded variants per day; a tint layer that weather will use in stage 2.
- [ ] Stepped light and sky updates taken from world time; a "light changed enough" signal and a darkness signal for the game's lamps and probes.
- [ ] The plugin offers values only; it never sets the tonemapper or exposure. Looks are tuned under AgX.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-101, EX-102 ([catalogue](../examples.md)).
- [ ] Screenshots at morning, noon, golden hour and night in the demo scene, approved by the user.
- [ ] Two days with different seeds show different sunsets; the same seed shows the same one.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

---
id: WT-015
title: "Rain and snow in the air"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-012, WT-010, WT-092]
ideas: [WI-201, WI-213, WI-216, WI-217, WI-222, WI-223, WI-420]
---

# WT-015 · Rain and snow in the air

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-012, WT-010, WT-092 | WI-201, WI-213, WI-216, WI-217, WI-222, WI-223, WI-420 |

## Goal

Draw falling rain and snow at a constant cost, exact when seeking.

## Work

- [ ] Stateless streaks and flakes: quads placed by a hash of position and weather time, wrapped around the view, tilted by wind, hidden under cover. Every preset.
- [ ] High and up: engine particles on top, with a splash pool through one particle system.
- [ ] A time-scale input: in slow motion streaks become hanging beads and splashes bloom slowly.
- [ ] Lens drops with an off switch. Wakes and trails in a texture around the view, rebuilt from the start of a run in a replay.
- [ ] A visibility floor near the view, so rain never hides the line.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-202, EX-203 ([catalogue](../examples.md)).
- [ ] The same seed and time give the same streak positions (a test compares two frames after a seek).
- [ ] Heavy rain costs the same as light rain on the Low tier (the Deck), and the cost is in the cost table.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — The Deck tier is now Low (RQ-39).
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra (RQ-39, RQ-40): engine particles and the splash pool stay on High and up (High, Very High, Ultra).

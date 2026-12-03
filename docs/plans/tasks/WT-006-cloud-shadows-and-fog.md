---
id: WT-006
title: "Cloud shadows and base fog"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-005, WT-092]
ideas: [WI-107, WI-109]
---

# WT-006 · Cloud shadows and base fog

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-005, WT-092 | WI-107, WI-109 |

## Goal

Tie the ground to the sky: cloud shadows and fog from the same state.

## Work

- [ ] Cloud shadows projected on the city from the cloud map, at the sun's angle.
- [ ] Height and distance fog on every preset, with colour and density from the state and a sun side and a far side. Volumetric fog on High and up.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-104 ([catalogue](../examples.md)).
- [ ] Shadow patches on the ground match the clouds above in a top-down check.
- [ ] Fog looks the same in kind on Deck and Ultra in side-by-side screenshots.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra (RQ-39, RQ-40): volumetric fog stays on High and up (High, Very High, Ultra).

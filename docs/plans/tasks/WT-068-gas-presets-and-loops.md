---
id: WT-068
title: "Gas presets: steam, dust, smoke, and baked loops"
status: todo
stage: gas
where: ~/Repos/godot-rheo
depends_on: [WT-067, WT-040, WT-092]
ideas: [FQI-003, FQI-004, FQI-005, FQI-006, TQI-021]
---

# WT-068 · Gas presets: steam, dust, smoke, and baked loops

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| gas | ~/Repos/godot-rheo | WT-067, WT-040, WT-092 | FQI-003, FQI-004, FQI-005, FQI-006, TQI-021 |

## Goal

Provide ready gas looks and their cheap baked forms.

## Work

- [ ] Presets for steam (vent, manhole, hydrant mist), crash dust and smoke (exhaust, chimney, column).
- [ ] Extend the loop baker to gas and play the loops with velocity blending for repeated and far plumes.
- [ ] An example for each preset in the examples project.
- [ ] Gas loops follow the loop recipe of TQI-021.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-801, EX-802, EX-803, EX-804, EX-805 ([catalogue](../examples.md)).
- [ ] Every preset can be placed with one spawn call.
- [ ] A street with many vents uses loops for the far ones with no visible switch.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): loop recipe.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

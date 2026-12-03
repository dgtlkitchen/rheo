---
id: WT-071
title: "Flames and sparks"
status: todo
stage: fire
where: ~/Repos/godot-rheo
depends_on: [WT-068, WT-065, WT-086, WT-092]
ideas: [FQI-007, FQI-022]
---

# WT-071 · Flames and sparks

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| fire | ~/Repos/godot-rheo | WT-068, WT-065, WT-086, WT-092 | FQI-007, FQI-022 |

## Goal

Draw fire with the gas containers.

## Work

- [ ] Emissive colour from temperature, spark particles that read the field velocity, a flickering light with a budget.
- [ ] A flame loop for far and repeated fires, and a ground-fire look driven by a list of burning cells handed in by the host.
- [ ] Smoke from a fire goes into the same containers.
- [ ] Flames, sparks and fire smoke lean with a wind direction and strength handed in by the host (FQ-17).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-901, EX-903, EX-904 ([catalogue](../examples.md)).
- [ ] A fire, a burning ground patch and a burning body each have a preset and an example in the examples project.
- [ ] The Deck cost is written in this file.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Fire is built last: this task starts after the water tasks and WT-065 to WT-070 are done (FQ-16).
- 2026-12-03 — Added the fixed spot wind (interview 22, R1).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Revision R5 of interview 23 (TQ-24): no longer waits for the game's tasks WT-056 and WT-070; it waits for the plugin's force cones (WT-086) instead. The game still builds fire last (FQ-16).

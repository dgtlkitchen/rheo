---
id: WT-046
title: "Authoring nodes, presets and the editor preview"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-035, WT-092]
ideas: [AQI-504, AQI-505, AQI-510]
---

# WT-046 · Authoring nodes, presets and the editor preview

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-035, WT-092 | AQI-504, AQI-505, AQI-510 |

## Goal

Make water something a level designer places and tunes without code.

## Work

- [ ] Nodes: water volume, container, source, obstacle, drain, jet and flood patch, as Rust classes in `rheo/src/authoring/` (`RheoWaterVolume`, `RheoWaterBody`, `RheoForceCone`, `RheoSpillSource`, `RheoValve`, ...; RQ-26), with gizmos and inspector shortcuts from `rheo_editor` (RQ-24). The plugin never scans a scene's colliders.
- [ ] Presets as resources (`authoring/presets.rs`) that hold every setting, with stable `snake_case` ids, and one spawn call that takes a preset.
- [ ] The field runs in the editor view, with a test disturber under the mouse.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-401, EX-1001 ([catalogue](../examples.md)).
- [ ] A designer can place a basin, drag the mouse through it and see ripples without starting the game.
- [ ] Every preset in the examples project spawns through the one call.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Edits after interview 24 (RQ-24, RQ-26).

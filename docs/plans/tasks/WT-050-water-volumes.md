---
id: WT-050
title: "Water volumes, depth classes and currents in the simulation"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-033, WT-034, WT-077, WT-085, WT-091]
ideas: [AQI-101, AQI-102, AQI-103, AQI-123, TQI-025, TQI-028]
---

# WT-050 · Water volumes, depth classes and currents in the simulation

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-033, WT-034, WT-077, WT-085, WT-091 | AQI-101, AQI-102, AQI-103, AQI-123, TQI-025, TQI-028 |

> **Moved to the game plan as [WP-4017](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4017-water-volumes.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4017 is the live task. Do not work from this file.

## Goal

Widen deterministic water from the harbour to every body of water.

## Work

- [ ] Write the game-plan revision first: W-08, world §4.4 and WP-1016 cover more than the harbour.
- [ ] A loader for water volumes in the plugin's data format: integers, hashed, counted in the content hash.
- [ ] A volume is a plane or a box with a level, a depth, drag values and a current: one vector, or a small baked flow grid for a channel with bends.
- [ ] Depth classes with fixed rules. In v1: wade (strong drag, no floating, skim possible) and deep (buoyancy, splashdown). Film and puddle come with WT-064.
- [ ] Currents carry bodies. Everything runs on the fixed tick with the allowed maths only (physics §6).
- [ ] The generic rules are the plugin's water volume rules (WT-085) behind its adapter (WT-084), plug and play on any physics server (TQ-11). This task wires them into the game: it loads the volumes, registers bodies with their proxies and owner ids, and maps depth classes to the game's rules. AQ-17 no longer holds for these rules.
- [ ] Write the WP-1016 revision: buoyancy and drag come from the plugin's water volume rules instead of `native/mbnb/buoyancy.*`; the splashdown end condition stays game code on the plugin's crossing events.
- [ ] TimeDirector calls `RheoPhysics.step(tick)` before the Box3D step; the node's own tick source is off in the game.
- [ ] Fix the order within the tick (technical spec §8.3) and write it into physics §3 as a revision.

## Done when

- [ ] Unit tests for each depth class and for a current.
- [ ] A golden replay with a body carried by a current.
- [ ] The plugin's adapter tests (WT-084, WT-085) pass on Box3D in the game's CI.

## Notes

- Builds on WP-1016 (splashdown and the harbour), whose buoyancy is replaced by the plugin's rules (pending revision).
- Builds on the physics server switch (WP-1030).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native EnvVolumes, data path, tick order.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): water volumes come from the plugin; WP-1016 revision; tick order.
- 2026-12-03 — Revision R2 of interview 23 (TQ-13): the game builds Rheo's module first (WT-091).
- 2026-12-03 — Moved to the game plan as WP-4017 by its orchestrator (TQ-24); id retired here.

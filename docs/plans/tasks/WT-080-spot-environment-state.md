---
id: WT-080
title: "Spot environment state: one SPOT file, the loader and the replay header"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-077, WT-084]
ideas: [TQI-015]
---

# WT-080 · Spot environment state: one SPOT file, the loader and the replay header

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-077, WT-084 | TQI-015 |

> **Moved to the game plan as [WP-5017](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5017-spot-environment-state.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-5017 is the live task. Do not work from this file.

## Goal

Hold everything about a spot's fixed environment in one place, so a ranked run always starts from the same state (AQ-10, WX-05, FQ-17).

## Work

- [ ] **One `SPOT` file per spot** in `res://rheo_data/spots/<spot_id>/` (RQ-57), in the `.ovcd` format of WT-077. Its fields:
  - water levels and valve positions;
  - the phase of each jet and vent cycle;
  - the fire state: burning nodes and cells at the start, usually none;
  - the wind: a direction in eight steps and an integer strength;
  - the time of day.
- [ ] **A loader** under `game/sim/world/spots/`. It reads the file through `RheoData` (WT-077, RQ-55) and hands the state to the plugin through `RheoPhysics.set_state()` (WT-084) on the tick the spot run starts.
- [ ] **Free roam:** the same structure is filled from the world state when no spot is active.
- [ ] **Replay header:** write the revision of the replay format (replay_clips spec §1, WP-5001):
  - the spot environment id;
  - the free-roam world-clock start;
  - the Rheo version and the event schema version.
- [ ] **One component:** WT-055 (water state), WT-072 (fire state and wind) and later WT-022 (weather condition) add their fields to this file instead of each defining their own.

## Done when

- [ ] Two runs of one spot start from equal environment arrays (a unit test compares them).
- [ ] The file's hash is part of the content hash, and changing one field makes replay verification fail.
- [ ] The determinism lint and the layer lint are clean.

## Notes

- Builds on the spot runs of WP-3006 and the replay format of WP-5001, which are game-plan tasks.

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): state goes to the plugin.
- 2026-12-03 — Moved to the game plan as WP-5017 by its orchestrator (TQ-24); id retired here.
- 2026-12-03 — Interview 24 R5 (RQ-55, RQ-57): SPOT files live under `res://rheo_data/` and load through `RheoData`.

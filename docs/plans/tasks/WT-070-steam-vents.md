---
id: WT-070
title: "Timed steam vents in the simulation"
status: moved
stage: gas game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-051, WT-069, WT-086]
ideas: [FQI-010, FQI-011, FQI-020, TQI-025]
---

# WT-070 · Timed steam vents in the simulation

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| gas game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-069, WT-086 | FQI-010, FQI-011, FQI-020, TQI-025 |

> **Moved to the game plan as [WP-4025](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4025-steam-vents.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4025 is the live task. Do not work from this file.

## Goal

Let steam vents push and launch on a learnable timeline.

## Work

- [ ] Vents as force volumes with a cycle in ticks, reusing the jet code; strength from an integer table.
- [ ] Events for scoring and for the picture; the field is never read back.
- [ ] Write the game-plan revisions this needs (world spec, interviews 05 and 06).
- [ ] Vents are the plugin's force cones (WT-086), authored as `FCON` data.

## Done when

- [ ] A golden replay with a launch from a vent.
- [ ] The cycle is the same in every run of a spot.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): vents as ForceCones.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): vents are the plugin's force cones.
- 2026-12-03 — Moved to the game plan as WP-4025 by its orchestrator (TQ-24); id retired here.

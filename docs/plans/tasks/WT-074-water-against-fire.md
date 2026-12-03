---
id: WT-074
title: "Water against fire"
status: moved
stage: fire game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-051, WT-054, WT-072, WT-088]
ideas: [FQI-004, FQI-018, TQI-025]
---

# WT-074 · Water against fire

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| fire game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-054, WT-072, WT-088 | FQI-004, FQI-018, TQI-025 |

> **Moved to the game plan as [WP-4027](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4027-water-against-fire.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4027 is the live task. Do not work from this file.

## Goal

Let water put fire out.

## Work

- [ ] Jets, water volumes and spills extinguish burning objects, ground cells and bodies by fixed rules.
- [ ] An extinguish event raises a steam burst in the plugin.
- [ ] Putting fire out is part of the plugin's fire rule (WT-088), from volumes, cones and spills in the same step. This task checks it in the game's scenes; `extinguished` events go to the cosmetic event track (WT-083).

## Done when

- [ ] Golden replays: a hydrant puts out a fire, and a burning body dives into water.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Fire is built last: this task starts after the water tasks and WT-065 to WT-070 are done (FQ-16).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native extinguishing.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): extinguishing comes from the plugin.
- 2026-12-03 — Moved to the game plan as WP-4027 by its orchestrator (TQ-24); id retired here.

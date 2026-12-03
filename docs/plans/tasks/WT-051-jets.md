---
id: WT-051
title: "Jets as force volumes, their timing and the jet-launch special"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-050, WT-086]
ideas: [AQI-105, AQI-106, AQI-128, TQI-025]
---

# WT-051 · Jets as force volumes, their timing and the jet-launch special

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-086 | AQI-105, AQI-106, AQI-128, TQI-025 |

> **Moved to the game plan as [WP-4018](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4018-jets.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4018 is the live task. Do not work from this file.

## Goal

Let pressurised water push and launch.

## Work

- [ ] A jet is a force volume: a cone with a direction, a strength that falls off with distance from an integer table, and an on and off timeline in ticks.
- [ ] Fountain jets run a fixed cycle from the start of the run. A hydrant jet starts on the tick the hydrant breaks and runs to the end of the run.
- [ ] A "hit by jet" event, and `special:jet_launch` (a world §5 revision; the surcharge is set with the WT-033 values).
- [ ] Jet on and off events go to the plugin for the picture.
- [ ] Jets are the plugin's force cones (WT-086), authored as `FCON` data. This task places them and adds the jet-launch special on the plugin's events.

## Done when

- [ ] A golden replay with a launch from a jet.
- [ ] A test shows the fountain cycle is the same in every run of a spot.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native ForceCones.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): jets are the plugin's force cones.
- 2026-12-03 — Moved to the game plan as WP-4018 by its orchestrator (TQ-24); id retired here.

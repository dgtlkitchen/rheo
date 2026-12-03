---
id: WT-054
title: "Baked spills in the simulation: swept away and carried"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-050, WT-040, WT-087]
ideas: [AQI-113, AQI-115, AQI-104, TQI-025]
---

# WT-054 · Baked spills in the simulation: swept away and carried

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-040, WT-087 | AQI-113, AQI-115, AQI-104, TQI-025 |

> **Moved to the game plan as [WP-4019](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4019-baked-spills.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4019 is the live task. Do not work from this file.

## Goal

Let a spill push bodies, from baked data sampled on the tick.

## Work

- [ ] Load baked spill data (the WT-040 format). From its trigger tick, sample depth and velocity at each body: a push, and drag by depth class.
- [ ] `special:swept_away` when a spill carries a body further than a set distance.
- [ ] `special:carried`: the distance a body travels in a channel's current scores.
- [ ] A spill resets on every retry (L-07).
- [ ] Spills are the plugin's spill rules (WT-087). This task places the baked spills and adds the swept-away and carried specials on the plugin's events.

## Done when

- [ ] A golden replay of a body swept away by a spill.
- [ ] Picture and push agree within the margin from WT-034.

## Notes

- Both specials are world §5 revisions.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native SpillSampler.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): spills come from the plugin.
- 2026-12-03 — Moved to the game plan as WP-4019 by its orchestrator (TQ-24); id retired here.
- 2026-12-03 — Interview 24 R5 (RQ-58): "height" now reads depth, as in SPIL.

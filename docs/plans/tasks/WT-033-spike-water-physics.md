---
id: WT-033
title: "Spike: how much jet, skip, current and drag"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: []
ideas: [AQI-125]
---

# WT-033 · Spike: how much jet, skip, current and drag

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | — | AQI-125 |

> **Moved to the game plan as [WP-1031](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/physics/tasks/WP-1031-spike-water-physics.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-1031 is the live task. Do not work from this file.

## Goal

Find the limits of water forces on the ragdoll and the board before any rule is written.

## Work

- [ ] A test scene with prototype forces on the ragdoll, the board with its rider and a few props: a jet cone, a skip bounce by speed and angle, a current, and drag for wading and deep water.
- [ ] Find the ranges where each force looks right and stays fun, and where it breaks.
- [ ] Check that the solver stays stable when drag jumps at the surface at high speed (research 11 reports this problem in another game).
- [ ] Try the board skim across a 20 m basin: the speed it needs and the speed it loses.
- [ ] It can share its scene with the weather physics spike (WT-021).

## Done when

- [ ] A table of starting values and hard limits for each rule, used by WT-050 to WT-053.
- [ ] A list of what broke. The spike code is not merged.

## Notes

- Needs the physics facade from the game plan (WP-1030), not a task of this plan.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Moved to the game plan as WP-1031 by its orchestrator (TQ-24); id retired here.

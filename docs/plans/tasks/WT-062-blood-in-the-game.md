---
id: WT-062
title: "Blood in the game: bleed events, settings and the ratings check"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-045, WT-049]
ideas: [AQI-402, AQI-407, AQI-412]
---

# WT-062 · Blood in the game: bleed events, settings and the ratings check

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-045, WT-049 | AQI-402, AQI-407, AQI-412 |

> **Moved to the game plan as [WP-8107](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/render/tasks/WP-8107-blood-in-the-game.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-8107 is the live task. Do not work from this file.

## Goal

Connect the injury system to the stain module.

## Work

- [ ] The injury system emits a bleed event at a fracture or an open injury: position, amount, body part. Nothing else about blood is simulation state.
- [ ] The adapter feeds the plugin. Stains reset on every retry (L-07). Injured body parts get their stain value.
- [ ] The slow-motion pool starts on the X-ray timeline (render §4.1).
- [ ] Settings: blood is on by default, with off and a second colour.
- [ ] A check against store age ratings before v1 ships.

## Done when

- [ ] A sliding injured ragdoll leaves a smear; a retry clears it.
- [ ] With blood off, a replay of the same run shows none.
- [ ] The ratings check is written down.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Moved to the game plan as WP-8107 by its orchestrator (TQ-24); id retired here.

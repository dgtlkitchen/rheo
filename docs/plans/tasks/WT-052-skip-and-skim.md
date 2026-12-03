---
id: WT-052
title: "Skip and skim"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-050, WT-084]
ideas: [AQI-107, AQI-108, AQI-109, AQI-127, AQI-129, TQI-026]
---

# WT-052 · Skip and skim

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-084 | AQI-107, AQI-108, AQI-109, AQI-127, AQI-129, TQI-026 |

> **Moved to the game plan as [WP-2012](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/skate_input/tasks/WP-2012-skip-and-skim.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-2012 is the live task. Do not work from this file.

## Goal

Let bodies skip across water like a stone, and let the skater ride across shallow water.

## Work

- [ ] The skip rule: at surface contact, a body inside the speed and angle thresholds from WT-033 bounces with a loss. Below them it sinks.
- [ ] It applies to the ragdoll, the loose board and props.
- [ ] The nudge: one steer input in a short window around contact stretches the next skip. It comes through an input action, like all ragdoll steering.
- [ ] Board skim: on the board, the skater crosses wade-class water above a set speed and loses speed per metre.
- [ ] `special:skip_chain` grows with each skip in a row (a world §5 revision).
- [ ] The skip rule is a game-only rule (technical spec §8.3): integer GDScript under `game/sim/`, registered as a custom rule on the plugin's extension API (WT-084). It reads `surface_crossed` events and quantised body states and adds its own impulse. Unit vectors on both sides of each threshold.

## Done when

- [ ] A golden replay with a chain of three skips.
- [ ] Tests on both sides of each threshold.

## Notes

- Revisions: world §5 and the skate input spec (board skim).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native SkipRule.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): skip rule as a game rule on the extension API.
- 2026-12-03 — Moved to the game plan as WP-2012 by its orchestrator (TQ-24); id retired here.

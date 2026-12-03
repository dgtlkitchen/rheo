---
id: WT-073
title: "The burn injury and its score"
status: moved
stage: fire game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-072, WT-088]
ideas: [FQI-017, TQI-026]
---

# WT-073 · The burn injury and its score

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| fire game | ~/Repos/meat-bones-n-boards-game | WT-072, WT-088 | FQI-017, TQI-026 |

> **Moved to the game plan as [WP-3014](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/injury_scoring/tasks/WP-3014-burn-injury.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-3014 is the live task. Do not work from this file.

## Goal

Add burns beside broken bones.

## Work

- [ ] One whole-body burn value from heat and time, with a few grades; bones are unchanged.
- [ ] Score events per grade; show the grade in the tally and on the model.
- [ ] Write the injury and scoring revision (interview 03) and bring the values to the user.
- [ ] Exposure per body comes from the plugin's `burn_exposure` events (WT-088). The burn grades are a game-only rule (technical spec §8.3) in integer GDScript under `game/sim/`.

## Done when

- [ ] A golden replay reaches each grade.
- [ ] Turning the burning-body visuals off does not change the score.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Fire is built last: this task starts after the water tasks and WT-065 to WT-070 are done (FQ-16).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native BurnMeter.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): burn grades as a game rule on the plugin's exposure events.
- 2026-12-03 — Moved to the game plan as WP-3014 by its orchestrator (TQ-24); id retired here.

---
id: WT-072
title: "Fire spread in the simulation"
status: moved
stage: fire game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-050, WT-055, WT-056, WT-065, WT-070, WT-080, WT-088]
ideas: [FQI-010, FQI-013, FQI-015, FQI-016, FQI-022, TQI-017, TQI-025]
---

# WT-072 · Fire spread in the simulation

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| fire game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-055, WT-056, WT-065, WT-070, WT-080, WT-088 | FQI-010, FQI-013, FQI-015, FQI-016, FQI-022, TQI-017, TQI-025 |

> **Moved to the game plan as [WP-4026](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4026-fire-spread.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4026 is the live task. Do not work from this file.

## Goal

Make fire spread the same way on every machine, within fixed limits.

## Work

- [ ] The spread itself is the plugin's fire rule (WT-088). This task tags flammable objects, vehicles and bodies, and authors fuel and dry grass as `FIRE` data.
- [ ] Set the game's caps and burn-out times, a full reset on retry through `set_state()`, and the fire state of a spot.
- [ ] Crash ignition above an impact threshold.
- [ ] Measure the tick cost at the maximum first, then fix the caps.
- [ ] Write the game-plan revisions this needs (world and physics specs, interviews 05 and 06).
- [ ] Network readiness: fire state is simulation state keyed to its owner, never to "the player". Write who owns it in a free-roam lobby and how it reaches other players (online spec, interview 07).
- [ ] A fixed wind per spot (a direction in eight steps and an integer strength) biases the spread and is part of the spot's fire state; no wind outside spots; it does not push bodies (FQ-17).
- [ ] Crash ignition calls the plugin's ignition with the tick and the owner id.
- [ ] The fire state and the wind are fields of the `SPOT` file of WT-080.
- [ ] The lobby rule is decided (TQ-08): an ignition is the owner's world event, peers run the spread on their own copy, and a late joiner fast-forwards the active fires. Write it into online spec §4.

## Done when

- [ ] Golden replays with a spreading fire pass on every platform.
- [ ] No randf, sin, cos or pow under game/sim/.
- [ ] Caps and tick cost are written in this file.
- [ ] A golden replay shows the spread following the spot wind.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Fire is built last: this task starts after the water tasks and WT-065 to WT-070 are done (FQ-16).
- 2026-12-03 — Added the fixed spot wind (interview 22, R1).
- 2026-12-03 — Technical edits after interview 23 (TQ-04, TQ-08): native FireSpread, SPOT file, lobby rule.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): the spread comes from the plugin; the game tags, sets caps and ignites.
- 2026-12-03 — Moved to the game plan as WP-4026 by its orchestrator (TQ-24); id retired here.

---
id: WT-055
title: "Valves, drains and the water state of a spot"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-050, WT-080, WT-087]
ideas: [AQI-119, AQI-121, TQI-017, TQI-025]
---

# WT-055 · Valves, drains and the water state of a spot

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-080, WT-087 | AQI-119, AQI-121, TQI-017, TQI-025 |

> **Moved to the game plan as [WP-4020](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/world/tasks/WP-4020-valves-and-spot-state.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-4020 is the live task. Do not work from this file.

## Goal

Let the level fill and drain water, and fix the water state of every ranked spot.

## Work

- [ ] A valve changes a volume's level over a fixed number of ticks. In free roam, switching it is a replay event.
- [ ] First uses: the fountain basin and a sluice on the flood channel. A drained pool as a skate bowl waits for a pool (AQ-35).
- [ ] Each spot names its water state as authored simulation data: levels, valve positions, the phase of each jet cycle.
- [ ] The water state is a set of fields in the `SPOT` file of WT-080, not a resource of its own. WT-022 adds the weather condition to the same file.
- [ ] Valves are the plugin's valve rule (WT-087). The spot's water state goes in and out through `get_state()` and `set_state()` (WT-084).
- [ ] Write the online spec §4 revision: an opened valve or a broken hydrant is the owner's world event. Peers run it on their own copy, and a late joiner fast-forwards it (TQ-08).

## Done when

- [ ] Two runs of one spot start from the same water state, shown by a test.
- [ ] A valve switched in free roam replays exactly.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04, TQ-08): native Valves, SPOT file, lobby rule.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): valves come from the plugin.
- 2026-12-03 — Moved to the game plan as WP-4020 by its orchestrator (TQ-24); id retired here.

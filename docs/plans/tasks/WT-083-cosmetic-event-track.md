---
id: WT-083
title: "Cosmetic event track in replays and the event bridge"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-036]
ideas: [TQI-016]
---

# WT-083 · Cosmetic event track in replays and the event bridge

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-036 | TQI-016 |

> **Moved to the game plan as [WP-5018](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5018-cosmetic-event-track.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-5018 is the live task. Do not work from this file.

## Goal

Give the field its events while a replay is scrubbed or sought, without re-simulating and without storing field data (TQ-09, AQ-11).

## Work

- [ ] **Write the revision first:** the replay format (replay_clips spec §1, WP-5001) and the transform track (WP-5002) gain a cosmetic event track.
- [ ] **The track:** tick-stamped presentation events (splash, bleed, ignite, extinguish, valve, spill start, hydrant break, tower break) in Rheo's versioned event schema (technical spec §2.3). It is delta-coded and stored next to the transform track.
- [ ] **The recorder** in `game/sim/replay/` takes these events from `SimWorld`'s intake during a run. They are copies of simulation events, never something the presentation made.
- [ ] **The bridge** in `game/presentation/`:
  - in play, it sends simulation events to `RheoRig.submit_events`;
  - in replays, it sends the track's events in their place;
  - on a seek, it hands the last W seconds to `RheoRig.seek` (spec §5.7).
- [ ] An old replay with no track rebuilds from disturbers only (spec §13).

## Done when

- [ ] Scrubbing a replay to a splash shows the splash and its floaters in kind, with no re-simulation.
- [ ] The track of a 60 s run with water is under 2 KB, and the replay's checksums are unchanged by it.
- [ ] A replay recorded without a track still plays.

## Notes

- Clip export re-simulates (WP-5012) and does not need the track.

## Log

- 2026-12-03 — Written after interview 23 (TQ-09).
- 2026-12-03 — Moved to the game plan as WP-5018 by its orchestrator (TQ-24); id retired here.

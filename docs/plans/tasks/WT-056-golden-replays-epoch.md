---
id: WT-056
title: "Golden replays and the leaderboard epoch for water"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-051, WT-052, WT-053, WT-054, WT-055]
ideas: [AQI-122, TQI-022]
---

# WT-056 · Golden replays and the leaderboard epoch for water

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-051, WT-052, WT-053, WT-054, WT-055 | AQI-122, TQI-022 |

> **Moved to the game plan as [WP-5019](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5019-golden-replays-epoch.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-5019 is the live task. Do not work from this file.

## Goal

Lock the water rules down before they reach a leaderboard.

## Work

- [ ] Golden replays for: buoyancy with a current, a jet launch, a skip chain, a big splash, a soft landing, a spill and a valve.
- [ ] They run in CI on every OS with the other golden replays (physics §6).
- [ ] An epoch note for the leaderboards and the store FAQ.
- [ ] A rule for later work: every new water rule adds a golden replay before it merges.
- [ ] Apply the epoch rule (TQI-022): an epoch only if public leaderboards exist when the water rules land. Otherwise re-record the golden replays, and write down which case applied.

## Done when

- [ ] All water golden replays pass on all platforms.
- [ ] The epoch note is written.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): epoch rule.
- 2026-12-03 — Moved to the game plan as WP-5019 by its orchestrator (TQ-24); id retired here.

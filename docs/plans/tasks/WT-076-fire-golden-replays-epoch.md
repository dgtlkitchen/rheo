---
id: WT-076
title: "Golden replays and the leaderboard epoch for fire"
status: moved
stage: fire game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-073, WT-074, WT-075]
ideas: [FQI-020, TQI-022]
---

# WT-076 · Golden replays and the leaderboard epoch for fire

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| fire game | ~/Repos/meat-bones-n-boards-game | WT-073, WT-074, WT-075 | FQI-020, TQI-022 |

> **Moved to the game plan as [WP-5020](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/replay_clips/tasks/WP-5020-fire-golden-replays-epoch.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-5020 is the live task. Do not work from this file.

## Goal

Freeze the fire rules for ranked play.

## Work

- [ ] The full set of fire golden replays, including a spread at the caps.
- [ ] A leaderboard epoch for fire and burns, written into the online and physics specs.
- [ ] Apply the epoch rule (TQI-022).

## Done when

- [ ] The golden set passes on macOS, Windows, Linux and the Deck.
- [ ] The Deck run reads "not run: no machine (TQ-05)" until a Deck exists. The golden replays themselves are headless and run on every CI OS.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Fire is built last: this task starts after the water tasks and WT-065 to WT-070 are done (FQ-16).
- 2026-12-03 — Technical edits after interview 23 (TQ-05, TQ-10): epoch rule, Deck evidence.
- 2026-12-03 — Moved to the game plan as WP-5020 by its orchestrator (TQ-24); id retired here.

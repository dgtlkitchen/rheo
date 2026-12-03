---
id: WT-017
title: "Lightning visuals, thunder and the flash limiter"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-005, WT-010, WT-092]
ideas: [WI-114, WI-115, WI-120]
---

# WT-017 · Lightning visuals, thunder and the flash limiter

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-005, WT-010, WT-092 | WI-114, WI-115, WI-120 |

## Goal

Show lightning safely.

## Work

- [ ] A bolt with a light pulse, and a flash inside the clouds. A flash changes only a global value and the environment energy.
- [ ] Thunder events with a delay from the strike distance.
- [ ] A flash limiter: at most three flashes per second of real time, a size cap, a soft lightning mode. It also holds in slow motion and in fast replay playback.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-205 ([catalogue](../examples.md)).
- [ ] A test drives a storm at 8x playback and counts no more than three flashes in any real second.
- [ ] The strike position and time are inputs: the plugin draws what the caller schedules.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

---
id: WT-019
title: "Audio values, events and a default player"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-010, WT-012, WT-092]
ideas: [WI-306]
---

# WT-019 · Audio values, events and a default player

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-010, WT-012, WT-092 | WI-306 |

## Goal

Give a game's audio system everything it needs to play the weather.

## Work

- [ ] Values: rain strength, wind strength, an inside value, the surface the rain falls on near the anchor.
- [ ] Events: thunder with its delay, rain started and stopped, gust.
- [ ] A simple default player for projects with no audio system of their own; it can be left out.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-207 ([catalogue](../examples.md)).
- [ ] The demo project plays rain, wind and thunder through the default player.
- [ ] With the default player removed, the values and events still arrive (a test).

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

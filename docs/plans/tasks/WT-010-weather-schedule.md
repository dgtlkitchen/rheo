---
id: WT-010
title: "Weather schedule, forecast and surface state"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-002]
ideas: [WI-002, WI-004, WI-006, WI-007, WI-008, WI-009, WI-010, WI-014, WI-015, WI-017, WI-018, WI-019, WI-020, WI-414, WI-602]
---

# WT-010 · Weather schedule, forecast and surface state

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-002 | WI-002, WI-004, WI-006, WI-007, WI-008, WI-009, WI-010, WI-014, WI-015, WI-017, WI-018, WI-019, WI-020, WI-414, WI-602 |

## Goal

Make the weather run by itself: spells, transitions, forecast, wet ground.

## Work

- [ ] Presets gain schedule data (duration range, chance, tags). The generator picks spells of 5 to 15 minutes with transitions of a minute or two, from weighted tables per season with follow rules and limiters; an editor check flags dead ends.
- [ ] Two layers: a weight per preset on top, the small state underneath. A curve per module turns state into strength.
- [ ] The slow surface state (wetness, puddle level, snow cover) is stepped once when the day is built and stored as keyframes.
- [ ] A forecast call, a fixed order of sources, signals with thresholds, rain strength classes, season and temperature inputs with the rain-to-snow shift.
- [ ] Game-defined values per preset, and a second, lighter ambience schedule.
- [ ] Odds that keep bad weather short and rarer than mild weather (WX-06).

## Done when

- [ ] A simulated year of days shows the wanted share of each weather type and no forbidden jump (a test prints the table).
- [ ] The forecast for the next hour equals what then happens, to the tick.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).

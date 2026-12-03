---
id: WT-093
title: "Open water: lakes, sea and shore, rivers along curves, swamps"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-037, WT-041, WT-043, WT-082]
ideas: [TQI-036]
---

# WT-093 · Open water: lakes, sea and shore, rivers along curves, swamps

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-037, WT-041, WT-043, WT-082 | TQI-036 |

## Goal

Give Rheo large water bodies, not only basins, pools and puddles (TQ-23).

## Work

- [ ] **Large water surfaces** beyond the follow window: an analytic or baked wave layer for lakes and seas, with the field's ripples, wakes and foam added on top inside the window, and its passive pattern outside.
- [ ] **Moods:** calm, windy and stormy presets that blend over time, with wind from the weather state.
- [ ] **Shores:** waves that run up and draw back on a sloped shore, with foam at the line, from the ground map (`GRND`) or a shore curve.
- [ ] **Rivers along a curve:** an authored curve gives flow speed and direction to the field and the surface; floaters and foam move downstream; obstacles make eddies behind them.
- [ ] **Swamp:** a still, murky preset with slow drift and floating debris.
- [ ] Seek and replay: the wave layer is a pure function of time and seed, so a seek lands on the same waves.
- [ ] Examples EX-412, EX-413, EX-414 and EX-415 (examples catalogue).

## Done when

- [ ] EX-412 to EX-415 run in the examples project and pass their image tests.
- [ ] EX-413 holds its cost on each tier; the Deck figure reads "not run: no machine (TQ-05)".
- [ ] A seek in EX-413 shows the same sea as playing up to that time.

## Log

- 2026-12-03 — Written after revision R5 of interview 23 (TQ-22 to TQ-25).

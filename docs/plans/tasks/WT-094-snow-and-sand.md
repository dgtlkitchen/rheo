---
id: WT-094
title: "Snow and sand: tracks, dents and kicked-up powder and dust"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-014, WT-036, WT-063]
ideas: [TQI-037]
---

# WT-094 · Snow and sand: tracks, dents and kicked-up powder and dust

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-014, WT-036, WT-063 | TQI-037 |

## Goal

Let bodies and wheels leave tracks in snow and sand that stay, with powder and dust thrown up (TQ-23).

## Work

- [ ] A deformation layer in the follow window: disturbers press tracks, ruts and dents that stay while the area is near and fade back slowly; drawn with displacement or parallax in the snow and sand materials.
- [ ] Tracks survive the window moving away and back, within a set memory (a texture around the view, as WI-222).
- [ ] Powder and dust are thrown up where the field's flow is fast, as particles that read the field and never write it.
- [ ] Snow cover from the weather (WT-014) and the tracks combine; fresh snow fills old tracks over time.
- [ ] Examples EX-701 and EX-702.

## Done when

- [ ] EX-701 and EX-702 run and pass their image tests.
- [ ] A seek rebuilds the tracks from the event track and the disturber history within the seek window (spec §5.7).

## Log

- 2026-12-03 — Written after revision R5 of interview 23 (TQ-22 to TQ-25).

---
id: WT-042
title: "Underwater view, waterline and the stencil plan"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-041, WT-092]
ideas: [AQI-211, AQI-212, AQI-217]
---

# WT-042 · Underwater view, waterline and the stencil plan

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-041, WT-092 | AQI-211, AQI-212, AQI-217 |

## Goal

Let the camera cross the surface cleanly.

## Work

- [ ] A compositor effect after the transparent pass: the waterline from the list of analytic water planes and the depth buffer; below it a tint, fog, a soft distortion and bubbles.
- [ ] A cheaper variant for the Deck if the compositor effect costs too much there.
- [ ] A written stencil plan: the X-ray keeps `ref = 1` (render §4.2); water uses other bits, and only to hide water inside closed things such as a hull.
- [ ] Under the X-ray grade, water loses colour with the world and keeps its foam and highlight.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-410 ([catalogue](../examples.md)).
- [ ] A camera that crosses the surface of the harbour and pool presets shows one clean line.
- [ ] The X-ray test scene looks the same with and without water in view.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

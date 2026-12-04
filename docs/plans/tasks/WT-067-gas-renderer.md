---
id: WT-067
title: "Smoke and steam renderer"
status: todo
stage: gas
where: ~/Repos/godot-rheo
depends_on: [WT-066, WT-092]
ideas: [FQI-002]
---

# WT-067 · Smoke and steam renderer

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| gas | ~/Repos/godot-rheo | WT-066, WT-092 | FQI-002 |

## Goal

Draw gas on every preset, the Deck included.

## Work

- [ ] A spatial shader on a camera-facing card that ray-marches the 2D density as a thickness field, with self-shadow from one light.
- [ ] Flow detail mapping, soft fade against scene depth, and an unlit tier.
- [ ] Check sorting against water, glass and the X-ray stencil.
- [ ] A cost read-out for the close-camera case, where overdraw is worst.
- [ ] There is no half-resolution transparent pass, so cost is held by a card size cap, a step cap per tier, a near fade and an overlap limit (technical spec §7). They are measured against the gas share of TQ-02 (0.9 ms).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-304 ([catalogue](../examples.md)).
- [ ] Steam shows on the Deck preset with volumetric fog off.
- [ ] The X-ray moment looks right with a plume in front of the body.
- [ ] Cost per container and per screen coverage is written in this file.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Technical edits after interview 23 (TQ-02): overdraw controls.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-04 — Interview 22 revision R2 (FQ-18): on Low the card is the first thing that gives way: a cap of 8 march steps, unlit when it fills the screen. WT-031 measured a screen-filling card at 0.55 ms (8 steps, unlit) to 2.02 ms (32 steps, lit) on the M1 (MoltenVK).

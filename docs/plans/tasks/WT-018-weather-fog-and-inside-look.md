---
id: WT-018
title: "Weather fog, local fog volumes and the inside look"
status: todo
stage: stage 2
where: godot-rheo
depends_on: [WT-006, WT-012, WT-092]
ideas: [WI-109, WI-110, WI-118]
---

# WT-018 · Weather fog, local fog volumes and the inside look

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | godot-rheo | WT-006, WT-012, WT-092 | WI-109, WI-110, WI-118 |

## Goal

Fog as weather, and a look that changes indoors.

## Work

- [ ] A cheap screen-space moving fog for heavy rain and mist on the presets with no volumetric fog.
- [ ] Local fog volumes: sprites below High, real fog volumes on High and up.
- [ ] An inside value from the cover data that lowers fog and sky light in arcades and car parks.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-301 ([catalogue](../examples.md)).
- [ ] Fog, mist and the inside look are shown in the demo scene on Deck and Ultra.
- [ ] Walking into the arcade changes the look smoothly, with no pop.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra (RQ-39, RQ-40): real fog volumes stay on High and up (High, Very High, Ultra).
- 2026-12-04 — Interview 23 revision R11 (TQ-33): WT-004 builds the base height and distance fog and the stepped sky light from research 15; this task builds on them.
- 2026-12-04 — WT-004 now draws the fog in its own pass, `RheoSkyEffect` (`sky/effect.rs`, kernel `shaders/compute/sky_fog.glsl`, WI-131, WI-132): two height layers integrated along the view ray, a sun lobe and light shafts, after the opaque pass. While it runs, `RheoSky` turns the `Environment`'s own fog off, so fog changes go through `RheoSky` and the pass's `FogPass` values (`sky/fog.rs`), not through `Environment` fog properties. Godot's fog is driven only without a rendering device. Transparent surfaces get no fog from the pass.

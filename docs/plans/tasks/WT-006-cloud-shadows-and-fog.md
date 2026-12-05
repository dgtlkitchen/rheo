---
id: WT-006
title: "Cloud shadows and base fog"
status: todo
stage: stage 1
where: godot-rheo
depends_on: [WT-005, WT-092]
ideas: [WI-107, WI-109]
---

# WT-006 · Cloud shadows and base fog

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | godot-rheo | WT-005, WT-092 | WI-107, WI-109 |

## Goal

Tie the ground to the sky: cloud shadows and fog from the same state.

## Work

- [ ] Cloud shadows projected on the city from the cloud map, at the sun's angle.
- [ ] Height and distance fog on every preset, with colour and density from the state and a sun side and a far side. Volumetric fog on High and up.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-104 ([catalogue](../examples.md)).
- [ ] Shadow patches on the ground match the clouds above in a top-down check.
- [ ] Fog looks the same in kind on Deck and Ultra in side-by-side screenshots.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra (RQ-39, RQ-40): volumetric fog stays on High and up (High, Very High, Ultra).
- 2026-12-04 — Interview 23 revision R11 (TQ-33): WT-004 builds the base height and distance fog and the stepped sky light from research 15; this task builds on them.
- 2026-12-04 — WT-004 now draws the fog in its own pass, `RheoSkyEffect` (`sky/effect.rs`, kernel `shaders/compute/sky_fog.glsl`, WI-131, WI-132): two height layers integrated along the view ray, a sun lobe and light shafts, after the opaque pass. While it runs, `RheoSky` turns the `Environment`'s own fog off, so fog changes go through `RheoSky` and the pass's `FogPass` values (`sky/fog.rs`), not through `Environment` fog properties. Godot's fog is driven only without a rendering device. Transparent surfaces get no fog from the pass.

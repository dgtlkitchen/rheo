---
id: WT-066
title: "Gas containers in the field core"
status: todo
stage: gas
where: ~/Repos/godot-rheo
depends_on: [WT-035, WT-036, WT-078, WT-092]
ideas: [FQI-001, TQI-007, TQI-031, TQI-032]
---

# WT-066 · Gas containers in the field core

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| gas | ~/Repos/godot-rheo | WT-035, WT-036, WT-078, WT-092 | FQI-001, TQI-007, TQI-031, TQI-032 |

## Goal

Let the shared field carry gas.

## Work

- [ ] An upright container that turns toward the view, with density, temperature and velocity and a buoyancy force, in an atlas.
- [ ] The shared disturber list and event intake feed it; bodies in front of and behind the plane count within a depth band.
- [ ] The container rules of WT-035 apply: activation, pause when unseen, lower rate when far, simulation time, warm-up after a seek.
- [ ] Gas quality tiers from the WT-031 numbers.
- [ ] Gas layers use the formats of technical spec §5.3, and containers are atlas tiles with an indirect dispatch (spec §5.6).
- [ ] Gas uses the same pressure method per tier as the water velocity layer (TQ-16), and obstacles as walls or masks by the same rule (TQ-17, spec §5.3.1).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-304 ([catalogue](../examples.md)).
- [ ] A body crossing a plume cuts and swirls it, in slow motion too.
- [ ] No visible jump when the view circles a container.

## Log

- 2026-12-03 — Written from the accepted ideas after interview 22 (sign-off 5.1).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): formats and atlas.
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

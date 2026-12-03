---
id: WT-039
title: "Flood patches: shallow water, emitters, drains and spray"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-037, WT-038, WT-078, WT-092]
ideas: [AQI-013, AQI-308, AQI-304, TQI-007]
---

# WT-039 · Flood patches: shallow water, emitters, drains and spray

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-037, WT-038, WT-078, WT-092 | AQI-013, AQI-308, AQI-304, TQI-007 |

## Goal

Build the third solver layer: water that floods over the ground inside a bounded patch.

## Work

- [ ] A bounded shallow-water grid (pipe model) over the baked ground height, with a real wet and dry front and clamps for steep slopes.
- [ ] Emitter and drain nodes: a hydrant or a burst tank feeds the patch, a grate empties it.
- [ ] Spray is thrown where the patch is steep, runs off an edge or meets a disturber.
- [ ] A patch runs live for looks and offline for bakes (WT-040).
- [ ] A cost cap per patch and a limit on active patches per tier.
- [ ] Depth in `R32_SFLOAT` and four outflows in `R32G32B32A32_SFLOAT`. Substeps follow the rule of technical spec §5.3, at most 4 per step. Clamps: depth ≥ 0, a wet-and-dry threshold of 1 mm, outflow scaling. A NaN check runs on the debug tier.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-406, EX-407 ([catalogue](../examples.md)).
- [ ] In the demo, a tank emptied at the top of a sloped street runs down, around obstacles and into a drain, with spray at the kerbs.
- [ ] The cost per tier is measured.
- [ ] The water volume in a closed patch changes by less than 1% over 60 s (a kernel test).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): flood formats, substeps, clamps.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

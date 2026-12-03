---
id: WT-037
title: "Solver layers: ripples, velocity, foam and flow detail"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-035, WT-036, WT-078, WT-092]
ideas: [AQI-013, AQI-016, AQI-216, TQI-007, TQI-031, TQI-032, TQI-033]
---

# WT-037 · Solver layers: ripples, velocity, foam and flow detail

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-035, WT-036, WT-078, WT-092 | AQI-013, AQI-016, AQI-216, TQI-007, TQI-031, TQI-032, TQI-033 |

## Goal

Build the two layers that run everywhere: ripples and a velocity field that carries foam and dye.

## Work

- [ ] Layer 1: wave-equation ripples in the window and in every container.
- [ ] Layer 2: a velocity field with advection and a pressure step, carrying a foam channel and a dye channel.
- [ ] Foam is made where the flow is fast or a body hits, and fades at a set rate.
- [ ] Flow detail mapping in the reader include: the velocity moves a fine normal, foam or caustic texture, so the grid can stay small.
- [ ] Obstacles: `GRND` obstacle bits are wall cells in the pressure step, with no flow through and free slip along (TQ-17, spec §5.3.1). Moving bodies stay disturbers. On a tier with the filter step, walls are damping masks.
- [ ] Use the kernels of WT-078: red-black over-relaxed pressure with a warm start and the iterations per tier of technical spec §5.3, or the filter step on a tier where WT-031 adopted it (TQ-16); MacCormack only on High and Ultra; pressure and divergence in `R32_SFLOAT`, on a half-resolution grid where WT-031 adopted it (TQ-18).
- [ ] Downhill flow from the `GRND` slope, weighted by local density, on the tiers where WT-031 adopted it (TQ-18).
- [ ] External forces are weighted by the local dye or foam density, so they move fluid that is there and do not stir empty cells.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-401 ([catalogue](../examples.md)).
- [ ] A disturber dragged through a container leaves rings, a wake and foam that drifts with the flow.
- [ ] Both layers hold the cost measured in WT-031 for each tier.
- [ ] The divergence left after the pressure step stays below a stated bound on every tier (a kernel test): after one step for the relaxation, after k still steps for the filter step (spec §5.3.1).
- [ ] A wake dragged along a wall slides along it and does not pass through it on a relaxation tier.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): solver choices.
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.

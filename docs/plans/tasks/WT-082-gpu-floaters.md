---
id: WT-082
title: "GPU floaters: things that float and drift with the field"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-078, WT-035, WT-038, WT-092]
ideas: [TQI-011, TQI-033]
---

# WT-082 · GPU floaters: things that float and drift with the field

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-078, WT-035, WT-038, WT-092 | TQI-011, TQI-033 |

## Goal

Let balls, bottles, litter, leaves and debris bits float, bob and drift with the live water, with no readback (TQ-01, technical spec §5.10).

## Work

- [ ] **A floater buffer:** position, velocity, orientation, angular velocity, radius, density and a kind id per floater, in a storage buffer on the main device.
- [ ] **One compute pass per field step,** using the kernel library of WT-078:
  - gravity;
  - buoyancy from the water height under the floater (window, containers, flood patches, analytic water planes);
  - drag toward the field's velocity;
  - a spin from the curl of the flow;
  - collision with the ground map (WT-038);
  - a soft push apart between close floaters, on a grid.
- [ ] **Drawing:** the same pass writes transforms into a MultiMesh buffer (`multimesh_get_buffer_rd_rid`), so nothing returns to the CPU. One MultiMesh per floater kind.
- [ ] **Spawning:** from events (a crash scatters litter, a spill carries bottles) and from authored spawn areas. Seeds come from the event id and tick, so the same events give the same floaters in kind.
- [ ] Floaters may stir the field as weak disturbers gathered on the GPU.
- [ ] Interpolation between steps for slow motion (spec §5.7). A seek respawns floaters from the event track (TQ-09).
- [ ] Caps per tier from spec §5.4: 256 on Low (the Deck) to 2048 on Very High and Ultra.
- [ ] The cheap mode on the Deck if WT-031 adopted it (TQ-18): height straight from the field's water height, no vertical inertia, drift and spin kept.
- [ ] Floaters leaving the window fade out by chance in a soft band at its edge, and fall back to an analytic water plane where one exists (spec §5.10).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-409 ([catalogue](../examples.md)).
- [ ] In the demo, a hundred balls dropped into a basin bob and then drift along a wake that a disturber draws through them.
- [ ] Floaters carried by a flood patch pile up at a kerb from the ground map.
- [ ] The pass and the draw fit the 0.6 ms share of TQ-02 on the Mac at the High cap. Deck figures read "not run: no machine (TQ-05)".
- [ ] A search finds no readback of the floater buffer outside tools and tests.

## Notes

- Floaters never touch a physics body, a score or a replay (AQ-06).

## Log

- 2026-12-03 — Written after interview 23 (TQ-01).
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra (RQ-39, RQ-40): the floater caps follow the §5.4 table.

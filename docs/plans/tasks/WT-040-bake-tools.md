---
id: WT-040
title: "Bake tools: spill bake, simulation data, sequence player, loop baker"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-039, WT-034, WT-077, WT-092]
ideas: [AQI-309, AQI-511, AQI-310, AQI-311, TQI-021, TQI-023]
---

# WT-040 · Bake tools: spill bake, simulation data, sequence player, loop baker

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-039, WT-034, WT-077, WT-092 | AQI-309, AQI-511, AQI-310, AQI-311, TQI-021, TQI-023 |

## Goal

Turn a flood patch into data: a picture to play back and integer data for the simulation.

## Work

- [ ] The bake tools live in `rheo_editor` (RQ-24): the studio (`studio/sim_view.rs`, `controls.rs`, `takes.rs`, `bake_view.rs`) for live sim, takes and a bake preview; the bake job queue (`bake.rs`, `bake/spill.rs`, `bake/loops.rs`, `bake/provenance.rs`), spread over frames; the bottom panel lists bakes and staleness; a "Bake" and "Open in Studio" button on `RheoSpillSource` in the inspector.
- [ ] The bake: run a flood patch in the editor and save keyframed depth and velocity in `SPIL` (RQ-58); foam goes only into the picture textures of the same run.
- [ ] The simulation data file in the WT-034 format: integers, a version, a hash, and a header that names the patch and its trigger.
- [ ] The baked-sequence player: frame blending warped by velocity, and a time input from outside, so slow motion and scrubbing stay smooth.
- [ ] The loop baker: record the live field to a density atlas and a velocity atlas and generate the material, for water that repeats in dozens.
- [ ] Bakes run on a local device (technical spec §5.1) and write `SPIL` files through WT-077, with provenance.
- [ ] The loop baker follows the recipe of TQI-021: a periodic domain, repeating sources, a warm-up, one recorded period, and a loop closure blended along the flow.
- [ ] An option to scale baked velocity by density, so velocity-warped playback is not spoiled next to a strong source (research 13 §7). Off for flow maps.
- [ ] Bakes in this repository go through Git LFS (RQ-09). Whether the game needs new LFS patterns for them is decided with WP-0040.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-408, EX-1004 ([catalogue](../examples.md)).
- [ ] A baked spill plays at 0.25× and scrubs backwards with no visible stepping.
- [ ] The picture and the data file come from one bake run and carry the same hash.
- [ ] A staleness check flags a spill whose scene changed after the bake.

## Notes

- A bake runs on a GPU and is not the same on every machine. That is fine: it is made once and shipped as data, so every player has the same file.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): local-device bakes, loop recipe, provenance.
- 2026-12-03 — Design notes from the source study (research 13), after revision R3 of interview 23.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Edits after interview 24 (RQ-09, RQ-24).
- 2026-12-03 — Interview 24 R5 (RQ-58): the data file holds depth and velocity; foam is picture-only.

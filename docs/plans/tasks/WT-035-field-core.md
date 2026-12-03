---
id: WT-035
title: "Field core: textures, follow window, containers, time and tiers"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-031, WT-078]
ideas: [AQI-001, AQI-002, AQI-003, AQI-004, AQI-005, AQI-010, AQI-011, AQI-017, AQI-019, TQI-008, TQI-010]
---

# WT-035 · Field core: textures, follow window, containers, time and tiers

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-001, WT-031, WT-078 | AQI-001, AQI-002, AQI-003, AQI-004, AQI-005, AQI-010, AQI-011, AQI-017, AQI-019, TQI-008, TQI-010 |

## Goal

Build the shared field that every water and wet reader samples.

## Work

- [ ] The field module of the plugin: textures for height, velocity, wetness, and foam or dye, published as `rheo_*` global shader values together with the window's origin and size. The names join the frozen list of WT-001.
- [ ] The follow window: one anchor per view (gameplay camera, replay camera, clip camera), whole-cell steps, content shifted with the window.
- [ ] Fixed containers for a basin, a pool or a hydrant patch: an activation distance, a pause when unseen, a lower step rate when far, a start from a saved snapshot. All containers share one atlas texture.
- [ ] The time contract: the field steps on the host's simulation time with a fixed internal step and a step cap. Slow motion, hit-stop and pause scale it. A seek resets the field and replays the last seconds of recorded events.
- [ ] A shader include for readers: sample the field with an edge fade and fall back to the material's passive pattern outside the window.
- [ ] Quality tiers from the WT-031 numbers: grid size, step rate, staggered updates.
- [ ] Field time as in technical spec §5.7: `step_ticks = 120 / rate`, at most 4 steps per frame, interpolation between published states, and a rebuild over W seconds on a seek (2 s, 1 s on the Deck) at most 30 steps per frame.
- [ ] Publish per view slot (spec §5.9, WT-078).
- [ ] Start the tiers from the table of spec §5.4.

## Done when

- [ ] The window follows a camera at skate speed with no visible pop at its edge.
- [ ] A seek test lands on a field with the same sources in the same places.
- [ ] Tiers switch at run time, and no shader in the module uses `TIME`.
- [ ] At 0.25× the field shows no stepping. At 4× playback, dropped steps are logged and the field stays stable.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): time contract, view slots, tier table.

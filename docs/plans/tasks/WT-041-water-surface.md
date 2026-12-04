---
id: WT-041
title: "Water surface shader and body presets"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-032, WT-037, WT-092]
ideas: [AQI-201, AQI-202, AQI-203, AQI-204, AQI-205, AQI-206, AQI-209, AQI-210, AQI-213, AQI-214]
---

# WT-041 · Water surface shader and body presets

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-032, WT-037, WT-092 | AQI-201, AQI-202, AQI-203, AQI-204, AQI-205, AQI-206, AQI-209, AQI-210, AQI-213, AQI-214 |

## Goal

Draw every body of water with one shader, stylized with real depth.

## Work

- [ ] The shader agreed in WT-032, built for the transparent pass: refraction through the screen texture, reflections from probes and the sky, sorting per object.
- [ ] Presets: harbour (waves as a pure function of the time value, small near quays), channel (a flow map, with the flow around piers baked once), fountain basin and pool (containers whose walls reflect ripples), and liquid in a prop (a wobble for barriers and tanks).
- [ ] Caustics from a container's own normals on its floor; a cheap moving texture under the harbour and the channel.
- [ ] Edges: foam by depth where water meets a wall, and a dark wet band above the waterline.
- [ ] All motion comes from the plugin's time input, never from `TIME` (render §2).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-402 ([catalogue](../examples.md)).
- [ ] Each preset has an example in the examples project.
- [ ] A seek to any time shows the same harbour waves.
- [ ] The cost per preset and tier is written down.

## Notes

- A planar reflection for one hero surface is parked (AQ-26).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-04 — Interview 22 revision R2 (FQ-18): the Low tier needs a variant without refraction through the screen texture, as the second thing that gives way. WT-031 measured refraction at about 1.1 ms of 1.8 to 2.5 ms at 1280×800 on the M1 (MoltenVK).

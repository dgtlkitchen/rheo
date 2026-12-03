---
id: WT-038
title: "Ground map: baked height and obstacles per chunk"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-077]
ideas: [AQI-014, TQI-023]
---

# WT-038 · Ground map: baked height and obstacles per chunk

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-001, WT-077 | AQI-014, TQI-023 |

## Goal

Give the field the shape of the ground without any capture at run time.

## Work

- [ ] An editor tool that renders a top-down height map and an obstacle mask per district chunk and saves them as data.
- [ ] One baker and one file layout for this map and the cover map (WT-012). Whichever task runs first builds the baker; the other adds its reader.
- [ ] The window and the containers sample the map for collision and for the downhill direction.
- [ ] A check that flags a chunk whose map is older than its scene.
- [ ] Store the map as `GRND` in the `.ovcd` format of WT-077, with provenance; a texture is built from it at load.

## Done when

- [ ] A demo chunk is baked, water stops at a kerb and runs downhill.
- [ ] No top-down camera exists at run time.

## Notes

- Moving things (a bus, a fallen wall) are not in the map. They reach the field as disturbers (AQ-16).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): GRND format and provenance.

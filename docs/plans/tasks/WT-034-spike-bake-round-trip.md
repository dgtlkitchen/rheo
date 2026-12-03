---
id: WT-034
title: "Spike: bake round trip from the field to the simulation"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-031]
ideas: [AQI-517, AQI-309, AQI-113, AQI-511]
---

# WT-034 · Spike: bake round trip from the field to the simulation

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-031 | AQI-517, AQI-309, AQI-113, AQI-511 |

## Goal

Show that a baked spill pushes a body where the picture shows water.

## Work

- [ ] In the WT-031 demo, run a small flood patch (a tank emptying down a slope) and save keyframed water depth and velocity (`SPIL`, spec §4.2, RQ-58).
- [ ] Write them as an integer data file with a version and a hash.
- [ ] Load the file in a headless test of the plugin and sample it on a fixed tick, with integer maths only, pushing a body on `GodotPhysics3D` through the demo adapter. The game repeats the check in its own simulation with its own task (TQ-24).
- [ ] Compare, tick by tick, where the simulation says water is with where the picture shows it.
- [ ] Decide the grid size, the keyframe rate and the file size for a spill of 20 to 40 seconds.
- [ ] Write the spill file with the `.ovcd` writer of WT-077 if it exists, or in its draft layout. The sampler is a throwaway prototype (GDScript or Rust) of the plugin's spill rule (WT-087): fixed-point bilinear in space and linear between keyframes (technical spec §8.1).
- [ ] Target: 4 MB or less per spill (spec §4.2).

## Done when

- [ ] Picture and push agree within a stated margin (cells and ticks), and the margin is written down.
- [ ] A draft of the data format and the size of one spill.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native sampler prototype, file size target.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): the sampler prototypes the plugin's rule.
- 2026-12-03 — Revision R5 of interview 23 (TQ-24): plugin-only; the game's half moved to the game's plan.
- 2026-12-03 — Edits after interview 24 (RQ-03).
- 2026-12-03 — Interview 24 R5 (RQ-58): SPIL holds depth and velocity; "height" now reads depth.

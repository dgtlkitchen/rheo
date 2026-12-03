---
id: WT-092
title: "The examples project: numbering, docs pages and test hooks"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-079]
ideas: [TQI-035, AQI-506, AQI-512]
---

# WT-092 · The examples project: numbering, docs pages and test hooks

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001, WT-079 | TQI-035, AQI-506, AQI-512 |

## Goal

Give Rheo one place where every effect can be seen, copied and tested ([examples](../examples.md), TQ-22, TQ-25).

## Work

- [ ] The `examples/` folder of the one root project (RQ-01), using the plugin from `addons/rheo/`, with `examples/main.tscn` listing every example by family and id. Scenes are `examples/<family>/ex_nnn_<slug>.tscn` (for example `examples/100_sky/ex_101_day_in_one_minute.tscn`), RQ-11.
- [ ] A scene template, `examples/_template/ex_template.tscn`: a fixed camera path, a fixed start time and seed, a title card with the id, and placeholder art only (primitives, CSG, the generated checker, RQ-09). `cargo xtask new-example` scaffolds a scene and its docs page (RQ-27).
- [ ] The demo adapter for Godot's own physics bodies (AQI-512), so examples run on `GodotPhysics3D` and `Jolt Physics` with no game.
- [ ] A docs page template, `docs/examples/_template.md`; each page is `docs/examples/EX-nnn.md`: what it shows, which nodes and settings, how to copy it (RQ-11).
- [ ] Test hooks: the bench of WT-079 runs any example as an image test, and an example marked **cost** as a cost scene with its budget per tier.
- [ ] A check that every id in the catalogue has a scene and a docs page once its building task is done, and that no id is reused.
- [ ] A first example to prove the chain: EX-101 as a stub, until WT-004 builds it.

## Done when

- [ ] The start scene lists the catalogue, and opening any example runs it with no errors.
- [ ] One command runs every built example as an image test on the Mac, and on Linux CI through software Vulkan (TQ-21).
- [ ] An example copied into an empty project with the plugin runs there unchanged.

## Log

- 2026-12-03 — Written after revision R5 of interview 23 (TQ-22 to TQ-25).
- 2026-12-03 — Edits after interview 24 (RQ-01, RQ-09, RQ-11, RQ-27).
- 2026-12-03 — The user made EX-101 (`examples/100_sky/ex_101_day_in_one_minute.tscn`) the project's `run/main_scene` "for now" (WT-079 session: "We need to make the 101 example scene the default scene for this project for now."). This task switches it back to `examples/main.tscn` when the catalogue lists the examples.

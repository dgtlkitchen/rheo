---
id: WT-047
title: "Debug views, budget view, benchmark and format test"
status: todo
stage: water
where: godot-rheo
depends_on: [WT-037, WT-079, WT-092]
ideas: [AQI-507, AQI-025, AQI-508, AQI-509, TQI-013, TQI-018]
---

# WT-047 · Debug views, budget view, benchmark and format test

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | godot-rheo | WT-037, WT-079, WT-092 | AQI-507, AQI-025, AQI-508, AQI-509, TQI-013, TQI-018 |

## Goal

Make the field's state and cost visible, and catch a broken GPU path early.

## Work

- [ ] Wire boxes for the window, the containers and their activation ranges; a viewer for each field texture.
- [ ] A readback of the field for tools and tests only, marked as late and never exact.
- [ ] A warning when a budget overflows: disturbers, containers, active patches, particles.
- [ ] A budget view that shows field cost and material cost apart per tier; it joins the cost read-out of WT-007.
- [ ] A benchmark scene with many containers and patches.
- [ ] A format test scene that runs every kernel and checks every texture format at start-up, on Metal first, then Vulkan and D3D12.
- [ ] The benchmark and the format test run through the bench of WT-079 and follow its evidence protocol.
- [ ] The budget view shows timestamps per module (`RheoGpu.get_timestamps`, TQ-31) against the shares of TQ-02, memory against 128 MB, and CPU against 0.5 ms (0.2 ms on the M1).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-1002, EX-1003 ([catalogue](../examples.md)).
- [ ] The benchmark gives one number per tier on the Deck profile.
- [ ] The format test passes on all three back ends, or names what failed.
- [ ] Back ends with no machine read "not run: no machine (TQ-05)".

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-02, TQ-05): bench, budget view targets.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-04 — Interview 23 revision R10 (TQ-31, WT-078): timestamps are one pair per module, read through `RheoGpu.get_timestamps`; per-pass pairs are a debug mode. CPU time per module is `RheoGpu.get_cpu_times`, memory `get_memory_usage`.

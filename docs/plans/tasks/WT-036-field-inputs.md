---
id: WT-036
title: "Field inputs: disturbers, sources and the event intake"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-035, WT-092]
ideas: [AQI-006, AQI-007, AQI-008, AQI-009, AQI-512, TQI-009, TQI-016]
---

# WT-036 · Field inputs: disturbers, sources and the event intake

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-035, WT-092 | AQI-006, AQI-007, AQI-008, AQI-009, AQI-512, TQI-009, TQI-016 |

## Goal

Give the field one neutral way in for bodies and one for events.

## Work

- [ ] The disturber list: plain arrays of shape, position, radius, velocity and flags, handed over each tick. No physics type appears in the interface.
- [ ] Line splats: each disturber is drawn as a segment from its last to its current position.
- [ ] Per source: stir only or add matter, and a speed gate below which it is ignored.
- [ ] The event intake: sources with a tick stamp (splash, jet on and off, spill start, bleed), kept in a list that a replay can feed in again.
- [ ] The firewall: nothing in the plugin reads the field back for gameplay. This rule stands in the module's first paragraph.
- [ ] A demo adapter for Godot's own physics bodies, in the demo project only.
- [ ] Disturber and event batches in the structure-of-arrays layout of technical spec §2.3, with a schema version.
- [ ] Inputs are gathered per cell, with no float atomics. Above 64 segments a binning pass uses `uint` atomics (spec §5.8).
- [ ] The event ring buffer covers the seek window W and can be filled from the replay's cosmetic event track (TQ-09, WT-083).
- [ ] Measure the main-thread cost of packing against the 0.2 ms proxy on the M1 (spec §5.11).

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-603 ([catalogue](../examples.md)).
- [ ] A fast disturber leaves a continuous wake.
- [ ] The same event list fed in twice gives the same sources in the same places.
- [ ] A search finds no physics class in the core.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-09, TQ-10): batch layout, gather, ring buffer.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Revision R8 of interview 23 (TQ-29): this task alone builds the demo adapter (AQI-512); WT-092 no longer does. It goes in `examples/shared/`.

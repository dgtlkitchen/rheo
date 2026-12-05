---
id: WT-022
title: "Simulation adapter, spot conditions and replay data"
status: todo
stage: game
where: host game
depends_on: [WT-010, WT-012]
ideas: [WI-412, WI-413, WI-016, WI-421, WI-205, WI-612]
---

# WT-022 · Simulation adapter, spot conditions and replay data

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| game | host game | WT-010, WT-012 | WI-412, WI-413, WI-016, WI-421, WI-205, WI-612 |

## Goal

Feed the weather into the simulation, deterministically.

## Work

- [ ] The host's weather adapter: the only code that reads the core. It hands quantised values to the simulation each tick.
- [ ] A spot condition resource per spot (weather values, wind, wetness, time of day), as simulation data in the content hash.
- [ ] The replay header names the condition id, or seed, day index and start tick for free skating. Daily-challenge modifiers may replace the condition.
- [ ] Cover data is loaded as simulation data. No weather sync in multiplayer.
- [ ] A physics epoch bump when weather physics goes live.
- [ ] The spot condition is a set of fields in the `SPOT` file of WT-080, not a resource of its own.

## Done when

- [ ] Golden replays with weather re-simulate to the same checksums on every platform.
- [ ] A spot run started in a storm uses the spot's condition, not the storm.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): one spot state.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): wording.
- 2026-12-05 — Retired ids dropped from `depends_on`, and references to the host game's plan made neutral (RQ-85).

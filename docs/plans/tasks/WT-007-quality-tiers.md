---
id: WT-007
title: "Quality tiers and a cost read-out"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-005, WT-006]
ideas: [WI-603, TQI-012, TQI-013]
---

# WT-007 · Quality tiers and a cost read-out

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-005, WT-006 | WI-603, TQI-012, TQI-013 |

## Goal

Give every module tiers that map to the game's presets, with measured costs.

## Work

- [ ] Tier resources per module (Low, Medium, High, Very High, Ultra) and one call that applies a preset.
- [ ] A cost table per module and tier, measured on the Deck profile and on a desktop GPU.
- [ ] The cost table's columns are the shares of TQ-02 and the memory and CPU targets of technical spec §5.11. Rows over a target are marked.
- [ ] Only the Mac exists (TQ-05): its rows hold Mac figures, and the Deck-profile and desktop rows read "not run: no machine".

## Done when

- [ ] Switching the preset at run time changes every module with no restart.
- [ ] The cost table is in the repository and matches a fresh measurement.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-02, TQ-05): budget columns.
- 2026-12-03 — Tiers are low, medium, high, very_high and ultra; Low carries the Deck budgets (RQ-39). A new rig starts at `rheo/quality/default_tier` (RQ-36).

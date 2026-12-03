---
id: WT-049
title: "Bring the water modules into the game"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-009, WT-041, WT-043, WT-047]
ideas: [AQI-501, AQI-502, AQI-512, AQI-019]
---

# WT-049 · Bring the water modules into the game

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-009, WT-041, WT-043, WT-047 | AQI-501, AQI-502, AQI-512, AQI-019 |

> **Moved to the game plan as [WP-0041](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0041-water-into-the-game.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-0041 is the live task. Do not work from this file.

## Goal

Install the water modules with the plugin and connect them to the game.

## Work

- [ ] Vendor the water modules with the plugin, the way WT-009 does: an exact copy at a pinned commit and a row in `game/addons/README.md`.
- [ ] The game's adapter, in presentation: wheels, board, ragdoll bones, props and vehicles become disturbers, per body and per `player_id`, never "the player".
- [ ] Simulation events become field events. Nothing goes the other way.
- [ ] The gameplay camera, the replay camera and the clip renderer each name their anchor; a replay seek runs the warm-up.
- [ ] Tiers follow the game's presets: on the Deck a small grid at half rate, fewer readers, no mist.
- [ ] Debug views go through the debug-draw wrapper. The layer lint gets its rule together with WT-009's.
- [ ] The skill and an AGENTS.md entry for water work.
- [ ] The adapter packs disturbers once per tick in the layout of technical spec §2.3, and stays inside the CPU target of spec §5.11.
- [ ] The clip-export viewport uses view slot 1 (spec §5.9).

## Done when

- [ ] In the game, the harbour reacts to a ragdoll, and a replay of that run shows the same splashes in the same places.
- [ ] The Deck profile holds its frame budget with water in view.
- [ ] Lints are clean.

## Notes

- Hot files (`game/project.godot`, `AGENTS.md`) are touched by one agent at a time.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): packing budget, view slots.
- 2026-12-03 — Moved to the game plan as WP-0041 by its orchestrator (TQ-24); id retired here.

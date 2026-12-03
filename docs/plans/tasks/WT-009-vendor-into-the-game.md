---
id: WT-009
title: "Bring stage 1 into the game"
status: moved
stage: stage 1
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-003, WT-006, WT-007, WT-008]
ideas: [WI-609, WI-613, WI-016, TQI-001, TQI-003, TQI-004]
---

# WT-009 · Bring stage 1 into the game

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/meat-bones-n-boards-game | WT-003, WT-006, WT-007, WT-008 | WI-609, WI-613, WI-016, TQI-001, TQI-003, TQI-004 |

> **Moved to the game plan as [WP-0040](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/infra/tasks/WP-0040-vendor-into-the-game.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-0040 is the live task. Do not work from this file.

## Goal

Install Rheo stage 1 in the game and hand the day/night cycle to it.

## Work

- [ ] Copy `addons/rheo/` at a pinned commit into `game/addons/`, with a row in `game/addons/README.md`, as for `godot_mcp/`.
- [ ] A boundary rule in `tools/lint/arch_lint.py`: only `game/sim/weather/` may reference the core, only presentation may reference the rig.
- [ ] The world clock in the game: UTC, a 40-minute day, the fixed seed. Spot runs use the spot's authored time of day. The replay header records which.
- [ ] A repo skill `.claude/skills/rheo/` and an AGENTS.md entry.
- [ ] WP-8001 then builds on the plugin (its prerequisite line names this task).
- [ ] Write the revisions: a row in infra §1.1 for `addons/rheo/` (`game/sim/` may use only `core/` and `data/`), and the determinism lint extended to `addons/rheo/core/` and `addons/rheo/data/` (technical spec §2.2).
- [ ] A CI check recomputes the vendored tree hash and compares it with `addons/rheo/VERSION`.
- [ ] The export presets include `*.ovcd` as non-resource files (`export_presets.cfg` is a hot file).

## Done when

- [ ] The game runs a full day with the plugin's sky on the Deck profile.
- [ ] A replay of a free-skating run and of a spot run restores its time of day.
- [ ] A planted `randf` in the vendored core fails the game's determinism lint.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): layer and lint rules, vendored hash, export filter.
- 2026-12-03 — Moved to the game plan as WP-0040 by its orchestrator (TQ-24); id retired here.

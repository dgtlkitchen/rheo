---
id: WT-091
title: "Build Rheo's native module in the game"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-090, WT-009]
ideas: [TQI-030]
---

# WT-091 · Build Rheo's native module in the game

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-090, WT-009 | TQI-030 |

> **Moved to the game plan as [WP-1032](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/physics/tasks/WP-1032-rheo-native-in-the-game.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-1032 is the live task. Do not work from this file.

## Goal

Build Rheo's native module from source in our game, like mbnb, with no committed binaries (TQ-14, technical spec §2.5).

## Work

- [ ] Vendor the plugin's `native/` folder next to `game/addons/rheo/`, covered by the vendored tree hash of WT-009.
- [ ] `native/build.py` and `.github/workflows/native.yml` build it for the host platform and write the library into `game/addons/rheo/bin/`. Both are hot files: one agent at a time, under the native lock.
- [ ] The same strict-float check as for mbnb runs on its compile commands.
- [ ] Ignore the built libraries in git, like `game/addons/mbnb_physics/bin/`.
- [ ] Write the revisions: physics §2 (a second library built from vendored source) and infra §1 (where the vendored source lives).

## Done when

- [ ] The game's native CI builds both libraries on all three platforms and loads Rheo's in a headless run.
- [ ] No binary of Rheo is tracked in the game repository.

## Notes

- Box3D and Rheo's module are separate libraries. That is allowed: the one-library rule is about copies of Box3D (physics §11), and Rheo reaches Box3D only through `PhysicsServer3D`.

## Log

- 2026-12-03 — Written after interview 23, revision R2 (TQ-14).
- 2026-12-03 — Moved to the game plan as WP-1032 by its orchestrator (TQ-24); id retired here.
- 2026-12-03 — Interview 24 (RQ-05): the game no longer builds Rheo's library from source; it vendors Rheo's release libraries through Git LFS. A pending revision for WP-1032 (README, "Pending game-plan revisions from interview 24").

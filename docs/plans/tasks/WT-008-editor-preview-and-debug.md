---
id: WT-008
title: "Editor preview, debug panel and developer controls"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-004, WT-005]
ideas: [WI-604, WI-607, WI-512]
---

# WT-008 · Editor preview, debug panel and developer controls

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-004, WT-005 | WI-604, WI-607, WI-512 |

## Goal

Let artists and developers see any time and weather at once.

## Work

- [ ] Time of day and weather are inspector properties of `RheoRig` (seed, day, time, weather preset, cover, wind, tier). The rig is a tool class and updates live in the editor; the values are saved as the scene's authored start, and `set_clock` overrides them at run time (RQ-25). This replaces the dock that saved nothing.
- [ ] The editor UI frame of RQ-24: the main-screen "Rheo" studio (`rheo_editor/src/studio.rs`), the bottom panel (`panel.rs`), inspector shortcuts (`inspector.rs`) and gizmos (`gizmos.rs`). Logs go through `godot_print!`, `godot_warn!` and `godot_error!`.
- [ ] A debug panel for the running game (`rheo::debug`, RQ-23): force any mix, show the forecast strip and the cost per module. Developer only.
- [ ] A developer override as the last source in the source order.

## Done when

- [ ] Changing the rig's time in the inspector updates the editor view at once, and the saved scene holds the authored start (a test reopens it).
- [ ] The debug panel can force every state value and release it again.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Edits after interview 24 (RQ-23, RQ-24, RQ-25).
- 2026-12-03 — Interview 24 R2 (RQ-38): the always-on `Rheo` singleton (`rig/autoload.rs`, `version()` from WT-001) gains here the active-rig lookup, `set_clock` and `set_tier` forwarded to it, and a relay of its signals. This task names the `rheo/debug/` keys it needs in a revision (RQ-36).
- 2026-12-03 — Interview 24 R4 (RQ-51): this task builds the Godot preset Resource in `rheo/src/authoring/presets.rs`, with "save current state as preset", on top of WT-002's `rheo_sim::core::presets` tables.

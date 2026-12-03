---
name: debug-draw
description: Debug drawing in Rheo with the development-only Debug Draw 3D 1.7.3 addon (lines, boxes, spheres, labels) for examples and the runtime debug tools (rheo::debug::wire). Read before drawing debug shapes, adding a debug overlay, opening a windowed Godot with this project, or reviewing code that calls DebugDraw3D.
---

# Debug drawing

Debug Draw 3D **1.7.3** lives in `addons/debug_draw_3d/`. It is development only (RQ-08) and never vendored into a game. Its pin is in [addons/README.md](../../../addons/README.md).

## Telemetry: check before opening any window

The addon's editor library sends usage data unless the editor setting `debug_draw_3d/settings/telemetry_state` is `2` (refuse). Check it before opening the editor, running an example in a window or running GPU tests. Only read it; never change it for the user:

```sh
grep telemetry_state "$HOME/Library/Application Support/Godot/editor_settings-4.7.tres"   # must print "= 2"
```

If it is missing or not 2, stop and ask the user to set it ([steps](../../../addons/README.md#debug-draw-3d-opt-out-of-telemetry-first)). Headless runs register no telemetry.

## Using it

- **Rheo must run without it.** Rheo's runtime code never requires the addon. `rheo::debug::wire` checks at run time that the class exists (`ClassDB.class_exists("DebugDraw3D")`), calls it through Godot's object API, and does nothing when the class is missing. A game that does not vendor the addon still runs.
- **Examples** may call `DebugDraw3D` from GDScript, but each call must sit behind a check that the class exists, so a copied example runs in a project without the addon.
- **Use:** wire boxes for the field window, tiles and activation ranges, volumes and cones, and floater bounds (spec §12). Persistent shapes come from the debug tier or setting, never on by default.
- **Release exports** must exclude `addons/debug_draw_3d/`.

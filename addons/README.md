# addons/

`rheo/` is Rheo itself. The other three folders are **development-only** addons for this repository (RQ-08). They are never vendored into a game and are outside the VERSION tree hash.

## Pinned versions

Each is an exact local copy of the same addon in the game repository (`meat-bones-n-boards-game/game/addons/`, copied 2026-12-03), which pins it as below.

| Addon | Version | Licence | Source | Pin |
|---|---|---|---|---|
| `gdUnit4/` GdUnit4 | 6.2.3 | MIT | https://github.com/MikeSchulze/gdUnit4 | archive `8fb1a298af110be6d73067af66132bf036049deb6d5929d4a16756e18d2228bb` |
| `debug_draw_3d/` Debug Draw 3D (development only) | 1.7.3 (`c6d9112ac3`) | MIT | https://github.com/DmitriySalnikov/godot_debug_draw_3d | commit `c6d9112ac335e8fee39a524c1f349af3a01361ca`, archive `e16c7e1bd7f4c30d8e503ce424caef5b9e2fd5f44094cf00be66c334aff54c70` |
| `godot_mcp/` Godot MCP bridge (in-house) | `7bd55dd` of `godot-mcp` | MIT | our `godot-mcp` repository | commit `7bd55dd`; `server/index.mjs` SHA-256 `3fac963b8e31a23b47c20662dc99bf3cd81fb6f913ad49cc5b21e911bac45a62` |

To update one, update it in the game first, then copy it again with `rsync -a --delete` and record the new pin here.

## Debug Draw 3D: opt out of telemetry first

**Every developer, on every machine, before first opening this project in a windowed editor:** the addon's editor library sends anonymous usage data unless you opt out. The switch is a per-user editor setting, so the repository cannot set it for you.

1. Close every Godot editor.
2. Open your Godot 4.7 editor settings file (macOS: `~/Library/Application Support/Godot/editor_settings-4.7.tres`, Linux: `~/.config/godot/`, Windows: `%APPDATA%\Godot\`).
3. Under `[resource]`, add or change this line and save:

   ```
   debug_draw_3d/settings/telemetry_state = 2
   ```

CI writes the same setting in `.github/actions/setup-godot` before Godot first runs. Keep that step. The game's `game/addons/README.md` records what was and was not verified.

## Godot MCP bridge

`godot_mcp/` is enabled in `project.godot` (plugin and the `godot_mcp` runtime autoload). `.mcp.json` points Claude Code at `http://127.0.0.1:5320/mcp`, served while the editor is open. The plugin needs Node 24 or newer on the Godot process `PATH`. It adds a runtime autoload, so release exports must exclude it.

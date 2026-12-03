---
name: godot-mcp
description: Inspect or change a Godot 4.7 project through the local Godot MCP editor and runtime tools. Use when a task needs live Godot project, scene, resource, script, editor, export, or running-game access.
---

# Godot MCP

The server advertises 30 tools since the 2026-11-30 catalog trim. Inline GDScript covers everything without a dedicated tool.
Read [references/inline-execution.md](references/inline-execution.md) before the first inline call: it has the contract, the `ctx` handles, verified recipes, and the failure modes.
[references/tools.md](references/tools.md) is a historical record of the 278-tool catalog; 251 of those tools were deleted.

## Select Tools

- Start with the dedicated readers: `project_get_info`, `editor_get_state`, `scene_get_tree`, `runtime_get_status`, `runtime_get_scene_tree`.
- Use `editor_execute_inline` for editor inspection and authoring and `runtime_execute_inline` for the running game.
- Call `api_describe_class` before writing inline code against an API you have not confirmed for this engine version.
- In the editor, make persistent changes through `ctx.mutation` or `ctx.undo_redo`. Direct writes create no undo entry.
- `editor_execute_inline` returns `UNSAVED_WORK` while any scene is unsaved. Save in the same call or with `scene_save`.
- Keep each inline call small and return the state you need to verify it.

## Mutate Safely

1. Inspect the current target. Confirm file and resource paths use `res://` or `user://`, confirm node targets use observed `NodePath` values from the relevant edited scene or running game, and for pathless tools confirm the actual editor or runtime target.
2. Confirm that the requested task authorizes the specific mutation.
3. Call the narrowest mutation tool with bounded arguments.
4. Read the affected state again and report the observed result.

Request explicit authorization before file deletion, script execution, export, or runtime mutation when the user's request does not already authorize the operation. Do not infer mutation authorization from an MCP permission preset.

Persistent editor mutations use Godot's editor mutation path and undo history where the owning tool supports them. Runtime mutations affect the current game process and do not create editor undo history.

Treat every structured error as the result. Use its `code`, `message`, `hint`, and optional `details` to correct one input. Do not repeat a destructive call without evidence that a retry is safe.

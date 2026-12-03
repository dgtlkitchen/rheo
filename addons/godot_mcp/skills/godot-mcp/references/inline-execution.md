# Inline GDScript Execution

Since the 2026-11-30 catalog trim the server advertises 30 tools.
`editor_execute_inline` and `runtime_execute_inline` are the general route for everything else: write native Godot API calls instead of looking for a dedicated tool.
Design, probe evidence and decisions: `docs/superpowers/specs/2026-11-30-inline-gdscript-execution-design.md`.

Evidence status: every recipe and behaviour below ran on Godot `4.7.2.stable.official.ed1daf0bf` on 2026-11-30, unless marked unverified.
[Safety Rules](#safety-rules), [`editor_execute_script`](#editor_execute_script), [Windowed Editor Results](#windowed-editor-results) and [Running Game](#running-game-in-a-windowed-editor) come from a live editor on macOS (Godot 4.7.2 stable). Everything else comes from a disposable headless editor.

**Before any editor edit:** confirm the active scene and guard the script on it (see [Safety Rules](#safety-rules)). Do not trust `scene_open` alone.

## Advertised Tools

| Group | Tools |
| --- | --- |
| Execution | `editor_execute_inline`, `runtime_execute_inline`, `editor_execute_script` |
| API lookup | `api_describe_class` |
| Target and recovery | `project_get_info`, `editor_get_state`, `editor_get_errors`, `editor_clear_errors`, `editor_reload_project`, `runtime_get_status`, `runtime_get_diagnostics` |
| Scenes | `scene_get_tree`, `scene_open`, `scene_save`, `scene_history`, `scene_play`, `scene_stop`, `runtime_get_scene_tree` |
| Files | `project_list_files`, `project_search_files`, `script_read`, `script_create`, `script_edit`, `script_validate` |
| Images | `editor_capture_screenshot`, `editor_frame_nodes`, `editor_set_view`, `runtime_capture_screenshot`, `resource_get_preview` |
| Export | `export_run` |

The descriptors and handlers of the other 251 tools were deleted on 2026-11-30. Calling one fails with "Tool not found".
[tools.md](tools.md) still describes them as a historical record; none of it applies to the current server except the entries for the tools above.

## Contract

`source` is a **function body**, not a script. `ctx` is in scope. `return` yields the result.

| Input | Meaning |
| --- | --- |
| `source` | Function body, at most 65,536 characters. |
| `arguments` | JSON object, available as `ctx.args`. |
| `timeout_ms` | 1 to 20,000, default 5,000. Deadline for `await` only. |
| `strict_warnings` | Default false: every GDScript warning is ignored, so untyped code compiles in projects that treat warnings as errors. |

| `ctx` in the editor | Value |
| --- | --- |
| `ctx.args` | The `arguments` object. |
| `ctx.editor` | `EditorInterface`. |
| `ctx.scene_root` | Edited scene root, or `null`. |
| `ctx.selection` | Selected nodes. |
| `ctx.mutation` | `MutationService`: undoable `set_property`, `set_properties`, `add_node`, `remove_node`, `call_method_action`, `write_file`, `delete_file`, `save_resource`, `save_scene`, `update_project_setting`. |
| `ctx.undo_redo` | `EditorUndoRedoManager`. |

| `ctx` in the game | Value |
| --- | --- |
| `ctx.args` | The `arguments` object. |
| `ctx.tree`, `ctx.root`, `ctx.current_scene` | The running `SceneTree`, its root window, and the current scene. |

| Outcome | Shape |
| --- | --- |
| Success | `status: "completed"`, `result`, `output` (print and printerr lines), `errors` (non-fatal, such as `push_warning`), `awaited`, `duration_ms`, `frames_elapsed`. The editor adds `undo_actions_added` and `unsaved_scenes`. |
| `PARSE_ERROR` | Nothing ran. `details.errors` has lines relative to `source`. |
| `SCRIPT_ERROR` | A script error occurred in the source. Side effects remain. `details` has the same fields as success. |
| `TIMEOUT` | An `await` did not finish. The coroutine was dropped. Side effects before the `await` remain. |
| `RESULT_LIMIT` | The source ran, but the returned value exceeds depth 8, 4,096 items, or 256 KiB. |
| `UNSAVED_WORK` | Editor only. A scene has unsaved changes, so nothing ran. There is no override. |
| `EXECUTION_BUSY` | Another inline run is still awaiting, or the game is stuck in synchronous code. |
| `EXECUTION_DISABLED` | `godot_mcp/execution/inline_mode` excludes this target. |
| `RUNTIME_PAUSED` | The game is stopped in the debugger. |

Objects in the result become summaries: class, `instance_id`, and `scene_path` (edited scene) or `path` (game).
Math types use the `{"type": "Vector3", ...}` encoding.

## Behaviour To Rely On

- **An error does not stop the script.** GDScript ends only the failing function. Later statements in callers still run. Check `SCRIPT_ERROR` and inspect state before retrying.
- **Direct writes are not persistent edits.** `node.position = ...` in the editor creates no undo entry and does not mark the scene unsaved. Use `ctx.mutation` or `ctx.undo_redo`, then confirm `undo_actions_added`.
- **The editor tool refuses to run while any scene is unsaved.** It returns `UNSAVED_WORK`, because a hang or crash would lose that work. Call `scene_save`, or undo with `scene_history`, then retry. A script that edits the scene should save it in the same call (see the recipes), otherwise the next inline call is rejected.
- **Synchronous code cannot be interrupted.** An infinite loop in the editor takes the editor down. In the game the call fails with `TIMEOUT` after `timeout_ms` plus 5 s; recover with `scene_stop` and `scene_play`.
- **A script error in the game pauses it in the debugger.** The bridge resumes the game and reports `debugger_continues`. After 16 resumes in one call it tells the game to ignore error breaks until the call ends. It also resumes user breakpoints hit during the call.
- **Compiling does not check method names on Object-typed values.** Use `api_describe_class` first.
- **Multi-line string literals change.** Continuation lines gain one indentation unit. Build such strings with `"\n".join([...])`.
- **No script-level declarations.** Use lambdas for helpers. For functions, classes or signals, save a script and use `editor_execute_script`.
- **One run per target at a time.** No state survives between calls except what the script stores in the engine.
- `api_describe_class` has no documentation text, no built-in Variant types such as `Vector3`, and no global functions.

Unverified: some game behaviour with a windowed editor (see [Running Game](#running-game-in-a-windowed-editor)), Windows and Linux, exported release builds, and several simultaneous game sessions.

## Safety Rules

- **`scene_open` can report success without opening the scene.** Seen with a `user://` path: the tool returned success, the editor showed the alert "Error loading scene, it must be inside the project path", and the previous scene stayed active. Later edits then went into that scene. Editable scenes must be under `res://`. After opening, confirm `scene.edited_scene` with `editor_get_state`. `EditorInterface.open_scene_from_path` showed the same alert and returned nothing to the script.
- **Guard every editing script on the scene path**, before the first change:

```gdscript
var target = "res://path/to/scene.tscn"
if ctx.scene_root == null or ctx.scene_root.scene_file_path != target:
	return {"guard": "wrong scene", "active": ctx.scene_root.scene_file_path if ctx.scene_root else ""}
```

- **Check the saved path.** `save_scene` returns the file it wrote in `data.path`.
- **Do not reload or switch scenes in an inline call that holds the scene root.** A call that ran `reload_scene_from_path` and then `open_scene_from_path` ended in "Bridge request timed out". The editor log showed `encode_result` receiving a previously freed object, so the reload most likely freed `ctx.scene_root`. The editor kept running. To close the active scene, save it, then use `ctx.editor.call_deferred("close_scene")` and confirm with `editor_get_state`.
- **Only some changes get an undo step.** `ctx.mutation.add_node` is undoable. Later direct calls on the node or its resources, such as `AnimationPlayer.add_animation_library` or `GridMap.set_cell_item`, add no undo step of their own, although a scene save keeps them. Use `ctx.mutation` or `ctx.undo_redo` when the change must be undoable by itself.
- **Inspect before each `scene_history` undo.** Once, the guard returned by an undo was rejected on the next call with "The scene guard no longer matches". `inspect` showed the same history version with different hashes, and the undo worked with those.
- **Opening a failed path can leave a modal alert** in the user's editor. Find visible `AcceptDialog` nodes under `ctx.editor.get_base_control().get_tree().root` (include internal children), read `dialog_text`, and hide only an alert your own call caused.
- **Keep experiments out of real scenes.** Use a clearly named temporary folder under `res://`, take a `git status` snapshot first, and delete the folder afterwards. A shared working copy makes this essential.

## `editor_execute_script`

Use it for reusable tools that need classes, functions or signals. Use `editor_execute_inline` for everything else.

- **The script needs `@tool`.** Without it the call fails with "The editor script cannot be instantiated".
- **There is no `ctx`.** `mcp_execute` takes only the arguments dictionary. Reach the editor through the `EditorInterface` singleton, and undo through `EditorInterface.get_editor_undo_redo()`.
- **Arguments are JSON scalars only.** Pass structured data as a JSON string.
- **A runtime error still reports success.** A script that indexed an empty array inside a helper function returned its normal result. The error appeared only in `editor_get_errors`. Call `editor_clear_errors` before the run and `editor_get_errors` after it.
- The response held `entry_method`, `result` and `script_path`, with no printed output.
- It has no scene guard of its own. Check `EditorInterface.get_edited_scene_root().scene_file_path` in the script.

Verified with `extends RefCounted`: an inner class, a signal, an undo action that added a node with children (committed, not undone), and `EditorInterface.save_scene()`.

## Windowed Editor Results

Authoring through `editor_execute_inline` on macOS, in a temporary scene:

| Area | Verified | Evidence |
| --- | --- | --- |
| Animation | `AnimationPlayer`, `AnimationLibrary`, position and bone rotation tracks, `Skeleton3D` bones, `seek` preview | Previewed values; track count and bone count after a fresh load from disk; Animation panel in a window capture |
| Map building | CSG subtraction, path-extruded `CSGPolygon3D`, instanced sub-scene, `MultiMesh`, `GridMap` with a `MeshLibrary` built in code | 3D screenshot; GridMap cells and MultiMesh count after a fresh load |
| Map building, in the running game | `SurfaceTool` mesh with trimesh collision; `CSGCombiner3D` with `use_collision` | Game screenshot; sampled `RigidBody3D` positions stayed above the wedge slope and, to within about 0.02 units, inside the bowl wall |
| Particles | `GPUParticles3D` with `ParticleProcessMaterial`, colour ramp, scale curve | Particles moved between editor screenshots |
| Shaders | `.gdshader` file with uniforms and a `NoiseTexture2D`, `ShaderMaterial`, `VisualShader` built from nodes | Screenshots; uniform list |
| Baking | `bake_static_mesh`, `bake_collision_shape` on CSG; navmesh from source geometry | Mesh saved, shape returned, polygon count above zero |
| Assets | PNG write plus import; GLB export with `GLTFDocument` | `.import` file and `CompressedTexture2D`; export returned OK (GLB not reopened) |

Playback of value, Bezier and method tracks, an `AnimationTree`, and a custom `shader_type particles` material was verified later in the [running game](#running-game-in-a-windowed-editor).

`add_blend_point` without a name logged a deprecation warning. Pass a name.

One early editor capture showed only a speck for a new `GPUParticles3D` fountain. It rendered in the running game and in a later editor capture. The cause is unknown, so check again before treating one capture as a failure.

Unverified: TileMaps, lightmap and occlusion baking, blend shapes, audio, input maps, autoloads and persistent project settings.

**Shader compile errors are visible.** Assigning a material with a broken shader to a visible node, then awaiting 0.5 s, returned the compiler message and line number in the call's `errors`, the marked source in `output`, and the same errors in `editor_get_errors`. `get_shader_uniform_list` on that shader was empty.

To check a fresh copy of what was saved, bypass the resource cache:

```gdscript
var fresh = ResourceLoader.load(ctx.scene_root.scene_file_path, "", ResourceLoader.CACHE_MODE_IGNORE_DEEP).instantiate()
var count = fresh.get_child_count()
fresh.free()
return count
```

Import a file written by a script:

```gdscript
var path = "res://path/to/texture.png"
var filesystem = ctx.editor.get_resource_filesystem()
filesystem.update_file(path)
filesystem.reimport_files(PackedStringArray([path]))
return FileAccess.file_exists(path + ".import")
```

`editor_capture_screenshot` shows only the 2D and 3D viewports. To see docks and panels such as Animation, capture the whole editor window, then read the PNG. Pass an absolute path outside the project as `ctx.args.shot`:

```gdscript
var tree = ctx.editor.get_base_control().get_tree()
for i in 4:
	await tree.process_frame
var image = ctx.editor.get_base_control().get_viewport().get_texture().get_image()
return image.save_png(ctx.args.shot)
```

`ctx.editor.edit_node(node)` selects a node and opens its editor, and `ctx.editor.set_main_screen_editor("3D")` switches the main screen.

## Running Game In A Windowed Editor

Run on macOS with the game embedded in the editor, over two `scene_play` sessions on 2026-11-30. Pass `scene_path` to `scene_play`.

**Wait for the bridge after `scene_play`.** `playing: true` does not mean the game tools are ready. Calls made straight after launch to `runtime_execute_inline`, `runtime_capture_screenshot` and `runtime_get_diagnostics` failed with "The runtime capture is not ready". Meanwhile `runtime_get_status` showed `running: true` and `available: false`. It showed `available: true` after a further wait of about 10 s; the second session was first checked after 15 s and was ready. Check for `available: true` before the first game call. The exact startup time was not measured. To wait, an `editor_execute_inline` call can await a timer while the game runs:

```gdscript
await ctx.editor.get_base_control().get_tree().create_timer(10.0).timeout
return ctx.editor.is_playing_scene()
```

Set `timeout_ms` above the wait, for example 20,000.

| Verified | Evidence |
| --- | --- |
| `runtime_execute_inline` reading live nodes and awaiting `process_frame` for 10 s | 1,202 frames sampled; reported frame rate 120 |
| Awaiting `physics_frame` | Rigid body positions sampled over several seconds |
| `runtime_capture_screenshot` | PNG of the running scene |
| `ctx.tree.paused`: pause in one call, capture, unpause in the next | The capture showed a short particle burst; later inline calls ran normally |
| `ctx.tree.reload_current_scene()` | After two `process_frame` awaits, `ctx.tree.current_scene` served the following reads |
| `scene_stop` | Returned `playing: false` |
| Position, value, Bezier and bone rotation tracks with `autoplay` | Sampled values changed |
| Method track calling `restart()` on a one-shot `GPUParticles3D` | `emitting` rose twice in 10 s; burst visible in a capture |
| `AnimationTree` state machine with a 1D blend space | Both states seen; a value track on another `AnimationPlayer` moved `blend_position` from near 0 to near 1; the animated node moved |
| Custom `shader_type particles` material | Its pattern was visible in captures |

To catch a short effect in a capture, await frames until the animation reaches the wanted time, set `ctx.tree.paused = true`, then call `runtime_capture_screenshot`. This pause is not the debugger stop reported as `RUNTIME_PAUSED`. Unpause afterwards.

Still unverified in a windowed editor: the input, raycast, time scale and spawn recipes, recovery from a game script error or `TIMEOUT`, `runtime_get_diagnostics` once ready, and `runtime_get_scene_tree`. Particle collision, baked collision and navigation pathfinding were not checked.

**Game warnings can be missing from `editor_get_errors`.** That tool excludes remote game errors. After the two sessions it returned no errors, while the editor's Debugger tab listed 13 GDScript warnings raised as project scripts loaded. Capture the editor window to see the badge. To read the entries, search `ctx.editor.get_base_control()` (include internal children) for `Tree` nodes under a `ScriptEditorDebugger`, then read the item text. This relies on editor internals and may change between Godot versions.

## Editor Recipes

Read state:

```gdscript
var box = ctx.scene_root.get_node("Box")
return {"position": box.position, "visible": box.visible, "children": box.get_children()}
```

Find nodes by class:

```gdscript
return ctx.scene_root.find_children("*", "MeshInstance3D", true, false)
```

Add, change and remove nodes with undo, then save so the next call is accepted:

```gdscript
var mesh = MeshInstance3D.new()
mesh.name = "Crate"
mesh.mesh = BoxMesh.new()
ctx.mutation.add_node(ctx.scene_root, mesh, ctx.scene_root)
ctx.mutation.set_properties(mesh, {"position": Vector3(0, 1, 0), "scale": Vector3(2, 2, 2)})
ctx.mutation.remove_node(ctx.scene_root.get_node("Old"))
return ctx.mutation.save_scene(ctx.scene_root, ctx.scene_root.scene_file_path)
```

Instantiate a saved scene:

```gdscript
var instance = load("res://crate.tscn").instantiate(PackedScene.GEN_EDIT_STATE_INSTANCE)
return ctx.mutation.add_node(ctx.scene_root, instance, ctx.scene_root)
```

Connect a signal persistently with undo:

```gdscript
var button = ctx.scene_root.get_node("Go")
var callable = Callable(ctx.scene_root.get_node("Timer"), "start")
return ctx.mutation.call_method_action(button, &"connect", [&"pressed", callable, CONNECT_PERSIST], &"disconnect", [&"pressed", callable], "Connect pressed")
```

Change a project setting or write a file with undo:

```gdscript
ctx.mutation.update_project_setting(&"application/config/description", "Demo")
return ctx.mutation.write_file("res://notes.txt", "hello")
```

Each `ctx.mutation` call is one undo step, and the save is one more.
To undo, use the `scene_history` tool: an inline call cannot run while the scene is unsaved, and `scene_history` can.
Read back with `scene_get_tree`.

## Game Recipes

Read live state:

```gdscript
var player = ctx.current_scene.get_node("Player")
return {"position": player.global_position, "frame": Engine.get_process_frames()}
```

Wait for frames, then measure:

```gdscript
var start = ctx.current_scene.get_node("Ball").global_position
for i in 30:
	await ctx.tree.physics_frame
return ctx.current_scene.get_node("Ball").global_position - start
```

Send input:

```gdscript
var event = InputEventAction.new()
event.action = &"ui_accept"
event.pressed = true
Input.parse_input_event(event)
await ctx.tree.process_frame
await ctx.tree.process_frame
return Input.is_action_pressed(&"ui_accept")
```

Raycast:

```gdscript
await ctx.tree.physics_frame
var space = ctx.current_scene.get_world_3d().direct_space_state
return space.intersect_ray(PhysicsRayQueryParameters3D.create(Vector3(0, 10, 0), Vector3(0, -10, 0)))
```

Pause, change time scale, spawn:

```gdscript
ctx.tree.paused = true
Engine.time_scale = 0.5
var node = load("res://enemy.tscn").instantiate()
ctx.current_scene.add_child(node)
return node
```

## Settings And Permissions

`godot_mcp/execution/inline_mode` in Project Settings: `editor_and_runtime` (default), `editor`, or `disabled`.
The handlers check the setting on every call. The advertised catalog changes after the MCP server restarts.

Inline source can do anything the Godot process can: run programs, read and write any file, use the network, restart or crash the editor.
There is no sandbox and no source filter. The client's permission prompt and the `inline_mode` setting are the only controls.
The read-only preset does not include the inline tools. The full preset allows them without a prompt.

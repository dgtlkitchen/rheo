@tool
class_name McpExecutionHandler
extends McpHandler

const EDITOR_TOOL := "editor_execute_inline"
const RUNTIME_TOOL := "runtime_execute_inline"
const ARGUMENTS := ["source", "arguments", "timeout_ms", "strict_warnings"]
const SCRIPT_ERROR := "SCRIPT_ERROR"
const RESULT_LIMIT := "RESULT_LIMIT"
const EXECUTION_BUSY := "EXECUTION_BUSY"
const EXECUTION_DISABLED := "EXECUTION_DISABLED"
const UNSAVED_WORK := "UNSAVED_WORK"

var _exec := McpInlineExec.new()

func _init(value: McpContext = null) -> void:
	super(value)

func tool_names() -> PackedStringArray:
	return PackedStringArray([EDITOR_TOOL, RUNTIME_TOOL])

func execute(tool: StringName, _arguments: Dictionary) -> Dictionary:
	return McpResult.error(McpResult.UNSUPPORTED, "Inline execution requires asynchronous dispatch", "Call the tool through the editor dispatcher or the runtime bridge", {"tool": String(tool)})

# The editor dispatcher calls this entry. The reply is sent when the inline run completes or times out.
func execute_editor_async(tool: StringName, arguments: Dictionary, completion: Callable) -> bool:
	if String(tool) != EDITOR_TOOL or not completion.is_valid():
		return false
	_start(true, arguments, completion)
	return true

# The runtime bridge calls this entry inside the game process.
func execute_async(tool: StringName, arguments: Dictionary, completion: Callable) -> bool:
	if not completion.is_valid():
		return false
	if String(tool) != RUNTIME_TOOL:
		completion.call(execute(tool, arguments))
		return true
	_start(false, arguments, completion)
	return true

func _start(in_editor: bool, arguments: Dictionary, completion: Callable) -> void:
	var mode := McpInlineExec.mode()
	if mode == "disabled" or (not in_editor and mode != "editor_and_runtime"):
		completion.call(McpResult.error(EXECUTION_DISABLED, "Inline execution is disabled for this target", "Set godot_mcp/execution/inline_mode in Project Settings, then restart the MCP server", {"inline_mode": mode}))
		return
	for key in arguments:
		if not ARGUMENTS.has(String(key)):
			completion.call(McpResult.error(McpResult.INVALID_ARGUMENT, "The inline tool received an unknown argument", "Use only the documented arguments", {"argument": String(key)}))
			return
	var source_value: Variant = arguments.get("source", "")
	if not source_value is String or String(source_value).strip_edges().is_empty():
		completion.call(McpResult.error(McpResult.INVALID_ARGUMENT, "The inline source is empty", "Provide a GDScript function body. Use return to produce a result"))
		return
	var source := String(source_value)
	if source.length() > McpInlineExec.MAX_SOURCE_LENGTH:
		completion.call(McpResult.error(McpResult.INVALID_ARGUMENT, "The inline source is too long", "Provide at most 65536 characters, or save a script and use editor_execute_script"))
		return
	var argument_value: Variant = arguments.get("arguments", {})
	if argument_value == null:
		argument_value = {}
	if not argument_value is Dictionary:
		completion.call(McpResult.error(McpResult.INVALID_ARGUMENT, "The inline arguments must be an object", "Provide a JSON object. It is available as ctx.args"))
		return
	var timeout_value: Variant = arguments.get("timeout_ms", McpInlineExec.DEFAULT_TIMEOUT_MSEC)
	if not (timeout_value is int or timeout_value is float) or int(timeout_value) < 1 or int(timeout_value) > McpInlineExec.MAX_TIMEOUT_MSEC:
		completion.call(McpResult.error(McpResult.INVALID_ARGUMENT, "The inline timeout is invalid", "Provide timeout_ms from 1 through 20000"))
		return
	if _exec.is_busy():
		completion.call(McpResult.error(EXECUTION_BUSY, "Another inline run is still in progress", "Wait for the pending run to complete or time out, then retry. A run stuck in synchronous game code needs scene_stop and scene_play"))
		return
	var ctx := {"args": argument_value}
	var history := {}
	if in_editor:
		if context == null or context.editor == null:
			completion.call(McpResult.error(McpResult.UNSUPPORTED, "The editor interface is unavailable", "Run the tool inside the Godot editor"))
			return
		# Synchronous inline code cannot be interrupted, so a hang or crash would lose unsaved work. The guard has no override.
		var unsaved := context.editor.get_unsaved_scenes()
		if not unsaved.is_empty():
			completion.call(McpResult.error(UNSAVED_WORK, "The editor has unsaved scenes", "Save them with scene_save or undo the changes with scene_history, then retry. A script that edits the scene can save it in the same call with ctx.mutation.save_scene", {"unsaved_scenes": unsaved}))
			return
		ctx["editor"] = context.editor
		ctx["scene_root"] = context.editor.get_edited_scene_root()
		ctx["selection"] = context.editor.get_selection().get_selected_nodes()
		ctx["mutation"] = MutationService.new(context)
		ctx["undo_redo"] = context.undo_redo
		history = _history_versions()
		_exec.path_root = ctx["scene_root"]
	else:
		var tree := Engine.get_main_loop() as SceneTree
		if tree == null:
			completion.call(McpResult.error(McpResult.RUNTIME_UNAVAILABLE, "The running SceneTree is unavailable", "Start the game with scene_play"))
			return
		ctx["tree"] = tree
		ctx["root"] = tree.root
		ctx["current_scene"] = tree.current_scene
	_exec.start(source, ctx, int(timeout_value), bool(arguments.get("strict_warnings", false)), Callable(self, "_finish").bind(in_editor, history, completion))

func _finish(report: Dictionary, in_editor: bool, history: Dictionary, completion: Callable) -> void:
	var data := report.duplicate(true)
	if in_editor and context != null and context.editor != null:
		var after := _history_versions()
		var added := 0
		for id in after:
			added += maxi(0, int(after[id]) - int(history.get(id, after[id])))
		data["undo_actions_added"] = added
		data["unsaved_scenes"] = context.editor.get_unsaved_scenes()
	var status := String(data["status"])
	var first_error := ""
	for error in data["errors"]:
		if bool(error.get("in_source", false)):
			first_error = "line %d: %s" % [int(error["line"]), String(error["message"])]
			break
	match status:
		"completed":
			completion.call(McpResult.ok(data))
		"parse_error":
			completion.call(McpResult.error(McpResult.PARSE_ERROR, "The inline source did not compile. %s" % first_error, "Fix the reported lines. Lines are relative to the source argument. Nothing was executed", data))
		"script_error":
			completion.call(McpResult.error(SCRIPT_ERROR, "The inline source raised a script error. %s" % first_error, "A GDScript error ends only the failing function. Later statements may have run, and earlier side effects remain. Inspect state before retrying", data))
		"timeout":
			completion.call(McpResult.error(McpResult.TIMEOUT, "The inline source did not finish awaiting before timeout_ms", "The pending coroutine was dropped. Side effects before the await remain", data))
		"result_limit":
			completion.call(McpResult.error(RESULT_LIMIT, "The returned value exceeds the result limit: %s" % String(data.get("result_limit", "")), "The source ran. Return a smaller value: at most depth 8, 4096 items, and 256 KiB", data))
		_:
			completion.call(McpResult.error(McpResult.INTERNAL_ERROR, "The inline run could not start", "Retry the call", data))

func _history_versions() -> Dictionary:
	var versions := {}
	if context == null or context.undo_redo == null or context.editor == null:
		return versions
	var ids: Array[int] = [EditorUndoRedoManager.GLOBAL_HISTORY]
	var root := context.editor.get_edited_scene_root()
	if root != null and is_instance_valid(root):
		ids.append(context.undo_redo.get_object_history_id(root))
	for id in ids:
		var history := context.undo_redo.get_history_undo_redo(id)
		if history != null:
			versions[id] = history.get_version()
	return versions

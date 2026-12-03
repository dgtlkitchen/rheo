@tool
class_name McpInlineExec
extends RefCounted

# Compiles one function body per call and runs it on the main thread.
# Design and probe evidence: docs/superpowers/specs/2026-11-30-inline-gdscript-execution-design.md

const SETTING_MODE := "godot_mcp/execution/inline_mode"
const DEFAULT_MODE := "editor_and_runtime"
const ENTRY_METHOD := &"__mcp_run"
const HEADER_LINES := 4
const MAX_SOURCE_LENGTH := 64 * 1024
const DEFAULT_TIMEOUT_MSEC := 5000
const MAX_TIMEOUT_MSEC := 20000
const MAX_LOG_ENTRIES := 256
const MAX_LOG_BYTES := 64 * 1024
const MAX_RESULT_DEPTH := 8
const MAX_RESULT_ITEMS := 4096
const MAX_RESULT_STRING_LENGTH := 64 * 1024
const MAX_RESULT_BYTES := 256 * 1024
const MAX_BYTE_ARRAY_SIZE := 48 * 1024
const SCRIPT_ERROR_TYPE := 2

class Capture extends Logger:
	var _entries: Array[Dictionary] = []
	var _bytes := 0
	var _dropped := 0
	var _main_thread := OS.get_main_thread_id()
	# Logger callbacks run on multiple threads. Only main-thread entries belong to the inline call.
	var _mutex := Mutex.new()

	func _log_message(message: String, error: bool) -> void:
		if OS.get_thread_caller_id() != _main_thread:
			return
		_append({"kind": "output", "stream": "stderr" if error else "stdout", "text": message.left(8192)})

	func _log_error(function: String, file: String, line: int, code: String, rationale: String, _editor_notify: bool, error_type: int, _script_backtraces: Array[ScriptBacktrace]) -> void:
		if OS.get_thread_caller_id() != _main_thread:
			return
		# push_error and script errors put their text in code and leave rationale empty.
		_append({"kind": "error", "function": function.left(256), "file": file.left(1024), "line": line, "message": (code if rationale.is_empty() else rationale).left(4096), "error_type": error_type})

	func _append(entry: Dictionary) -> void:
		var size := JSON.stringify(entry).length()
		_mutex.lock()
		# Keep the first entries. A recursion overflow emits more than a thousand follow-up errors.
		if _entries.size() >= MAX_LOG_ENTRIES or _bytes + size > MAX_LOG_BYTES:
			_dropped += 1
		else:
			_entries.append(entry)
			_bytes += size
		_mutex.unlock()

	func take() -> Dictionary:
		_mutex.lock()
		var result := {"entries": _entries.duplicate(true), "dropped": _dropped}
		_mutex.unlock()
		return result

# A path-less GDScript is never freed after reload(), so one script object is reused.
var _slot := GDScript.new()
var _warning_names := ""
var _run: Dictionary = {}
var _next_token := 1
# When set, nodes under this root are reported with a path relative to it, as the scene tools do.
var path_root: Node

func _init() -> void:
	var names := PackedStringArray()
	for property in ProjectSettings.get_property_list():
		var property_name := String(property.get("name", ""))
		if property_name.begins_with("debug/gdscript/warnings/") and typeof(ProjectSettings.get_setting(property_name)) == TYPE_INT:
			names.append("\"%s\"" % property_name.get_file())
	_warning_names = ", ".join(names)

static func mode() -> String:
	var value := String(ProjectSettings.get_setting(SETTING_MODE, DEFAULT_MODE))
	return value if value in ["disabled", "editor", "editor_and_runtime"] else "disabled"

func is_busy() -> bool:
	return not _run.is_empty()

static func normalize_source(source: String) -> String:
	return source.replace("\r\n", "\n").replace("\r", "\n")

static func indent_unit(body: String) -> String:
	for line in body.split("\n"):
		if line.begins_with("\t"):
			return "\t"
		if line.begins_with(" ") and not line.strip_edges().is_empty():
			return line.substr(0, line.length() - line.lstrip(" ").length())
	return "\t"

func build(body: String, strict_warnings: bool) -> String:
	var unit := indent_unit(body)
	var lines := body.split("\n")
	for index in range(lines.size()):
		lines[index] = unit + lines[index]
	var second := "# strict_warnings"
	if not strict_warnings and not _warning_names.is_empty():
		second = "@warning_ignore_start(%s)" % _warning_names
	# The header stays HEADER_LINES long so reported lines map back to the caller's source.
	return "@tool\n%s\nextends RefCounted\n@warning_ignore(\"untyped_declaration\") func __mcp_run(ctx):\n%s\n" % [second, "\n".join(lines)]

# Calls completion exactly once with a report Dictionary. The call can happen before start() returns.
func start(source: String, ctx: Dictionary, timeout_msec: int, strict_warnings: bool, completion: Callable) -> void:
	var body := normalize_source(source)
	var capture := Capture.new()
	var token := _next_token
	_next_token += 1
	_run = {
		"token": token,
		"capture": capture,
		"completion": completion,
		"started_usec": Time.get_ticks_usec(),
		"started_frame": Engine.get_process_frames(),
		"awaited": false,
		"script_path": "gdscript://%d.gd" % _slot.get_instance_id(),
	}
	OS.add_logger(capture)
	_slot.source_code = build(body, strict_warnings)
	if _slot.reload() != OK:
		_finish(token, "parse_error", null)
		return
	var created: Variant = _slot.new()
	if not created is Object:
		_finish(token, "internal_error", null)
		return
	# Object.call returns a suspended coroutine as a GDScriptFunctionState. Callable.call raises a script error instead.
	var instance: Object = created
	var returned: Variant = instance.call(ENTRY_METHOD, ctx)
	if _run.is_empty() or int(_run["token"]) != token:
		return
	if returned is Object and is_instance_valid(returned) and (returned as Object).get_class() == "GDScriptFunctionState":
		var state: Object = returned
		var tree := Engine.get_main_loop() as SceneTree
		if tree == null:
			_finish(token, "internal_error", null)
			return
		_run["awaited"] = true
		_run["state"] = state
		_run["instance"] = instance
		_run["deadline_msec"] = Time.get_ticks_msec() + clampi(timeout_msec, 1, MAX_TIMEOUT_MSEC)
		_run["on_completed"] = Callable(self, "_on_completed").bind(token)
		_run["on_frame"] = Callable(self, "_on_frame").bind(token)
		state.connect("completed", _run["on_completed"])
		tree.process_frame.connect(_run["on_frame"])
		return
	_finish(token, "completed", returned)

func _on_completed(value: Variant, token: int) -> void:
	_finish(token, "completed", value)

func _on_frame(token: int) -> void:
	if _run.is_empty() or int(_run["token"]) != token:
		return
	if Time.get_ticks_msec() >= int(_run["deadline_msec"]):
		_finish(token, "timeout", null)

func _finish(token: int, status: String, value: Variant) -> void:
	if _run.is_empty() or int(_run["token"]) != token:
		return
	var run := _run
	_run = {}
	var capture: Capture = run["capture"]
	OS.remove_logger(capture)
	if run.has("on_frame"):
		var tree := Engine.get_main_loop() as SceneTree
		if tree != null and tree.process_frame.is_connected(run["on_frame"]):
			tree.process_frame.disconnect(run["on_frame"])
	if run.has("state") and is_instance_valid(run["state"]):
		var state: Object = run["state"]
		if state.is_connected("completed", run["on_completed"]):
			state.disconnect("completed", run["on_completed"])
	if status == "timeout":
		# The abandoned coroutine still owns the old script. Dropping every reference stops it from resuming.
		_slot = GDScript.new()
	var captured := capture.take()
	var output: Array[Dictionary] = []
	var errors: Array[Dictionary] = []
	var failed := false
	for entry in captured["entries"]:
		if String(entry["kind"]) == "output":
			output.append({"stream": entry["stream"], "text": entry["text"]})
			continue
		var item := {"message": entry["message"], "function": entry["function"], "error_type": entry["error_type"]}
		if String(entry["file"]) == String(run["script_path"]):
			item["in_source"] = true
			item["line"] = int(entry["line"]) - HEADER_LINES
			if int(entry["error_type"]) == SCRIPT_ERROR_TYPE:
				failed = true
		else:
			item["in_source"] = false
			item["file"] = entry["file"]
			item["line"] = entry["line"]
		errors.append(item)
	if status == "completed" and failed:
		status = "script_error"
	var report := {
		"status": status,
		"result": null,
		"output": output,
		"errors": errors,
		"log_dropped": int(captured["dropped"]),
		"awaited": bool(run["awaited"]),
		"duration_ms": (Time.get_ticks_usec() - int(run["started_usec"])) / 1000.0,
		"frames_elapsed": Engine.get_process_frames() - int(run["started_frame"]),
	}
	if status == "completed" or status == "script_error":
		var encoded := encode_result(value, path_root)
		if bool(encoded["ok"]):
			report["result"] = encoded["value"]
		else:
			report["result_limit"] = encoded["reason"]
			if status == "completed":
				report["status"] = "result_limit"
	var completion: Callable = run["completion"]
	if completion.is_valid():
		completion.call(report)

static func encode_result(value: Variant, root: Node = null) -> Dictionary:
	var budget := {"items": 0, "reason": "", "root": root}
	var encoded: Variant = _encode(value, 0, budget)
	if not String(budget["reason"]).is_empty():
		return {"ok": false, "reason": budget["reason"]}
	if JSON.stringify(encoded).length() > MAX_RESULT_BYTES:
		return {"ok": false, "reason": "bytes"}
	return {"ok": true, "value": encoded}

static func _encode(value: Variant, depth: int, budget: Dictionary) -> Variant:
	if not String(budget["reason"]).is_empty():
		return null
	budget["items"] = int(budget["items"]) + 1
	if int(budget["items"]) > MAX_RESULT_ITEMS:
		budget["reason"] = "item_count"
		return null
	match typeof(value):
		TYPE_NIL, TYPE_BOOL, TYPE_INT:
			return value
		TYPE_FLOAT:
			return value if is_finite(value) else str(value)
		TYPE_STRING, TYPE_STRING_NAME:
			var text := String(value)
			if text.length() > MAX_RESULT_STRING_LENGTH:
				budget["reason"] = "string_length"
				return null
			return text
		TYPE_OBJECT:
			return _encode_object(value, budget["root"])
		TYPE_DICTIONARY:
			if depth >= MAX_RESULT_DEPTH:
				budget["reason"] = "depth"
				return null
			var dictionary := {}
			for key in value:
				dictionary[str(key)] = _encode(value[key], depth + 1, budget)
			return dictionary
		TYPE_PACKED_BYTE_ARRAY:
			if value.size() > MAX_BYTE_ARRAY_SIZE:
				budget["reason"] = "byte_array_size"
				return null
			return {"type": "PackedByteArray", "size": value.size(), "base64": Marshalls.raw_to_base64(value)}
		TYPE_ARRAY, TYPE_PACKED_INT32_ARRAY, TYPE_PACKED_INT64_ARRAY, TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_FLOAT64_ARRAY, TYPE_PACKED_STRING_ARRAY, TYPE_PACKED_VECTOR2_ARRAY, TYPE_PACKED_VECTOR3_ARRAY, TYPE_PACKED_VECTOR4_ARRAY, TYPE_PACKED_COLOR_ARRAY:
			if depth >= MAX_RESULT_DEPTH:
				budget["reason"] = "depth"
				return null
			var array := []
			for child in value:
				array.append(_encode(child, depth + 1, budget))
			return array
		TYPE_CALLABLE, TYPE_SIGNAL, TYPE_RID:
			return str(value)
	return McpTypeCodec.encode(value)

static func _encode_object(value: Variant, root: Variant) -> Variant:
	if not is_instance_valid(value):
		return {"type": "Object", "freed": true}
	var object: Object = value
	var encoded := {"type": "Object", "class": object.get_class(), "instance_id": str(object.get_instance_id())}
	var script: Variant = object.get_script()
	if script is Script and not String((script as Script).resource_path).is_empty():
		encoded["script"] = (script as Script).resource_path
	if object is Node:
		var node: Node = object
		encoded["type"] = "Node"
		encoded["name"] = String(node.name)
		if root is Node and is_instance_valid(root) and (node == root or (root as Node).is_ancestor_of(node)):
			encoded["scene_path"] = String((root as Node).get_path_to(node))
		else:
			encoded["path"] = String(node.get_path()) if node.is_inside_tree() else ""
	elif object is Resource:
		var resource: Resource = object
		encoded["type"] = "Resource"
		encoded["path"] = resource.resource_path
		if not resource.resource_name.is_empty():
			encoded["name"] = resource.resource_name
	return encoded

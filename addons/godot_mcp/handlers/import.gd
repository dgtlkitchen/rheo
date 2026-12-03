@tool
class_name McpImportHandler
extends McpHandler

const MAX_PATH_LENGTH := 4096
const MAX_HANDLES := 16
const MAX_TERMINAL := 32
const MAX_PREVIEW_BYTES := 1024 * 1024
const MAX_OUTPUT_BYTES := 1024 * 1024

var _mutation: MutationService
var _filesystem: EditorFileSystem
var _previewer: EditorResourcePreview
var _reimport: Dictionary = {}
var _native_action: Dictionary = {}
var _previews: Dictionary = {}
var _terminal: Dictionary = {}
var _terminal_kinds: Dictionary = {}
var _terminal_order: Array[String] = []

func _init(value: McpContext) -> void:
	super(value)
	_mutation = MutationService.new(value)
	if context.editor != null:
		_filesystem = context.editor.get_resource_filesystem()
		_previewer = context.editor.get_resource_previewer()
	if _filesystem != null:
		_filesystem.resources_reimporting.connect(_on_resources_reimporting)
		_filesystem.resources_reimported.connect(_on_resources_reimported)

func tool_names() -> PackedStringArray:
	return PackedStringArray(["resource_get_preview"])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match tool:
		&"resource_get_preview": return _resource_preview(arguments)
	return McpResult.error(McpResult.UNSUPPORTED, "The import handler does not support this tool", "Use a registered import tool", {"tool": String(tool)})

func process_frame() -> void:
	var now := Time.get_ticks_msec()
	if not _reimport.is_empty() and String(_reimport.get("status", "")) in ["queued", "scheduled"]:
		if now >= int(_reimport["deadline_ms"]):
			var timed_out := McpResult.error(McpResult.TIMEOUT, "The queued reimport exceeded its deadline", "Retry the update with a larger timeout_ms", _operation_details(_reimport, "timed_out"))
			_store_terminal(String(_reimport["operation_id"]), timed_out)
		elif String(_reimport["status"]) == "queued":
			# Let the next sidecar frame flush the queued-handle response before native work blocks.
			_reimport["status"] = "scheduled"
		else:
			_run_queued_reimport()
	var expired: Array[String] = []
	for operation_id in _previews:
		if now >= int(_previews[operation_id]["deadline_ms"]):
			expired.append(String(operation_id))
	for operation_id in expired:
		var state: Dictionary = _previews[operation_id]
		_store_terminal(operation_id, McpResult.error(McpResult.TIMEOUT, "The resource preview exceeded its deadline", "Request another preview with a larger timeout_ms", _operation_details(state, "timed_out")))

func shutdown() -> void:
	if _filesystem != null:
		if _filesystem.resources_reimporting.is_connected(_on_resources_reimporting):
			_filesystem.resources_reimporting.disconnect(_on_resources_reimporting)
		if _filesystem.resources_reimported.is_connected(_on_resources_reimported):
			_filesystem.resources_reimported.disconnect(_on_resources_reimported)
	_previews.clear()
	_reimport = {}
	_native_action = {}

func _run_queued_reimport() -> void:
	var action_state: Dictionary = _reimport
	action_state["status"] = "writing"
	var current_result := _load_import(String(action_state["path"]))
	if not bool(current_result.get("ok", false)):
		_store_terminal(String(action_state["operation_id"]), current_result)
		return
	if current_result["fingerprint"] != action_state["expected_files"]:
		_store_terminal(String(action_state["operation_id"]), McpResult.error(
			McpSceneContract.STALE_STATE,
			"The imported source files changed while the reimport was queued",
			"Read import options again before applying",
			{"expected": action_state["expected_files"], "actual": current_result["fingerprint"]},
		))
		return
	var mutation_result := _mutation.write_files(
		[{"path": action_state["sidecar_path"], "content": action_state["encoded"]}],
		"Set import options",
		Callable(self, "_reimport_postcondition").bind(action_state),
	)
	if not bool(mutation_result.get("ok", false)):
		_store_terminal(String(action_state["operation_id"]), mutation_result)
		return
	var completion: Dictionary = action_state.get("completion", {})
	completion.merge({"mutation": mutation_result.get("data", {}), "changes": action_state["changes"]}, true)
	var result := _bounded_ok(completion, "The import completion result exceeds the output limit", "Use importer options with smaller values")
	_store_terminal(String(action_state["operation_id"]), result)

func _resource_preview(arguments: Dictionary) -> Dictionary:
	var action: Variant = arguments.get("action", "request")
	if not action is String or not ["request", "status"].has(String(action)):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The preview action is invalid", "Use request or status")
	if String(action) == "status":
		return _status(arguments, "preview")
	var keys_result := _keys(arguments, ["action", "path", "max_dimension", "max_bytes", "timeout_ms"])
	if not bool(keys_result.get("ok", false)):
		return keys_result
	var path_result := _source_path(arguments.get("path"))
	if not bool(path_result.get("ok", false)):
		return path_result
	var path: String = path_result["value"]
	if not FileAccess.file_exists(path) or not ResourceLoader.exists(path):
		return McpResult.error(McpResult.NOT_FOUND, "The saved resource was not found", "Provide an existing saved resource path", {"path": path})
	if _previewer == null:
		return McpResult.error(McpResult.UNSUPPORTED, "The editor resource preview service is unavailable", "Run the tool from an active Godot editor")
	if _previews.size() >= MAX_HANDLES:
		return McpResult.error("PREVIEW_BUSY", "The preview handle limit was reached", "Poll an existing preview before requesting another", {"maximum": MAX_HANDLES})
	var dimension_result := _integer(arguments.get("max_dimension", 512), 16, 2048, "max_dimension")
	if not bool(dimension_result.get("ok", false)):
		return dimension_result
	var bytes_result := _integer(arguments.get("max_bytes", MAX_PREVIEW_BYTES), 1024, MAX_PREVIEW_BYTES, "max_bytes")
	if not bool(bytes_result.get("ok", false)):
		return bytes_result
	var timeout_result := _integer(arguments.get("timeout_ms", 10000), 100, 30000, "timeout_ms")
	if not bool(timeout_result.get("ok", false)):
		return timeout_result
	var operation_id := _operation_id()
	if operation_id.is_empty():
		return McpResult.error(McpResult.INTERNAL_ERROR, "Godot could not create a preview operation identifier", "Retry the preview request")
	var started_ms := Time.get_ticks_msec()
	_previews[operation_id] = {
		"kind": "preview",
		"operation_id": operation_id,
		"path": path,
		"max_dimension": dimension_result["value"],
		"max_bytes": bytes_result["value"],
		"timeout_ms": timeout_result["value"],
		"started_ms": started_ms,
		"deadline_ms": started_ms + int(timeout_result["value"]),
		"status": "pending",
	}
	_previewer.queue_resource_preview(path, self, &"_on_preview_ready", operation_id)
	return McpResult.ok(_operation_details(_previews[operation_id], "pending"))

func _load_import(raw_path: Variant) -> Dictionary:
	var path_result := _source_path(raw_path)
	if not bool(path_result.get("ok", false)):
		return path_result
	var path: String = path_result["value"]
	var sidecar_path := path + ".import"
	if not FileAccess.file_exists(path) or not FileAccess.file_exists(sidecar_path):
		return McpResult.error(McpResult.NOT_FOUND, "The imported source or its sidecar was not found", "Provide an imported source path from res://", {"path": path, "sidecar_path": sidecar_path})
	var config := ConfigFile.new()
	var error := config.load(sidecar_path)
	if error != OK:
		return McpResult.error(McpResult.PARSE_ERROR, "Godot could not parse the import sidecar", "Fix or reimport the source before changing options", {"path": sidecar_path, "error": error})
	if not config.has_section_key("remap", "importer") or not config.has_section("params"):
		return McpResult.error(McpResult.PARSE_ERROR, "The import sidecar lacks authoritative importer metadata", "Reimport the source before changing options", {"path": sidecar_path})
	var importer: Variant = config.get_value("remap", "importer")
	if not importer is String or String(importer).is_empty():
		return McpResult.error(McpResult.PARSE_ERROR, "The import sidecar has an invalid importer identity", "Reimport the source before changing options", {"path": sidecar_path})
	var tracked_paths := PackedStringArray([path, sidecar_path])
	var destinations: Variant = config.get_value("deps", "dest_files", [])
	if destinations is Array or destinations is PackedStringArray:
		if destinations.size() > 62:
			return McpResult.error(McpSceneContract.LIMIT_EXCEEDED, "The imported source declares too many destination files", "Use an importer with at most 62 destination files", {"maximum": 62, "actual": destinations.size()})
		for destination in destinations:
			if destination is String and MutationService.is_allowed_path(String(destination)):
				tracked_paths.append(String(destination))
	var fingerprint_result := McpSceneContract.file_guard(tracked_paths)
	if not bool(fingerprint_result.get("ok", false)):
		return fingerprint_result
	return {
		"ok": true,
		"path": path,
		"sidecar_path": sidecar_path,
		"importer": String(importer),
		"config": config,
		"tracked_paths": tracked_paths,
		"fingerprint": fingerprint_result["value"],
	}

func _reimport_postcondition(_snapshot: Dictionary, action_state: Dictionary) -> Dictionary:
	if _filesystem == null:
		return {"ok": false, "error": "editor_filesystem_unavailable"}
	if action_state.is_empty() or not action_state.has("path"):
		return {"ok": false, "error": "action_state_unavailable"}
	action_state["status"] = "reimporting"
	action_state["signal_started"] = false
	action_state["signal_completed"] = false
	_native_action = action_state
	_filesystem.reimport_files(PackedStringArray([action_state["path"]]))
	_native_action = {}
	if not bool(action_state.get("signal_completed", false)):
		return {"ok": false, "error": "resources_reimported_not_observed"}
	var verified := _load_import(action_state["path"])
	if not bool(verified.get("ok", false)):
		return {"ok": false, "error": verified}
	var config: ConfigFile = verified["config"]
	if config.has_section_key("remap", "valid") and not bool(config.get_value("remap", "valid", true)):
		return {"ok": false, "error": "import_sidecar_invalid"}
	var resource: Resource = ResourceLoader.load(action_state["path"], "", ResourceLoader.CACHE_MODE_IGNORE)
	if resource == null:
		return {"ok": false, "error": "reimported_resource_unloadable"}
	action_state["status"] = "reimport_completed"
	action_state["completion"] = {
		"operation_id": action_state["operation_id"],
		"path": action_state["path"],
		"status": "completed",
		"completed": true,
		"elapsed_ms": Time.get_ticks_msec() - int(action_state["started_ms"]),
		"timeout_ms": action_state["timeout_ms"],
		"deadline_exceeded": Time.get_ticks_msec() >= int(action_state["deadline_ms"]),
		"signal_started": action_state["signal_started"],
		"signal_completed": action_state["signal_completed"],
		"resource_type": _filesystem.get_file_type(action_state["path"]),
		"loaded_class": resource.get_class(),
		"files": verified["fingerprint"],
	}
	return {"ok": true}

func _on_resources_reimporting(resources: PackedStringArray) -> void:
	if not _native_action.is_empty() and resources.has(String(_native_action["path"])):
		_native_action["signal_started"] = true

func _on_resources_reimported(resources: PackedStringArray) -> void:
	if not _native_action.is_empty() and resources.has(String(_native_action["path"])):
		_native_action["signal_completed"] = true

func _on_preview_ready(path: String, preview: Texture2D, thumbnail: Texture2D, userdata: Variant) -> void:
	if not userdata is String or not _previews.has(String(userdata)):
		return
	var operation_id := String(userdata)
	var state: Dictionary = _previews[operation_id]
	if path != String(state["path"]):
		_store_terminal(operation_id, McpResult.error(McpResult.INTERNAL_ERROR, "The preview callback returned another resource path", "Retry the preview request", _operation_details(state, "failed")))
		return
	var texture: Texture2D = preview if preview != null else thumbnail
	if texture == null:
		_store_terminal(operation_id, McpResult.error(McpResult.UNSUPPORTED, "Godot could not create a preview for the resource", "Use a resource type with a native editor preview", _operation_details(state, "failed")))
		return
	var image := texture.get_image()
	if image == null or image.is_empty():
		_store_terminal(operation_id, McpResult.error(McpResult.UNSUPPORTED, "The native resource preview returned no pixels", "Retry after the resource finishes loading", _operation_details(state, "failed")))
		return
	var maximum := int(state["max_dimension"])
	if image.get_width() > maximum or image.get_height() > maximum:
		var scale := minf(float(maximum) / float(image.get_width()), float(maximum) / float(image.get_height()))
		image.resize(maxi(1, roundi(image.get_width() * scale)), maxi(1, roundi(image.get_height() * scale)), Image.INTERPOLATE_LANCZOS)
	var png := image.save_png_to_buffer()
	if png.is_empty():
		_store_terminal(operation_id, McpResult.error(McpResult.INTERNAL_ERROR, "Godot could not encode the resource preview", "Retry the preview request", _operation_details(state, "failed")))
		return
	if png.size() > int(state["max_bytes"]):
		_store_terminal(operation_id, McpResult.error(McpResult.INVALID_ARGUMENT, "The resource preview exceeds max_bytes", "Request a smaller max_dimension or larger max_bytes", _operation_details(state, "failed", {"bytes": png.size()})))
		return
	var result := McpResult.ok(_operation_details(state, "completed", {"completed": true, "width": image.get_width(), "height": image.get_height(), "bytes": png.size()}))
	result["content"] = [{"type": "image", "data": Marshalls.raw_to_base64(png), "mimeType": "image/png"}]
	result = _bounded_result(result, "The encoded resource preview exceeds the output limit", "Request a smaller max_dimension")
	_store_terminal(operation_id, result)

func _status(arguments: Dictionary, kind: String) -> Dictionary:
	var keys_result := _keys(arguments, ["action", "operation_id"])
	if not bool(keys_result.get("ok", false)):
		return keys_result
	var operation_id: Variant = arguments.get("operation_id")
	if not operation_id is String or not _valid_operation_id(String(operation_id)):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The operation identifier is invalid", "Use the operation_id from the matching request")
	var id := String(operation_id)
	if kind == "import" and not _reimport.is_empty() and String(_reimport["operation_id"]) == id:
		var details := _operation_details(_reimport, String(_reimport["status"]), {"deadline_exceeded": Time.get_ticks_msec() >= int(_reimport["deadline_ms"]), "native_work_running": String(_reimport["status"]) == "reimporting"})
		if bool(details["deadline_exceeded"]):
			return McpResult.error(McpResult.TIMEOUT, "The native reimport exceeded its response deadline", "Poll the operation until native work completes", details)
		return McpResult.ok(details)
	if kind == "preview" and _previews.has(id):
		return McpResult.ok(_operation_details(_previews[id], "pending"))
	if _terminal.has(id) and String(_terminal_kinds.get(id, "")) == kind:
		return _terminal[id]
	return McpResult.error(McpResult.NOT_FOUND, "The operation was not found", "Use a current operation_id from the matching tool", {"operation_id": id, "kind": kind})

func _store_terminal(operation_id: String, result: Dictionary) -> void:
	var kind := ""
	if _previews.has(operation_id):
		kind = "preview"
	elif not _reimport.is_empty() and String(_reimport.get("operation_id", "")) == operation_id:
		kind = "import"
	_terminal[operation_id] = result
	_terminal_kinds[operation_id] = kind
	_terminal_order.append(operation_id)
	while _terminal_order.size() > MAX_TERMINAL:
		var expired_id := _terminal_order.pop_front()
		_terminal.erase(expired_id)
		_terminal_kinds.erase(expired_id)
	if _previews.has(operation_id):
		_previews.erase(operation_id)
	if not _reimport.is_empty() and String(_reimport.get("operation_id", "")) == operation_id:
		_reimport = {}

func _operation_details(state: Dictionary, status: String, extra: Dictionary = {}) -> Dictionary:
	var details := {
		"operation_id": state["operation_id"],
		"path": state["path"],
		"kind": state["kind"],
		"status": status,
		"completed": false,
		"elapsed_ms": Time.get_ticks_msec() - int(state["started_ms"]),
		"timeout_ms": state["timeout_ms"],
	}
	details.merge(extra, true)
	return details

func _bounded_ok(data: Dictionary, message: String, hint: String) -> Dictionary:
	return _bounded_result(McpResult.ok(data), message, hint)

func _bounded_result(result: Dictionary, message: String, hint: String) -> Dictionary:
	var data: Variant = result.get("data", {})
	var tool_result := {"content": result.get("content", [{"type": "text", "text": JSON.stringify(data)}])}
	if data is Dictionary:
		tool_result["structuredContent"] = data
	# Reserve space for the JSON-RPC wrapper added after bridge result conversion.
	var bytes := JSON.stringify(McpTypeCodec.encode(tool_result)).to_utf8_buffer().size() + 4096
	if bytes > MAX_OUTPUT_BYTES:
		return McpResult.error(McpSceneContract.LIMIT_EXCEEDED, message, hint, {"maximum_bytes": MAX_OUTPUT_BYTES, "actual_bytes": bytes})
	return result

func _source_path(raw: Variant) -> Dictionary:
	if not raw is String:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The resource path must be a string", "Provide a saved res:// path")
	var path := String(raw)
	if path.is_empty() or path.length() > MAX_PATH_LENGTH or not path.begins_with("res://") or path == "res://" or path.contains("\\") or path.to_utf8_buffer().has(0) or path.substr(6).split("/").has("") or path.substr(6).split("/").has(".") or path.substr(6).split("/").has(".."):
		return McpResult.error(McpResult.INVALID_PATH, "The resource path is outside the allowed project location", "Use a canonical non-root res:// path without traversal", {"path": path.left(256)})
	return {"ok": true, "value": path}

func _integer(raw: Variant, minimum: int, maximum: int, field: String) -> Dictionary:
	if (typeof(raw) != TYPE_INT and typeof(raw) != TYPE_FLOAT) or not is_finite(float(raw)) or float(raw) != floor(float(raw)) or int(raw) < minimum or int(raw) > maximum:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s value is outside its integer range" % field, "Use an integer from %d through %d" % [minimum, maximum])
	return {"ok": true, "value": int(raw)}

func _keys(arguments: Dictionary, allowed: Array[String]) -> Dictionary:
	var unknown: Array[String] = []
	for key in arguments:
		if not allowed.has(String(key)):
			unknown.append(String(key))
	if not unknown.is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The request contains an unknown argument", "Use only the documented arguments", {"keys": unknown.slice(0, 8)})
	return {"ok": true}

func _operation_id() -> String:
	var token := Crypto.new().generate_random_bytes(16)
	return token.hex_encode() if token.size() == 16 else ""

func _valid_operation_id(value: String) -> bool:
	if value.length() != 32:
		return false
	for character in value:
		if not "0123456789abcdef".contains(character):
			return false
	return true

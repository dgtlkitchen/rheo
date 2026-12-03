@tool
class_name McpRuntimeHandler
extends McpHandler

signal diagnostics_changed(state: Dictionary)

const RuntimeDiagnostics = preload("res://addons/godot_mcp/runtime/diagnostics.gd")
const MAX_SUGGESTION_CANDIDATES := 512
const MAX_SUGGESTIONS := 5
const MAX_TREE_DEPTH := 32
const MAX_TREE_NODES := 512
const MAX_METADATA_ITEMS := 512
const MAX_IMAGE_CAPTURE_WAIT_MS := 2000
const MAX_OUTPUT_DEPTH := 16
const MAX_OUTPUT_ITEMS := 16384
const MAX_OUTPUT_STRING_LENGTH := 4096
const MAX_OUTPUT_BYTES := 65536
const MAX_ERROR_DETAILS_BYTES := 65536
const MAX_SCREENSHOT_BYTES := 4194304
const MAX_SCREENSHOT_BASE64_LENGTH := 5592408
const MAX_ASYNC_DURATION_MS := 24000
const MAX_OBSERVATION_BYTES := 256 * 1024
const MAX_OBSERVATION_ITEMS := 65536
const MAX_OBSERVATION_DEPTH := 24
var _async_next_id := 1
var _async_operations: Dictionary = {}
var _runtime_owner: Node
var _diagnostics := RuntimeDiagnostics.new()

func _init(value: McpContext = null) -> void:
	super(value)

func tool_names() -> PackedStringArray:
	return PackedStringArray([
		"runtime_get_status",
		"runtime_get_diagnostics",
		"runtime_get_scene_tree",
		"runtime_capture_screenshot",
	])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match String(tool):
		"runtime_get_status": return _get_status()
		"runtime_get_diagnostics": return _get_diagnostics(arguments)
		"runtime_get_scene_tree": return _get_scene_tree(arguments)
		"runtime_capture_screenshot": return _error(McpResult.INTERNAL_ERROR, "The runtime image capture requires asynchronous dispatch", "Retry through the runtime debugger bridge")
		_:
			return _error(McpResult.UNSUPPORTED, "The runtime tool is not supported", "Use a registered runtime tool", {"tool": String(tool)})

func execute_async(tool: StringName, arguments: Dictionary, completion: Callable) -> bool:
	if not completion.is_valid():
		return false
	match String(tool):
		"runtime_capture_screenshot":
			return _execute_image_capture_async(String(tool), arguments, completion)
		_:
			completion.call(execute(tool, arguments))
			return true

func set_runtime_owner(owner: Node) -> void:
	_runtime_owner = owner

func shutdown_runtime() -> void:
	for operation in _async_operations.values():
		_cleanup_async_operation(operation)
	_async_operations.clear()

func _scene_tree() -> SceneTree:
	var main_loop := Engine.get_main_loop()
	var tree := main_loop as SceneTree
	if tree != null and tree.root != null:
		return tree
	return null

func _runtime_unavailable() -> Dictionary:
	return _error(McpResult.RUNTIME_UNAVAILABLE, "The running SceneTree is unavailable", "Start a game session before calling a runtime tool")

func _error(code: String, message: String, hint: String, details: Variant = null) -> Dictionary:
	var bounded_message := message if _bounded_error_text(message) else "The runtime operation returned an error"
	var bounded_hint := hint if _bounded_error_text(hint) else "Retry with bounded runtime arguments"
	if details == null:
		return McpResult.error(code, bounded_message, bounded_hint)
	return McpResult.error(code, bounded_message, bounded_hint, _bounded_error_details(details))

func _bounded_error_text(value: String) -> bool:
	return value.length() <= MAX_OUTPUT_STRING_LENGTH and value.to_utf8_buffer().size() <= MAX_ERROR_DETAILS_BYTES

func _bounded_error_details(details: Variant) -> Variant:
	var state := {"items": 0}
	if not _validate_output_value(details, 0, state, false):
		return {"truncated": true, "max_depth": MAX_OUTPUT_DEPTH, "max_items": MAX_OUTPUT_ITEMS, "max_string_length": MAX_OUTPUT_STRING_LENGTH, "max_bytes": MAX_ERROR_DETAILS_BYTES}
	var encoded := McpTypeCodec.encode(details)
	state = {"items": 0}
	if not _validate_output_value(encoded, 0, state, false) or var_to_bytes(encoded).size() > MAX_ERROR_DETAILS_BYTES:
		return {"truncated": true, "max_depth": MAX_OUTPUT_DEPTH, "max_items": MAX_OUTPUT_ITEMS, "max_string_length": MAX_OUTPUT_STRING_LENGTH, "max_bytes": MAX_ERROR_DETAILS_BYTES}
	return details

func _ok(data: Variant, allow_large_string := false) -> Dictionary:
	var state := {"items": 0}
	if not _validate_output_value(data, 0, state, allow_large_string):
		return _error(McpResult.INTERNAL_ERROR, "The runtime result exceeds finite output bounds", "Reduce the result size or value magnitude", {"max_depth": MAX_OUTPUT_DEPTH, "max_items": MAX_OUTPUT_ITEMS})
	var encoded := McpTypeCodec.encode(data)
	state = {"items": 0}
	if not _validate_output_value(encoded, 0, state, allow_large_string):
		return _error(McpResult.INTERNAL_ERROR, "The encoded runtime result exceeds finite output bounds", "Reduce the result size or value magnitude", {"max_depth": MAX_OUTPUT_DEPTH, "max_items": MAX_OUTPUT_ITEMS})
	return {"ok": true, "data": encoded}

func _validate_output_value(value: Variant, depth: int, state: Dictionary, allow_large_string: bool, max_items := MAX_OUTPUT_ITEMS) -> bool:
	if depth > MAX_OUTPUT_DEPTH or int(state.get("items", 0)) >= max_items:
		return false
	state["items"] = int(state.get("items", 0)) + 1
	if value is float:
		return is_finite(value) and abs(value) <= 1000000000.0
	if value is int:
		return abs(float(value)) <= 1000000000.0
	if value is String:
		var max_length := MAX_SCREENSHOT_BASE64_LENGTH if allow_large_string else MAX_OUTPUT_STRING_LENGTH
		var max_bytes := MAX_SCREENSHOT_BASE64_LENGTH if allow_large_string else MAX_OUTPUT_BYTES
		return value.length() <= max_length and value.to_utf8_buffer().size() <= max_bytes
	if value is Array:
		if value.size() > MAX_METADATA_ITEMS:
			return false
		for item in value:
			if not _validate_output_value(item, depth + 1, state, allow_large_string, max_items):
				return false
		return true
	if value is Dictionary:
		if value.size() > MAX_METADATA_ITEMS:
			return false
		for key in value:
			if String(key).length() > MAX_OUTPUT_STRING_LENGTH or not _validate_output_value(value[key], depth + 1, state, allow_large_string, max_items):
				return false
		return true
	if value is PackedByteArray or value is PackedInt32Array or value is PackedInt64Array or value is PackedFloat32Array or value is PackedFloat64Array or value is PackedStringArray or value is PackedVector2Array or value is PackedVector3Array or value is PackedVector4Array or value is PackedColorArray:
		if value.size() > MAX_METADATA_ITEMS:
			return false
		if value is PackedByteArray and value.size() > MAX_OUTPUT_BYTES:
			return false
		for item in value:
			if not _validate_output_value(item, depth + 1, state, allow_large_string, max_items):
				return false
		return true
	if value is Vector2 or value is Vector2i or value is Vector3 or value is Vector3i or value is Vector4 or value is Vector4i or value is Rect2 or value is Rect2i or value is Transform2D or value is Transform3D or value is Plane or value is Quaternion or value is AABB or value is Basis or value is Projection or value is Color:
		return _validate_output_value(McpTypeCodec.encode(value), depth + 1, state, allow_large_string, max_items)
	return true

func _get_status() -> Dictionary:
	var bridge := _plugin_value("_debugger_bridge")
	if not bridge is Object or not is_instance_valid(bridge) or not bridge.has_method("has_active_session"):
		return _ok({"available": false, "running": false, "game_instance": "", "diagnostics": {"available": false, "capture_epoch": "", "enabled": false, "reason": "No active runtime capture"}, "evidence": {"debugger_bridge": false, "capture_ready": false}})
	var active := bool(bridge.call("has_active_session"))
	var ready: bool = false
	if active and bridge.has_method("has_ready_session"):
		ready = bridge.call("has_ready_session")
	var game_instance := ""
	if bridge.has_method("get_game_instance"):
		game_instance = String(bridge.call("get_game_instance"))
	var diagnostic_state := {"available": false, "capture_epoch": "", "enabled": false, "reason": "Runtime diagnostic state is unavailable through the editor bridge"}
	if bridge.has_method("get_diagnostics_status"):
		diagnostic_state = bridge.call("get_diagnostics_status")
	return _ok({
		"available": ready,
		"running": active,
		"evidence": {"debugger_bridge": true, "active_session": active, "capture_ready": ready},
		"debugger_session": "active" if active else "unavailable",
		"game_instance": game_instance,
		"diagnostics": diagnostic_state,
	})

func get_diagnostics_status() -> Dictionary:
	var state := _diagnostics.state()
	return {"available": bool(state["available"]), "capture_epoch": String(state["capture_epoch"]), "enabled": bool(state["enabled"]), "reason": String(state["reason"])}

func _get_diagnostics(arguments: Dictionary) -> Dictionary:
	var validation := _diagnostic_arguments(arguments)
	if not validation.is_empty():
		return validation
	var captured_usec := Time.get_ticks_usec()
	var page := _diagnostics.page(int(arguments.get("after_sequence", 0)), String(arguments.get("capture_epoch", "")), int(arguments.get("limit", 64)), arguments.get("severity", []), String(arguments.get("target_path", "")))
	if not bool(page.get("ok", false)):
		return page
	var data: Dictionary = page["data"]
	data["game_instance"] = _game_instance()
	data["captured_usec"] = captured_usec
	data["process_frame"] = Engine.get_process_frames()
	data["physics_frame"] = Engine.get_physics_frames()
	data["interval"] = {"started_usec": captured_usec, "ended_usec": captured_usec}
	data["unavailable"] = []
	data["output_truncated"] = false
	data["dropped_entries"] = 0
	return _observation_ok(_fit_diagnostic_result(data, int(arguments.get("after_sequence", 0))))

func _game_instance() -> String:
	if _runtime_owner != null and is_instance_valid(_runtime_owner):
		return _runtime_owner.get_game_instance()
	return ""

func _diagnostic_arguments(arguments: Dictionary) -> Dictionary:
	var keys := _only_argument_keys(arguments, ["after_sequence", "capture_epoch", "limit", "severity", "target_path"])
	if not keys.is_empty():
		return keys
	for field in [["after_sequence", 0, 9007199254740991, true], ["limit", 1, 256, true]]:
		var error := _integer_argument(arguments, field[0], field[1], field[2], field[3])
		if not error.is_empty():
			return error
	if arguments.has("capture_epoch"):
		var epoch_error := _bounded_string_value(arguments["capture_epoch"], "capture_epoch", 64)
		if not epoch_error.is_empty():
			return epoch_error
	if arguments.has("target_path"):
		var path_error := _bounded_string_value(arguments["target_path"], "target_path", 1024)
		if not path_error.is_empty():
			return path_error
	if arguments.has("severity"):
		if not arguments["severity"] is Array or arguments["severity"].size() > 3:
			return _error(McpResult.INVALID_ARGUMENT, "The diagnostic severity filter is invalid", "Provide at most error, warning, and message")
		for severity in arguments["severity"]:
			if not severity is String or not ["error", "warning", "message"].has(String(severity)):
				return _error(McpResult.INVALID_ARGUMENT, "A diagnostic severity is invalid", "Use error, warning, or message")
	return {}

func _only_argument_keys(arguments: Dictionary, allowed: Array) -> Dictionary:
	for key in arguments:
		if not allowed.has(String(key)):
			return _error(McpResult.INVALID_ARGUMENT, "The runtime arguments contain an unknown field", "Use only documented runtime arguments", {"field": String(key)})
	return {}

func _bounded_string_value(value: Variant, field: String, maximum: int) -> Dictionary:
	if not value is String or String(value).is_empty() or String(value).length() > maximum:
		return _error(McpResult.INVALID_ARGUMENT, "A runtime string argument is invalid", "Provide a non-empty string within the documented bound", {"field": field, "maximum": maximum})
	return {}

func _integer_argument(arguments: Dictionary, field: String, minimum: int, maximum: int, optional: bool) -> Dictionary:
	if optional and not arguments.has(field):
		return {}
	var value: Variant = arguments.get(field)
	var integral: bool = value is int or value is float and is_finite(value) and floor(value) == value
	if not integral or float(value) < float(minimum) or float(value) > float(maximum):
		return _error(McpResult.INVALID_ARGUMENT, "A runtime integer argument is invalid", "Provide an integer within the documented bound", {"field": field, "minimum": minimum, "maximum": maximum})
	return {}

func _target_identity(node: Node) -> Dictionary:
	return {"path": String(node.get_path()), "instance_id": str(node.get_instance_id()), "class": node.get_class()}

func _fit_diagnostic_result(result: Dictionary, after_sequence: int) -> Dictionary:
	var removed_sequences: Array[int] = []
	while not _observation_fits(result) and not result.get("entries", []).is_empty():
		var removed: Dictionary = result["entries"].pop_back()
		removed_sequences.push_front(int(removed["sequence"]))
		result["dropped_entries"] = int(result["dropped_entries"]) + 1
		result["output_truncated"] = true
	if result.get("entries", []).is_empty() and not removed_sequences.is_empty():
		result["next_sequence"] = maxi(after_sequence, removed_sequences.back())
		result["skipped_sequences"] = removed_sequences
	elif not result.get("entries", []).is_empty():
		result["next_sequence"] = int(result["entries"].back()["sequence"])
	return result

func _json_bytes(value: Variant) -> int:
	return JSON.stringify(value).to_utf8_buffer().size()

func _observation_ok(data: Dictionary) -> Dictionary:
	if not _observation_fits(data):
		return _error(McpResult.INTERNAL_ERROR, "The runtime observation exceeds its output bound", "Reduce targets, properties, samples, or events", {"max_bytes": MAX_OBSERVATION_BYTES})
	return {"ok": true, "data": data}

func _observation_fits(value: Variant, max_bytes := MAX_OBSERVATION_BYTES) -> bool:
	var state := {"items": 0}
	return _validate_observation_wire(value, 0, state) and _json_bytes(value) <= max_bytes

func _validate_observation_wire(value: Variant, depth: int, state: Dictionary) -> bool:
	if depth > MAX_OBSERVATION_DEPTH or int(state["items"]) >= MAX_OBSERVATION_ITEMS:
		return false
	state["items"] = int(state["items"]) + 1
	if value is float:
		return is_finite(value) and abs(value) <= 9007199254740991.0
	if value is int:
		return abs(float(value)) <= 9007199254740991.0
	if value is String:
		return value.length() <= MAX_OUTPUT_STRING_LENGTH and value.to_utf8_buffer().size() <= MAX_OUTPUT_BYTES
	if value is Array:
		if value.size() > MAX_METADATA_ITEMS:
			return false
		for item in value:
			if not _validate_observation_wire(item, depth + 1, state):
				return false
		return true
	if value is Dictionary:
		if value.size() > MAX_METADATA_ITEMS:
			return false
		for key in value:
			if not (key is String or key is StringName or key is NodePath):
				return false
			var encoded_key := String(key)
			if encoded_key.length() > MAX_OUTPUT_STRING_LENGTH or encoded_key.to_utf8_buffer().size() > MAX_OUTPUT_BYTES or not _validate_observation_wire(value[key], depth + 1, state):
				return false
		return true
	return value == null or value is bool

func _plugin_value(property_name: String) -> Variant:
	if context == null or context.plugin == null or not is_instance_valid(context.plugin):
		return null
	return context.plugin.get(property_name)

func _get_scene_tree(arguments: Dictionary) -> Dictionary:
	var tree := _scene_tree()
	if tree == null:
		return _runtime_unavailable()
	var max_depth := clampi(int(arguments.get("max_depth", MAX_TREE_DEPTH)), 0, MAX_TREE_DEPTH)
	var max_nodes := clampi(int(arguments.get("max_nodes", MAX_TREE_NODES)), 1, MAX_TREE_NODES)
	var state := {"count": 0, "truncated": false, "max_nodes": max_nodes}
	var snapshot: Dictionary = _node_snapshot(tree.root, 0, max_depth, state)
	return _ok({
		"root": snapshot,
		"node_count": int(state["count"]),
		"truncated": bool(state["truncated"]),
		"max_depth": max_depth,
		"max_nodes": max_nodes,
	})

func _execute_image_capture_async(tool: String, arguments: Dictionary, completion: Callable) -> bool:
	var prepared := _prepare_image_capture(tool, arguments)
	if not bool(prepared.get("ok", false)):
		completion.call(prepared)
		return true
	var tree: SceneTree = prepared["tree"]
	var operation_id := _begin_async_operation(tree, completion, "image_capture", MAX_IMAGE_CAPTURE_WAIT_MS)
	if operation_id < 0:
		completion.call(_error(McpResult.INTERNAL_ERROR, "The runtime image capture could not start", "Wait for the pending runtime asynchronous request to finish"))
		return true
	var viewport: Viewport = prepared["viewport"]
	var operation: Dictionary = _async_operations[operation_id]
	operation["capture_tool"] = tool
	operation["capture_arguments"] = prepared["arguments"]
	operation["capture_started_usec"] = Time.get_ticks_usec()
	operation["viewport"] = weakref(viewport)
	operation["viewport_instance_id"] = viewport.get_instance_id()
	operation["viewport_identity"] = _target_identity(viewport)
	var callback := Callable(self, "_image_frame_post_draw").bind(operation_id)
	operation["draw_callback"] = callback
	_async_operations[operation_id] = operation
	var connection_error := RenderingServer.frame_post_draw.connect(callback, CONNECT_ONE_SHOT)
	if connection_error != OK:
		_finish_async(operation_id, _error(McpResult.RUNTIME_UNAVAILABLE, "The runtime image capture could not observe frame_post_draw", "Retry with an available renderer", {"error": connection_error}))
	return true

func _prepare_image_capture(tool: String, arguments: Dictionary) -> Dictionary:
	var keys := _only_argument_keys(arguments, ["viewport_path"])
	if not keys.is_empty():
		return keys
	var raw_viewport_path: Variant = arguments.get("viewport_path", "/root")
	var path_error := _bounded_string_value(raw_viewport_path, "viewport_path", 1024)
	if not path_error.is_empty():
		return path_error
	var viewport_path := String(raw_viewport_path)
	var tree := _scene_tree()
	if tree == null:
		return _runtime_unavailable()
	var display_name := DisplayServer.get_name().to_lower()
	var renderer := RenderingServer.get_current_rendering_driver_name()
	if renderer.is_empty():
		return _error(McpResult.RUNTIME_UNAVAILABLE, "The active rendering driver is unavailable", "Start the game with an initialized renderer", {"display_server": DisplayServer.get_name()})
	if display_name.contains("headless") or renderer.to_lower().contains("dummy"):
		return _error(McpResult.UNSUPPORTED, "The active renderer cannot capture viewport pixels", "Run the game with a non-headless rendering driver", {"display_server": DisplayServer.get_name(), "renderer": renderer})
	var resolved := _resolve_node(tree, viewport_path)
	if not bool(resolved.get("ok", false)):
		return resolved
	var node: Node = resolved["node"]
	if not node is Viewport:
		return _error(McpResult.INVALID_ARGUMENT, "The runtime image target is not a Viewport", "Choose a Viewport path from the running scene tree", {"path": viewport_path, "class": node.get_class()})
	return {"ok": true, "tree": tree, "viewport": node, "arguments": arguments.duplicate(true)}

func _image_frame_post_draw(operation_id: int) -> void:
	if not _async_operations.has(operation_id):
		return
	var operation: Dictionary = _async_operations[operation_id]
	var viewport := _weak_capture_viewport(operation)
	if viewport == null:
		_finish_async(operation_id, _error(McpResult.RUNTIME_UNAVAILABLE, "The exact runtime viewport became unavailable before capture", "Resolve the current Viewport and retry", {"target": operation.get("viewport_identity", {})}))
		return
	var texture := viewport.get_texture()
	if texture == null:
		_finish_async(operation_id, _error(McpResult.RUNTIME_UNAVAILABLE, "The running viewport texture is unavailable", "Retry after the viewport renders", {"target": operation["viewport_identity"]}))
		return
	var image := texture.get_image()
	if image == null or image.is_empty():
		_finish_async(operation_id, _error(McpResult.RUNTIME_UNAVAILABLE, "The running viewport returned an empty image", "Retry after the viewport renders", {"target": operation["viewport_identity"]}))
		return
	var result := _encode_screenshot(image)
	if Time.get_ticks_usec() - int(operation["capture_started_usec"]) > MAX_IMAGE_CAPTURE_WAIT_MS * 1000:
		result = _error(McpResult.TIMEOUT, "The runtime image capture exceeded its deadline", "Reduce the measured rectangle or retry while the renderer is responsive", {"timeout_ms": MAX_IMAGE_CAPTURE_WAIT_MS, "target": operation["viewport_identity"]})
	_finish_async(operation_id, result)

func _weak_capture_viewport(operation: Dictionary) -> Viewport:
	var reference: WeakRef = operation["viewport"]
	var value: Variant = reference.get_ref()
	if value is Viewport and is_instance_valid(value) and value.get_instance_id() == int(operation["viewport_instance_id"]):
		return value
	return null

func _encode_screenshot(image: Image) -> Dictionary:
	var png := image.save_png_to_buffer()
	if png.is_empty():
		return _error(McpResult.INTERNAL_ERROR, "The viewport PNG encoding failed", "Capture the screenshot after the viewport renders")
	if png.size() > MAX_SCREENSHOT_BYTES:
		return _error(McpResult.INTERNAL_ERROR, "The viewport PNG exceeds the finite output bound", "Capture a smaller viewport image", {"max_bytes": MAX_SCREENSHOT_BYTES})
	var encoded := Marshalls.raw_to_base64(png)
	if encoded.length() > MAX_SCREENSHOT_BASE64_LENGTH:
		return _error(McpResult.INTERNAL_ERROR, "The viewport PNG encoding exceeds the finite output bound", "Capture a smaller viewport image", {"max_base64_length": MAX_SCREENSHOT_BASE64_LENGTH})
	var result := _ok({"mime_type": "image/png", "width": image.get_width(), "height": image.get_height()})
	result["content"] = [{"type": "image", "data": encoded, "mimeType": "image/png"}]
	return result

func _resolve_node(tree: SceneTree, path: String) -> Dictionary:
	if path.is_empty():
		return _error(McpResult.INVALID_ARGUMENT, "The runtime node path is empty", "Provide a node path from the running root")
	var root := tree.root
	var node: Node
	if path == "." or path == "/" or path == "/root":
		node = root
	else:
		node = root.get_node_or_null(NodePath(path))
	if node != null and is_instance_valid(node):
		return {"ok": true, "node": node}
	return _error(McpResult.NOT_FOUND, "The runtime node was not found", "Use a path from runtime_get_scene_tree", {"path": path, "suggestions": _node_suggestions(root, path)})

func _node_snapshot(node: Node, depth: int, max_depth: int, state: Dictionary) -> Dictionary:
	if int(state["count"]) >= int(state["max_nodes"]):
		state["truncated"] = true
		return {}
	state["count"] = int(state["count"]) + 1
	var output := _node_info(node)
	# Each node adds a dictionary and child array. Groups add two more levels.
	if depth >= mini(max_depth, floori(float(MAX_OUTPUT_DEPTH - 3) / 2.0)):
		if not node.get_children().is_empty():
			state["truncated"] = true
		return output
	var children: Array[Dictionary] = []
	for child in node.get_children():
		if int(state["count"]) >= int(state["max_nodes"]):
			state["truncated"] = true
			break
		children.append(_node_snapshot(child, depth + 1, max_depth, state))
	output["children"] = children
	return output

func _node_info(node: Node) -> Dictionary:
	var groups: Array[String] = []
	for group in node.get_groups():
		if groups.size() >= MAX_METADATA_ITEMS:
			break
		groups.append(String(group))
	return {
		"name": String(node.name),
		"type": node.get_class(),
		"path": String(node.get_path()),
		"parent": String(node.get_parent().get_path()) if node.get_parent() != null else "",
		"owner": String(node.owner.get_path()) if node.owner != null else "",
		"groups": groups,
		"child_count": node.get_child_count(),
	}

func _node_suggestions(root: Node, query: String) -> Array[String]:
	var candidates: Array[String] = []
	_collect_node_paths(root, candidates)
	return _rank_suggestions(query, candidates)

func _collect_node_paths(node: Node, candidates: Array[String]) -> void:
	if candidates.size() >= MAX_SUGGESTION_CANDIDATES:
		return
	candidates.append(String(node.get_path()))
	for child in node.get_children():
		if candidates.size() >= MAX_SUGGESTION_CANDIDATES:
			return
		_collect_node_paths(child, candidates)

func _rank_suggestions(query: String, candidates: Array[String]) -> Array[String]:
	var scored: Array[Dictionary] = []
	for candidate in candidates:
		scored.append({"value": candidate, "score": query.similarity(candidate)})
	scored.sort_custom(Callable(self, "_sort_suggestions"))
	var result: Array[String] = []
	for index in range(mini(MAX_SUGGESTIONS, scored.size())):
		result.append(String(scored[index]["value"]))
	return result

func _sort_suggestions(left: Dictionary, right: Dictionary) -> bool:
	return float(left["score"]) > float(right["score"])

func _begin_async_operation(tree: SceneTree, completion: Callable, kind: String, timeout_ms := MAX_ASYNC_DURATION_MS) -> int:
	if tree == null or tree.root == null or not completion.is_valid() or not _async_operations.is_empty():
		return -1
	var operation_id := _async_next_id
	_async_next_id += 1
	_async_operations[operation_id] = {"kind": kind, "tree": tree, "completion": completion, "timeout_ms": timeout_ms, "timeout": null, "timeout_callback": Callable()}
	var timeout := tree.create_timer(float(timeout_ms) / 1000.0, true, false, true)
	var timeout_callback := Callable(self, "_async_timeout").bind(operation_id)
	var operation: Dictionary = _async_operations[operation_id]
	operation["timeout"] = timeout
	operation["timeout_callback"] = timeout_callback
	_async_operations[operation_id] = operation
	timeout.timeout.connect(timeout_callback, CONNECT_ONE_SHOT)
	return operation_id

func _finish_async(operation_id: int, result: Dictionary) -> void:
	if not _async_operations.has(operation_id):
		return
	var operation: Dictionary = _async_operations[operation_id]
	_async_operations.erase(operation_id)
	_cleanup_async_operation(operation)
	var completion: Callable = operation.get("completion", Callable())
	if completion.is_valid():
		completion.call(result)

func _cleanup_async_operation(operation: Dictionary) -> void:
	var draw_callback: Callable = operation.get("draw_callback", Callable())
	if draw_callback.is_valid() and RenderingServer.frame_post_draw.is_connected(draw_callback):
		RenderingServer.frame_post_draw.disconnect(draw_callback)
	var timeout: Variant = operation.get("timeout")
	var timeout_callback: Callable = operation.get("timeout_callback", Callable())
	if timeout is Object and is_instance_valid(timeout) and timeout_callback.is_valid() and timeout.timeout.is_connected(timeout_callback):
		timeout.timeout.disconnect(timeout_callback)

func _async_timeout(operation_id: int) -> void:
	if not _async_operations.has(operation_id):
		return
	var operation: Dictionary = _async_operations[operation_id]
	_finish_async(operation_id, _error(McpResult.TIMEOUT, "The runtime image capture did not reach frame_post_draw before its deadline", "Retry while the renderer produces frames", {"timeout_ms": MAX_IMAGE_CAPTURE_WAIT_MS, "target": operation.get("viewport_identity", {})}))

@tool
class_name McpDispatcher
extends RefCounted

# Keep this count equal to the descriptor count checked in server/src/tools/index.ts.
const EXPECTED_TOOL_COUNT := 30
const RUNTIME_INLINE_TOOL := "runtime_execute_inline"
const RUNTIME_INLINE_MARGIN_MSEC := 5000
const RUNTIME_INLINE_CONTINUE_INTERVAL_MSEC := 50
const MAX_RUNTIME_INLINE_CONTINUES := 16

var _handlers: Dictionary = {}
var _queue: Array[Dictionary] = []
var _debugger_bridge: McpDebuggerBridge
var _response_sender: Callable
# Inline calls in flight to the game, by request ID. A script error there stops the game in the debugger.
var _runtime_inline: Dictionary = {}

func set_debugger_bridge(value: McpDebuggerBridge) -> void:
	_debugger_bridge = value

func set_response_sender(value: Callable) -> void:
	_response_sender = value

func register_handlers(handlers: Array) -> Dictionary:
	var names: Array[StringName] = []
	for handler in handlers:
		if not handler is McpHandler:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A handler value has the wrong type", "Register McpHandler instances")
		for tool in handler.tool_names():
			var key := StringName(tool)
			if _handlers.has(key) or names.has(key):
				return McpResult.error(McpResult.INVALID_ARGUMENT, "A handler already owns the tool", "Register each tool once", {"tool": String(key)})
			names.append(key)
	if names.size() != EXPECTED_TOOL_COUNT:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The handler registry must own exactly %d tools" % EXPECTED_TOOL_COUNT, "Register every handler with matching descriptors", {"actual": names.size(), "expected": EXPECTED_TOOL_COUNT})
	for handler in handlers:
		for tool in handler.tool_names():
			_handlers[StringName(tool)] = handler
	return McpResult.ok({"handlers": handlers.size(), "tools": names.size()})

func enqueue(message: Dictionary) -> Dictionary:
	if not message.has("kind") or not message["kind"] is String or message["kind"] != "request":
		return McpResult.error(McpResult.INVALID_REQUEST, "The bridge message is not a request", "Use kind=request")
	var id := ""
	var tool := ""
	var target := ""
	if message.has("id") and message["id"] is String:
		id = message["id"]
	if message.has("tool") and message["tool"] is String:
		tool = message["tool"]
	if message.has("target") and message["target"] is String:
		target = message["target"]
	if not message.has("id") or not message["id"] is String or not message.has("tool") or not message["tool"] is String or not message.has("target") or not message["target"] is String or not message.has("arguments") or not message["arguments"] is Dictionary or id.is_empty() or tool.is_empty() or (target != "editor" and target != "runtime"):
		var invalid := McpResult.error(McpResult.INVALID_REQUEST, "The bridge request is incomplete", "Provide id, tool, target, and an object of arguments")
		_reply(id, invalid)
		return invalid
	_queue.push_back({"kind": "request", "id": id, "tool": tool, "target": target, "arguments": message["arguments"]})
	return McpResult.ok({"queued": true})

func process_frame() -> void:
	_service_runtime_inline()
	if _queue.is_empty():
		return
	# ponytail: one global FIFO request per frame, upgrade to per-target queues if throughput requires it.
	var request: Dictionary = _queue.pop_front()
	if request["target"] == "runtime":
		var inline := String(request["tool"]) == RUNTIME_INLINE_TOOL
		if inline and _debugger_bridge != null and _debugger_bridge.is_breaked():
			_reply(request["id"], McpResult.error("RUNTIME_PAUSED", "The game is stopped in the debugger", "Resume the game in the debugger, or call scene_stop and scene_play"))
			return
		if _debugger_bridge == null or not _debugger_bridge.send_request(request):
			_reply(request["id"], McpResult.error(McpResult.RUNTIME_UNAVAILABLE, "The runtime capture is not ready", "Retry after runtime_get_status reports available=true"))
		elif inline:
			var timeout_value: Variant = request["arguments"].get("timeout_ms", McpInlineExec.DEFAULT_TIMEOUT_MSEC)
			var timeout_msec := clampi(int(timeout_value), 1, McpInlineExec.MAX_TIMEOUT_MSEC) if (timeout_value is int or timeout_value is float) else McpInlineExec.DEFAULT_TIMEOUT_MSEC
			_runtime_inline[request["id"]] = {"deadline_msec": Time.get_ticks_msec() + timeout_msec + RUNTIME_INLINE_MARGIN_MSEC, "continues": 0, "next_continue_msec": 0, "ignoring": false}
		return
	_execute_editor(request)

func handle_runtime_response(response: Dictionary) -> void:
	if String(response.get("kind", "")) != "response":
		return
	var id := String(response.get("id", ""))
	if _runtime_inline.has(id):
		var continues := int(_runtime_inline[id]["continues"])
		_finish_runtime_inline(id)
		if continues > 0:
			var payload: Variant = response.get("data") if bool(response.get("ok", false)) else response.get("error", {}).get("details")
			if payload is Dictionary:
				payload["debugger_continues"] = continues
	if _response_sender.is_valid():
		_response_sender.call(response)

func _service_runtime_inline() -> void:
	if _runtime_inline.is_empty():
		return
	var now := Time.get_ticks_msec()
	for id in _runtime_inline.keys():
		var entry: Dictionary = _runtime_inline[id]
		if now >= int(entry["deadline_msec"]):
			_finish_runtime_inline(id)
			_reply(id, McpResult.error(McpResult.TIMEOUT, "The game did not answer the inline call", "Synchronous code cannot be interrupted. If runtime_get_status stays available while the game does not advance, call scene_stop and scene_play", {"debugger_continues": int(entry["continues"])}))
			continue
		if _debugger_bridge == null or not _debugger_bridge.is_breaked() or now < int(entry["next_continue_msec"]):
			continue
		# A script error breaks into the debugger and freezes the game. Resume it so the call can report the error.
		if int(entry["continues"]) >= MAX_RUNTIME_INLINE_CONTINUES and not bool(entry["ignoring"]):
			_debugger_bridge.send_core_message("set_ignore_error_breaks", [true])
			entry["ignoring"] = true
		_debugger_bridge.send_core_message("continue")
		entry["continues"] = int(entry["continues"]) + 1
		entry["next_continue_msec"] = now + RUNTIME_INLINE_CONTINUE_INTERVAL_MSEC
		_runtime_inline[id] = entry

func _finish_runtime_inline(id: String) -> void:
	if not _runtime_inline.has(id):
		return
	var entry: Dictionary = _runtime_inline[id]
	_runtime_inline.erase(id)
	if bool(entry["ignoring"]) and _debugger_bridge != null:
		_debugger_bridge.send_core_message("set_ignore_error_breaks", [false])

func _execute_editor(request: Dictionary) -> void:
	var key := StringName(request["tool"])
	if not _handlers.has(key):
		_reply(request["id"], McpResult.error(McpResult.UNSUPPORTED, "No editor handler is registered for the tool", "Register the matching Wave 1 handler", {"tool": String(key)}))
		return
	var handler: McpHandler = _handlers[key]
	if handler.has_method("execute_editor_async"):
		var started: Variant = handler.call("execute_editor_async", key, request["arguments"], Callable(self, "_complete_editor_async").bind(String(request["id"])))
		if started is bool and bool(started):
			return
	var result: Dictionary = handler.execute(key, request["arguments"])
	_reply(request["id"], result)

func _complete_editor_async(result: Variant, id: String) -> void:
	if result is Dictionary:
		_reply(id, result)
	else:
		_reply(id, McpResult.error(McpResult.INTERNAL_ERROR, "The asynchronous editor handler returned an invalid result", "Inspect editor_get_errors"))

func _reply(id: String, result: Dictionary) -> void:
	if id.is_empty() or not _response_sender.is_valid():
		return
	_response_sender.call(McpResult.response(id, result))

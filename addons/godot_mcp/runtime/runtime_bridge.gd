@tool
extends Node

const ASYNC_TIMEOUT_MSEC: int = 25000
const RUNTIME_HANDLER_SCRIPTS := [
	preload("res://addons/godot_mcp/handlers/execution.gd"),
	preload("res://addons/godot_mcp/handlers/runtime.gd"),
]

var _handlers: Dictionary = {}
var _pending: Dictionary = {}
var _game_instance := ""
var _shutting_down := false
var _responses_enabled := true

func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_game_instance = _new_opaque_id()
	if _game_instance.is_empty():
		push_error("Cannot generate the Godot MCP game identity")
		return
	for handler_script in RUNTIME_HANDLER_SCRIPTS:
		var registration := register_handler(handler_script.new(null))
		if not bool(registration.get("ok", false)):
			push_error("Cannot register Godot MCP runtime handlers: %s" % registration)
			return
	EngineDebugger.register_message_capture("godot_mcp", _capture)
	set_process(true)
	if EngineDebugger.is_active():
		EngineDebugger.send_message("godot_mcp:ready", [{"game_instance": _game_instance, "diagnostics": _diagnostics_status()}])

func _exit_tree() -> void:
	_shutting_down = true
	_responses_enabled = false
	_pending.clear()
	EngineDebugger.unregister_message_capture("godot_mcp")
	_shutdown_handlers()
	set_process(false)

func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec()
	for id in _pending.keys():
		var pending: Dictionary = _pending[id]
		if now < int(pending["deadline"]):
			continue
		_send_response_once(String(id), McpResult.error(McpResult.TIMEOUT, "The runtime handler timed out", "Complete the runtime request within 25000 milliseconds", {"tool": pending["tool"], "timeout_ms": ASYNC_TIMEOUT_MSEC}))

func register_handler(handler: McpHandler) -> Dictionary:
	if handler == null:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "Cannot register an empty runtime handler", "Provide a McpHandler instance")
	var names: Array[StringName] = []
	for tool in handler.tool_names():
		var key := StringName(tool)
		if _handlers.has(key) or names.has(key):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A runtime handler already owns the tool", "Register each tool once", {"tool": String(key)})
		names.append(key)
	for key in names:
		_handlers[key] = handler
	if handler.has_method("set_runtime_owner"):
		handler.call("set_runtime_owner", self)
	if handler.has_signal("diagnostics_changed"):
		var callback := Callable(self, "_on_diagnostics_changed")
		if not handler.is_connected("diagnostics_changed", callback):
			handler.connect("diagnostics_changed", callback)
	return McpResult.ok({"tools": handler.tool_names()})

func _diagnostics_status() -> Dictionary:
	var handler: Variant = _handlers.get(&"runtime_get_diagnostics")
	if handler != null and handler.has_method("get_diagnostics_status"):
		return handler.call("get_diagnostics_status")
	return {"available": false, "capture_epoch": "", "enabled": false, "reason": "Runtime diagnostic capture is unavailable"}

func _on_diagnostics_changed(state: Dictionary) -> void:
	if _shutting_down or not _responses_enabled or not EngineDebugger.is_active():
		return
	EngineDebugger.send_message("godot_mcp:diagnostics", [{"game_instance": _game_instance, "diagnostics": state.duplicate(true)}])

func get_game_instance() -> String:
	return _game_instance

func _shutdown_handlers() -> void:
	var called: Dictionary = {}
	for handler in _handlers.values():
		if not handler is Object or not is_instance_valid(handler):
			continue
		var instance_id := (handler as Object).get_instance_id()
		if called.has(instance_id):
			continue
		called[instance_id] = true
		if handler.has_method("shutdown_runtime"):
			handler.call("shutdown_runtime")

func _new_opaque_id() -> String:
	var bytes := Crypto.new().generate_random_bytes(16)
	if bytes.size() != 16:
		return ""
	return bytes.hex_encode()

func _capture(message: String, data: Array) -> bool:
	if message != "request" and message != "godot_mcp:request":
		return false
	var request: Dictionary = {}
	if not data.is_empty() and data[0] is Dictionary:
		request = data[0]
	var id := String(request.get("id", ""))
	if request.is_empty() or String(request.get("kind", "")) != "request":
		_send_invalid_response(id, McpResult.error(McpResult.INVALID_REQUEST, "The runtime request is invalid", "Provide a bridge request object"))
		return true
	if id.is_empty() or _pending.has(id):
		return true
	var prepared := _prepare_request(request)
	if not bool(prepared.get("ok", false)):
		_pending[id] = _pending_entry("")
		_send_response_once(id, prepared["error"])
		return true
	_pending[id] = _pending_entry(String(prepared["tool"]))
	if _start_async(id, prepared):
		return true
	if not _pending.has(id):
		_pending[id] = _pending_entry(String(prepared["tool"]))
	var pending: Dictionary = _pending[id]
	pending["returned"] = true
	_pending[id] = pending
	_send_response_once(id, _execute_prepared(prepared))
	return true

func _prepare_request(request: Dictionary) -> Dictionary:
	var key := StringName(request.get("tool", ""))
	var arguments: Variant = request.get("arguments", {})
	if String(key).is_empty() or not arguments is Dictionary:
		return {"ok": false, "error": McpResult.error(McpResult.INVALID_REQUEST, "The runtime request is incomplete", "Provide a tool and an arguments object")}
	if not _handlers.has(key):
		return {"ok": false, "error": McpResult.error(McpResult.UNSUPPORTED, "No runtime handler is registered for the tool", "Register the matching Wave 1 handler", {"tool": String(key)})}
	var handler: Variant = _handlers[key]
	if not handler is McpHandler:
		return {"ok": false, "error": McpResult.error(McpResult.INTERNAL_ERROR, "The registered runtime handler has an invalid type", "Re-register the tool handler")}
	return {"ok": true, "handler": handler, "tool": key, "arguments": arguments}

func _execute_prepared(prepared: Dictionary) -> Dictionary:
	return _normalize_result(prepared["handler"].execute(prepared["tool"], prepared["arguments"]))

func _start_async(id: String, prepared: Dictionary) -> bool:
	var handler: Variant = prepared["handler"]
	if not handler.has_method("execute_async"):
		_pending.erase(id)
		return false
	var completion := Callable(self, "_complete_async").bind(id)
	var result: Variant = Callable(handler, "execute_async").call(prepared["tool"], prepared["arguments"], completion)
	var pending: Dictionary = _pending[id]
	pending["returned"] = true
	_pending[id] = pending
	if result is bool and bool(result):
		if bool(pending.get("completed", false)):
			_send_response_once(id, pending["result"])
		return true
	_pending.erase(id)
	return false

func _complete_async(result: Variant, id: String) -> void:
	if not _pending.has(id):
		return
	var pending: Dictionary = _pending[id]
	var response := _normalize_result(result)
	if not bool(pending.get("returned", false)):
		if bool(pending.get("completed", false)):
			return
		pending["completed"] = true
		pending["result"] = response
		_pending[id] = pending
		return
	_send_response_once(id, response)

func _pending_entry(tool: String) -> Dictionary:
	return {"deadline": Time.get_ticks_msec() + ASYNC_TIMEOUT_MSEC, "tool": tool, "returned": false, "completed": false}

func _send_invalid_response(id: String, result: Dictionary) -> void:
	if not _responses_enabled:
		return
	if id.is_empty():
		EngineDebugger.send_message("godot_mcp:response", [McpResult.response(id, result)])
		return
	if _pending.has(id):
		return
	_pending[id] = _pending_entry("")
	_send_response_once(id, result)

func _send_response_once(id: String, result: Variant) -> void:
	if not _responses_enabled:
		if not id.is_empty():
			_pending.erase(id)
		return
	if id.is_empty():
		EngineDebugger.send_message("godot_mcp:response", [McpResult.response(id, _normalize_result(result))])
		return
	if not _pending.has(id):
		return
	_pending.erase(id)
	EngineDebugger.send_message("godot_mcp:response", [McpResult.response(id, _normalize_result(result))])

func _normalize_result(result: Variant) -> Dictionary:
	if not _is_result(result):
		return McpResult.error(McpResult.INTERNAL_ERROR, "The runtime handler returned an invalid result", "Return an McpResult dictionary")
	return result

func _is_result(result: Variant) -> bool:
	if not result is Dictionary or not result.has("ok") or not result["ok"] is bool:
		return false
	if bool(result["ok"]):
		return result.has("data")
	if not result.has("error") or not result["error"] is Dictionary:
		return false
	var error: Dictionary = result["error"]
	return error.has("code") and error["code"] is String and error.has("message") and error["message"] is String

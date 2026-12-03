@tool
class_name McpDebuggerBridge
extends EditorDebuggerPlugin

signal response_received(response: Dictionary)

var _session_ids: Array[int] = []
var _session_started_callbacks: Dictionary = {}
var _session_stopped_callbacks: Dictionary = {}
var _ready_session_ids: Array[int] = []
var _session_game_instances: Dictionary = {}
var _session_diagnostics: Dictionary = {}

func _has_capture(capture: String) -> bool:
	return String(capture) == "godot_mcp"

func _capture(message: String, data: Array, session_id: int) -> bool:
	var session := get_session(session_id)
	if session == null or not session.is_active() or not _session_ids.has(session_id):
		_ready_session_ids.erase(session_id)
		_session_game_instances.erase(session_id)
		_session_diagnostics.erase(session_id)
		return true
	if message == "ready" or message == "godot_mcp:ready":
		if not _ready_session_ids.has(session_id):
			_ready_session_ids.append(session_id)
		var game_instance := ""
		if not data.is_empty() and data[0] is Dictionary:
			game_instance = String(data[0].get("game_instance", ""))
		if game_instance.length() >= 1 and game_instance.length() <= 64:
			_session_game_instances[session_id] = game_instance
			var diagnostics := _diagnostics_value(data[0].get("diagnostics") if not data.is_empty() and data[0] is Dictionary else null)
			if bool(diagnostics.get("valid", false)):
				diagnostics.erase("valid")
				_session_diagnostics[session_id] = diagnostics
			else:
				_session_diagnostics[session_id] = _unavailable_diagnostics("The runtime reported invalid diagnostic capability")
		else:
			_session_game_instances.erase(session_id)
			_session_diagnostics.erase(session_id)
		return true
	if message == "diagnostics" or message == "godot_mcp:diagnostics":
		if data.is_empty() or not data[0] is Dictionary or not _ready_session_ids.has(session_id):
			return true
		var payload: Dictionary = data[0]
		if String(payload.get("game_instance", "")) != String(_session_game_instances.get(session_id, "")):
			return true
		var diagnostics := _diagnostics_value(payload.get("diagnostics"))
		if bool(diagnostics.get("valid", false)):
			diagnostics.erase("valid")
			_session_diagnostics[session_id] = diagnostics
		return true
	if message != "response" and message != "godot_mcp:response":
		return false
	if data.is_empty() or not data[0] is Dictionary:
		return true
	response_received.emit(data[0])
	return true

func _setup_session(session_id: int) -> void:
	var session := get_session(session_id)
	if session == null:
		return
	if not _session_ids.has(session_id):
		_session_ids.append(session_id)
	if not _session_started_callbacks.has(session_id):
		var callback := Callable(self, "_on_session_started").bind(session_id)
		session.started.connect(callback)
		_session_started_callbacks[session_id] = callback
	if not _session_stopped_callbacks.has(session_id):
		var callback := Callable(self, "_on_session_stopped").bind(session_id)
		session.stopped.connect(callback)
		_session_stopped_callbacks[session_id] = callback
	if session.is_active():
		_move_session_to_newest(session_id)

func _on_session_started(session_id: int) -> void:
	_ready_session_ids.erase(session_id)
	_session_game_instances.erase(session_id)
	_session_diagnostics.erase(session_id)
	var session := get_session(session_id)
	if session == null:
		_session_ids.erase(session_id)
		_session_started_callbacks.erase(session_id)
		_session_stopped_callbacks.erase(session_id)
		return
	if session.is_active():
		if not _session_ids.has(session_id):
			_session_ids.append(session_id)
		_move_session_to_newest(session_id)

func _on_session_stopped(session_id: int) -> void:
	_ready_session_ids.erase(session_id)
	_session_game_instances.erase(session_id)
	_session_diagnostics.erase(session_id)
	_session_ids.erase(session_id)

func _move_session_to_newest(session_id: int) -> void:
	_session_ids.erase(session_id)
	_session_ids.append(session_id)

func has_active_session() -> bool:
	return get_active_session() != null

func has_ready_session() -> bool:
	return get_ready_session() != null

func get_active_session() -> EditorDebuggerSession:
	for index in range(_session_ids.size() - 1, -1, -1):
		var session_id := _session_ids[index]
		var session := get_session(session_id)
		if session == null:
			_session_ids.remove_at(index)
			_session_started_callbacks.erase(session_id)
			_session_stopped_callbacks.erase(session_id)
			_ready_session_ids.erase(session_id)
			_session_game_instances.erase(session_id)
			_session_diagnostics.erase(session_id)
			continue
		if session.is_active():
			return session
		_session_ids.remove_at(index)
		_ready_session_ids.erase(session_id)
		_session_game_instances.erase(session_id)
		_session_diagnostics.erase(session_id)
	return null

func get_ready_session() -> EditorDebuggerSession:
	var session := get_active_session()
	if session == null or _session_ids.is_empty() or not _ready_session_ids.has(_session_ids.back()):
		return null
	return session

func get_game_instance() -> String:
	if get_ready_session() == null or _session_ids.is_empty():
		return ""
	return String(_session_game_instances.get(_session_ids.back(), ""))

func get_diagnostics_status() -> Dictionary:
	if get_ready_session() == null or _session_ids.is_empty():
		return _unavailable_diagnostics("No ready runtime session")
	return _session_diagnostics.get(_session_ids.back(), _unavailable_diagnostics("The runtime did not report diagnostic capability")).duplicate(true)

func _diagnostics_value(value: Variant) -> Dictionary:
	if not value is Dictionary:
		var unavailable := _unavailable_diagnostics("The runtime did not report diagnostic capability")
		unavailable["valid"] = true
		return unavailable
	for key in ["available", "capture_epoch", "enabled", "reason"]:
		if not value.has(key):
			return {"valid": false}
	if not value["available"] is bool or not value["capture_epoch"] is String or not value["enabled"] is bool or not value["reason"] is String:
		return {"valid": false}
	if String(value["capture_epoch"]).length() > 64 or String(value["reason"]).length() > 4096:
		return {"valid": false}
	return {"valid": true, "available": bool(value["available"]), "capture_epoch": String(value["capture_epoch"]), "enabled": bool(value["enabled"]), "reason": String(value["reason"])}

func _unavailable_diagnostics(reason: String) -> Dictionary:
	return {"available": false, "capture_epoch": "", "enabled": false, "reason": reason}

func is_breaked() -> bool:
	var session := get_ready_session()
	return session != null and session.is_breaked()

# Sends a core debugger command such as continue to the newest active game session.
func send_core_message(message: String, data: Array = []) -> bool:
	var session := get_active_session()
	if session == null:
		return false
	session.send_message(message, data)
	return true

func send_request(request: Dictionary) -> bool:
	var session := get_ready_session()
	if session == null:
		return false
	session.send_message("godot_mcp:request", [request])
	return true

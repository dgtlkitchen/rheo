@tool
class_name McpSidecar
extends RefCounted

signal message_received(message: Dictionary)
signal activity_received(message: Dictionary)

const Settings = preload("res://addons/godot_mcp/core/settings.gd")
const MAX_BYTES_PER_FRAME := 1024 * 1024
const MAX_LINE_BYTES := 4 * 1024 * 1024
const MAX_STDERR_PARTIAL_BYTES := 64 * 1024
const MAX_OUTBOUND_CHUNK_BYTES := 8 * 1024
const MAX_OUTBOUND_MESSAGE_BYTES := 8 * 1024 * 1024
const MAX_OUTBOUND_BUFFER_BYTES := 12 * 1024 * 1024
const MAX_OUTBOUND_ACK_WAIT_MSEC := 5000
const MAX_OUTBOUND_PUMP_USEC := 4000

class ErrorCapture extends Logger:
	const MAX_ERRORS := 128
	const MAX_BYTES := 64 * 1024
	var _errors: Array[Dictionary] = []
	var _bytes := 0
	var _dropped := 0
	# Logger callbacks run on multiple threads. The mutex protects the complete buffer state.
	var _mutex := Mutex.new()

	func _log_error(function: String, file: String, line: int, code: String, rationale: String, _editor_notify: bool, error_type: int, _script_backtraces: Array[ScriptBacktrace]) -> void:
		var entry := {"source": "editor_logger", "function": function.left(256), "file": file.left(1024), "line": line, "code": code.left(1024), "message": rationale.left(4096), "error_type": error_type}
		var bytes := JSON.stringify(entry).to_utf8_buffer().size()
		_mutex.lock()
		while not _errors.is_empty() and (_errors.size() >= MAX_ERRORS or _bytes + bytes > MAX_BYTES):
			_bytes -= JSON.stringify(_errors.pop_front()).to_utf8_buffer().size()
			_dropped += 1
		_errors.append(entry)
		_bytes += bytes
		_mutex.unlock()

	func snapshot(limit: int) -> Dictionary:
		_mutex.lock()
		var errors: Array[Dictionary] = []
		for index in range(mini(limit, _errors.size())):
			errors.append(_errors[index].duplicate())
		var result := {"errors": errors, "truncated": _errors.size() > limit or _dropped > 0, "dropped": _dropped}
		_mutex.unlock()
		return result

	func clear() -> void:
		_mutex.lock()
		_errors.clear()
		_bytes = 0
		_dropped = 0
		_mutex.unlock()

var _error_capture: ErrorCapture
var _stdout_pipe: FileAccess
var _stderr_pipe: FileAccess
var _pid := -1
var _stdout_buffer := PackedByteArray()
var _stderr_buffer := PackedByteArray()
var _outbound_lines: Array[Dictionary] = []
var _outbound_bytes := 0
var _outbound_ack_id := ""
var _outbound_ack_index := -1
var _outbound_ack_deadline_msec := -1
var _stderr_tail := ""
var _last_error := ""
var _restart_index := 0
var _restart_due_msec := -1
var _stopping := true
var _termination_failed := false
var _ready_port := 0
var _ready_host := ""
var _settings: McpSettings
var _configuration_error := ""

func connection_status() -> Dictionary:
	var endpoint := ""
	if _ready_port > 0:
		endpoint = "http://%s:%d/mcp" % [_ready_host, _ready_port]
	elif _settings != null:
		var host := _settings.host
		endpoint = "http://%s:%d/mcp" % [("[" + host + "]") if host.contains(":") else host, _settings.port]
	var state := {"label": "Starting", "color": "warning_color", "endpoint": endpoint, "details": ""}
	if not _configuration_error.is_empty():
		state.merge({"label": "Invalid settings", "color": "error_color", "details": _configuration_error}, true)
		return state
	if _stopping:
		state.merge({"label": "Stopped", "color": "error_color"}, true)
	elif _restart_due_msec >= 0:
		state.merge({"label": "Restart pending", "details": _last_error + "\n" + _stderr_tail}, true)
		if not _last_error.is_empty() or not _stderr_tail.is_empty():
			state.merge({"label": "Start failed", "color": "error_color"}, true)
	elif _ready_port > 0 and is_available():
		state.merge({"label": "Ready", "color": "success_color"}, true)
	return state

func restart() -> void:
	if _read_settings() == null:
		return
	if stop():
		start()

func _read_settings() -> McpSettings:
	var result := Settings.read()
	_configuration_error = "" if result["ok"] else String(result["error"]["message"])
	return result["settings"] if result["ok"] else null

func start() -> void:
	_settings = _read_settings()
	if _settings == null:
		return
	_last_error = ""
	_stderr_tail = ""
	if _error_capture == null:
		_error_capture = ErrorCapture.new()
		OS.add_logger(_error_capture)
	_restart_index = 0
	_termination_failed = false
	_stopping = false
	_restart_due_msec = -1
	if not is_available():
		_start_process()

func stop() -> bool:
	_termination_failed = false
	_stopping = true
	_restart_due_msec = -1
	var pid := _pid
	if pid > 0 and OS.is_process_running(pid):
		if not send_message({"kind": "shutdown"}):
			_record_termination_failure("The Node sidecar shutdown write failed")
		else:
			_poll_outbound()
		if OS.is_process_running(pid):
			var kill_error := OS.kill(pid)
			if kill_error != OK:
				_record_termination_failure("The Node sidecar termination failed with error %d" % kill_error)
	_close_pipes()
	if _error_capture != null:
		OS.remove_logger(_error_capture)
		_error_capture = null
	if _termination_failed:
		return false
	_pid = -1
	_stdout_buffer.clear()
	_stderr_buffer.clear()
	_outbound_lines.clear()
	_outbound_bytes = 0
	_outbound_ack_id = ""
	_outbound_ack_index = -1
	_outbound_ack_deadline_msec = -1
	return true

func termination_failed() -> bool:
	return _termination_failed

func process_frame() -> void:
	if _stdout_pipe != null:
		_poll_stdout()
	if _stdout_pipe != null and (not _outbound_lines.is_empty() or not _outbound_ack_id.is_empty()):
		_pump_outbound()
	if _stderr_pipe != null:
		_poll_stderr()
	if _pid > 0 and not OS.is_process_running(_pid):
		_close_pipes()
		_pid = -1
		if not _stopping:
			_schedule_restart()
	elif _pid <= 0 and not _stopping and _restart_due_msec >= 0 and Time.get_ticks_msec() >= _restart_due_msec:
		_restart_due_msec = -1
		_start_process()

func is_available() -> bool:
	return _pid > 0 and OS.is_process_running(_pid) and _stdout_pipe != null

func send_message(message: Dictionary) -> bool:
	if not is_available():
		return false
	var bytes := JSON.stringify(message).to_utf8_buffer()
	if bytes.size() > MAX_OUTBOUND_MESSAGE_BYTES:
		_last_error = "The Godot bridge response exceeds the outbound message limit"
		return false
	if bytes.size() <= MAX_OUTBOUND_CHUNK_BYTES:
		return _queue_outbound_line(bytes)
	var id := String(message.get("id", ""))
	if id.is_empty():
		_last_error = "The oversized Godot bridge message has no request ID"
		return false
	var total := ceili(float(bytes.size()) / MAX_OUTBOUND_CHUNK_BYTES)
	var lines: Array[Dictionary] = []
	var wire_bytes := 0
	for index in range(total):
		var start := index * MAX_OUTBOUND_CHUNK_BYTES
		var chunk := bytes.slice(start, mini(start + MAX_OUTBOUND_CHUNK_BYTES, bytes.size()))
		var line := JSON.stringify({"kind": "response_chunk", "id": id, "index": index, "total": total, "data": Marshalls.raw_to_base64(chunk)}).to_utf8_buffer()
		line.append(10)
		wire_bytes += line.size()
		lines.append({"bytes": line, "ack": true, "id": id, "index": index})
	if _outbound_bytes + wire_bytes > MAX_OUTBOUND_BUFFER_BYTES:
		_last_error = "The Godot bridge outbound buffer limit was reached"
		return false
	for line in lines:
		_outbound_lines.append(line)
	_outbound_bytes += wire_bytes
	return true

func last_stderr() -> String:
	return _stderr_tail

func last_error() -> String:
	return _last_error

func get_errors(limit: int) -> Dictionary:
	var errors: Array[Dictionary] = []
	if not _last_error.is_empty():
		errors.append({"source": "addon_sidecar", "stream": "error", "message": _last_error.left(4096)})
	if not _stderr_tail.is_empty():
		errors.append({"source": "addon_sidecar", "stream": "stderr", "message": _stderr_tail.left(4096)})
	var state := {"errors": [], "truncated": false, "dropped": 0}
	if _error_capture != null:
		state = _error_capture.snapshot(maxi(0, limit - errors.size()))
	var truncated := errors.size() > limit or bool(state["truncated"])
	errors.resize(mini(errors.size(), limit))
	for error in state["errors"]:
		errors.append(error)
	return {"errors": errors, "truncated": truncated, "dropped": state["dropped"], "sources": ["editor_logger", "addon_sidecar"], "capture_active": _error_capture != null, "remote_game_errors_available": false, "private_editor_log_available": false}

func clear_errors() -> void:
	_last_error = ""
	_stderr_tail = ""
	_stderr_buffer.clear()
	if _error_capture != null:
		_error_capture.clear()

func _start_process() -> void:
	var arguments := PackedStringArray(["addons/godot_mcp/server/index.mjs", JSON.stringify(_settings.to_dictionary())])
	var process: Dictionary = OS.execute_with_pipe("node", arguments, false)
	var stdout_value: Variant = process.get("stdio")
	var stderr_value: Variant = process.get("stderr")
	var pid_value: Variant = process.get("pid", -1)
	if not stdout_value is FileAccess or not stderr_value is FileAccess or not pid_value is int or int(pid_value) <= 0:
		_last_error = "The Node sidecar did not return valid process pipes"
		_schedule_restart()
		return
	_stdout_pipe = stdout_value
	_stderr_pipe = stderr_value
	_pid = int(pid_value)
	_stdout_buffer.clear()
	_stderr_buffer.clear()
	_outbound_lines.clear()
	_outbound_bytes = 0
	_outbound_ack_id = ""
	_outbound_ack_index = -1
	_outbound_ack_deadline_msec = -1

func _queue_outbound_line(bytes: PackedByteArray) -> bool:
	var line := bytes.duplicate()
	line.append(10)
	if _outbound_bytes + line.size() > MAX_OUTBOUND_BUFFER_BYTES:
		_last_error = "The Godot bridge outbound buffer limit was reached"
		return false
	_outbound_lines.append({"bytes": line, "ack": false})
	_outbound_bytes += line.size()
	return true

func _poll_outbound() -> void:
	if not _outbound_ack_id.is_empty():
		if Time.get_ticks_msec() >= _outbound_ack_deadline_msec:
			_fail_outbound("The Godot bridge chunk acknowledgment timed out; the sidecar will restart because delivery state is unknown")
		return
	if _outbound_lines.is_empty():
		return
	var entry: Dictionary = _outbound_lines.front()
	var line: PackedByteArray = entry["bytes"]
	var write_ok := _stdout_pipe.store_buffer(line)
	if not write_ok or _stdout_pipe.get_error() != OK:
		_fail_outbound("The Godot bridge outbound write failed; the sidecar will restart because the JSON stream can be incomplete")
		return
	_outbound_lines.pop_front()
	_outbound_bytes -= line.size()
	if bool(entry["ack"]):
		_outbound_ack_id = String(entry["id"])
		_outbound_ack_index = int(entry["index"])
		_outbound_ack_deadline_msec = Time.get_ticks_msec() + mini(_settings.request_timeout_ms, MAX_OUTBOUND_ACK_WAIT_MSEC)

func _pump_outbound() -> void:
	var deadline := Time.get_ticks_usec() + MAX_OUTBOUND_PUMP_USEC
	while _stdout_pipe != null:
		_poll_outbound()
		if _stdout_pipe == null or (_outbound_lines.is_empty() and _outbound_ack_id.is_empty()):
			return
		if Time.get_ticks_usec() >= deadline:
			return
		_poll_stdout()

func _fail_outbound(message: String) -> void:
	_last_error = message
	_outbound_lines.clear()
	_outbound_bytes = 0
	_outbound_ack_id = ""
	_outbound_ack_index = -1
	_outbound_ack_deadline_msec = -1
	var pid := _pid
	_close_pipes()
	if pid > 0 and OS.is_process_running(pid):
		var kill_error := OS.kill(pid)
		if kill_error != OK:
			_pid = pid
			_record_termination_failure("%s; the Node sidecar termination failed with error %d" % [message, kill_error])
			return
	_pid = -1
	_schedule_restart()

func _schedule_restart() -> void:
	if _stopping or _restart_due_msec >= 0:
		return
	var delay_seconds := mini(_settings.restart_initial_seconds * (1 << _restart_index), _settings.restart_max_seconds)
	_restart_index = mini(_restart_index + 1, 22)
	_restart_due_msec = Time.get_ticks_msec() + delay_seconds * 1000

func _poll_stdout() -> void:
	_read_pipe(_stdout_pipe, _stdout_buffer, MAX_BYTES_PER_FRAME)
	_consume_stdout()

func _poll_stderr() -> void:
	_read_pipe(_stderr_pipe, _stderr_buffer, MAX_BYTES_PER_FRAME)
	while true:
		var newline := _stderr_buffer.find(10)
		if newline < 0:
			break
		var line := _stderr_buffer.slice(0, newline).get_string_from_utf8()
		_stderr_buffer = _stderr_buffer.slice(newline + 1)
		_stderr_tail = (_stderr_tail + line + "\n").right(4096)
	if _stderr_buffer.size() > MAX_STDERR_PARTIAL_BYTES:
		_last_error = "The Node sidecar sent an oversized stderr partial line"
		_stderr_buffer.clear()


func _read_pipe(pipe: FileAccess, buffer: PackedByteArray, byte_budget: int) -> void:
	var available: int = pipe.get_length()
	var total_read := 0
	while available > 0 and total_read < byte_budget:
		var amount := mini(available, byte_budget - total_read)
		var chunk := pipe.get_buffer(amount)
		if chunk.is_empty():
			break
		buffer.append_array(chunk)
		total_read += chunk.size()
		available = pipe.get_length()

func _consume_stdout() -> void:
	while true:
		var newline := _stdout_buffer.find(10)
		if newline < 0:
			break
		var line_bytes := _stdout_buffer.slice(0, newline)
		_stdout_buffer = _stdout_buffer.slice(newline + 1)
		if line_bytes.size() > MAX_LINE_BYTES:
			_last_error = "The Node sidecar sent an oversized JSON line"
			continue
		var line := line_bytes.get_string_from_utf8()
		if line.is_empty():
			continue
		var parsed: Variant = JSON.parse_string(line)
		if not parsed is Dictionary:
			_last_error = "The Node sidecar sent invalid JSON"
			continue
		var message: Dictionary = parsed
		var kind := String(message.get("kind", ""))
		if kind == "ping":
			var id := String(message.get("id", ""))
			if not id.is_empty():
				send_message(McpResult.pong(id))
			continue
		if kind == "response_chunk_ack":
			if String(message.get("id", "")) == _outbound_ack_id and int(message.get("index", -1)) == _outbound_ack_index:
				_outbound_ack_id = ""
				_outbound_ack_index = -1
				_outbound_ack_deadline_msec = -1
			continue
		if kind == "ready":
			_ready_port = int(message.get("port", 0))
			_ready_host = String(message.get("host", "127.0.0.1"))
			if _ready_host.contains(":"):
				_ready_host = "[" + _ready_host + "]"
			_restart_due_msec = -1
			continue
		if kind == "activity":
			activity_received.emit(message)
			continue
		if kind == "request":
			message_received.emit(message)
	if _stdout_buffer.size() > MAX_LINE_BYTES:
		_last_error = "The Node sidecar sent an oversized JSON partial line"
		_stdout_buffer.clear()

func _record_termination_failure(message: String) -> void:
	_termination_failed = true
	_last_error = message

func _close_pipes() -> void:
	_ready_port = 0
	if _stdout_pipe != null:
		_stdout_pipe.close()
	if _stderr_pipe != null:
		_stderr_pipe.close()
	_stdout_pipe = null
	_stderr_pipe = null

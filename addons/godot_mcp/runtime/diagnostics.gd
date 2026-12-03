@tool
class_name McpRuntimeDiagnostics
extends Logger

const MAX_ENTRIES := 512
const MAX_BYTES := 256 * 1024
const MAX_MESSAGE_LENGTH := 4096
const MAX_FRAMES := 32

var _entries: Array[Dictionary] = []
var _bytes := 0
var _next_sequence := 1
var _lost_before_sequence := 0
var _capture_epoch := ""
var _enabled := false
var _operation_id := ""
var _entry_limit := 128
var _capture_messages := false
var _mutex := Mutex.new()

func start_capture(operation_id: String, capture_messages: bool, max_entries: int) -> Dictionary:
	_mutex.lock()
	if _enabled:
		_mutex.unlock()
		return McpResult.error("RUNTIME_BUSY", "Runtime diagnostic capture is already active", "Wait for the active diagnostic operation to finish")
	_entries.clear()
	_bytes = 0
	_next_sequence = 1
	_lost_before_sequence = 0
	_capture_epoch = _new_epoch()
	_operation_id = operation_id
	_entry_limit = clampi(max_entries, 1, MAX_ENTRIES)
	_capture_messages = capture_messages
	_enabled = true
	_mutex.unlock()
	OS.add_logger(self)
	return McpResult.ok(state())

func stop_capture(operation_id: String) -> Dictionary:
	_mutex.lock()
	var remove := _enabled and _operation_id == operation_id
	if remove:
		_enabled = false
		_operation_id = ""
	_mutex.unlock()
	if remove:
		OS.remove_logger(self)
	return {"diagnostic_logger_removed": remove, "diagnostic_entries_retained": entry_count()}

func state() -> Dictionary:
	_mutex.lock()
	var result := {
		"available": true,
		"capture_epoch": _capture_epoch,
		"enabled": _enabled,
		"reason": "" if _enabled else "Capture activates only through explicit runtime_sample_state diagnostics input",
		"startup_coverage": false,
		"startup_unavailable_reason": "Messages before explicit capture are unavailable",
	}
	_mutex.unlock()
	return result

func page(after_sequence: int, capture_epoch: String, limit: int, severities: Array, target_path: String) -> Dictionary:
	_mutex.lock()
	if not capture_epoch.is_empty() and capture_epoch != _capture_epoch:
		var current_epoch := _capture_epoch
		_mutex.unlock()
		return McpResult.error("STALE_TARGET", "The diagnostic capture epoch is stale", "Read the current diagnostic state before requesting another page", {"capture_epoch": capture_epoch, "current_capture_epoch": current_epoch})
	var output: Array[Dictionary] = []
	for entry in _entries:
		if int(entry["sequence"]) <= after_sequence:
			continue
		if not severities.is_empty() and not severities.has(String(entry["severity"])):
			continue
		var item: Dictionary = entry.duplicate(true)
		if not target_path.is_empty():
			item["attribution"] = "window_only"
		output.append(item)
		if output.size() >= limit:
			break
	var result := {
		"available": true,
		"capture_epoch": _capture_epoch,
		"enabled": _enabled,
		"reason": "" if _enabled else "No explicit runtime diagnostic capture is active",
		"entries": output,
		"next_sequence": after_sequence if output.is_empty() else int(output.back()["sequence"]),
		"lost_before_sequence": _lost_before_sequence if after_sequence < _lost_before_sequence else null,
		"target_filter": {"path": target_path, "supported": target_path.is_empty(), "attribution": "native" if target_path.is_empty() else "window_only"},
		"coverage": {"runtime": true, "editor": false, "import": false, "sidecar": false, "startup": false},
	}
	_mutex.unlock()
	return McpResult.ok(result)

func entry_count() -> int:
	_mutex.lock()
	var count := _entries.size()
	_mutex.unlock()
	return count

func _log_message(message: String, error: bool) -> void:
	_mutex.lock()
	var capture := _enabled and (_capture_messages or error)
	if capture:
		_append_locked("error" if error else "message", message, "", null, [], [{"field": "file", "reason": "not_provided", "source": "Logger._log_message"}, {"field": "line", "reason": "not_provided", "source": "Logger._log_message"}])
	_mutex.unlock()

func _log_error(_function: String, file: String, line: int, code: String, rationale: String, _editor_notify: bool, error_type: int, script_backtraces: Array[ScriptBacktrace]) -> void:
	_mutex.lock()
	if not _enabled:
		_mutex.unlock()
		return
	var severity := "warning" if error_type == Logger.ERROR_TYPE_WARNING else "error"
	var message := rationale if not rationale.is_empty() else code
	var frames: Array[Dictionary] = []
	for backtrace in script_backtraces:
		if backtrace == null or backtrace.is_empty():
			continue
		for index in range(mini(backtrace.get_frame_count(), MAX_FRAMES)):
			frames.append({"file": backtrace.get_frame_file(index).left(1024), "line": backtrace.get_frame_line(index), "function": backtrace.get_frame_function(index).left(256)})
		break
	_append_locked(severity, message, file, line, frames, [])
	_mutex.unlock()

func _append_locked(severity: String, message: String, file: String, line: Variant, frames: Array[Dictionary], unavailable: Array) -> void:
	var entry := {
		"sequence": _next_sequence,
		"monotonic_usec": Time.get_ticks_usec(),
		"source": "runtime",
		"severity": severity,
		"message": message.left(MAX_MESSAGE_LENGTH),
		"file": file.left(1024),
		"line": line,
		"column": null,
		"frames": frames,
		"operation_id": _operation_id if not _operation_id.is_empty() else null,
		"attribution": "native",
		"unavailable": unavailable,
	}
	_next_sequence += 1
	var bytes := JSON.stringify(entry).to_utf8_buffer().size()
	while not _entries.is_empty() and (_entries.size() >= _entry_limit or _entries.size() >= MAX_ENTRIES or _bytes + bytes > MAX_BYTES):
		var removed: Dictionary = _entries.pop_front()
		_bytes -= JSON.stringify(removed).to_utf8_buffer().size()
		_lost_before_sequence = int(removed["sequence"])
	if bytes <= MAX_BYTES:
		_entries.append(entry)
		_bytes += bytes
	else:
		_lost_before_sequence = int(entry["sequence"])

func _new_epoch() -> String:
	var bytes := Crypto.new().generate_random_bytes(16)
	return bytes.hex_encode() if bytes.size() == 16 else "%d" % Time.get_ticks_usec()

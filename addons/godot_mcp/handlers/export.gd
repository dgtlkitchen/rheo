@tool
class_name McpExportHandler
extends McpHandler

const PRESETS_PATH := "res://export_presets.cfg"
const MAX_PRESETS := 128
const MAX_PRESET_NAME_LENGTH := 128
const MAX_ENTRY_NAME_LENGTH := 256
const MAX_METADATA_TEXT_LENGTH := 4096
const MAX_OUTPUT_PATH_LENGTH := 1024
const MAX_PRESETS_FILE_BYTES := 1024 * 1024
const DEFAULT_TIMEOUT_MS := 120000
const MIN_TIMEOUT_MS := 1000
const MAX_TIMEOUT_MS := 600000
const MAX_TERMINAL_RECORDS := 16
const SHUTDOWN_OWNER_META := &"godot_mcp_export_shutdown_owner"
const MAX_SHUTDOWN_RETRIES := 3

var _active: Dictionary = {}
var _terminal: Dictionary = {}
var _terminal_order: Array[String] = []
var _shutdown_recovery := false
var _shutdown_retry_ms := 50
var _next_shutdown_retry_ms := 0
var _shutdown_retry_attempts := 0

func tool_names() -> PackedStringArray:
	return PackedStringArray(["export_run"])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match tool:
		&"export_run":
			return _run_export(arguments)
	return McpResult.error(McpResult.UNSUPPORTED, "Unsupported export tool", "Use one of the registered export tools", {"tool": String(tool)})

func process_frame() -> void:
	if _active.is_empty():
		return
	if _poll_natural_completion():
		return
	if Time.get_ticks_msec() - int(_active["started_ms"]) >= int(_active["timeout_ms"]) and not bool(_active.get("timeout_termination_attempted", false)):
		_active["timeout_termination_attempted"] = true
		_terminate_active("timed_out")

func shutdown() -> void:
	if _active.is_empty():
		return
	if _poll_natural_completion():
		return
	var result := _terminate_active("cancelled")
	if not bool(result.get("ok", false)):
		push_error("Godot MCP export shutdown failed: %s" % result)
		_begin_shutdown_recovery()

func _run_export(arguments: Dictionary) -> Dictionary:
	var action_value: Variant = arguments.get("action", "start")
	if not action_value is String or not ["start", "status", "cancel"].has(String(action_value)):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export action is invalid", "Use start, status, or cancel")
	var action := String(action_value)
	if action != "start":
		return _control_export(action, arguments)
	if OS.get_name() == "Windows":
		return McpResult.error(McpResult.UNSUPPORTED, "Managed export starts are unsupported on Windows because Godot does not wait for process termination", "Export directly through the Godot editor on Windows")
	var unknown_keys: Array[String] = []
	for key in arguments:
		if not ["action", "preset_name", "output_path", "debug", "timeout_ms"].has(String(key)):
			unknown_keys.append(String(key))
	if not unknown_keys.is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "export_run received an unknown argument", "Use action, preset_name, output_path, debug, and timeout_ms", {"keys": unknown_keys.slice(0, 8)})
	var retained_owner: Variant = _retained_shutdown_owner()
	if retained_owner != null and retained_owner != self:
		return McpResult.error("EXPORT_BUSY", "An export from an unloaded plugin instance still owns native work", "Wait for native shutdown recovery before starting another export", {"status": "running", "native_work_running": true, "shutdown_recovery": true})
	if not _active.is_empty():
		return McpResult.error("EXPORT_BUSY", "An export operation is already running", "Wait for the active operation or cancel it", {"operation_id": _active["operation_id"], "status": "running", "native_work_running": true})

	var preset_value: Variant = arguments.get("preset_name")
	if not preset_value is String:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export preset name must be a string", "Provide the exact preset_name from export_get_presets")
	var preset_name := String(preset_value)
	if preset_name.is_empty() or preset_name.length() > MAX_PRESET_NAME_LENGTH:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export preset name is empty or too long", "Use a preset_name between 1 and 128 characters")
	var output_result := _validate_output_path(arguments.get("output_path"))
	if not bool(output_result.get("ok", false)):
		return output_result
	var debug_value: Variant = arguments.get("debug", false)
	if not debug_value is bool:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export debug flag must be a boolean", "Set debug to true or false")
	var timeout_value: Variant = arguments.get("timeout_ms", DEFAULT_TIMEOUT_MS)
	if typeof(timeout_value) != TYPE_INT and typeof(timeout_value) != TYPE_FLOAT:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export timeout must be an integer from 1000 through 600000", "Provide timeout_ms in milliseconds")
	var timeout_number := float(timeout_value)
	if not is_finite(timeout_number) or timeout_number != floor(timeout_number) or timeout_number < MIN_TIMEOUT_MS or timeout_number > MAX_TIMEOUT_MS:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export timeout must be an integer from 1000 through 600000", "Provide timeout_ms in milliseconds")
	var timeout_ms := int(timeout_number)

	var config_result := _load_presets_config()
	if not bool(config_result.get("ok", false)):
		return config_result
	var preset_result := _find_preset(config_result["metadata"], preset_name)
	if not bool(preset_result["found"]):
		if bool(config_result["truncated"]):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The export preset list exceeds the supported limit", "Use a preset within the first 128 configured presets")
		return McpResult.error(McpResult.NOT_FOUND, "The export preset was not found: %s" % preset_name, "Use an exact name from export_get_presets", {"preset_name": preset_name})

	var executable := OS.get_executable_path()
	var token := Crypto.new().generate_random_bytes(16)
	if token.size() != 16:
		return McpResult.error("EXPORT_ID_UNAVAILABLE", "Godot could not generate an export operation identifier", "Retry the export")
	var operation_id := token.hex_encode()
	var target_existed_before := FileAccess.file_exists(String(output_result["path"]))
	var process_arguments := PackedStringArray([
		"--headless",
		"--path",
		ProjectSettings.globalize_path("res://"),
		"--export-debug" if bool(debug_value) else "--export-release",
		preset_name,
		String(output_result["absolute"]),
	])
	var pid := OS.create_process(executable, process_arguments, false)
	if pid <= 0:
		return McpResult.error("EXPORT_LAUNCH_FAILED", "Godot could not launch the export process", "Check the editor executable and project permissions", {"preset_name": preset_name, "output_path": output_result["path"]})
	var preset: Dictionary = preset_result["preset"]
	var started_ms := Time.get_ticks_msec()
	_active = {
		"operation_id": operation_id,
		"pid": pid,
		"preset_name": preset_name,
		"platform": _metadata_string(preset, "platform"),
		"output_path": output_result["path"],
		"debug": bool(debug_value),
		"timeout_ms": timeout_ms,
		"started_ms": started_ms,
		"target_existed_before": target_existed_before,
		"timeout_termination_attempted": false,
	}
	return McpResult.ok({
		"operation_id": operation_id,
		"preset_name": preset_name,
		"platform": _metadata_string(preset, "platform"),
		"output_path": output_result["path"],
		"debug": bool(debug_value),
		"pid": pid,
		"status": "running",
		"completed": false,
		"elapsed_ms": 0,
		"timeout_ms": timeout_ms,
	})

func _control_export(action: String, arguments: Dictionary) -> Dictionary:
	for key in arguments:
		if not ["action", "operation_id"].has(String(key)):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "Export control received a start argument", "Use only action and operation_id for status or cancel", {"key": String(key)})
	var id_value: Variant = arguments.get("operation_id")
	if not id_value is String or not _is_operation_id(String(id_value)):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The export operation identifier is invalid", "Provide the opaque operation_id from export_run")
	var operation_id := String(id_value)
	if not _active.is_empty() and String(_active["operation_id"]) == operation_id:
		if _poll_natural_completion():
			return _terminal[operation_id]
		if action == "cancel":
			return _terminate_active("cancelled")
		if _active.has("termination_error"):
			return _active["termination_error"]
		return McpResult.ok(_running_summary())
	if _terminal.has(operation_id):
		return _terminal[operation_id]
	return McpResult.error(McpResult.NOT_FOUND, "The export operation was not found", "Use a current operation_id from export_run", {"operation_id": operation_id, "status": "not_found", "native_work_running": not _active.is_empty()})

func _running_summary() -> Dictionary:
	return {
		"operation_id": _active["operation_id"],
		"preset_name": _active["preset_name"],
		"platform": _active["platform"],
		"output_path": _active["output_path"],
		"debug": _active["debug"],
		"pid": _active["pid"],
		"status": "running",
		"completed": false,
		"elapsed_ms": Time.get_ticks_msec() - int(_active["started_ms"]),
		"timeout_ms": _active["timeout_ms"],
	}

func _poll_natural_completion() -> bool:
	var pid := int(_active["pid"])
	if OS.is_process_running(pid):
		return false
	var operation := _active
	var exit_code := OS.get_process_exit_code(pid)
	if exit_code < 0:
		_store_terminal(operation, McpResult.error("EXPORT_STATUS_UNAVAILABLE", "Godot could not read the completed export process status", "Inspect the native process state and export output", _terminal_details(operation, "failed", {"exit_code": exit_code})))
	else:
		_finish_natural(exit_code)
	return true

func _finish_natural(exit_code: int) -> void:
	var operation := _active
	if exit_code != 0:
		_store_terminal(operation, McpResult.error("EXPORT_EXIT_FAILED", "The export process exited with a nonzero status", "Inspect the Godot export output and preserve any partial artifacts", _terminal_details(operation, "failed", {"exit_code": exit_code})))
		return
	var path := String(operation["output_path"])
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		_store_terminal(operation, McpResult.error("EXPORT_ARTIFACT_MISSING", "The export process exited successfully without a readable primary artifact", "Check the preset output and project permissions", _terminal_details(operation, "failed", {"exit_code": exit_code, "file_error": FileAccess.get_open_error()})))
		return
	var bytes := file.get_length()
	file.close()
	if bytes <= 0:
		_store_terminal(operation, McpResult.error("EXPORT_ARTIFACT_MISSING", "The export process produced an empty primary artifact", "Check the preset output and export logs", _terminal_details(operation, "failed", {"exit_code": exit_code, "bytes": bytes})))
		return
	var data := _terminal_details(operation, "completed", {"exit_code": exit_code, "bytes": bytes, "target_existed_before": operation["target_existed_before"]})
	data["completed"] = true
	_store_terminal(operation, McpResult.ok(data))

func _terminate_active(status: String) -> Dictionary:
	var operation := _active
	var kill_error := OS.kill(int(operation["pid"]))
	if kill_error != OK:
		var failure := McpResult.error("EXPORT_TERMINATION_FAILED", "Godot could not terminate the owned export process", "Retry cancel while native work remains active", _terminal_details(operation, "running", {"requested_status": status, "kill_error": kill_error, "native_work_running": true}))
		_active["termination_error"] = failure
		return failure
	var result: Dictionary
	if status == "timed_out":
		result = McpResult.error(McpResult.TIMEOUT, "The export operation exceeded its timeout", "Start another export with a larger timeout_ms", _terminal_details(operation, status, {"native_work_running": false}))
	else:
		var data := _terminal_details(operation, status, {"native_work_running": false})
		data["completed"] = false
		result = McpResult.ok(data)
	_store_terminal(operation, result)
	return result
func _begin_shutdown_recovery() -> void:
	if _shutdown_recovery:
		return
	context = null
	var tree := Engine.get_main_loop() as SceneTree
	if tree == null:
		push_error("Godot MCP cannot retain export shutdown ownership because the SceneTree is unavailable; native process termination is unconfirmed")
		return
	_shutdown_recovery = true
	_shutdown_retry_ms = 50
	_shutdown_retry_attempts = 0
	_next_shutdown_retry_ms = Time.get_ticks_msec() + _shutdown_retry_ms
	tree.set_meta(SHUTDOWN_OWNER_META, self)
	tree.process_frame.connect(_shutdown_recovery_frame)

func _shutdown_recovery_frame() -> void:
	if _active.is_empty() or _poll_natural_completion():
		_end_shutdown_recovery()
		return
	var now := Time.get_ticks_msec()
	if now < _next_shutdown_retry_ms:
		return
	if _shutdown_retry_attempts >= MAX_SHUTDOWN_RETRIES:
		return
	_shutdown_retry_attempts += 1
	var result := _terminate_active("cancelled")
	if bool(result.get("ok", false)):
		_end_shutdown_recovery()
		return
	if _shutdown_retry_attempts >= MAX_SHUTDOWN_RETRIES:
		var operation := _active
		var exhausted := McpResult.error("EXPORT_TERMINATION_EXHAUSTED", "Godot could not terminate the owned export process after bounded retries", "Quit Godot and terminate the native PID manually if it does not exit", _terminal_details(operation, "running", {"native_work_running": true, "shutdown_recovery": true, "termination_retries": _shutdown_retry_attempts, "retry_exhausted": true}))
		_active["termination_error"] = exhausted
		push_error("Godot MCP export shutdown retries exhausted; ownership is retained while polling natural completion: %s" % exhausted)
		return
	_shutdown_retry_ms *= 2
	_next_shutdown_retry_ms = now + _shutdown_retry_ms

func _end_shutdown_recovery() -> void:
	var tree := Engine.get_main_loop() as SceneTree
	if tree != null:
		if tree.process_frame.is_connected(_shutdown_recovery_frame):
			tree.process_frame.disconnect(_shutdown_recovery_frame)
		if tree.has_meta(SHUTDOWN_OWNER_META) and tree.get_meta(SHUTDOWN_OWNER_META) == self:
			tree.remove_meta(SHUTDOWN_OWNER_META)
	_shutdown_recovery = false
	_shutdown_retry_attempts = 0

func _retained_shutdown_owner() -> Variant:
	var tree := Engine.get_main_loop() as SceneTree
	if tree == null or not tree.has_meta(SHUTDOWN_OWNER_META):
		return null
	return tree.get_meta(SHUTDOWN_OWNER_META)

func _terminal_details(operation: Dictionary, status: String, extra: Dictionary) -> Dictionary:
	var details := {
		"operation_id": operation["operation_id"],
		"preset_name": operation["preset_name"],
		"platform": operation["platform"],
		"output_path": operation["output_path"],
		"debug": operation["debug"],
		"pid": operation["pid"],
		"status": status,
		"completed": false,
		"elapsed_ms": Time.get_ticks_msec() - int(operation["started_ms"]),
		"timeout_ms": operation["timeout_ms"],
	}
	details.merge(extra, true)
	return details

func _store_terminal(operation: Dictionary, result: Dictionary) -> void:
	var operation_id := String(operation["operation_id"])
	_terminal[operation_id] = result
	_terminal_order.append(operation_id)
	while _terminal_order.size() > MAX_TERMINAL_RECORDS:
		_terminal.erase(_terminal_order.pop_front())
	_active = {}

func _is_operation_id(value: String) -> bool:
	if value.length() != 32:
		return false
	for character in value:
		if not "0123456789abcdef".contains(character):
			return false
	return true

func _load_presets_config() -> Dictionary:
	var path_result := MutationService.validate_path(PRESETS_PATH)
	if not bool(path_result.get("ok", false)):
		return path_result
	if not FileAccess.file_exists(PRESETS_PATH):
		return {"ok": true, "exists": false, "metadata": {}, "count": 0, "truncated": false}
	var file := FileAccess.open(PRESETS_PATH, FileAccess.READ)
	if file == null:
		var open_error := FileAccess.get_open_error()
		return McpResult.error(McpResult.INTERNAL_ERROR, "The export preset file could not be opened", "Check res://export_presets.cfg permissions and retry", {"path": PRESETS_PATH, "error": open_error})
	var file_bytes := file.get_length()
	file.close()
	if file_bytes > MAX_PRESETS_FILE_BYTES:
		return McpResult.error("FILE_SIZE_LIMIT", "The export preset file exceeds the parse limit", "Reduce res://export_presets.cfg below one MiB and retry", {"path": PRESETS_PATH, "bytes": file_bytes, "limit": MAX_PRESETS_FILE_BYTES})
	var config := ConfigFile.new()
	var load_error := config.load(PRESETS_PATH)
	if load_error != OK:
		return McpResult.error(McpResult.PARSE_ERROR, "The export preset file could not be parsed", "Fix res://export_presets.cfg and retry", {"path": PRESETS_PATH, "error": load_error})
	var metadata: Dictionary = {}
	var count := 0
	var sections := config.get_sections()
	sections.sort()
	for section in sections:
		if not section.begins_with("preset."):
			continue
		var suffix := section.substr("preset.".length())
		if suffix.is_empty() or not suffix.is_valid_int():
			continue
		var index := suffix.to_int()
		if index < 0 or metadata.has(index):
			continue
		count += 1
		var name_value: Variant = config.get_value(section, "name") if config.has_section_key(section, "name") else null
		if name_value is String and String(name_value).length() > MAX_PRESET_NAME_LENGTH:
			return McpResult.error(McpResult.PARSE_ERROR, "The export preset name exceeds the supported limit", "Rename the preset to 128 characters or fewer", {"section": section, "length": String(name_value).length()})
		if metadata.size() < MAX_PRESETS:
			metadata[index] = _read_metadata(config, section)
	return {"ok": true, "exists": true, "metadata": metadata, "count": count, "truncated": count > MAX_PRESETS}

func _read_metadata(config: ConfigFile, section: String) -> Dictionary:
	var metadata: Dictionary = {}
	for key in ["name", "platform", "custom_features", "include_filter", "exclude_filter"]:
		if not config.has_section_key(section, key):
			continue
		var value: Variant = config.get_value(section, key)
		if value is String:
			metadata[key] = String(value) if key == "name" else String(value).left(MAX_METADATA_TEXT_LENGTH)
	if config.has_section_key(section, "runnable"):
		var runnable: Variant = config.get_value(section, "runnable")
		if runnable is bool:
			metadata["runnable"] = runnable
	if config.has_section_key(section, "export_filter"):
		var export_filter: Variant = config.get_value(section, "export_filter")
		if export_filter is String:
			metadata["export_filter"] = String(export_filter).left(MAX_ENTRY_NAME_LENGTH)
		elif export_filter is int:
			metadata["export_filter"] = export_filter
	return metadata

func _find_preset(metadata: Dictionary, name: String) -> Dictionary:
	for value in metadata.values():
		if value is Dictionary and _metadata_string(value, "name") == name:
			return {"found": true, "preset": value}
	return {"found": false}

func _validate_output_path(value: Variant) -> Dictionary:
	if not value is String:
		return McpResult.error(McpResult.INVALID_PATH, "The export output path must be a string", "Use a canonical res:// or user:// path")
	var path := String(value).strip_edges()
	if path.length() > MAX_OUTPUT_PATH_LENGTH or not _is_canonical_output_path(path) or not MutationService.is_allowed_path(path):
		return McpResult.error(McpResult.INVALID_PATH, "The export output path is outside the allowed project locations", "Use a canonical non-root res:// or user:// path without aliases, traversal, or export_presets.cfg")
	var absolute := ProjectSettings.globalize_path(path)
	if absolute.is_empty():
		return McpResult.error(McpResult.INVALID_PATH, "Godot could not resolve the export output path", "Use a valid canonical res:// or user:// path")
	return {"ok": true, "path": path, "absolute": absolute}

func _is_canonical_output_path(path: String) -> bool:
	if path.is_empty() or path.to_utf8_buffer().has(0) or path.contains("\\"):
		return false
	var scheme := ""
	if path.begins_with("res://"):
		scheme = "res://"
	elif path.begins_with("user://"):
		scheme = "user://"
	else:
		return false
	var relative := path.substr(scheme.length())
	if relative.is_empty() or path.to_lower() == PRESETS_PATH:
		return false
	for segment in relative.split("/"):
		if segment.is_empty() or segment == "." or segment == "..":
			return false
	return true

func _metadata_string(metadata: Dictionary, key: String) -> String:
	var value: Variant = metadata.get(key, "")
	return String(value) if value is String else ""

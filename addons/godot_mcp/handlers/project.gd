@tool
class_name ProjectMcpHandler
extends McpHandler

const MAX_PATH_LENGTH := 512
const MAX_QUERY_LENGTH := 256
const MAX_SETTING_VALUE_LENGTH := 4096
const MAX_SETTING_ARRAY_ITEMS := 64
const MAX_SETTING_DEPTH := 8
const MAX_SETTING_TOTAL_ITEMS := 256
const MAX_SCAN_DEPTH := 32
const MAX_SCAN_RESULTS := 1000
const MAX_SCAN_DIRECTORIES := 4096
const MAX_SCAN_ENTRIES := 100000
const MAX_SEARCH_FILE_BYTES := 1024 * 1024
const MAX_SEARCH_TOTAL_BYTES := 16 * 1024 * 1024
const MAX_UID_TEXT_LENGTH := 64

var mutation: MutationService

func _init(value: McpContext) -> void:
	super(value)
	mutation = MutationService.new(value)

func tool_names() -> PackedStringArray:
	return PackedStringArray([
		"project_get_info",
		"project_list_files",
		"project_search_files",
	])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match String(tool):
		"project_get_info":
			return _project_get_info(arguments)
		"project_list_files":
			return _project_list_files(arguments)
		"project_search_files":
			return _project_search_files(arguments)
	return McpResult.error(McpResult.UNSUPPORTED, "The project handler does not support this tool", "Use one of the registered project tools", {"tool": String(tool)})

func _project_get_info(_arguments: Dictionary) -> Dictionary:
	var features: Variant = ProjectSettings.get_setting("application/config/features", PackedStringArray())
	var icon := String(ProjectSettings.get_setting("application/config/icon", ""))
	var icon_result := _metadata_path(icon, "application/config/icon")
	if not bool(icon_result.get("ok", false)):
		return icon_result
	var main_scene := String(ProjectSettings.get_setting("application/run/main_scene", ""))
	var main_scene_result := _metadata_path(main_scene, "application/run/main_scene")
	if not bool(main_scene_result.get("ok", false)):
		return main_scene_result
	var data := {
		"name": String(ProjectSettings.get_setting("application/config/name", "")).left(MAX_SETTING_VALUE_LENGTH),
		"description": String(ProjectSettings.get_setting("application/config/description", "")).left(MAX_SETTING_VALUE_LENGTH),
		"version": String(ProjectSettings.get_setting("application/config/version", "")).left(MAX_SETTING_VALUE_LENGTH),
		"icon": icon,
		"main_scene": main_scene,
		"features": _bounded_setting_value(features),
		"project_file": "res://project.godot",
		"project_path": ProjectSettings.globalize_path("res://"),
	}
	var config_version: Variant = _project_config_version()
	if config_version is int:
		data["config_version"] = config_version
	return McpResult.ok(data)

func _project_list_files(arguments: Dictionary) -> Dictionary:
	var options := _scan_options(arguments)
	if not bool(options.get("ok", false)):
		return options
	var values: Dictionary = options["data"]
	var after := ""
	if arguments.has("after"):
		var after_result := _string_argument(arguments, "after", "", MAX_PATH_LENGTH)
		if not bool(after_result.get("ok", false)):
			return after_result
		after = String(after_result["data"]["value"])
		var after_path_result := _validate_path(after, false)
		if not bool(after_path_result.get("ok", false)):
			return after_path_result
		var root_prefix := String(values["path"])
		if not root_prefix.ends_with("/"):
			root_prefix += "/"
		if not after.begins_with(root_prefix):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The continuation path is outside the requested root", "Use the next_cursor from a previous request with the same root", {"root": values["path"], "after": after})
	var scan := _scan_files(values["path"], values["recursive"], values["max_depth"], values["max_results"], after)
	if not bool(scan.get("ok", false)):
		return scan
	var data: Dictionary = scan["data"]
	return McpResult.ok({
		"root": values["path"],
		"recursive": values["recursive"],
		"max_depth": values["max_depth"],
		"files": data["files"],
		"count": data["files"].size(),
		"truncated": data["truncated"],
		"scan_incomplete": data["scan_incomplete"],
		"next_cursor": data["files"].back() if data["has_more"] and not data["files"].is_empty() else null,
	})

func _project_search_files(arguments: Dictionary) -> Dictionary:
	var query_result := _string_argument(arguments, "query", "", MAX_QUERY_LENGTH)
	if not bool(query_result.get("ok", false)):
		return query_result
	var query := String(query_result["data"]["value"])
	if query.is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The file search query is empty", "Provide at least one character to search for", {"argument": "query"})
	var case_result := _bool_argument(arguments, "case_sensitive", false)
	if not bool(case_result.get("ok", false)):
		return case_result
	var options := _scan_options(arguments)
	if not bool(options.get("ok", false)):
		return options
	var values: Dictionary = options["data"]
	var scan := _scan_files(values["path"], values["recursive"], values["max_depth"], values["max_results"])
	if not bool(scan.get("ok", false)):
		return scan
	var scan_data: Dictionary = scan["data"]
	var matches: Array[Dictionary] = []
	var unmatched_files: Array[String] = []
	var partial_files: Array[Dictionary] = []
	var skipped_files: Array[Dictionary] = []
	var truncated := bool(scan_data["truncated"])
	var scanned_files := 0
	var scanned_bytes := 0
	for path_value in scan_data["files"]:
		var remaining_bytes := MAX_SEARCH_TOTAL_BYTES - scanned_bytes
		if remaining_bytes <= 0:
			truncated = true
			break
		var file_result := _search_file(String(path_value), query, bool(case_result["data"]["value"]), remaining_bytes)
		if not bool(file_result.get("ok", false)):
			return file_result
		var file_data: Dictionary = file_result["data"]
		scanned_files += 1
		scanned_bytes += int(file_data.get("read_bytes", 0))
		if not bool(file_data["readable"]):
			skipped_files.append({
				"path": file_data["path"],
				"error": file_data["error"],
			})
			continue
		if bool(file_data["matched"]):
			matches.append(file_data["match"])
		else:
			unmatched_files.append(String(file_data["path"]))
		if bool(file_data["partial"]):
			partial_files.append(file_data["partial_metadata"])
	if scanned_bytes >= MAX_SEARCH_TOTAL_BYTES and (scanned_files < scan_data["files"].size() or not partial_files.is_empty()):
		truncated = true
	unmatched_files.sort()
	partial_files.sort_custom(Callable(self, "_sort_search_metadata"))
	skipped_files.sort_custom(Callable(self, "_sort_search_metadata"))
	return McpResult.ok({
		"root": values["path"],
		"query": query,
		"case_sensitive": case_result["data"]["value"],
		"matches": matches,
		"count": matches.size(),
		"scanned_files": scanned_files,
		"scanned_bytes": scanned_bytes,
		"unmatched_files": unmatched_files,
		"partial_files": partial_files,
		"skipped_files": skipped_files,
		"partial": not partial_files.is_empty() or not skipped_files.is_empty(),
		"truncated": truncated,
	})

func _scan_options(arguments: Dictionary) -> Dictionary:
	var path_result := _path_argument(arguments, "path", true, "res://")
	if not bool(path_result.get("ok", false)):
		return path_result
	var recursive_result := _bool_argument(arguments, "recursive", true)
	if not bool(recursive_result.get("ok", false)):
		return recursive_result
	var depth_result := _int_argument(arguments, "max_depth", 16, 0, MAX_SCAN_DEPTH)
	if not bool(depth_result.get("ok", false)):
		return depth_result
	var max_result := _int_argument(arguments, "max_results", 200, 1, MAX_SCAN_RESULTS)
	if not bool(max_result.get("ok", false)):
		return max_result
	return McpResult.ok({
		"path": path_result["data"]["path"],
		"recursive": recursive_result["data"]["value"],
		"max_depth": depth_result["data"]["value"],
		"max_results": max_result["data"]["value"],
	})

func _scan_files(path: String, recursive: bool, max_depth: int, max_results: int, after: String = "") -> Dictionary:
	var files: Array[String] = []
	var state := {"directories": 0, "entries": 0, "truncated": false}
	var walk_result := _walk_directory(path, 0, recursive, max_depth, max_results + 1, files, state, after)
	if not bool(walk_result.get("ok", false)):
		return walk_result
	files.sort()
	var has_more := files.size() > max_results
	if has_more:
		files.resize(max_results)
	return McpResult.ok({
		"files": files,
		"has_more": has_more,
		"scan_incomplete": bool(walk_result["data"]["truncated"]) or bool(state["truncated"]),
		"truncated": has_more or bool(walk_result["data"]["truncated"]) or bool(state["truncated"]),
	})

func _walk_directory(path: String, depth: int, recursive: bool, max_depth: int, max_results: int, files: Array[String], state: Dictionary, after: String) -> Dictionary:
	var path_result := _validate_path(path, true)
	if not bool(path_result.get("ok", false)):
		return path_result
	state["directories"] = int(state["directories"]) + 1
	if int(state["directories"]) > MAX_SCAN_DIRECTORIES:
		state["truncated"] = true
		return McpResult.ok({"truncated": true})
	var directory := DirAccess.open(path)
	if directory == null:
		return McpResult.error(McpResult.NOT_FOUND, "Cannot open project directory %s" % path, "Provide an existing res:// or user:// directory", {"path": path, "error": DirAccess.get_open_error()})
	var list_error: Error = directory.list_dir_begin()
	if list_error != OK:
		directory.list_dir_end()
		return McpResult.error(McpResult.INTERNAL_ERROR, "Cannot list project directory %s" % path, "Check the directory and project permissions", {"path": path, "error": list_error})
	var entries: Array[Dictionary] = []
	var entry_limit_hit := false
	var truncated := false
	while not bool(state["truncated"]):
		var entry := directory.get_next()
		if entry.is_empty():
			break
		state["entries"] = int(state["entries"]) + 1
		if int(state["entries"]) > MAX_SCAN_ENTRIES:
			entry_limit_hit = true
			break
		if entry == "." or entry == "..":
			continue
		entries.append({"name": entry, "is_dir": directory.current_is_dir()})
	directory.list_dir_end()
	entries.sort_custom(Callable(self, "_sort_directory_entries"))
	for item in entries:
		if files.size() >= max_results:
			break
		if bool(state["truncated"]):
			break
		var entry := String(item["name"])
		var child_path := path.path_join(entry)
		if child_path.length() > MAX_PATH_LENGTH:
			return McpResult.error(McpResult.INVALID_PATH, "The discovered project path is too long", "Use project files below the path length bound", {"path": child_path, "maximum": MAX_PATH_LENGTH})
		var child_result := _validate_path(child_path, true)
		if not bool(child_result.get("ok", false)):
			return child_result
		if bool(item["is_dir"]):
			if not recursive:
				continue
			if depth >= max_depth:
				truncated = true
				continue
			var nested := _walk_directory(child_path, depth + 1, recursive, max_depth, max_results, files, state, after)
			if not bool(nested.get("ok", false)):
				return nested
			truncated = truncated or bool(nested["data"]["truncated"])
		elif after.is_empty() or child_path > after:
			files.append(child_path)
	if entry_limit_hit:
		state["truncated"] = true
	return McpResult.ok({"truncated": truncated})

func _sort_directory_entries(left: Dictionary, right: Dictionary) -> bool:
	var left_key := String(left["name"]) + ("/" if left["is_dir"] else "")
	var right_key := String(right["name"]) + ("/" if right["is_dir"] else "")
	return left_key < right_key

func _project_config_version() -> Variant:
	var file := FileAccess.open("res://project.godot", FileAccess.READ)
	if file == null:
		return null
	var inspected_bytes := 0
	while not file.eof_reached() and inspected_bytes <= MAX_SETTING_VALUE_LENGTH:
		var line := file.get_line().strip_edges()
		inspected_bytes += line.to_utf8_buffer().size() + 1
		if line.begins_with("["):
			break
		if not line.begins_with("config_version="):
			continue
		var value := line.trim_prefix("config_version=").strip_edges()
		if value.is_valid_int() and int(value) >= 0:
			file.close()
			return int(value)
		break
	file.close()
	return null

func _search_file(path: String, query: String, case_sensitive: bool, remaining_bytes: int) -> Dictionary:
	var path_result := _validate_path(path, false)
	if not bool(path_result.get("ok", false)):
		return path_result
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return McpResult.ok({
			"path": path,
			"read_bytes": 0,
			"readable": false,
			"matched": false,
			"partial": true,
			"error": {
				"code": McpResult.INTERNAL_ERROR,
				"message": "Cannot open project file for search",
				"hint": "Check that the file still exists and is readable",
				"details": {"path": path, "error": FileAccess.get_open_error()},
			},
		})
	var file_length := int(file.get_length())
	var bytes_to_read := mini(mini(file_length, MAX_SEARCH_FILE_BYTES), remaining_bytes)
	var content_bytes := file.get_buffer(bytes_to_read)
	var read_error: Error = file.get_error()
	file.close()
	if read_error != OK:
		return McpResult.ok({
			"path": path,
			"read_bytes": bytes_to_read,
			"readable": false,
			"matched": false,
			"partial": true,
			"error": {
				"code": McpResult.PARSE_ERROR,
				"message": "Cannot read project file for search",
				"hint": "Check the file contents and permissions",
				"details": {"path": path, "error": read_error},
			},
		})
	var content := content_bytes.get_string_from_utf8()
	var needle := query if case_sensitive else query.to_lower()
	var path_value := path if case_sensitive else path.to_lower()
	var content_value := content if case_sensitive else content.to_lower()
	var match_types: Array[String] = []
	if path_value.contains(needle):
		match_types.append("path")
	if content_value.contains(needle):
		match_types.append("content")
	return McpResult.ok({
		"path": path,
		"read_bytes": bytes_to_read,
		"readable": true,
		"matched": not match_types.is_empty(),
		"match": {
			"path": path,
			"matches": match_types,
			"content_truncated": file_length > bytes_to_read,
		},
		"partial": file_length > bytes_to_read,
		"partial_metadata": {
			"path": path,
			"reason": "content_limit",
			"size_bytes": mini(file_length, bytes_to_read + 1),
			"read_bytes": bytes_to_read,
			"size_capped": file_length > bytes_to_read + 1,
		},
	})

func _sort_search_metadata(left: Dictionary, right: Dictionary) -> bool:
	return String(left.get("path", "")) < String(right.get("path", ""))

func _metadata_path(value: String, field: String) -> Dictionary:
	if value.is_empty():
		return McpResult.ok({"path": ""})
	if value.begins_with("uid://"):
		if value.length() > MAX_UID_TEXT_LENGTH or ResourceUID.text_to_id(value) <= 0:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The project metadata UID is invalid", "Use valid uid:// metadata text", {"field": field})
		return McpResult.ok({"path": value})
	var path_result := _validate_path(value, false)
	if not bool(path_result.get("ok", false)):
		return McpResult.error(McpResult.INVALID_PATH, "The project metadata path is invalid", "Use a valid res:// or user:// metadata path", {"field": field, "path": value, "error": path_result.get("error", {})})
	return path_result

func _path_argument(arguments: Dictionary, name: String, allow_root: bool, default_value: String = "") -> Dictionary:
	var path_result := _string_argument(arguments, name, default_value, MAX_PATH_LENGTH)
	if not bool(path_result.get("ok", false)):
		return path_result
	return _validate_path(String(path_result["data"]["value"]), allow_root)

func _validate_path(path: String, allow_root: bool) -> Dictionary:
	if path.length() > MAX_PATH_LENGTH:
		return McpResult.error(McpResult.INVALID_PATH, "The project path is too long", "Use a path with at most 512 characters", {"path_length": path.length(), "maximum": MAX_PATH_LENGTH})
	var validation := MutationService.validate_path(path, allow_root)
	if not bool(validation.get("ok", false)):
		return validation
	return McpResult.ok({"path": validation["value"]})

func _string_argument(arguments: Dictionary, name: String, default_value: String, maximum: int) -> Dictionary:
	var value: Variant = arguments.get(name, default_value)
	if not value is String:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument must be a string" % name, "Provide a string value", {"argument": name})
	var text := String(value)
	if text.length() > maximum:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument is too long" % name, "Use at most %d characters" % maximum, {"argument": name, "length": text.length(), "maximum": maximum})
	return McpResult.ok({"value": text})

func _bool_argument(arguments: Dictionary, name: String, default_value: bool) -> Dictionary:
	var value: Variant = arguments.get(name, default_value)
	if not value is bool:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument must be a boolean" % name, "Provide true or false", {"argument": name})
	return McpResult.ok({"value": bool(value)})

func _int_argument(arguments: Dictionary, name: String, default_value: int, minimum: int, maximum: int) -> Dictionary:
	var value: Variant = arguments.get(name, default_value)
	if not value is int and not value is float:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument must be an integer" % name, "Provide a bounded integer value", {"argument": name})
	var number := float(value)
	if not is_finite(number) or number != floor(number) or number < minimum or number > maximum:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument is outside its allowed integer range" % name, "Use a finite whole value from %d through %d" % [minimum, maximum], {"argument": name, "minimum": minimum, "maximum": maximum})
	return McpResult.ok({"value": int(number)})

func _bounded_setting_value(value: Variant) -> Variant:
	return _bounded_setting_value_inner(value, 0, {"total_items": 0})

func _bounded_setting_value_inner(value: Variant, depth: int, state: Dictionary) -> Variant:
	state["total_items"] = int(state["total_items"]) + 1
	if depth > MAX_SETTING_DEPTH or int(state["total_items"]) > MAX_SETTING_TOTAL_ITEMS:
		return "[truncated]"
	if value is float and not is_finite(float(value)):
		return {"value": null, "truncated": true, "reason": "non_finite_number"}
	if value is String:
		var text := String(value)
		return text if text.length() <= MAX_SETTING_VALUE_LENGTH else text.left(MAX_SETTING_VALUE_LENGTH) + "[truncated]"
	if value is Array:
		var output: Array = []
		var count := mini(value.size(), MAX_SETTING_ARRAY_ITEMS)
		for index in range(count):
			output.append(_bounded_setting_value_inner(value[index], depth + 1, state))
		if value.size() > count:
			output.append("[truncated]")
		return output
	if value is Dictionary:
		var output: Dictionary = {}
		var keys: Array = value.keys()
		keys.sort()
		var count := mini(keys.size(), MAX_SETTING_ARRAY_ITEMS)
		for index in range(count):
			var key: Variant = keys[index]
			output[String(key)] = _bounded_setting_value_inner(value[key], depth + 1, state)
		if keys.size() > count:
			output["[truncated]"] = true
		return output
	if value is PackedByteArray or value is PackedInt32Array or value is PackedInt64Array or value is PackedFloat32Array or value is PackedFloat64Array or value is PackedStringArray or value is PackedVector2Array or value is PackedVector3Array or value is PackedColorArray:
		var packed_output: Array = []
		var packed_count := mini(value.size(), MAX_SETTING_ARRAY_ITEMS)
		for index in range(packed_count):
			packed_output.append(_bounded_setting_value_inner(value[index], depth + 1, state))
		if value.size() > packed_count:
			packed_output.append("[truncated]")
		return packed_output
	if value is Vector2 or value is Vector2i or value is Vector3 or value is Vector3i or value is Vector4 or value is Vector4i or value is Rect2 or value is Rect2i or value is Transform2D or value is Transform3D or value is Basis or value is Quaternion or value is AABB or value is Plane or value is Projection or value is Color or value is NodePath:
		return _bounded_setting_value_inner(McpTypeCodec.encode(value), depth, state)
	if value is Resource:
		return McpTypeCodec.encode(value)
	return value

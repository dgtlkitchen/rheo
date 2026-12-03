@tool
class_name McpScriptHandler
extends McpHandler

const MAX_PATH_LENGTH := 512
const MAX_SCRIPT_BYTES := 1024 * 1024
const MAX_EDIT_BYTES := 64 * 1024
const MAX_EDIT_LINE := 100000
const MAX_EDIT_COLUMN := 65536
var _mutation_service: MutationService

func tool_names() -> PackedStringArray:
	return PackedStringArray([
		"script_read",
		"script_create",
		"script_edit",
		"script_validate",
	])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match String(tool):
		"script_read": return _read(arguments)
		"script_create": return _create(arguments)
		"script_edit": return _edit(arguments)
		"script_validate": return _validate(arguments)
	return McpResult.error(McpResult.UNSUPPORTED, "The script handler does not support this tool", "Use one of the script tool names", {"tool": String(tool)})

func _read(arguments: Dictionary) -> Dictionary:
	var path := String(arguments.get("path", ""))
	var path_result := _validate_script_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = String(path_result["value"])
	var file_result := _read_source(path, "read")
	if not bool(file_result.get("ok", false)):
		return file_result
	return McpResult.ok({
		"path": path,
		"content": file_result["text"],
		"byte_length": file_result["bytes"].size(),
	})

func _create(arguments: Dictionary) -> Dictionary:
	var path := String(arguments.get("path", ""))
	var path_result := _validate_script_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = String(path_result["value"])
	var mutation_context_result := _validate_mutation_context()
	if not bool(mutation_context_result.get("ok", false)):
		return mutation_context_result
	var content := String(arguments.get("content", ""))
	var content_bytes := content.to_utf8_buffer()
	if content_bytes.size() > MAX_SCRIPT_BYTES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The script content exceeds the bounded file size", "Use a script smaller than 1 MiB", {"path": path, "byte_length": content_bytes.size(), "maximum_bytes": MAX_SCRIPT_BYTES})
	var overwrite := bool(arguments.get("overwrite", false))
	if FileAccess.file_exists(path) and not overwrite:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The script file already exists", "Set overwrite to true to replace the existing script", {"path": path})
	var mutation_result := _mutation_service.write_file(path, content, "Create script")
	if not bool(mutation_result.get("ok", false)):
		return mutation_result
	return McpResult.ok({"path": path, "content": content, "byte_length": content_bytes.size(), "mutation": mutation_result.get("data", {})})

func _edit(arguments: Dictionary) -> Dictionary:
	var path := String(arguments.get("path", ""))
	var path_result := _validate_script_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = String(path_result["value"])
	var mutation_context_result := _validate_mutation_context()
	if not bool(mutation_context_result.get("ok", false)):
		return mutation_context_result
	var file_result := _read_source(path, "edit")
	if not bool(file_result.get("ok", false)):
		return file_result
	var source := String(file_result["text"])
	var start_line_result := _integer_argument(arguments, "start_line", 0, 1, MAX_EDIT_LINE)
	if not bool(start_line_result.get("ok", false)):
		return start_line_result
	var start_line: int = start_line_result["value"]
	var start_column_result := _integer_argument(arguments, "start_column", -1, 0, MAX_EDIT_COLUMN)
	if not bool(start_column_result.get("ok", false)):
		return start_column_result
	var start_column: int = start_column_result["value"]
	var end_line_result := _integer_argument(arguments, "end_line", 0, 1, MAX_EDIT_LINE)
	if not bool(end_line_result.get("ok", false)):
		return end_line_result
	var end_line: int = end_line_result["value"]
	var end_column_result := _integer_argument(arguments, "end_column", -1, 0, MAX_EDIT_COLUMN)
	if not bool(end_column_result.get("ok", false)):
		return end_column_result
	var end_column: int = end_column_result["value"]
	var old_text := String(arguments.get("old_text", ""))
	var new_text := String(arguments.get("new_text", ""))
	if old_text.is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit text is empty", "Provide the exact non-empty old_text value", {"path": path})
	var old_bytes := old_text.to_utf8_buffer()
	var new_bytes := new_text.to_utf8_buffer()
	if old_bytes.size() > MAX_EDIT_BYTES or new_bytes.size() > MAX_EDIT_BYTES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit text exceeds the bounded edit size", "Keep old_text and new_text below 64 KiB", {"path": path, "maximum_bytes": MAX_EDIT_BYTES})
	var start_result := _line_column_offset(source, start_line, start_column)
	if not bool(start_result.get("ok", false)):
		return start_result
	var end_result := _line_column_offset(source, end_line, end_column)
	if not bool(end_result.get("ok", false)):
		return end_result
	var start_offset := int(start_result["offset"])
	var end_offset := int(end_result["offset"])
	if start_offset > end_offset:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit range is reversed", "Set the start position before the end position", {"path": path, "start_line": start_line, "start_column": start_column, "end_line": end_line, "end_column": end_column})
	var actual_text := source.substr(start_offset, end_offset - start_offset)
	if actual_text != old_text:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit range does not contain old_text", "Read the current script and retry with an exact range and text", {"path": path, "start_line": start_line, "start_column": start_column, "end_line": end_line, "end_column": end_column, "expected_length": old_text.length(), "actual_length": actual_text.length()})
	var updated_source := source.substr(0, start_offset) + new_text + source.substr(end_offset)
	if updated_source.to_utf8_buffer().size() > MAX_SCRIPT_BYTES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edited script exceeds the bounded file size", "Keep the resulting script smaller than 1 MiB", {"path": path, "maximum_bytes": MAX_SCRIPT_BYTES})
	var mutation_result := _mutation_service.write_file(path, updated_source, "Edit script")
	if not bool(mutation_result.get("ok", false)):
		return mutation_result
	return McpResult.ok({"path": path, "content": updated_source, "byte_length": updated_source.to_utf8_buffer().size(), "mutation": mutation_result.get("data", {})})

func _validate(arguments: Dictionary) -> Dictionary:
	var path := String(arguments.get("path", ""))
	var script_result := _load_gdscript(path, "validate")
	if not bool(script_result.get("ok", false)):
		return script_result
	path = String(script_result["path"])
	var script: GDScript = script_result["script"]
	var reload_error: Error = script.reload(true)
	var source := script.get_source_code()
	var source_bytes := source.to_utf8_buffer()
	if source_bytes.size() > MAX_SCRIPT_BYTES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The loaded script exceeds the bounded source size", "Use a script smaller than 1 MiB", {"path": path, "source_bytes": source_bytes.size(), "maximum_bytes": MAX_SCRIPT_BYTES})
	if reload_error != OK:
		return McpResult.error(McpResult.PARSE_ERROR, "Godot could not reload the script %s" % path, "Fix the parser error before using the script", {"path": path, "resource_type": script.get_class(), "reload_error": reload_error, "source_bytes": source_bytes.size()})
	return McpResult.ok({
		"path": path,
		"valid": true,
		"resource_type": script.get_class(),
		"reload_error": reload_error,
		"source_bytes": source_bytes.size(),
		"method_count": script.get_script_method_list().size(),
	})

func _validate_script_path(path: String) -> Dictionary:
	var path_result := MutationService.validate_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	if path.length() > MAX_PATH_LENGTH:
		return McpResult.error(McpResult.INVALID_PATH, "The script path is outside the allowed project locations", "Use a res:// or user:// path without parent traversal", {"path": path})
	if not path.ends_with(".gd"):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The script path does not use the GDScript extension", "Use a path that ends with .gd", {"path": path})
	return {"ok": true, "value": path_result["value"]}

func _read_source(path: String, operation: String, maximum_bytes: int = MAX_SCRIPT_BYTES) -> Dictionary:
	var path_result := MutationService.validate_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = String(path_result["value"])
	if DirAccess.dir_exists_absolute(ProjectSettings.globalize_path(path)):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "Cannot %s the script directory %s" % [operation, path], "Provide a GDScript file path", {"path": path})
	if not FileAccess.file_exists(path):
		return McpResult.error(McpResult.NOT_FOUND, "Cannot %s the missing script file %s" % [operation, path], "Provide an existing .gd file", {"path": path})
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return McpResult.error(McpResult.INTERNAL_ERROR, "Cannot open the script file %s for %s" % [path, operation], "Check the file permissions", {"path": path, "error": FileAccess.get_open_error()})
	var length := file.get_length()
	if length < 0 or length > maximum_bytes:
		file.close()
		return {"ok": false, "oversized": true, "limit_reason": "byte_budget" if maximum_bytes < MAX_SCRIPT_BYTES else "file_byte_budget", "error": {"code": McpResult.INVALID_ARGUMENT, "message": "The script file exceeds the bounded read size", "hint": "Use a script within the active byte budget", "details": {"path": path, "byte_length": length, "maximum_bytes": maximum_bytes}}}
	var bytes := file.get_buffer(length)
	var read_error: Error = file.get_error()
	file.close()
	if read_error != OK or bytes.size() != length:
		return McpResult.error(McpResult.INTERNAL_ERROR, "The script file %s returned an incomplete read" % path, "Retry after checking the file contents and permissions", {"path": path, "error": read_error, "expected_bytes": length, "actual_bytes": bytes.size()})
	var text := bytes.get_string_from_utf8()
	if text.to_utf8_buffer() != bytes:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The script file %s is not valid UTF-8" % path, "Save the GDScript source as UTF-8", {"path": path, "byte_length": bytes.size()})
	return {"ok": true, "text": text, "bytes": bytes}

func _integer_argument(arguments: Dictionary, name: String, default_value: int, minimum: int, maximum: int) -> Dictionary:
	var raw_value: Variant = arguments.get(name, default_value)
	if not raw_value is int and not raw_value is float:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument is not a JSON number" % name, "Provide a finite whole JSON number", {"field": name})
	var integer_value: int
	if raw_value is float:
		var number_value: float = raw_value
		if not is_finite(number_value) or floor(number_value) != number_value:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument is not a finite whole JSON number" % name, "Provide a finite whole JSON number", {"field": name})
		if number_value < minimum or number_value > maximum:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument is outside the supported range" % name, "Use a value from %d through %d" % [minimum, maximum], {"field": name, "minimum": minimum, "maximum": maximum})
		integer_value = int(number_value)
	else:
		integer_value = raw_value
	if integer_value < minimum or integer_value > maximum:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The %s argument is outside the supported range" % name, "Use a value from %d through %d" % [minimum, maximum], {"field": name, "minimum": minimum, "maximum": maximum})
	return {"ok": true, "value": integer_value}

func _line_column_offset(source: String, line: int, column: int) -> Dictionary:
	if line < 1 or line > MAX_EDIT_LINE or column < 0 or column > MAX_EDIT_COLUMN:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit position is invalid", "Use a one-based line and zero-based column", {"line": line, "column": column})
	var current_line := 1
	var offset := 0
	while current_line < line:
		var newline := source.find("\n", offset)
		if newline < 0:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit line is outside the script", "Use a line from the current script", {"line": line, "column": column})
		offset = newline + 1
		current_line += 1
	var line_end := source.find("\n", offset)
	if line_end < 0:
		line_end = source.length()
	if column > line_end - offset:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edit column is outside the script line", "Use a column at or before the line ending", {"line": line, "column": column, "line_length": line_end - offset})
	return {"ok": true, "offset": offset + column}

func _validate_mutation_context() -> Dictionary:
	if context == null or context.undo_redo == null:
		return McpResult.error(McpResult.INTERNAL_ERROR, "The editor mutation context is unavailable", "Open the Godot editor before changing scripts")
	if _mutation_service == null:
		_mutation_service = MutationService.new(context)
	return {"ok": true}

func _load_gdscript(path: String, operation: String) -> Dictionary:
	var path_result := _validate_script_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = String(path_result["value"])
	var source_result := _read_source(path, operation + " source")
	if not bool(source_result.get("ok", false)):
		return source_result
	var loaded: Resource = ResourceLoader.load(path, "Script", ResourceLoader.CACHE_MODE_IGNORE)
	if loaded == null:
		return McpResult.error(McpResult.PARSE_ERROR, "Godot could not load the script resource %s" % path, "Fix parser errors before using the script resource", {"path": path, "resource_type": "GDScript"})
	if not loaded is GDScript:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The resource at %s is not a GDScript" % path, "Use a .gd resource that Godot loads as GDScript", {"path": path, "resource_type": loaded.get_class()})
	return {"ok": true, "path": path, "script": loaded, "source_bytes": source_result["bytes"].size()}

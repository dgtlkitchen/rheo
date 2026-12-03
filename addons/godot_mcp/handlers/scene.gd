@tool
class_name McpSceneHandler
extends McpHandler

const DEFAULT_TREE_DEPTH := 16
const DEFAULT_TREE_NODES := 1024
const MAX_TREE_DEPTH := 32
const MAX_TREE_NODES := 4096
const MAX_PATH_LENGTH := 512
var mutation: MutationService

func _init(value: McpContext) -> void:
	super(value)
	mutation = MutationService.new(value)

func tool_names() -> PackedStringArray:
	return PackedStringArray([
		"scene_get_tree",
		"scene_open",
		"scene_save",
		"scene_play",
		"scene_stop",
	])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match String(tool):
		"scene_get_tree":
			return _get_tree(arguments)
		"scene_open":
			return _open(arguments)
		"scene_save":
			return _save(arguments)
		"scene_play":
			return _play(arguments)
		"scene_stop":
			return _stop(arguments)
	return McpResult.error(McpResult.UNSUPPORTED, "The scene handler does not support the requested tool", "Use one of the registered scene tools", {"tool": String(tool)})

func _get_tree(arguments: Dictionary) -> Dictionary:
	var root_result := _current_root("scene_get_tree")
	if not bool(root_result.get("ok", false)):
		return root_result
	var depth_result := _bounded_int(arguments, "max_depth", "scene_get_tree", DEFAULT_TREE_DEPTH, 0, MAX_TREE_DEPTH)
	if not bool(depth_result.get("ok", false)):
		return depth_result
	var node_limit_result := _bounded_int(arguments, "max_nodes", "scene_get_tree", DEFAULT_TREE_NODES, 1, MAX_TREE_NODES)
	if not bool(node_limit_result.get("ok", false)):
		return node_limit_result
	var state := {"count": 0, "truncated": false}
	var tree: Node = root_result["root"]
	var serialized := _serialize_node(tree, tree, 0, int(depth_result["value"]), int(node_limit_result["value"]), state)
	return McpResult.ok({
		"scene_path": tree.scene_file_path,
		"node_count": state["count"],
		"truncated": state["truncated"],
		"tree": serialized,
	})

func _open(arguments: Dictionary) -> Dictionary:
	var editor_result := _require_editor("scene_open")
	if not bool(editor_result.get("ok", false)):
		return editor_result
	var path_result := _resource_path_argument(arguments, "path", "scene_open")
	if not bool(path_result.get("ok", false)):
		return path_result
	var path := String(path_result["value"])
	var scene_result := _load_scene(path, "scene_open", false)
	if not bool(scene_result.get("ok", false)):
		return scene_result
	if arguments.has("inherited") and not arguments["inherited"] is bool:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "scene_open inherited must be a boolean", "Provide true or false", {"argument": "inherited"})
	var inherited := bool(arguments.get("inherited", false))
	context.editor.open_scene_from_path(path, inherited)
	return McpResult.ok({"path": path, "inherited": inherited})

func _save(arguments: Dictionary) -> Dictionary:
	var root_result := _current_root("scene_save")
	if not bool(root_result.get("ok", false)):
		return root_result
	var path_result := _scene_path_argument(arguments, "path", "scene_save", true)
	if not bool(path_result.get("ok", false)):
		return path_result
	var root: Node = root_result["root"]
	var path := String(path_result["value"])
	if path.is_empty():
		path = root.scene_file_path
		if path.is_empty():
			return McpResult.error(McpResult.INVALID_PATH, "scene_save has no destination path for the unsaved scene", "Provide path for an unsaved edited scene")
		var current_path_result := _validate_scene_path(path, "scene_save", "path")
		if not bool(current_path_result.get("ok", false)):
			return current_path_result
	return mutation.save_scene(root, path)

func _play(arguments: Dictionary) -> Dictionary:
	var editor_result := _require_editor("scene_play")
	if not bool(editor_result.get("ok", false)):
		return editor_result
	var path_result := _resource_path_argument(arguments, "scene_path", "scene_play", true)
	if not bool(path_result.get("ok", false)):
		return path_result
	var path := String(path_result["value"])
	if path.is_empty():
		var root_result := _current_root("scene_play")
		if not bool(root_result.get("ok", false)):
			return root_result
		var current_path := String(root_result["root"].scene_file_path)
		if current_path.is_empty():
			return McpResult.error(McpResult.INVALID_PATH, "scene_play cannot play the unsaved current scene", "Save the edited scene or provide scene_path")
		var current_path_result := _validate_resource_path(current_path, "scene_play", "scene_path")
		if not bool(current_path_result.get("ok", false)):
			return current_path_result
		context.editor.play_current_scene()
		return McpResult.ok({"playing": true, "scene_path": current_path_result["value"]})
	var scene_result := _load_scene(path, "scene_play", true)
	if not bool(scene_result.get("ok", false)):
		return scene_result
	context.editor.play_custom_scene(path)
	return McpResult.ok({"playing": true, "scene_path": path})

func _stop(_arguments: Dictionary) -> Dictionary:
	var editor_result := _require_editor("scene_stop")
	if not bool(editor_result.get("ok", false)):
		return editor_result
	context.editor.stop_playing_scene()
	return McpResult.ok({"playing": false})

func _require_editor(operation: String) -> Dictionary:
	if context == null or context.editor == null:
		return McpResult.error(McpResult.INTERNAL_ERROR, "%s cannot access the Godot editor interface" % operation, "Run the tool from an active Godot editor")
	return {"ok": true}

func _current_root(operation: String) -> Dictionary:
	var editor_result := _require_editor(operation)
	if not bool(editor_result.get("ok", false)):
		return editor_result
	var root := context.editor.get_edited_scene_root()
	if root == null or not is_instance_valid(root):
		return McpResult.error(McpResult.NOT_FOUND, "%s has no edited scene root" % operation, "Open or create a scene before using this operation")
	return {"ok": true, "root": root}

func _resource_path_argument(arguments: Dictionary, key: String, operation: String, optional: bool = false) -> Dictionary:
	if optional and not arguments.has(key):
		return {"ok": true, "value": ""}
	var value_result := _string_argument(arguments, key, operation, false, MAX_PATH_LENGTH)
	if not bool(value_result.get("ok", false)):
		return value_result
	return _validate_resource_path(String(value_result["value"]), operation, key)

func _scene_path_argument(arguments: Dictionary, key: String, operation: String, optional: bool = false) -> Dictionary:
	var path_result := _resource_path_argument(arguments, key, operation, optional)
	if not bool(path_result.get("ok", false)) or String(path_result.get("value", "")).is_empty():
		return path_result
	return _validate_scene_extension(String(path_result["value"]), operation, key)

func _validate_scene_path(path: String, operation: String, key: String) -> Dictionary:
	var path_result := _validate_resource_path(path, operation, key)
	if not bool(path_result.get("ok", false)):
		return path_result
	return _validate_scene_extension(String(path_result["value"]), operation, key)

func _validate_resource_path(path: String, operation: String, key: String) -> Dictionary:
	if path.is_empty() or path.length() > MAX_PATH_LENGTH:
		return McpResult.error(McpResult.INVALID_PATH, "%s %s has an invalid length" % [operation, key], "Use a bounded res:// or user:// resource path", {"argument": key, "maximum": MAX_PATH_LENGTH})
	var path_result := MutationService.validate_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	var normalized_path := String(path_result["value"])
	return {"ok": true, "value": normalized_path}

func _validate_scene_extension(path: String, operation: String, key: String) -> Dictionary:
	var normalized_path := path
	if normalized_path.get_extension() != "tscn" and normalized_path.get_extension() != "scn":
		return McpResult.error(McpResult.INVALID_PATH, "%s %s is not a supported scene path: %s" % [operation, key, normalized_path], "Use a path ending in .tscn or .scn", {"argument": key, "path": normalized_path, "supported_extensions": ["tscn", "scn"]})
	return {"ok": true, "value": normalized_path}

func _string_argument(arguments: Dictionary, key: String, operation: String, allow_empty: bool, max_length: int) -> Dictionary:
	var value: Variant = arguments.get(key, null)
	if not value is String:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "%s %s must be a string" % [operation, key], "Provide a bounded string value", {"argument": key})
	var text := String(value)
	if (not allow_empty and text.is_empty()) or text.length() > max_length:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "%s %s has an invalid length" % [operation, key], "Provide a non-empty bounded string value", {"argument": key, "max_length": max_length})
	return {"ok": true, "value": text}

func _bounded_int(arguments: Dictionary, key: String, operation: String, default_value: int, minimum: int, maximum: int) -> Dictionary:
	if not arguments.has(key):
		return {"ok": true, "value": default_value}
	var value: Variant = arguments[key]
	var number: float
	if value is int:
		number = float(value)
	elif value is float:
		number = value
	else:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "%s %s must be an integer" % [operation, key], "Provide a bounded integer value", {"argument": key})
	if is_nan(number) or is_inf(number) or number != floor(number) or number < minimum or number > maximum:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "%s %s is outside its allowed range" % [operation, key], "Provide an integer within the documented bounds", {"argument": key, "minimum": minimum, "maximum": maximum})
	return {"ok": true, "value": int(number)}

func _load_scene(path: String, operation: String, require_instantiable: bool) -> Dictionary:
	var resource: Resource = ResourceLoader.load(path)
	if resource == null:
		return McpResult.error(McpResult.NOT_FOUND, "%s could not load scene resource: %s" % [operation, path], "Provide an existing PackedScene resource under res:// or user://", {"path": path})
	if not resource is PackedScene:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "%s resource is not a PackedScene: %s" % [operation, path], "Provide a scene resource with a PackedScene type", {"path": path, "resource_type": resource.get_class()})
	var scene := resource as PackedScene
	if require_instantiable and not scene.can_instantiate():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "%s PackedScene cannot instantiate: %s" % [operation, path], "Provide a PackedScene with a valid root node", {"path": path})
	return {"ok": true, "scene": scene}

func _serialize_node(root: Node, node: Node, depth: int, max_depth: int, max_nodes: int, state: Dictionary) -> Dictionary:
	if int(state["count"]) >= max_nodes:
		state["truncated"] = true
		return {}
	state["count"] = int(state["count"]) + 1
	var output: Dictionary = {
		"name": String(node.name),
		"type": node.get_class(),
		"path": "." if node == root else String(root.get_path_to(node)),
	}
	if node.owner != null and is_instance_valid(node.owner):
		output["owner"] = String(root.get_path_to(node.owner)) if node.owner == root or root.is_ancestor_of(node.owner) else null
	if depth >= max_depth:
		if node.get_child_count() > 0:
			state["truncated"] = true
			output["children_truncated"] = true
		return output
	var children: Array = []
	for child in node.get_children():
		if int(state["count"]) >= max_nodes:
			state["truncated"] = true
			break
		children.append(_serialize_node(root, child, depth + 1, max_depth, max_nodes, state))
	if not children.is_empty():
		output["children"] = children
	return output

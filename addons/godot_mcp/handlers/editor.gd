@tool
class_name McpEditorHandler
extends McpHandler

const ENTRY_METHOD := "mcp_execute"
const MAX_OPEN_SCENES := 128
const MAX_SELECTED_NODES := 256
const MAX_SCREENSHOT_BYTES := 2 * 1024 * 1024
const MAX_SCRIPT_ARGUMENTS := 32
const MAX_SCRIPT_PATH_LENGTH := 1024
const SCRIPT_RESULT_LIMIT := "SCRIPT_RESULT_LIMIT"
const SCRIPT_RESULT_INVALID := "SCRIPT_RESULT_INVALID"
const MAX_SCRIPT_RESULT_DEPTH := 4
const MAX_SCRIPT_RESULT_ITEMS := 256
const MAX_SCRIPT_RESULT_STRING_BYTES := 64 * 1024
const MAX_SCRIPT_RESULT_BYTES := 256 * 1024
const SCRIPT_METHOD_FLAG_VARARG := 16
const SCRIPT_METHOD_FLAG_STATIC := 32
var _rendered_frame := 0
var _pending_view_transforms: Dictionary = {}

func _init(value: McpContext) -> void:
	super(value)
	RenderingServer.frame_post_draw.connect(_on_frame_post_draw)

func tool_names() -> PackedStringArray:
	return PackedStringArray([
		"editor_get_state",
		"editor_capture_screenshot",
		"editor_frame_nodes",
		"editor_set_view",
		"editor_get_errors",
		"editor_clear_errors",
		"editor_execute_script",
		"editor_reload_project",
	])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match String(tool):
		"editor_get_state":
			return _get_state()
		"editor_capture_screenshot":
			return _capture_screenshot(arguments)
		"editor_frame_nodes":
			return _frame_nodes(arguments)
		"editor_set_view":
			return _set_view(arguments)
		"editor_get_errors":
			return _get_errors(arguments)
		"editor_clear_errors":
			return _clear_errors()
		"editor_execute_script":
			return _execute_script(arguments)
		"editor_reload_project":
			return _reload_project(arguments)
	return McpResult.error(McpResult.UNSUPPORTED, "The editor handler does not support this tool", "Use one of the advertised editor tools", {"tool": String(tool)})

func shutdown() -> void:
	if RenderingServer.frame_post_draw.is_connected(_on_frame_post_draw):
		RenderingServer.frame_post_draw.disconnect(_on_frame_post_draw)

func _get_state() -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var root := context.editor.get_edited_scene_root()
	var root_data: Variant = null
	if root != null and is_instance_valid(root):
		root_data = _node_info(root)
	var open_scenes: Array[String] = []
	var open_scene_values: PackedStringArray = context.editor.get_open_scenes()
	for index in range(mini(open_scene_values.size(), MAX_OPEN_SCENES)):
		open_scenes.append(String(open_scene_values[index]).left(1024))
	var open_scenes_truncated := open_scene_values.size() > MAX_OPEN_SCENES
	var unsaved_scene_values: PackedStringArray = context.editor.get_unsaved_scenes()
	var unsaved_scenes: Array[String] = []
	for index in range(mini(unsaved_scene_values.size(), MAX_OPEN_SCENES)):
		unsaved_scenes.append(String(unsaved_scene_values[index]).left(1024))
	var script_editor := context.editor.get_script_editor()
	var unsaved_script_values: PackedStringArray = script_editor.get_unsaved_files()
	var unsaved_scripts: Array[String] = []
	for index in range(mini(unsaved_script_values.size(), MAX_OPEN_SCENES)):
		unsaved_scripts.append(String(unsaved_script_values[index]).left(1024))
	var selection_data := _selection_data(MAX_SELECTED_NODES)
	var selected_paths_value: PackedStringArray = context.editor.get_selected_paths()
	var selected_paths: Array[String] = []
	for index in range(mini(selected_paths_value.size(), MAX_SELECTED_NODES)):
		selected_paths.append(String(selected_paths_value[index]).left(1024))
	return McpResult.ok({
		"editor": {
			"current_screen": "",
			"current_screen_available": false,
			"current_path": String(context.editor.get_current_path()).left(1024),
			"selected_path": selected_paths[0] if not selected_paths.is_empty() else "",
			"selected_paths": selected_paths,
			"selected_paths_truncated": selected_paths_value.size() > MAX_SELECTED_NODES,
		},
		"scene": {
			"root": root_data,
			"edited_scene": root.scene_file_path if root != null else "",
			"open_scenes": open_scenes,
			"open_scenes_count": open_scene_values.size(),
			"open_scenes_truncated": open_scenes_truncated,
			"playing_scene": String(context.editor.get_playing_scene()).left(1024),
		},
		"selection": selection_data,
		"unsaved": {
			"edited_scene": root != null and unsaved_scene_values.has(root.scene_file_path),
			"scene_paths": unsaved_scenes,
			"scene_paths_count": unsaved_scene_values.size(),
			"scene_paths_truncated": unsaved_scene_values.size() > MAX_OPEN_SCENES,
			"script_paths": unsaved_scripts,
			"script_paths_count": unsaved_script_values.size(),
			"script_paths_truncated": unsaved_script_values.size() > MAX_OPEN_SCENES,
			"has_changes": not unsaved_scene_values.is_empty() or not unsaved_script_values.is_empty(),
		},
	})

func _frame_nodes(arguments: Dictionary) -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var viewport_name := String(arguments.get("viewport", "3d"))
	if viewport_name == "2d":
		return _unsupported_view("2d_framing", "Godot 4.7 does not expose persistent 2D editor zoom and offset state")
	if viewport_name != "3d":
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor viewport is invalid", "Use viewport=2d or viewport=3d")
	var margin_value: Variant = arguments.get("margin", 1.1)
	if not margin_value is int and not margin_value is float:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor framing margin is invalid", "Use a finite margin from 1 through 10")
	var margin := float(margin_value)
	if not is_finite(margin) or margin < 1.0 or margin > 10.0:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor framing margin is outside the allowed range", "Use a finite margin from 1 through 10")
	var paths_value: Variant = arguments.get("paths")
	if not paths_value is Array:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor framing paths are invalid", "Provide from 1 through 256 unique scene-relative node paths")
	var paths := PackedStringArray()
	for path_value in paths_value:
		if not path_value is String:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An editor framing path is not a string", "Provide scene-relative node paths")
		paths.append(String(path_value))
	var view_result := _editor_view_3d(arguments.get("viewport_index", 0))
	if not bool(view_result.get("ok", false)):
		return view_result
	var viewport: SubViewport = view_result["viewport"]
	var camera: Camera3D = view_result["camera"]
	if camera.projection != Camera3D.PROJECTION_PERSPECTIVE:
		return _unsupported_view("orthographic_framing", "Switch the built-in 3D editor viewport to perspective before framing")
	var root := context.editor.get_edited_scene_root()
	var bounds_result := McpSceneGeometry.bounds(root, paths, "visual", "world")
	if not bool(bounds_result.get("ok", false)):
		return bounds_result
	var geometry: Dictionary = bounds_result["value"]
	if geometry["aggregate"] == null or not geometry["missing"].is_empty():
		return McpResult.error(McpResult.NOT_FOUND, "One or more editor framing targets have no visual geometry", "Choose Node3D branches with MeshInstance3D geometry", {"missing": geometry["missing"]})
	var size := viewport.size
	if size.x <= 0 or size.y <= 0:
		return McpResult.error(McpResult.UNSUPPORTED, "The 3D editor viewport has no usable size", "Open and display the requested 3D editor viewport")
	var aspect := float(size.x) / float(size.y)
	var half_vertical: float
	var half_horizontal: float
	if camera.keep_aspect == Camera3D.KEEP_WIDTH:
		half_horizontal = deg_to_rad(camera.fov) * 0.5
		half_vertical = atan(tan(half_horizontal) / aspect)
	else:
		half_vertical = deg_to_rad(camera.fov) * 0.5
		half_horizontal = atan(tan(half_vertical) * aspect)
	var limiting_angle := minf(half_vertical, half_horizontal)
	if not is_finite(limiting_angle) or limiting_angle <= 0.0:
		return McpResult.error(McpResult.UNSUPPORTED, "The 3D editor camera has an invalid perspective field of view", "Reset the editor camera projection before framing")
	var aggregate: Dictionary = geometry["aggregate"]
	var center: Vector3 = aggregate["center"]
	var aabb: AABB = aggregate["aabb"]
	var radius := maxf(aabb.size.length() * 0.5, 0.001)
	var distance := maxf(radius * margin / sin(limiting_angle), camera.near + radius * margin)
	if distance + radius * margin >= camera.far:
		return McpResult.error(McpResult.UNSUPPORTED, "The visual bounds exceed the editor camera clipping range", "Increase the editor camera far distance before framing", {"distance": distance, "radius": radius, "far": camera.far})
	var previous := _view_3d_metadata(camera, int(view_result["viewport_index"]))
	var requested := camera.global_transform
	requested.origin = center + requested.basis.z.normalized() * distance
	if not _editor_camera_transform_supported(requested):
		return McpResult.error(McpResult.UNSUPPORTED, "The current 3D editor camera basis cannot persist through native synchronization", "Reset the editor camera to unit scale with Euler X/Y rotation and zero roll before framing")
	var dirty_before := _scene_dirty(root)
	camera.global_transform = requested
	var dirty_after := _scene_dirty(root)
	var capture := _queue_view_verification(int(view_result["viewport_index"]), requested)
	return McpResult.ok({
		"viewport": "3d",
		"viewport_index": view_result["viewport_index"],
		"paths": paths,
		"margin": margin,
		"bounds": geometry,
		"previous_view": previous,
		"view": _view_3d_metadata(camera, int(view_result["viewport_index"])),
		"persistence": {"scope": "editor_state", "durable": false, "status": "pending_rendered_verification"},
		"capture": capture,
		"scene_dirty_before": dirty_before,
		"scene_dirty_after": dirty_after,
		"scene_dirty_changed": dirty_before != dirty_after,
		"gameplay_camera_changes": 0,
		"limitations": ["Camera preview state is not available through the public Godot 4.7 editor API."],
	})

func _set_view(arguments: Dictionary) -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var viewport_name := String(arguments.get("viewport", ""))
	if viewport_name == "2d" or arguments.has("canvas_transform"):
		return _unsupported_view("canvas_transform", "Godot 4.7 does not expose persistent 2D editor zoom and offset state")
	if viewport_name != "3d":
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor viewport is invalid", "Use viewport=2d or viewport=3d")
	if arguments.has("projection"):
		return _unsupported_view("projection", "Godot 4.7 does not expose persistent 3D editor projection state")
	if not arguments.has("transform"):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The 3D editor view transform is missing", "Provide an allowlisted Transform3D codec string")
	var decoded := McpTypeCodec.decode(arguments["transform"])
	if not bool(decoded.get("ok", false)):
		return decoded
	if not decoded["value"] is Transform3D or not _editor_camera_transform_supported(decoded["value"]):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The 3D editor view transform is not representable by the editor camera", "Use finite unit scale, no shear, and Euler X/Y rotation with zero roll within the coordinate limit")
	var view_result := _editor_view_3d(arguments.get("viewport_index", 0))
	if not bool(view_result.get("ok", false)):
		return view_result
	var camera: Camera3D = view_result["camera"]
	var previous := _view_3d_metadata(camera, int(view_result["viewport_index"]))
	var requested: Transform3D = decoded["value"]
	var root := context.editor.get_edited_scene_root()
	var dirty_before := _scene_dirty(root)
	camera.global_transform = requested
	var dirty_after := _scene_dirty(root)
	var capture := _queue_view_verification(int(view_result["viewport_index"]), requested)
	return McpResult.ok({
		"viewport": "3d",
		"viewport_index": view_result["viewport_index"],
		"previous_view": previous,
		"view": _view_3d_metadata(camera, int(view_result["viewport_index"])),
		"persistence": {"scope": "editor_state", "durable": false, "status": "pending_rendered_verification"},
		"capture": capture,
		"scene_dirty_before": dirty_before,
		"scene_dirty_after": dirty_after,
		"scene_dirty_changed": dirty_before != dirty_after,
		"gameplay_camera_changes": 0,
		"limitations": ["Camera preview state is not available through the public Godot 4.7 editor API."],
	})

func _capture_screenshot(arguments: Dictionary) -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var viewport_name := String(arguments.get("viewport", "2d"))
	if viewport_name != "2d" and viewport_name != "3d":
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor viewport is invalid", "Use viewport=2d or viewport=3d")
	var max_dimension := int(arguments.get("max_dimension", 1024))
	if max_dimension < 64 or max_dimension > 2048:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The screenshot dimension is outside the allowed range", "Use a maximum dimension from 64 through 2048")
	var viewport_index_value: Variant = arguments.get("viewport_index", 0)
	if not _is_wire_integer_in_range(viewport_index_value, 0, 3):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The 3D editor viewport index is invalid", "Use an integer from 0 through 3")
	var after_frame_value: Variant = arguments.get("after_rendered_frame", 0)
	if not _is_wire_integer_in_range(after_frame_value, 0, 9007199254740991):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The rendered-frame token is invalid", "Use a nonnegative token returned by editor_frame_nodes or editor_set_view")
	var view_verification: Variant = null
	if viewport_name == "3d" and int(after_frame_value) > 0:
		var verification_result := _verify_pending_view(int(viewport_index_value), int(after_frame_value))
		if not bool(verification_result.get("ok", false)):
			return verification_result
		if verification_result.get("status") == "pending":
			return McpResult.ok({"viewport": viewport_name, "viewport_index": int(viewport_index_value), "status": "pending", "rendered_frame": _rendered_frame, "after_rendered_frame": int(after_frame_value)})
		view_verification = verification_result.get("value")
	elif _rendered_frame < int(after_frame_value):
		return McpResult.ok({"viewport": viewport_name, "viewport_index": int(viewport_index_value), "status": "pending", "rendered_frame": _rendered_frame, "after_rendered_frame": int(after_frame_value)})
	var viewport: Variant = context.editor.get_editor_viewport_2d() if viewport_name == "2d" else context.editor.get_editor_viewport_3d(int(viewport_index_value))
	if not viewport is Object or not is_instance_valid(viewport):
		return McpResult.error(McpResult.UNSUPPORTED, "The requested editor viewport is unavailable", "Open the matching 2D or 3D editor view before capturing")
	if not viewport.has_method("get_texture"):
		return McpResult.error(McpResult.UNSUPPORTED, "The requested editor viewport has no texture API", "Use a rendered 2D or 3D editor viewport")
	var texture: Variant = viewport.call("get_texture")
	if not texture is Object or not is_instance_valid(texture):
		return McpResult.error(McpResult.UNSUPPORTED, "The requested editor viewport has no capture texture", "Wait for the editor viewport to initialize")
	if not texture.has_method("get_image"):
		return McpResult.error(McpResult.UNSUPPORTED, "The requested editor texture has no image API", "Use a rendered 2D or 3D editor viewport")
	var image_value: Variant = texture.call("get_image")
	if not image_value is Image:
		return McpResult.error(McpResult.UNSUPPORTED, "The editor viewport did not return an image", "Use a rendered 2D or 3D editor viewport")
	var image: Image = image_value
	var width := image.get_width()
	var height := image.get_height()
	if width <= 0 or height <= 0:
		return McpResult.error(McpResult.UNSUPPORTED, "The editor viewport image is empty", "Wait for the editor viewport to render")
	if width > max_dimension or height > max_dimension:
		var scale := minf(float(max_dimension) / float(width), float(max_dimension) / float(height))
		image.resize(maxi(1, roundi(float(width) * scale)), maxi(1, roundi(float(height) * scale)))
		width = image.get_width()
		height = image.get_height()
	var png := image.save_png_to_buffer()
	if png.is_empty():
		return McpResult.error(McpResult.INTERNAL_ERROR, "The editor viewport PNG encoding failed", "Retry after the viewport renders an image")
	if png.size() > MAX_SCREENSHOT_BYTES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor viewport PNG exceeds the response limit", "Request a smaller max_dimension", {"bytes": png.size(), "limit": MAX_SCREENSHOT_BYTES})
	var metadata_result := _capture_view_metadata(viewport_name, int(viewport_index_value), viewport)
	if not bool(metadata_result.get("ok", false)):
		return metadata_result
	var result := McpResult.ok({"viewport": viewport_name, "viewport_index": int(viewport_index_value), "width": width, "height": height, "bytes": png.size(), "status": "captured", "rendered_frame": _rendered_frame, "view": metadata_result["value"], "view_verification": view_verification})
	result["content"] = [{"type": "image", "data": Marshalls.raw_to_base64(png), "mimeType": "image/png"}]
	return result

func _get_errors(arguments: Dictionary) -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var max_errors := int(arguments.get("max_errors", 64))
	if max_errors < 1 or max_errors > 128:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The error limit is outside the allowed range", "Use a maximum of 128 errors")
	return McpResult.ok(_collect_error_state(max_errors))

func _clear_errors() -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var sidecar: McpSidecar = _plugin_value("_sidecar")
	if sidecar == null:
		return McpResult.error(McpResult.PROCESS_UNAVAILABLE, "The addon error capture is unavailable", "Keep the addon active")
	sidecar.clear_errors()
	return McpResult.ok({"cleared_sources": ["editor_logger", "addon_sidecar"], "errors_after": sidecar.get_errors(128)["errors"], "private_editor_log_available": false, "remote_game_errors_available": false})

func _execute_script(arguments: Dictionary) -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var path_value: Variant = arguments.get("script_path", "")
	if not path_value is String:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor script path must be a string", "Provide a res:// or user:// GDScript path")
	var script_path := String(path_value)
	if script_path.length() > MAX_SCRIPT_PATH_LENGTH:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor script path is too long", "Provide a path of at most 1024 characters")
	var path_result := MutationService.validate_path(script_path)
	if not bool(path_result.get("ok", false)):
		return path_result
	script_path = String(path_result["value"])
	if script_path.get_extension().to_lower() != "gd":
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor script path is not a GDScript resource", "Provide a path with the .gd extension")
	if not ResourceLoader.exists(script_path):
		return McpResult.error(McpResult.NOT_FOUND, "The editor script resource does not exist", "Provide an existing res:// or user:// .gd resource", {"script_path": script_path})
	var argument_value: Variant = arguments.get("arguments", {})
	var argument_result := _validate_script_arguments(argument_value)
	if not bool(argument_result.get("ok", false)):
		return argument_result
	var script_arguments: Dictionary = argument_result["value"]
	var resource: Variant = ResourceLoader.load(script_path)
	if not resource is Script:
		return McpResult.error(McpResult.PARSE_ERROR, "The editor script resource could not be loaded", "Fix the GDScript resource and provide a loadable .gd path", {"script_path": script_path})
	var script: Script = resource
	if not script.can_instantiate():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor script cannot be instantiated", "Define an instantiable GDScript resource")
	var signature_result := _validate_script_entry_method(script)
	if not bool(signature_result.get("ok", false)):
		return signature_result
	var instance: Variant = script.new()
	if not instance is Object or not is_instance_valid(instance):
		return McpResult.error(McpResult.INTERNAL_ERROR, "The editor script instance could not be created", "Use an instantiable GDScript resource")
	var executor: Object = instance
	var invocation_result: Dictionary
	var callable := Callable(executor, ENTRY_METHOD)
	if not callable.is_valid():
		invocation_result = McpResult.error(McpResult.INVALID_ARGUMENT, "The editor script instance cannot invoke mcp_execute", "Define func mcp_execute(arguments: Dictionary) -> Variant")
	else:
		var output: Variant = callable.call(script_arguments)
		if output is Dictionary and bool(output.get("ok", true)) == false:
			invocation_result = _script_error_result(output)
		else:
			var result_budget := _new_script_result_budget()
			var safe_output := _sanitize_script_result(output, 0, result_budget)
			if not bool(safe_output.get("ok", false)):
				invocation_result = _script_result_error(result_budget)
			else:
				var response_data := {"script_path": script_path, "entry_method": ENTRY_METHOD, "result": safe_output["value"]}
				if not _check_script_result_bytes(response_data, result_budget):
					invocation_result = _script_result_error(result_budget)
				else:
					invocation_result = McpResult.ok(response_data)
	_release_script_executor(executor)
	return invocation_result

func _validate_script_entry_method(script: Script) -> Dictionary:
	if not script.has_method("get_script_method_list"):
		return McpResult.error(McpResult.UNSUPPORTED, "The editor script has no method metadata API", "Use a Godot script resource with get_script_method_list")
	var method_values: Variant = script.call("get_script_method_list")
	if not method_values is Array:
		return McpResult.error(McpResult.PARSE_ERROR, "The editor script method metadata is invalid", "Fix the GDScript resource metadata")
	for method_info in method_values:
		if not method_info is Dictionary or String(method_info.get("name", "")) != ENTRY_METHOD:
			continue
		return _validate_script_entry_signature(method_info)
	return McpResult.error(McpResult.INVALID_ARGUMENT, "The editor script has no documented mcp_execute method", "Define func mcp_execute(arguments: Dictionary) -> Variant")

func _validate_script_entry_signature(method_info: Dictionary) -> Dictionary:
	var flags_value: Variant = method_info.get("flags", 0)
	if not flags_value is int:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method metadata has invalid flags", "Use standard Godot method metadata", {"method": ENTRY_METHOD})
	var flags: int = int(flags_value)
	var metadata_details := {"method": ENTRY_METHOD, "flags": flags}
	if (flags & SCRIPT_METHOD_FLAG_STATIC) != 0:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method must be non-static", "Define mcp_execute as an instance method", metadata_details)
	var raw_arguments: Variant = method_info.get("args", [])
	var raw_defaults: Variant = method_info.get("default_args", [])
	if not raw_arguments is Array or not raw_defaults is Array:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method metadata has invalid argument arrays", "Use inspectable optional argument metadata", metadata_details)
	var declared_arguments: Array = raw_arguments
	var default_arguments: Array = raw_defaults
	metadata_details["argument_count"] = declared_arguments.size()
	metadata_details["default_count"] = default_arguments.size()
	if declared_arguments.size() > MAX_SCRIPT_ARGUMENTS or default_arguments.size() > declared_arguments.size():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method metadata exceeds supported argument bounds", "Declare at most 32 arguments with valid trailing defaults", metadata_details)
	for declaration in declared_arguments:
		if not declaration is Dictionary or not declaration.has("type") or not declaration["type"] is int:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method argument metadata is invalid", "Declare Godot argument types in the script metadata", metadata_details)
	var required_count: int = declared_arguments.size() - default_arguments.size()
	var has_vararg: bool = (flags & SCRIPT_METHOD_FLAG_VARARG) != 0
	if required_count > 1 or (declared_arguments.is_empty() and not has_vararg):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method cannot accept exactly one Dictionary argument", "Declare one Dictionary argument, optional trailing arguments, or a vararg", metadata_details)
	if not declared_arguments.is_empty() and int(declared_arguments[0]["type"]) != TYPE_DICTIONARY:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The mcp_execute method first argument is not a Dictionary", "Declare the first mcp_execute argument as Dictionary", metadata_details)
	return {"ok": true}

func _release_script_executor(executor: Object) -> void:
	if not is_instance_valid(executor) or executor is RefCounted:
		return
	executor.free()

func _reload_project(arguments: Dictionary) -> Dictionary:
	if not _editor_available():
		return _editor_unavailable()
	var save_before_reload := bool(arguments.get("save_before_reload", true))
	context.editor.restart_editor(save_before_reload)
	return McpResult.ok({"restarted": true, "save_before_reload": save_before_reload})

func _editor_available() -> bool:
	return context != null and context.editor != null and is_instance_valid(context.editor)

func _editor_unavailable() -> Dictionary:
	return McpResult.error(McpResult.PROCESS_UNAVAILABLE, "The Godot editor interface is unavailable", "Keep the addon active in an editor project")

func _editor_view_3d(index_value: Variant) -> Dictionary:
	if not _is_wire_integer_in_range(index_value, 0, 3):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The 3D editor viewport index is invalid", "Use an integer from 0 through 3")
	var index := int(index_value)
	var viewport: Variant = context.editor.get_editor_viewport_3d(index)
	if not viewport is SubViewport or not is_instance_valid(viewport):
		return McpResult.error(McpResult.UNSUPPORTED, "The requested 3D editor viewport is unavailable", "Open the requested built-in 3D editor viewport", {"viewport_index": index})
	var camera: Variant = viewport.get_camera_3d()
	if not camera is Camera3D or not is_instance_valid(camera):
		return McpResult.error(McpResult.UNSUPPORTED, "The requested 3D editor viewport has no native camera", "Wait for the built-in 3D editor viewport to initialize", {"viewport_index": index})
	if camera.get_parent() != viewport:
		return McpResult.error(McpResult.UNSUPPORTED, "The active 3D camera is not owned by the editor viewport", "Exit camera preview before changing the editor view", {"viewport_index": index})
	return {"ok": true, "viewport": viewport, "camera": camera, "viewport_index": index}

func _is_wire_integer_in_range(value: Variant, minimum: int, maximum: int) -> bool:
	if not value is int and not value is float:
		return false
	var number := float(value)
	return is_finite(number) and floor(number) == number and number >= float(minimum) and number <= float(maximum)

func _queue_view_verification(viewport_index: int, expected: Transform3D) -> Dictionary:
	# Two boundaries cover the editor-camera synchronization tick and its subsequent rendered frame.
	var prior: Variant = _pending_view_transforms.get(viewport_index)
	var after_frame := _rendered_frame + 2
	if prior is Dictionary:
		after_frame = maxi(after_frame, int(prior.get("after_rendered_frame", after_frame)) + 1)
	_pending_view_transforms[viewport_index] = {"after_rendered_frame": after_frame, "expected": expected}
	return {"viewport": "3d", "viewport_index": viewport_index, "rendered_frame": _rendered_frame, "after_rendered_frame": after_frame, "status": "pending"}

func _verify_pending_view(viewport_index: int, after_frame: int) -> Dictionary:
	var pending: Variant = _pending_view_transforms.get(viewport_index)
	if not pending is Dictionary:
		if _rendered_frame < after_frame:
			return {"ok": true, "status": "pending"}
		return {"ok": true, "status": "untracked", "value": {"status": "untracked", "durable": false}}
	var expected_frame := int(pending["after_rendered_frame"])
	if after_frame != expected_frame:
		return McpResult.error("STALE_STATE", "The rendered-frame token was superseded by a newer editor view", "Use the latest token for this 3D editor viewport", {"viewport_index": viewport_index, "expected_after_rendered_frame": expected_frame, "actual_after_rendered_frame": after_frame})
	if _rendered_frame < after_frame:
		return {"ok": true, "status": "pending"}
	var view_result := _editor_view_3d(viewport_index)
	if not bool(view_result.get("ok", false)):
		return view_result
	var camera: Camera3D = view_result["camera"]
	var expected: Transform3D = pending["expected"]
	var readback := camera.global_transform
	_pending_view_transforms.erase(viewport_index)
	if not _transforms_equal(readback, expected):
		return McpResult.error(McpResult.WRITE_FAILED, "The 3D editor camera did not retain the requested transform after rendering", "Use a representable editor-camera transform and exit camera preview before retrying", {"viewport_index": viewport_index, "expected": expected, "readback": readback, "after_rendered_frame": after_frame, "durable": false})
	return {"ok": true, "status": "verified", "value": {"status": "verified", "durable": true, "after_rendered_frame": after_frame, "transform": readback}}

func _capture_view_metadata(viewport_name: String, viewport_index: int, viewport: Object) -> Dictionary:
	if viewport_name == "2d":
		if not viewport is SubViewport:
			return McpResult.error(McpResult.UNSUPPORTED, "The 2D editor viewport cannot expose native view metadata", "Use the built-in 2D editor viewport")
		var viewport_2d: SubViewport = viewport
		return {"ok": true, "value": {"viewport": "2d", "canvas_transform": viewport_2d.global_canvas_transform, "persistence": "until_canvas_editor_redraw"}}
	var view_result := _editor_view_3d(viewport_index)
	if not bool(view_result.get("ok", false)):
		return view_result
	if view_result["viewport"] != viewport:
		return McpResult.error(McpResult.INTERNAL_ERROR, "The 3D editor viewport changed during capture", "Retry the screenshot after the editor view settles", {"viewport_index": viewport_index})
	return {"ok": true, "value": _view_3d_metadata(view_result["camera"], viewport_index)}

func _view_3d_metadata(camera: Camera3D, viewport_index: int) -> Dictionary:
	var projection_name := "perspective"
	if camera.projection == Camera3D.PROJECTION_ORTHOGONAL:
		projection_name = "orthogonal"
	elif camera.projection == Camera3D.PROJECTION_FRUSTUM:
		projection_name = "frustum"
	return {
		"viewport": "3d",
		"viewport_index": viewport_index,
		"transform": camera.global_transform,
		"projection": {
			"type": projection_name,
			"fov": camera.fov,
			"size": camera.size,
			"near": camera.near,
			"far": camera.far,
			"frustum_offset": camera.frustum_offset,
			"keep_aspect": camera.keep_aspect,
		},
		"persistence": {"transform": "editor_state", "projection": "editor_owned"},
		"limitations": ["Godot 4.7 does not expose whether this editor viewport currently renders a gameplay-camera preview."],
	}

func _scene_dirty(root: Node) -> bool:
	if root == null or not is_instance_valid(root):
		return false
	return context.editor.get_unsaved_scenes().has(root.scene_file_path)

func _finite_transform(value: Transform3D) -> bool:
	if not value.is_finite() or absf(value.basis.determinant()) <= 0.0000001:
		return false
	for coordinate in [value.origin.x, value.origin.y, value.origin.z]:
		if absf(coordinate) > 1000000000000.0:
			return false
	return true

func _editor_camera_transform_supported(value: Transform3D) -> bool:
	if not _finite_transform(value):
		return false
	var euler := value.basis.get_euler(EULER_ORDER_YXZ)
	var representable := Basis.from_euler(Vector3(euler.x, euler.y, 0.0), EULER_ORDER_YXZ)
	return value.basis.is_equal_approx(representable)

func _transforms_equal(left: Transform3D, right: Transform3D) -> bool:
	return left.is_equal_approx(right)

func _unsupported_view(control: String, hint: String) -> Dictionary:
	return McpResult.error(McpResult.UNSUPPORTED, "Godot cannot persist the requested editor view control through its public API", hint, {"control": control, "persistence": "unsupported", "engine": "4.7"})

func _on_frame_post_draw() -> void:
	_rendered_frame += 1

func _selection_data(limit: int) -> Dictionary:
	var nodes: Array[Dictionary] = []
	var selection := context.editor.get_selection()
	if selection == null:
		return {"count": 0, "nodes": nodes}
	var selected_nodes := selection.get_selected_nodes()
	for index in range(mini(selected_nodes.size(), limit)):
		var node: Variant = selected_nodes[index]
		if node is Node and is_instance_valid(node):
			nodes.append(_node_info(node))
	return {"count": selected_nodes.size(), "nodes": nodes, "truncated": selected_nodes.size() > limit}

func _node_info(node: Node) -> Dictionary:
	return {"path": context.scene_path(node).left(1024), "name": String(node.name).left(128), "type": node.get_class().left(128)}

func _plugin_value(property_name: String) -> Variant:
	if context == null or context.plugin == null or not is_instance_valid(context.plugin):
		return null
	return context.plugin.get(property_name)

func _collect_error_state(max_errors: int) -> Dictionary:
	var sidecar: McpSidecar = _plugin_value("_sidecar")
	if sidecar == null:
		return {"errors": [], "sources": [], "capture_active": false, "unavailable_sources": ["editor_logger", "addon_sidecar"]}
	return sidecar.get_errors(max_errors)

func _validate_script_arguments(value: Variant) -> Dictionary:
	if value == null:
		return {"ok": true, "value": {}}
	if not value is Dictionary:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "Editor script arguments must be an object", "Provide at most 32 JSON scalar arguments")
	if value.size() > MAX_SCRIPT_ARGUMENTS:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "Editor script arguments exceed the limit", "Provide at most 32 arguments")
	var output: Dictionary = {}
	for key in value:
		if not key is String or String(key).is_empty() or String(key).length() > 64:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An editor script argument name is invalid", "Use non-empty names of at most 64 characters")
		var item: Variant = value[key]
		if not (item == null or item is String or item is bool or item is int or item is float):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An editor script argument is not a JSON scalar", "Use strings, finite numbers, booleans, or null values")
		if (item is int or item is float) and (not is_finite(float(item)) or abs(float(item)) > 1.0e12):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An editor script argument exceeds the numeric bound", "Use finite numbers no greater than 1e12 in magnitude")
		if item is String and String(item).length() > 4096:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An editor script string argument is too long", "Use strings of at most 4096 characters")
		output[String(key)] = item
	return {"ok": true, "value": output}

func _script_error_result(value: Dictionary) -> Dictionary:
	var error_value: Variant = value.get("error")
	if not error_value is Dictionary:
		return McpResult.error(McpResult.INTERNAL_ERROR, "The editor script returned an invalid structured failure", "Return {ok:false,error:{code,message}} from mcp_execute")
	var budget := _new_script_result_budget()
	var code_result := _script_result_text(String(error_value.get("code", McpResult.INTERNAL_ERROR)), budget)
	var message_result := _script_result_text(String(error_value.get("message", "The editor script reported a failure")), budget)
	var hint_result := _script_result_text(String(error_value.get("hint", "")), budget)
	if not bool(code_result.get("ok", false)) or not bool(message_result.get("ok", false)) or not bool(hint_result.get("ok", false)):
		return _script_result_error(budget)
	var code := String(code_result["value"])
	var message := String(message_result["value"])
	var hint := String(hint_result["value"])
	var payload_error := {"code": code, "message": message}
	var has_details: bool = error_value.has("details")
	var details: Variant = null
	if not hint.is_empty():
		payload_error["hint"] = hint
	if has_details:
		var details_result := _sanitize_script_result(error_value["details"], 0, budget)
		if not bool(details_result.get("ok", false)):
			return _script_result_error(budget)
		details = details_result["value"]
		payload_error["details"] = details
	if not _check_script_result_bytes({"error": payload_error}, budget):
		return _script_result_error(budget)
	if has_details:
		return McpResult.error(code, message, hint, details)
	return McpResult.error(code, message, hint)

func _new_script_result_budget() -> Dictionary:
	return {
		"max_depth": MAX_SCRIPT_RESULT_DEPTH,
		"max_items": MAX_SCRIPT_RESULT_ITEMS,
		"max_string_bytes": MAX_SCRIPT_RESULT_STRING_BYTES,
		"max_bytes": MAX_SCRIPT_RESULT_BYTES,
		"items": 0,
		"string_bytes": 0,
		"bytes": 0,
		"reason": "",
	}

func _script_result_text(value: String, budget: Dictionary) -> Dictionary:
	var byte_count := value.to_utf8_buffer().size()
	var used_bytes := int(budget["string_bytes"])
	if byte_count > int(budget["max_string_bytes"]) or used_bytes + byte_count > int(budget["max_string_bytes"]):
		return _script_result_failure(budget, "string_bytes")
	budget["string_bytes"] = used_bytes + byte_count
	return {"ok": true, "value": value}

func _sanitize_script_result(value: Variant, depth: int, budget: Dictionary) -> Dictionary:
	if depth > int(budget["max_depth"]):
		return _script_result_failure(budget, "depth")
	if int(budget["items"]) >= int(budget["max_items"]):
		return _script_result_failure(budget, "items")
	budget["items"] = int(budget["items"]) + 1
	if value is float and not is_finite(float(value)):
		return _script_result_failure(budget, "non_finite")
	if value == null or value is bool or value is int or value is float:
		return {"ok": true, "value": value}
	if value is String:
		return _script_result_text(String(value), budget)
	if value is NodePath or value is Vector2 or value is Vector2i or value is Vector3 or value is Vector3i or value is Vector4 or value is Vector4i or value is Rect2 or value is Rect2i or value is Transform2D or value is Transform3D or value is Basis or value is Quaternion or value is AABB or value is Plane or value is Projection or value is Color:
		return _sanitize_script_result(McpTypeCodec.encode(value), depth, budget)
	if value is PackedByteArray:
		return _sanitize_script_result({"type": "PackedByteArray", "size": value.size()}, depth, budget)
	if value is PackedInt32Array or value is PackedInt64Array or value is PackedFloat32Array or value is PackedFloat64Array or value is PackedStringArray or value is PackedVector2Array or value is PackedVector3Array or value is PackedColorArray:
		return _sanitize_script_sequence(value, depth, budget)
	if value is Resource:
		return _sanitize_script_result({"type": "Resource", "class": value.get_class(), "path": value.resource_path}, depth, budget)
	if value is Dictionary:
		var dictionary: Dictionary = {}
		for key in value:
			var key_result := _script_result_text(String(key), budget)
			if not bool(key_result.get("ok", false)):
				return key_result
			var dictionary_child_result := _sanitize_script_result(value[key], depth + 1, budget)
			if not bool(dictionary_child_result.get("ok", false)):
				return dictionary_child_result
			dictionary[String(key_result["value"])] = dictionary_child_result["value"]
		return {"ok": true, "value": dictionary}
	if value is Array:
		return _sanitize_script_sequence(value, depth, budget)
	return _script_result_text(String(value), budget)

func _sanitize_script_sequence(value: Variant, depth: int, budget: Dictionary) -> Dictionary:
	var array: Array = []
	for child in value:
		var array_child_result := _sanitize_script_result(child, depth + 1, budget)
		if not bool(array_child_result.get("ok", false)):
			return array_child_result
		array.append(array_child_result["value"])
	return {"ok": true, "value": array}

func _script_result_failure(budget: Dictionary, reason: String) -> Dictionary:
	budget["reason"] = reason
	return {"ok": false}

func _check_script_result_bytes(value: Variant, budget: Dictionary) -> bool:
	var encoded := JSON.stringify(value)
	var byte_count := encoded.to_utf8_buffer().size()
	budget["bytes"] = byte_count
	if byte_count > int(budget["max_bytes"]):
		budget["reason"] = "bytes"
		return false
	return true

func _script_result_error(budget: Dictionary) -> Dictionary:
	var reason := String(budget.get("reason", "limit"))
	if reason == "non_finite":
		return McpResult.error(SCRIPT_RESULT_INVALID, "The editor script returned a non-finite value", "Return only finite JSON values", _script_budget_details(budget))
	return McpResult.error(SCRIPT_RESULT_LIMIT, "The editor script result exceeded the response budget", "Return a smaller JSON-safe result", _script_budget_details(budget))

func _script_budget_details(budget: Dictionary) -> Dictionary:
	return {
		"reason": String(budget.get("reason", "limit")),
		"maximum_depth": int(budget["max_depth"]),
		"maximum_items": int(budget["max_items"]),
		"maximum_string_bytes": int(budget["max_string_bytes"]),
		"maximum_bytes": int(budget["max_bytes"]),
		"used_items": int(budget["items"]),
		"used_string_bytes": int(budget["string_bytes"]),
		"used_bytes": int(budget["bytes"]),
	}

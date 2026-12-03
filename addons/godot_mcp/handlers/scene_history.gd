@tool
class_name McpSceneHistoryHandler
extends McpHandler

var _mutation: MutationService
var _history: EditorUndoRedoManager
var _version_change_count := 0

func _init(value: McpContext) -> void:
	super(value)
	_mutation = MutationService.new(value)
	_history = value.undo_redo

func tool_names() -> PackedStringArray:
	return PackedStringArray(["scene_history"])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	match tool:
		&"scene_history":
			return _scene_history(arguments)
	return super(tool, arguments)

func _scene_history(arguments: Dictionary) -> Dictionary:
	var selected := _select_named_scene(arguments.get("path"))
	if not bool(selected.get("ok", false)):
		return selected
	var root: Node = selected["root"]
	var history_id := _history.get_object_history_id(root)
	var scene_history := _history.get_history_undo_redo(history_id)
	if scene_history == null:
		return McpResult.error(McpResult.NOT_FOUND, "The selected scene history is unavailable", "Keep the scene open and inspect it again", {"path": root.scene_file_path, "history_id": history_id})
	var guard_result := _scene_guard(root)
	if not bool(guard_result.get("ok", false)):
		return guard_result
	var action := String(arguments.get("action", "inspect"))
	if action == "inspect":
		return McpResult.ok(_history_state(root, scene_history, history_id, guard_result["value"]))
	if action not in ["undo", "redo"]:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The history action is invalid", "Use inspect, undo, or redo", {"action": action})
	var expected: Variant = arguments.get("expected")
	if not expected is Dictionary:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The inspected scene guard is missing", "Inspect this scene history and provide its complete guard")
	var expected_history_id: Variant = arguments.get("expected_history_id")
	if expected_history_id == null or int(expected_history_id) != history_id:
		return McpResult.error(McpSceneContract.STALE_STATE, "The native scene history identity no longer matches", "Inspect this scene history again before mutating it", {"expected": expected_history_id, "actual": history_id})
	var expected_version: Variant = arguments.get("expected_history_version")
	var expected_name: Variant = arguments.get("expected_action_name")
	context.editor.set_main_screen_editor("3D" if root is Node3D else "2D")
	var base_control := context.editor.get_base_control()
	var viewport: Viewport = base_control.get_viewport() if base_control != null else null
	if base_control == null or viewport == null:
		return McpResult.error(McpResult.NOT_FOUND, "The editor input viewport is unavailable", "Retry while the editor window is active")
	if base_control.get_last_exclusive_window() != base_control.get_window() or not viewport.get_embedded_subwindows().is_empty():
		return McpResult.error(McpResult.RUNTIME_UNAVAILABLE, "An editor popup blocks guarded history input", "Close editor dialogs and popups before retrying")
	if viewport.is_input_disabled():
		return McpResult.error(McpResult.RUNTIME_UNAVAILABLE, "The editor viewport has input disabled", "Enable editor viewport input before retrying")
	if int(Input.get_mouse_button_mask()) & 0x7:
		return McpResult.error(McpResult.RUNTIME_UNAVAILABLE, "Mouse input blocks editor history mutation", "Release the pressed mouse buttons before retrying")
	var focus_owner := viewport.gui_get_focus_owner()
	if focus_owner != null:
		focus_owner.release_focus()
	root = context.editor.get_edited_scene_root()
	if root == null or not is_instance_valid(root) or String(root.scene_file_path) != String(arguments.get("path")):
		return McpResult.error(McpSceneContract.STALE_STATE, "The inspected scene is no longer selected", "Inspect this scene history again before mutating it")
	var actual_history_id := _history.get_object_history_id(root)
	if actual_history_id != history_id:
		return McpResult.error(McpSceneContract.STALE_STATE, "The native scene history identity changed", "Inspect this scene history again before mutating it", {"expected": history_id, "actual": actual_history_id})
	scene_history = _history.get_history_undo_redo(actual_history_id)
	if scene_history == null:
		return McpResult.error(McpResult.NOT_FOUND, "The selected scene history became unavailable", "Keep the scene open and inspect it again")
	guard_result = _require_scene_guard(root, expected)
	if not bool(guard_result.get("ok", false)):
		return guard_result
	var actual_version := scene_history.get_version()
	var actual_name := scene_history.get_current_action_name()
	if expected_version == null or int(expected_version) != actual_version:
		return McpResult.error(McpSceneContract.STALE_STATE, "The scene history version no longer matches", "Inspect this scene history again before mutating it", {"expected": expected_version, "actual": actual_version})
	if expected_name == null or String(expected_name) != actual_name:
		return McpResult.error(McpSceneContract.STALE_STATE, "The current history action no longer matches", "Inspect this scene history again before mutating it", {"expected": expected_name, "actual": actual_name})
	if (action == "undo" and not scene_history.has_undo()) or (action == "redo" and not scene_history.has_redo()):
		return McpResult.error(McpResult.NOT_FOUND, "The requested history action is unavailable", "Inspect has_undo and has_redo before retrying", _history_state(root, scene_history, history_id, guard_result["value"]))
	var competing := _special_history_states(action)
	if bool(competing.get("blocked", false)):
		return McpResult.error(McpResult.RUNTIME_UNAVAILABLE, "A competing editor history can intercept the requested action", "Resolve the global or remote history before retrying", competing)
	var shortcut := context.editor.get_editor_settings().get_shortcut("ui_undo" if action == "undo" else "ui_redo")
	if not shortcut is Shortcut:
		return McpResult.error(McpResult.NOT_FOUND, "The native editor history shortcut is unavailable", "Restore the ui_undo or ui_redo editor shortcut")
	var before_action := scene_history.get_current_action()
	MutationService.reset_shared_failure()
	_version_change_count = 0
	var version_callable := Callable(self, "_on_version_changed")
	if not _history.version_changed.is_connected(version_callable):
		_history.version_changed.connect(version_callable)
	var event := InputEventShortcut.new()
	event.shortcut = shortcut
	viewport.push_input(event, false)
	if _history.version_changed.is_connected(version_callable):
		_history.version_changed.disconnect(version_callable)
	var failure := MutationService.get_shared_failure()
	if root == null or not is_instance_valid(root) or context.editor.get_edited_scene_root() != root or _history.get_object_history_id(root) != history_id:
		return McpResult.error(McpResult.INTERNAL_ERROR, "The guarded history route changed the selected scene identity", "Inspect the editor scene tabs and histories before retrying", {"path": arguments.get("path"), "expected_history_id": history_id})
	var after_guard := _scene_guard(root)
	var actual := _history_state(root, scene_history, history_id, after_guard.get("value", {}))
	var expected_action := before_action - 1 if action == "undo" else before_action + 1
	var transition_verified := _version_change_count == 1 and scene_history.get_version() != actual_version and scene_history.get_current_action() == expected_action
	var competing_after := _special_history_states("")
	var competing_unchanged: bool = _special_histories_unchanged(competing, competing_after)
	if not failure.is_empty():
		var failure_error: Dictionary = failure.get("error", {})
		return McpResult.error(String(failure_error.get("code", McpResult.INTERNAL_ERROR)), String(failure_error.get("message", "The history callback failed")), String(failure_error.get("hint", "Inspect the actual scene and recovery state before retrying")), {"history": actual, "failure": failure_error})
	if not transition_verified or not competing_unchanged or not bool(after_guard.get("ok", false)):
		return McpResult.error(McpResult.INTERNAL_ERROR, "The guarded editor history transition was not verified", "Inspect the scene and all editor histories before retrying", {"history": actual, "version_change_count": _version_change_count, "expected_action_index": expected_action, "actual_action_index": scene_history.get_current_action(), "competing_histories_unchanged": competing_unchanged, "competing_histories_before": competing.get("histories", {}), "competing_histories_after": competing_after.get("histories", {}), "guard_error": after_guard.get("error", {})})
	actual["action"] = action
	actual["changed"] = true
	actual["version_changed"] = true
	actual["manager_route"] = "editor_shortcut"
	return McpResult.ok(actual)

func _select_named_scene(raw_path: Variant) -> Dictionary:
	var path_result := _scene_path(raw_path, "path")
	if not bool(path_result.get("ok", false)):
		return path_result
	var path: String = path_result["value"]
	if context.editor == null:
		return McpResult.error(McpResult.NOT_FOUND, "The editor interface is unavailable", "Run this tool in the editor")
	if not context.editor.get_open_scenes().has(path):
		return McpResult.error(McpResult.NOT_FOUND, "The requested scene is not open", "Open the exact scene before using this tool", {"path": path})
	context.editor.open_scene_from_path(path)
	var root := context.editor.get_edited_scene_root()
	if root == null or not is_instance_valid(root) or root.scene_file_path != path:
		return McpResult.error(McpResult.NOT_FOUND, "The requested scene did not become the edited scene", "Select the scene tab and retry", {"path": path, "actual": root.scene_file_path if is_instance_valid(root) else ""})
	return {"ok": true, "root": root}

func _scene_path(raw_path: Variant, field: String) -> Dictionary:
	var result := MutationService.validate_path(raw_path)
	if not bool(result.get("ok", false)):
		return result
	var path := String(result["value"])
	if path.get_extension() not in ["tscn", "scn"]:
		return McpResult.error(McpResult.INVALID_PATH, "The scene path has an unsupported extension", "Use a .tscn or .scn path", {"field": field, "path": path})
	return {"ok": true, "value": path}

func _history_state(root: Node, scene_history: UndoRedo, history_id: int, guard: Dictionary) -> Dictionary:
	return {"path": root.scene_file_path, "scene_id": guard.get("scene_id", ""), "history_id": history_id, "history_version": scene_history.get_version(), "current_action_index": scene_history.get_current_action(), "current_action_name": scene_history.get_current_action_name(), "has_undo": scene_history.has_undo(), "has_redo": scene_history.has_redo(), "dirty": _is_dirty(root), "guard": guard}

func _scene_guard(root: Node) -> Dictionary:
	var scope := _scene_scope(root)
	if not bool(scope.get("ok", false)):
		return scope
	return McpSceneContract.guard(root, _history, scope["targets"], scope["properties"])

func _require_scene_guard(root: Node, expected: Dictionary) -> Dictionary:
	var scope := _scene_scope(root)
	if not bool(scope.get("ok", false)):
		return scope
	return McpSceneContract.require_guard(root, _history, expected, scope["targets"], scope["properties"])

func _scene_scope(root: Node) -> Dictionary:
	var targets: Array[Node] = []
	var pending: Array[Node] = [root]
	while not pending.is_empty():
		var node: Node = pending.pop_back()
		if targets.size() >= 256:
			return McpResult.error(McpSceneContract.LIMIT_EXCEEDED, "The scene exceeds the guarded target limit", "Use a scene with at most 256 nodes", {"limit": 256, "actual": targets.size() + 1})
		targets.append(node)
		var children := node.get_children(true)
		for index in range(children.size() - 1, -1, -1):
			pending.append(children[index])
	var packed := PackedScene.new()
	var pack_error := packed.pack(root)
	if pack_error != OK:
		return McpResult.error(McpResult.INTERNAL_ERROR, "The complete persistent scene scope could not be inspected", "Fix scene ownership errors before retrying", {"native_error": pack_error})
	var properties := {}
	var property_count := 0
	var states: Array[Dictionary] = [{"state": packed.get_state(), "base": NodePath(".")}]
	var inspected_states := {}
	while not states.is_empty():
		var record: Dictionary = states.pop_back()
		var state: SceneState = record["state"]
		var base: NodePath = record["base"]
		var state_key := "%d:%s" % [state.get_instance_id(), String(base)]
		if inspected_states.has(state_key):
			continue
		if inspected_states.size() >= 256:
			return McpResult.error(McpSceneContract.LIMIT_EXCEEDED, "The scene exceeds the guarded source-state limit", "Use a scene with at most 256 distinct base and instance source states", {"limit": 256, "actual": inspected_states.size() + 1})
		inspected_states[state_key] = true
		var base_state := state.get_base_scene_state()
		if base_state != null:
			states.append({"state": base_state, "base": base})
		for index in state.get_node_count():
			var state_path := _joined_scene_path(base, state.get_node_path(index))
			var state_node: Node = root if state_path == NodePath(".") else root.get_node_or_null(state_path)
			if state_node != null:
				var target_path := "." if state_node == root else String(root.get_path_to(state_node))
				var names: Array[String] = []
				for existing_name in properties.get(target_path, []):
					names.append(String(existing_name))
				for property_index in state.get_node_property_count(index):
					var name := String(state.get_node_property_name(index, property_index))
					if name.is_empty() or names.has(name):
						continue
					property_count += 1
					if property_count > 128:
						return McpResult.error(McpSceneContract.LIMIT_EXCEEDED, "The scene exceeds the guarded persistent-property limit", "Use a scene scope with at most 128 stored source properties", {"limit": 128, "actual": property_count})
					names.append(name)
				properties[target_path] = names
			var instance := state.get_node_instance(index)
			if instance is PackedScene and state_node != null:
				states.append({"state": instance.get_state(), "base": state_path})
	return {"ok": true, "targets": targets, "properties": properties}

func _joined_scene_path(base: NodePath, relative: NodePath) -> NodePath:
	if base == NodePath("."):
		return relative
	if relative == NodePath("."):
		return base
	return NodePath("%s/%s" % [String(base), String(relative)])

func _special_history_states(direction: String) -> Dictionary:
	var histories := {}
	var blocked := false
	for record in [
		{"name": "global", "id": EditorUndoRedoManager.GLOBAL_HISTORY},
		{"name": "remote", "id": EditorUndoRedoManager.REMOTE_HISTORY},
	]:
		var special := _history.get_history_undo_redo(int(record["id"]))
		if special == null:
			histories[record["name"]] = {"exists": false}
			continue
		var state := {"exists": true, "version": special.get_version(), "current_action": special.get_current_action(), "has_undo": special.has_undo(), "has_redo": special.has_redo()}
		histories[record["name"]] = state
		if (direction == "undo" and special.has_undo()) or (direction == "redo" and special.has_redo()):
			blocked = true
	return {"blocked": blocked, "histories": histories}

func _special_histories_unchanged(before: Dictionary, after: Dictionary) -> bool:
	var before_histories: Dictionary = before.get("histories", {})
	var after_histories: Dictionary = after.get("histories", {})
	for name in ["global", "remote"]:
		if _special_history_content(before_histories.get(name, {})) != _special_history_content(after_histories.get(name, {})):
			return false
	return true

func _special_history_content(state: Dictionary) -> Dictionary:
	if not bool(state.get("exists", false)):
		return {"version": 1, "current_action": -1, "has_undo": false, "has_redo": false}
	return {"version": state.get("version"), "current_action": state.get("current_action"), "has_undo": state.get("has_undo"), "has_redo": state.get("has_redo")}

func _on_version_changed() -> void:
	_version_change_count += 1

func _is_dirty(root: Node) -> bool:
	if context.editor == null or root == null or not is_instance_valid(root):
		return false
	return context.editor.get_unsaved_scenes().has(root.scene_file_path)

@tool
class_name MutationService
extends RefCounted

const MAX_SNAPSHOT_BYTES: int = 16 * 1024 * 1024
const MAX_BATCH_ENTRIES: int = 64

static var _shared_failure: Dictionary = {}
static var _shared_failure_cleanup_only := false
static var _scene_recovery_by_root: Dictionary = {}

var context: McpContext
var undo_redo: EditorUndoRedoManager
var _last_failure: Dictionary = {}
var _temporary_counter: int = 0
var _resource_uids: Dictionary = {}
var _cleanup_failures: Array[Dictionary] = []
var _last_failure_cleanup_only := false

func _init(value: McpContext) -> void:
	context = value
	undo_redo = value.undo_redo

func set_property(object: Object, property: StringName, value: Variant, action_name: String = "Set property") -> Dictionary:
	var properties := {}
	properties[property] = value
	return set_properties(object, properties, action_name)

func set_properties(object: Object, properties: Dictionary, action_name: String = "Set properties") -> Dictionary:
	if object == null or not is_instance_valid(object):
		return McpResult.error(McpResult.NOT_FOUND, "Cannot set properties on an invalid object", "Resolve the object before changing its properties")
	var recovery_gate := _scene_recovery_gate(object)
	if not bool(recovery_gate.get("ok", false)):
		return recovery_gate
	if properties.is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The property update is empty", "Provide at least one property value")
	var changes: Array[Dictionary] = []
	for key in properties:
		var property := StringName(key)
		if String(property).is_empty():
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The property name is empty", "Provide a valid property name")
		if not _property_is_writable(object, property):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The property cannot be written", "Provide a writable property name", {"property": String(property)})
		changes.append({"property": property, "value": properties[key], "previous": object.get(property)})
	_reset_action_state()
	var apply_result := _apply_properties(object, changes)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(action_name, object)
	undo_redo.add_do_method(self, "_apply_properties", object, changes)
	undo_redo.add_undo_method(self, "_restore_properties", object, changes)
	undo_redo.commit_action(false)
	return _action_result({"changed": changes.size()})

func set_resource_property(resource: Resource, property: StringName, value: Variant, action_name: String = "Set resource property") -> Dictionary:
	if resource == null or not is_instance_valid(resource):
		return McpResult.error(McpResult.NOT_FOUND, "Cannot set a property on an invalid resource", "Resolve the resource before changing the property")
	return set_property(resource, property, value, action_name)

func add_node(parent: Node, node: Node, owner: Node = null, index: int = -1, action_name: String = "Add node") -> Dictionary:
	if parent == null or not is_instance_valid(parent) or node == null or not is_instance_valid(node):
		return McpResult.error(McpResult.NOT_FOUND, "Cannot add an invalid node", "Resolve the parent and node before changing the scene")
	if node.get_parent() != null:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The node already has a parent", "Remove the node from its current parent first")
	var recovery_gate := _scene_recovery_gate(parent)
	if not bool(recovery_gate.get("ok", false)):
		return recovery_gate
	if index < -1 or (index >= 0 and index > parent.get_child_count()):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The node index is outside the parent range", "Use -1 or an index within the parent child range", {"index": index, "child_count": parent.get_child_count()})
	var owner_map := _owner_snapshot(node)
	_reset_action_state()
	var apply_result := _apply_add_node(parent, node, owner, index, owner_map)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(action_name, parent)
	_add_do_branch_references(owner_map)
	undo_redo.add_do_method(self, "_apply_add_node", parent, node, owner, index, owner_map)
	undo_redo.add_undo_method(self, "_undo_add_node", parent, node, owner, index, owner_map)
	undo_redo.commit_action(false)
	return _action_result({"node": String(node.name), "index": index})

func remove_node(node: Node, action_name: String = "Remove node") -> Dictionary:
	if node == null or not is_instance_valid(node) or node.get_parent() == null:
		return McpResult.error(McpResult.NOT_FOUND, "Cannot remove an unattached node", "Resolve an attached scene node")
	var recovery_gate := _scene_recovery_gate(node)
	if not bool(recovery_gate.get("ok", false)):
		return recovery_gate
	var parent := node.get_parent()
	var index := node.get_index()
	var owner_map := _owner_snapshot(node)
	_reset_action_state()
	var apply_result := _apply_remove_node(parent, node, index, owner_map)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(action_name, parent)
	_add_undo_branch_references(owner_map)
	undo_redo.add_do_method(self, "_apply_remove_node", parent, node, index, owner_map)
	undo_redo.add_undo_method(self, "_undo_remove_node", parent, node, index, owner_map)
	undo_redo.commit_action(false)
	return _action_result({"node": String(node.name), "index": index})

func write_file(path: String, content: Variant, action_name: String = "Write file", postcondition: Callable = Callable(), history_context: Object = null, record_history: bool = true) -> Dictionary:
	return write_files([{"path": path, "content": content}], action_name, postcondition, history_context, record_history)

func write_files(entries: Array, action_name: String = "Write files", postcondition: Callable = Callable(), history_context: Object = null, record_history: bool = true) -> Dictionary:
	if entries.is_empty() or entries.size() > MAX_BATCH_ENTRIES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The file batch size is outside the supported range", "Provide 1 through 64 file entries", {"count": entries.size(), "maximum": MAX_BATCH_ENTRIES})
	var postcondition_supplied := not postcondition.is_null()
	var postcondition_owner: Variant = null
	if postcondition_supplied and postcondition.is_valid():
		postcondition_owner = postcondition.get_object()
	var snapshots: Array[Dictionary] = []
	var normalized_paths: Dictionary = {}
	for entry in entries:
		if not entry is Dictionary:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A file batch entry is not an object", "Provide path and content for every entry")
		var path_result := validate_path(entry.get("path"))
		if not bool(path_result.get("ok", false)):
			return path_result
		var path: String = path_result["value"]
		if normalized_paths.has(path):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The file batch contains a duplicate target", "Provide one entry for each normalized path", {"path": path, "reason": "duplicate_target"})
		normalized_paths[path] = true
		var content_result := _content_bytes(entry.get("content"))
		if not bool(content_result.get("ok", false)):
			return content_result
		var snapshot_result := _snapshot_file(path)
		if not bool(snapshot_result.get("ok", false)):
			return snapshot_result
		snapshots.append({
			"path": path,
			"before_existed": bool(snapshot_result["existed"]),
			"before": snapshot_result["content"],
			"after_existed": true,
			"after": content_result["value"],
		})
	history_context = _history_context(history_context)
	var recovery_gate := _scene_recovery_gate(history_context)
	if not bool(recovery_gate.get("ok", false)):
		return recovery_gate
	_reset_action_state()
	var apply_result := _apply_file_batch(snapshots, true, postcondition, postcondition_owner, postcondition_supplied)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	if record_history:
		_create_action(action_name, history_context)
		undo_redo.add_do_method(self, "_apply_file_batch", snapshots, true, postcondition, postcondition_owner, postcondition_supplied)
		undo_redo.add_undo_method(self, "_apply_file_batch", snapshots, false, postcondition, postcondition_owner, postcondition_supplied)
		undo_redo.commit_action(false)
	var paths: Array[String] = []
	for snapshot in snapshots:
		paths.append(String(snapshot["path"]))
	return _action_result({"paths": paths, "history_recorded": record_history})

func delete_file(path: String, action_name: String = "Delete file") -> Dictionary:
	var path_result := validate_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = path_result["value"]
	var snapshot_result := _snapshot_file(path)
	if not bool(snapshot_result.get("ok", false)):
		return snapshot_result
	if not bool(snapshot_result["existed"]):
		return McpResult.error(McpResult.NOT_FOUND, "The file to delete does not exist", "Provide an existing file path", {"path": path})
	var entry := {
		"path": path,
		"before_existed": true,
		"before": snapshot_result["content"],
		"after_existed": false,
		"after": PackedByteArray(),
	}
	_reset_action_state()
	var apply_result := _apply_file_batch([entry], true)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(action_name)
	undo_redo.add_do_method(self, "_apply_file_batch", [entry], true)
	undo_redo.add_undo_method(self, "_apply_file_batch", [entry], false)
	undo_redo.commit_action(false)
	return _action_result({"path": path})

func save_resource(resource: Resource, path: String, action_name: String = "Save resource", record_history: bool = true, create_only: bool = false) -> Dictionary:
	if resource == null or not is_instance_valid(resource):
		return McpResult.error(McpResult.NOT_FOUND, "Cannot save an invalid resource", "Resolve the resource before saving")
	var path_result := validate_path(path)
	if not bool(path_result.get("ok", false)):
		return path_result
	path = path_result["value"]
	if create_only and _path_entry_exists(path):
		return McpResult.error(McpResult.WRITE_FAILED, "The new Resource destination already exists", "Choose an absent destination before creation", {"path": path, "phase": "create_only", "published": false, "retry_safe": false})
	var parent_path := path.get_base_dir()
	if not DirAccess.dir_exists_absolute(ProjectSettings.globalize_path(parent_path)):
		return McpResult.error(McpResult.NOT_FOUND, "The resource parent directory does not exist", "Create the parent directory before saving the resource", {"path": path, "parent_path": parent_path, "changed": false, "rolled_back": false, "recovery_state": "unchanged"})
	var snapshot_result := _snapshot_file(path)
	if not bool(snapshot_result.get("ok", false)):
		return snapshot_result
	var entry := {
		"path": path,
		"resource": resource,
		"before_existed": bool(snapshot_result["existed"]),
		"before": snapshot_result["content"],
		"before_uid": _resource_uid(path),
		"after_existed": true,
		"after": PackedByteArray(),
		"after_uid": 0,
		"create_only": create_only,
	}
	_reset_action_state()
	var apply_result := _apply_save_resource(entry)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	if record_history:
		_create_action(action_name)
		undo_redo.add_do_method(self, "_restore_resource_state", path, true, entry["after"], entry["after_uid"], bool(entry["before_existed"]), entry["before"], entry["before_uid"])
		undo_redo.add_undo_method(self, "_restore_resource_state", path, bool(entry["before_existed"]), entry["before"], entry["before_uid"], true, entry["after"], entry["after_uid"])
		undo_redo.commit_action(false)
	return _action_result({"path": path, "history_recorded": record_history})

func save_scene(root: Node, path: String, action_name: String = "Save scene") -> Dictionary:
	if not is_instance_valid(root) or context.editor == null or context.editor.get_edited_scene_root() != root:
		return McpResult.error(McpResult.NOT_FOUND, "The scene save target is not the edited root", "Open the target scene before saving")
	var recovery_gate := _scene_recovery_gate(root)
	if not bool(recovery_gate.get("ok", false)):
		return recovery_gate
	var validation := validate_path(path)
	if not bool(validation.get("ok", false)):
		return validation
	path = String(validation["value"])
	if path.get_extension() not in ["tscn", "scn"]:
		return McpResult.error(McpResult.INVALID_PATH, "The scene save destination has an unsupported extension", "Use a .tscn or .scn path", {"path": path})
	var before := _snapshot_file(path)
	if not bool(before.get("ok", false)):
		return before
	var before_path := root.scene_file_path
	var before_uid := _resource_uid(path)
	var before_modified := FileAccess.get_modified_time(path) if bool(before["existed"]) else 0
	_reset_action_state()
	context.editor.save_scene_as(path, false)
	var after := _snapshot_file(path)
	var associated := is_instance_valid(root) and context.editor.get_edited_scene_root() == root and root.scene_file_path == path
	var saved: Resource = null
	if bool(after.get("ok", false)) and bool(after.get("existed", false)):
		saved = ResourceLoader.load(path, "PackedScene", ResourceLoader.CACHE_MODE_IGNORE)
	if not associated or not saved is PackedScene or not saved.can_instantiate():
		var restored := _restore_snapshot_after_replacement(path, before)
		var file_restored := bool(restored.get("target_ok", restored.get("ok", false)))
		if file_restored:
			_refresh_resource_uid(path, before_uid, bool(before["existed"]), ResourceLoader.get_resource_uid(path))
		if is_instance_valid(root):
			root.scene_file_path = before_path
			if context.editor.get_edited_scene_root() == root:
				context.editor.mark_scene_as_unsaved()
		var rolled_back := file_restored and is_instance_valid(root) and root.scene_file_path == before_path
		_record_failure(McpResult.WRITE_FAILED, "The native scene save did not produce a valid associated PackedScene", "Inspect the save failure and retained recovery paths before retrying", {"path": path, "snapshot_error": after.get("error", {}), "associated": associated, "rollback": restored, "rolled_back": rolled_back, "recovery_state": "prior_restored" if rolled_back else "manual_recovery_required", "recovery_path": restored.get("recovery_path", ""), "recovery_paths": restored.get("recovery_paths", [])})
		return _action_result({})
	var after_uid := _refresh_resource_uid(path, ResourceLoader.get_resource_uid(path), true)
	var entry := {"root": root, "path": path, "before_existed": before["existed"], "before": before["content"], "before_uid": before_uid, "before_path": before_path, "after": after["content"], "after_uid": after_uid}
	# Native saving marks the history saved. This action must not make the scene dirty again.
	_create_action(action_name, root, false)
	undo_redo.add_do_method(self, "_restore_scene_save", entry, true)
	undo_redo.add_undo_method(self, "_restore_scene_save", entry, false)
	undo_redo.commit_action(false)
	var save_verified: bool = not bool(before["existed"]) or before["content"] != after["content"] or before_path != path or before_modified != FileAccess.get_modified_time(path)
	return _action_result({"path": path, "save_verified": save_verified, "verification": "native_write_observed" if save_verified else "unchanged_file_native_result_unavailable", "undo_redo_marks_unsaved": true})

func _restore_scene_save(entry: Dictionary, forward: bool) -> Dictionary:
	_reset_action_state()
	var root: Node = entry["root"]
	if not is_instance_valid(root) or context.editor.get_edited_scene_root() != root:
		return _callback_failure(McpResult.NOT_FOUND, "The scene save history target is not the edited root", "Open the original scene before using its save history", {"path": entry["path"]}, false)
	var result := _restore_resource_state(entry["path"], true if forward else bool(entry["before_existed"]), entry["after"] if forward else entry["before"], int(entry["after_uid"] if forward else entry["before_uid"]), bool(entry["before_existed"]) if forward else true, entry["before"] if forward else entry["after"], int(entry["before_uid"] if forward else entry["after_uid"]))
	if bool(result.get("ok", false)):
		root.scene_file_path = String(entry["path"] if forward else entry["before_path"])
	# Restored bytes do not prove that the live scene matches the restored file.
	context.editor.mark_scene_as_unsaved()
	return result

func call_method_action(target: Object, method: StringName, arguments: Array = [], undo_method: StringName = StringName(""), undo_arguments: Array = [], action_name: String = "Call method", undo_target: Object = null, do_owner_map: Array = [], undo_owner_map: Array = [], history_context: Object = null) -> Dictionary:
	if target == null or not is_instance_valid(target) or not target.has_method(method):
		return McpResult.error(McpResult.NOT_FOUND, "The mutation method target is invalid", "Resolve an object that exposes the requested method", {"method": String(method)})
	if not String(undo_method).is_empty():
		if undo_target == null:
			undo_target = target
		if not is_instance_valid(undo_target) or not undo_target.has_method(undo_method):
			return McpResult.error(McpResult.NOT_FOUND, "The mutation undo target is invalid", "Resolve an object that exposes the undo method", {"method": String(undo_method)})
	history_context = _history_context(history_context if history_context != null else target)
	var recovery_gate := _scene_recovery_gate(history_context)
	if not bool(recovery_gate.get("ok", false)):
		return recovery_gate
	_reset_action_state()
	var apply_result := _apply_method_action(target, method, arguments, undo_target, undo_method, undo_arguments)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(action_name, history_context)
	_add_do_branch_references(do_owner_map)
	_add_undo_branch_references(undo_owner_map)
	undo_redo.add_do_method(self, "_apply_method_action", target, method, arguments, undo_target, undo_method, undo_arguments)
	if not String(undo_method).is_empty():
		undo_redo.add_undo_method(self, "_undo_method_action", undo_target, undo_method, undo_arguments, target, method, arguments)
	undo_redo.commit_action(false)
	return _action_result({"method": String(method)})

# Native autoload methods own their undo actions and deferred project save.
func add_autoload_singleton(name: String, path: String) -> Dictionary:
	_reset_action_state()
	context.plugin.add_autoload_singleton(name, path)
	var setting_name := "autoload/" + name
	if ProjectSettings.get_setting(setting_name, null) != "*" + ResourceUID.path_to_uid(path):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "Godot rejected the autoload name or path", "Choose a valid singleton name and res:// script or scene", {"name": name, "path": path})
	return McpResult.ok({"setting": setting_name, "save_pending": true})

func remove_autoload_singleton(name: String) -> Dictionary:
	_reset_action_state()
	context.plugin.remove_autoload_singleton(name)
	var setting_name := "autoload/" + name
	if ProjectSettings.has_setting(setting_name):
		return McpResult.error(McpResult.WRITE_FAILED, "Godot did not remove the autoload", "Inspect the project settings before retrying removal", {"name": name})
	return McpResult.ok({"setting": setting_name, "save_pending": true})

func update_project_setting(setting: StringName, value: Variant, action_name: String = "Update project setting") -> Dictionary:
	if String(setting).strip_edges().is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The project setting name is empty", "Provide a project setting name")
	var existed := ProjectSettings.has_setting(setting)
	var previous: Variant = ProjectSettings.get_setting(setting) if existed else null
	_reset_action_state()
	var apply_result := _apply_project_setting(setting, true, value, existed, previous)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(action_name)
	undo_redo.add_do_method(self, "_apply_project_setting", setting, true, value, existed, previous)
	undo_redo.add_undo_method(self, "_apply_project_setting", setting, existed, previous, true, value)
	undo_redo.commit_action(false)
	return _action_result({"setting": String(setting)})

func update_input_action(action_name: String, deadzone: float, events: Array = [], undo_action_name: String = "Update input action", preserve_events: bool = false, apply_editor: bool = false) -> Dictionary:
	if action_name.strip_edges().is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The input action name is empty", "Provide an input action name")
	if not is_finite(deadzone) or deadzone < 0.0 or deadzone > 1.0:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The input action deadzone is outside the supported range", "Provide a finite deadzone from 0 through 1", {"deadzone": deadzone})
	var existed := ProjectSettings.has_setting("input/" + action_name)
	var previous_setting: Variant = _input_setting_snapshot(action_name)
	if existed and not previous_setting is Dictionary:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The project input action setting is not a dictionary", "Repair the project input action setting before updating it", {"action": action_name})
	var previous_events: Variant = previous_setting.get("events", []) if existed else []
	var previous_deadzone: Variant = previous_setting.get("deadzone", 0.5) if existed else 0.5
	if not previous_events is Array or (not previous_deadzone is float and not previous_deadzone is int):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The project input action setting has invalid fields", "Repair the project input events and deadzone before updating the action", {"action": action_name})
	var old_deadzone := float(previous_deadzone)
	if not is_finite(old_deadzone) or old_deadzone < 0.0 or old_deadzone > 1.0:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The project input action deadzone is outside the supported range", "Repair the project deadzone to a finite value from 0 through 1", {"action": action_name})
	var new_events: Dictionary
	if preserve_events:
		new_events = _copy_input_events(previous_events, false)
	else:
		if events.size() > MAX_BATCH_ENTRIES:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The input action event count exceeds the supported limit", "Provide no more than 64 input events", {"count": events.size(), "maximum": MAX_BATCH_ENTRIES})
		new_events = _copy_input_events(events, true)
	if not bool(new_events.get("ok", false)):
		return new_events
	var old_events := _copy_input_events(previous_events, false)
	if not bool(old_events.get("ok", false)):
		return old_events
	_reset_action_state()
	var desired_setting := _input_setting_for_update(previous_setting, deadzone, new_events["value"])
	var desired_state := {"existed": true, "deadzone": deadzone, "events": new_events["value"], "setting": desired_setting}
	var previous_state := {"existed": existed, "deadzone": old_deadzone, "events": old_events["value"], "setting": previous_setting}
	if apply_editor:
		previous_state["native"] = _native_input_action_snapshot(action_name)
		desired_state["native"] = input_editor_state(deadzone, new_events["value"])
	var apply_result := _apply_input_action(action_name, desired_state, previous_state)
	if not bool(apply_result.get("ok", false)):
		return _action_result({})
	_create_action(undo_action_name)
	undo_redo.add_do_method(self, "_apply_input_action", action_name, desired_state, previous_state)
	undo_redo.add_undo_method(self, "_apply_input_action", action_name, previous_state, desired_state)
	undo_redo.commit_action(false)
	return _action_result({"action": action_name, "deadzone": deadzone, "event_count": new_events["value"].size(), "created": not existed, "preserved_events": preserve_events})

func remove_input_action(action_name: String, undo_action_name: String = "Remove input action") -> Dictionary:
	if action_name.strip_edges().is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The input action name is empty", "Provide an input action name")
	if action_name.begins_with("ui_"):
		return McpResult.error(McpResult.UNSUPPORTED, "Built-in input actions cannot be removed", "Update the action override instead", {"action": action_name})
	var existed := ProjectSettings.has_setting("input/" + action_name)
	var native := _native_input_action_snapshot(action_name)
	if not existed and not bool(native["existed"]):
		return McpResult.ok({"action": action_name, "changed": false})
	var setting: Variant = _input_setting_snapshot(action_name)
	if existed and not setting is Dictionary:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The project input action setting is not a dictionary", "Repair the input action setting before removal", {"action": action_name})
	var previous := {"existed": existed, "setting": setting, "events": setting.get("events", []) if existed else [], "native": native}
	var desired := {"existed": false, "native": {"existed": false}}
	_reset_action_state()
	var applied := _apply_input_action(action_name, desired, previous)
	if not bool(applied.get("ok", false)):
		return _action_result({})
	_create_action(undo_action_name)
	undo_redo.add_do_method(self, "_apply_input_action", action_name, desired, previous)
	undo_redo.add_undo_method(self, "_apply_input_action", action_name, previous, desired)
	undo_redo.commit_action(false)
	return _action_result({"action": action_name, "removed": true})

func _native_input_action_snapshot(action_name: String) -> Dictionary:
	if not InputMap.has_action(action_name):
		return {"existed": false}
	return {"existed": true, "deadzone": InputMap.action_get_deadzone(action_name), "events": InputMap.action_get_events(action_name).duplicate_deep(Resource.DEEP_DUPLICATE_ALL)}

static func input_editor_state(deadzone: float, events: Array) -> Dictionary:
	var native_events := events.duplicate_deep(Resource.DEEP_DUPLICATE_ALL)
	for event in native_events:
		if event is InputEventKey and event.device == 0:
			event.device = InputEvent.DEVICE_ID_KEYBOARD
		elif event is InputEventMouse and event.device == 0:
			event.device = InputEvent.DEVICE_ID_MOUSE
	return {"existed": true, "deadzone": PackedFloat32Array([deadzone])[0], "events": native_events}

static func validate_path(raw_path: Variant, allow_read_root: bool = false) -> Dictionary:
	if not raw_path is String:
		return McpResult.error(McpResult.INVALID_PATH, "The path is not a string", "Provide a canonical res:// or user:// path", {"reason": "not_string"})
	var path: String = raw_path
	if path.to_utf8_buffer().has(0) or path.contains(String.chr(0xFFFD)):
		return _invalid_path(path, "nul", "Remove the NUL character from the path")
	if path.contains("\\"):
		return _invalid_path(path, "backslash", "Use forward slashes in the virtual path")
	var prefix := ""
	if path.begins_with("res://"):
		prefix = "res://"
	elif path.begins_with("user://"):
		prefix = "user://"
	else:
		return _invalid_path(path, "prefix", "Use a canonical res:// or user:// path")
	var relative := path.substr(prefix.length())
	if relative.is_empty():
		if allow_read_root:
			return {"ok": true, "value": prefix}
		return _invalid_path(path, "write_root", "Use a file path below the virtual root")
	if relative.begins_with("/") or relative.ends_with("/"):
		return _invalid_path(path, "empty_segment", "Remove empty path segments")
	for segment in relative.split("/"):
		if segment.is_empty():
			return _invalid_path(path, "empty_segment", "Remove empty path segments")
		if segment == ".":
			return _invalid_path(path, "dot_segment", "Remove dot path segments")
		if segment == "..":
			return _invalid_path(path, "parent_segment", "Remove parent path segments")
	var absolute := ProjectSettings.globalize_path(path)
	var symlink := _existing_symlink_component(absolute)
	if not symlink.is_empty():
		return _invalid_path(path, "symlink_component", "Use a path without symlink components", {"component": symlink})
	return {"ok": true, "value": path}

static func is_allowed_path(path: String) -> bool:
	return bool(validate_path(path).get("ok", false))

func get_last_failure() -> Dictionary:
	return _last_failure.duplicate(true)

static func reset_shared_failure() -> void:
	_shared_failure = {}
	_shared_failure_cleanup_only = false

static func get_shared_failure() -> Dictionary:
	return _shared_failure.duplicate(true)

static func scene_recovery_required(root: Node) -> bool:
	_prune_scene_recoveries()
	if root == null or not is_instance_valid(root):
		return false
	var entry: Dictionary = _scene_recovery_by_root.get(root.get_instance_id(), {})
	if entry.is_empty():
		return false
	var root_ref: Variant = entry.get("root")
	if not root_ref is WeakRef or root_ref.get_ref() != root:
		_scene_recovery_by_root.erase(root.get_instance_id())
		return false
	return true

static func require_scene_recovery(root: Node, plan: Dictionary) -> void:
	if root == null or not is_instance_valid(root):
		return
	_scene_recovery_by_root[root.get_instance_id()] = {"root": weakref(root), "plan": plan}

static func clear_scene_recovery_after_verified_restore(root: Node) -> void:
	if root != null and is_instance_valid(root):
		_scene_recovery_by_root.erase(root.get_instance_id())

static func _prune_scene_recoveries() -> void:
	for key in _scene_recovery_by_root.keys():
		var entry: Dictionary = _scene_recovery_by_root.get(key, {})
		var root_ref: Variant = entry.get("root")
		var stored_root: Variant = root_ref.get_ref() if root_ref is WeakRef else null
		var invalid := stored_root == null or not is_instance_valid(stored_root)
		if invalid:
			_scene_recovery_by_root.erase(key)

func _apply_properties(object: Object, changes: Array) -> Dictionary:
	_reset_action_state()
	if object == null or not is_instance_valid(object):
		return _callback_failure(McpResult.NOT_FOUND, "The property target became invalid", "Resolve the target before retrying", {}, false)
	var result := _set_property_values(object, changes, "value")
	if bool(result.get("ok", false)):
		return result
	var rolled_back := _restore_property_values(object, changes)
	_record_failure(McpResult.WRITE_FAILED, "The property postcondition failed", "The property update was rolled back", {"rolled_back": rolled_back, "recovery_state": "prior_restored" if rolled_back else "manual_recovery_required"})
	return {"ok": false, "changed": bool(result.get("changed", false))}

func _restore_properties(object: Object, changes: Array) -> Dictionary:
	_reset_action_state()
	if object == null or not is_instance_valid(object):
		return _callback_failure(McpResult.NOT_FOUND, "The property target became invalid during restore", "Resolve the target before retrying", {}, false)
	var result := _set_property_values(object, changes, "previous")
	if bool(result.get("ok", false)):
		return result
	var compensation := _set_property_values(object, changes, "value")
	_record_failure(McpResult.WRITE_FAILED, "The property restore postcondition failed", "The property update was compensated when possible", {"undo_failure": result, "compensation": compensation, "rolled_back": bool(compensation.get("ok", false)), "recovery_state": "prior_restored" if bool(compensation.get("ok", false)) else "manual_recovery_required"})
	return {"ok": false, "changed": bool(result.get("changed", false))}

func _set_property_values(object: Object, changes: Array, value_key: String) -> Dictionary:
	var changed := false
	for change in changes:
		if not change is Dictionary or not change.has("property") or not change.has(value_key) or not _property_is_writable(object, StringName(change["property"])):
			return {"ok": false, "changed": changed}
		object.set(change["property"], change[value_key])
		changed = true
	return {"ok": _verify_property_values(object, changes, value_key), "changed": changed}

func _callback_failure(code: String, message: String, hint: String, details: Dictionary, changed: bool) -> Dictionary:
	var failure_details := details.duplicate(true)
	failure_details["rolled_back"] = bool(failure_details.get("rolled_back", false))
	failure_details["recovery_state"] = String(failure_details.get("recovery_state", "unchanged" if not changed else "manual_recovery_required"))
	_record_failure(code, message, hint, failure_details)
	return {"ok": false, "changed": changed}

func _apply_add_node(parent: Node, node: Node, owner: Node, index: int, owner_map: Array) -> Dictionary:
	_reset_action_state()
	if parent == null or not is_instance_valid(parent) or node == null or not is_instance_valid(node) or node.get_parent() != null:
		return _callback_failure(McpResult.WRITE_FAILED, "The node add precondition failed", "Verify the parent and node attachment before retrying", {}, false)
	parent.add_child(node)
	if index >= 0:
		parent.move_child(node, index)
	_apply_owner_map(owner_map)
	node.set_owner(owner)
	if node.get_parent() != parent or (index >= 0 and node.get_index() != index) or node.owner != owner or not _verify_owner_map(owner_map, node, owner):
		var rolled_back := _remove_added_node(parent, node, owner_map)
		_record_failure(McpResult.WRITE_FAILED, "The node add postcondition failed", "The node add was rolled back", {"rolled_back": rolled_back, "recovery_state": "prior_restored" if rolled_back else "manual_recovery_required"})
		return {"ok": false, "changed": true}
	return {"ok": true, "changed": true}

func _undo_add_node(parent: Node, node: Node, owner: Node, index: int, owner_map: Array) -> Dictionary:
	_reset_action_state()
	if parent == null or not is_instance_valid(parent) or node == null or not is_instance_valid(node) or node.get_parent() != parent:
		return _callback_failure(McpResult.WRITE_FAILED, "The node add undo precondition failed", "Restore the expected parent and node before retrying", {}, false)
	parent.remove_child(node)
	if node.get_parent() != null or not _restore_owner_map(node, owner_map):
		var compensation := _restore_added_node_state(parent, node, owner, index, owner_map)
		_record_failure(McpResult.WRITE_FAILED, "The node add undo postcondition failed", "The node add was compensated when possible", {"undo_failure": {"ok": false, "changed": true}, "compensation": compensation, "rolled_back": compensation, "recovery_state": "prior_restored" if compensation else "manual_recovery_required"})
		return {"ok": false, "changed": true}
	return {"ok": true, "changed": true}

func _restore_added_node_state(parent: Node, node: Node, owner: Node, index: int, owner_map: Array) -> bool:
	if node.get_parent() == null:
		parent.add_child(node)
		if index >= 0:
			parent.move_child(node, index)
	_apply_owner_map(owner_map)
	node.set_owner(owner)
	return node.get_parent() == parent and (index < 0 or node.get_index() == index) and node.owner == owner and _verify_owner_map(owner_map, node, owner)

func _detach_removed_node_state(node: Node, owner_map: Array) -> bool:
	if node.get_parent() != null:
		node.get_parent().remove_child(node)
	return node.get_parent() == null and _verify_detached_owner_map(owner_map, node)

func _apply_remove_node(parent: Node, node: Node, index: int, owner_map: Array) -> Dictionary:
	_reset_action_state()
	if parent == null or not is_instance_valid(parent) or node == null or not is_instance_valid(node) or node.get_parent() != parent:
		return _callback_failure(McpResult.WRITE_FAILED, "The node remove precondition failed", "Verify the parent and node attachment before retrying", {}, false)
	parent.remove_child(node)
	if node.get_parent() != null or not _verify_detached_owner_map(owner_map, node):
		var rolled_back := _restore_removed_node(parent, node, index, owner_map)
		_record_failure(McpResult.WRITE_FAILED, "The node remove postcondition failed", "The node removal was rolled back", {"rolled_back": rolled_back, "recovery_state": "prior_restored" if rolled_back else "manual_recovery_required"})
		return {"ok": false, "changed": true}
	return {"ok": true, "changed": true}

func _undo_remove_node(parent: Node, node: Node, index: int, owner_map: Array) -> Dictionary:
	_reset_action_state()
	if parent == null or not is_instance_valid(parent) or node == null or not is_instance_valid(node) or node.get_parent() != null:
		return _callback_failure(McpResult.WRITE_FAILED, "The node remove undo precondition failed", "Restore the detached node before retrying", {}, false)
	parent.add_child(node)
	if index >= 0:
		parent.move_child(node, index)
	if not _restore_owner_map(node, owner_map) or node.get_parent() != parent or node.get_index() != index or not _verify_owner_map(owner_map, node, null, false):
		parent.remove_child(node)
		var compensation := _detach_removed_node_state(node, owner_map)
		_record_failure(McpResult.WRITE_FAILED, "The node remove undo postcondition failed", "The node removal was compensated when possible", {"undo_failure": {"ok": false, "changed": true}, "compensation": compensation, "rolled_back": compensation, "recovery_state": "prior_restored" if compensation else "manual_recovery_required"})
		return {"ok": false, "changed": true}
	return {"ok": true, "changed": true}

func _apply_file_batch(entries: Array, forward: bool, postcondition: Callable = Callable(), _postcondition_owner: Variant = null, postcondition_supplied: bool = false) -> Dictionary:
	_reset_action_state()
	var operations: Array[Dictionary] = []
	var staged: Array[Dictionary] = []
	for entry in entries:
		var desired_existed: bool = bool(entry["after_existed"] if forward else entry["before_existed"])
		var desired: PackedByteArray = entry["after"] if forward else entry["before"]
		var rollback_existed: bool = bool(entry["before_existed"] if forward else entry["after_existed"])
		var rollback: PackedByteArray = entry["before"] if forward else entry["after"]
		var operation := {"path": String(entry["path"]), "desired_existed": desired_existed, "desired": desired, "rollback_existed": rollback_existed, "rollback": rollback, "temp": ""}
		if desired_existed:
			var temp_path := _temporary_path(String(entry["path"]))
			if not _stage_bytes(temp_path, desired):
				_cleanup_staged(staged)
				return {"ok": false, "changed": false}
			operation["temp"] = temp_path
			staged.append(operation)
		operations.append(operation)
	var replaced: Array[Dictionary] = []
	var changed := false
	for operation in operations:
		replaced.append(operation)
		var replacement := _replace_operation(operation)
		operation["changed"] = bool(replacement.get("changed", false))
		changed = changed or bool(operation["changed"])
		if not bool(replacement.get("ok", false)):
			var rollback_result := _rollback_operations(replaced)
			var cleanup_ok := _cleanup_staged(staged)
			var rolled_back := bool(rollback_result.get("ok", false))
			_record_failure(McpResult.WRITE_FAILED, "The file batch failed", "The file batch state was restored when possible", {"changed": changed, "rollback": rollback_result, "rollback_failures": rollback_result.get("failures", []), "recovery_path": rollback_result.get("recovery_path", ""), "recovery_paths": rollback_result.get("recovery_paths", []), "cleanup_failures": _cleanup_failures.duplicate(true), "rolled_back": changed and rolled_back, "recovery_state": "unchanged" if not changed else "prior_restored" if rolled_back else "manual_recovery_required", "cleanup_ok": cleanup_ok})
			return {"ok": false, "changed": changed}
	if not _cleanup_staged(staged):
		var rollback_result := _rollback_operations(replaced)
		var rolled_back := bool(rollback_result.get("ok", false))
		_record_failure(McpResult.WRITE_FAILED, "The file batch cleanup failed", "The file batch state was restored when possible", {"changed": changed, "rollback": rollback_result, "rollback_failures": rollback_result.get("failures", []), "recovery_path": rollback_result.get("recovery_path", ""), "recovery_paths": rollback_result.get("recovery_paths", []), "cleanup_failures": _cleanup_failures.duplicate(true), "rolled_back": changed and rolled_back, "recovery_state": "unchanged" if not changed else "prior_restored" if rolled_back else "manual_recovery_required"})
		return {"ok": false, "changed": changed}
	var postcondition_result := _run_file_postcondition(postcondition, entries, _postcondition_owner, postcondition_supplied)
	if not bool(postcondition_result.get("ok", false)):
		var rollback_result := _rollback_operations(replaced)
		var compensation := {"ok": true, "skipped": not bool(rollback_result.get("ok", false))}
		if bool(rollback_result.get("ok", false)):
			compensation = _run_file_postcondition(postcondition, entries, _postcondition_owner, postcondition_supplied)
		var rolled_back := changed and bool(rollback_result.get("ok", false)) and bool(compensation.get("ok", false))
		var recovery_state := "unchanged" if not changed else "prior_restored" if rolled_back else "manual_recovery_required"
		_record_failure(McpResult.WRITE_FAILED, "The file postcondition failed", "The file state was compensated when possible", {"changed": changed, "postcondition": postcondition_result, "rollback": rollback_result, "rollback_failures": rollback_result.get("failures", []), "compensation": compensation, "recovery_path": rollback_result.get("recovery_path", ""), "recovery_paths": rollback_result.get("recovery_paths", []), "cleanup_failures": _dedupe_cleanup_failures(_cleanup_failures.duplicate(true)), "rolled_back": rolled_back, "recovery_state": recovery_state})
		return {"ok": false, "changed": changed}
	return {"ok": true, "changed": changed}


func _run_file_postcondition(postcondition: Callable, entries: Array, _postcondition_owner: Variant = null, postcondition_supplied: bool = false) -> Dictionary:
	if not postcondition_supplied:
		return {"ok": true}
	if not postcondition.is_valid():
		return {"ok": false, "callback": {"ok": false, "error": ERR_INVALID_DATA, "reason": "invalid_callback"}}
	for entry in entries:
		var path := String(entry["path"])
		var state_result := _snapshot_file(path)
		if not bool(state_result.get("ok", false)):
			return {"ok": false, "path": path, "state": state_result, "callback": {"ok": false, "error": state_result}}
		var state := {"path": path, "existed": bool(state_result.get("existed", false)), "content": state_result.get("content", PackedByteArray())}
		var callback_result: Variant
		if postcondition.get_argument_count() <= 0:
			callback_result = postcondition.call()
		elif postcondition.get_argument_count() == 1:
			callback_result = postcondition.call(state)
		else:
			callback_result = postcondition.call(path, state)
		if callback_result is Error and int(callback_result) != OK:
			return {"ok": false, "path": path, "state": state, "callback": {"ok": false, "error": callback_result}}
		if callback_result is bool and not callback_result:
			return {"ok": false, "path": path, "state": state, "callback": {"ok": false, "result": callback_result}}
		if callback_result is Dictionary and callback_result.has("ok") and not bool(callback_result["ok"]):
			return {"ok": false, "path": path, "state": state, "callback": callback_result}
	return {"ok": true}

func _apply_save_resource(entry: Dictionary) -> Dictionary:
	_reset_action_state()
	var path: String = entry["path"]
	var validation := validate_path(path)
	if not bool(validation.get("ok", false)):
		_record_result_failure(validation)
		return {"ok": false, "changed": false}
	var temp_path := _temporary_path(path, true)
	if temp_path.is_empty():
		_record_write_failure(path, ERR_CANT_CREATE, {"phase": "resource_stage"})
		return {"ok": false, "changed": false}
	var save_error: Error = ResourceSaver.save(entry["resource"], temp_path)
	if save_error != OK:
		_cleanup_staged([{ "temp": temp_path }])
		_record_failure(McpResult.WRITE_FAILED, "The resource staging save failed", "The target resource remained unchanged", {"path": path, "stage_path": temp_path, "save_error": save_error, "changed": false, "rolled_back": false, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false}
	var before_existed := bool(entry["before_existed"])
	var before_uid := int(entry["before_uid"])
	if before_existed and before_uid > 0:
		ResourceSaver.set_uid(temp_path, before_uid)
	var staged_result := _snapshot_file(temp_path)
	if not bool(staged_result.get("ok", false)) or not bool(staged_result.get("existed", false)):
		_cleanup_staged([{ "temp": temp_path }])
		if bool(staged_result.get("ok", false)):
			_record_write_failure(path, ERR_FILE_NOT_FOUND, {"phase": "resource_stage_verify", "stage_path": temp_path})
		else:
			_record_result_failure(staged_result)
		return {"ok": false, "changed": false}
	var staged_uid := ResourceLoader.get_resource_uid(temp_path)
	var expected_uid := before_uid if before_existed and before_uid > 0 else staged_uid
	if expected_uid > 0 and staged_uid != expected_uid:
		_cleanup_staged([{ "temp": temp_path }])
		_record_failure(McpResult.WRITE_FAILED, "The staged resource UID verification failed", "The target resource remained unchanged", {"path": path, "stage_path": temp_path, "phase": "resource_uid_stage_verify", "expected_uid": expected_uid, "staged_uid": staged_uid, "changed": false, "rolled_back": false, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false}
	var replacement := _replace_from_stage(temp_path, path, staged_result["content"], expected_uid, bool(entry.get("create_only", false)))
	_cleanup_staged([{ "temp": temp_path }])
	if not bool(replacement.get("ok", false)):
		if bool(replacement.get("changed", false)):
			_compensate_resource_save(entry, replacement, staged_uid)
		return {"ok": false, "changed": bool(replacement.get("changed", false))}
	entry["after"] = staged_result["content"]
	entry["after_uid"] = _refresh_resource_uid(path, int(entry["after_uid"]), true, staged_uid)
	if expected_uid > 0 and not _resource_uid_matches(path, expected_uid):
		_record_failure(McpResult.WRITE_FAILED, "The saved resource UID verification failed", "The target resource bytes were written but the final UID mapping is invalid", {"path": path, "phase": "resource_uid_final_verify", "expected_uid": expected_uid, "actual_uid": ResourceLoader.get_resource_uid(path), "changed": true, "rolled_back": false, "recovery_state": "manual_recovery_required"})
		_compensate_resource_save(entry, replacement, staged_uid)
		return {"ok": false, "changed": true}
	return {"ok": true, "changed": true}

func _compensate_resource_save(entry: Dictionary, replacement: Dictionary, staged_uid: int) -> void:
	var path: String = entry["path"]
	var existed := bool(entry["before_existed"])
	var uid := int(entry["before_uid"])
	var previous := {"existed": existed, "content": entry["before"]}
	var compensation := {"ok": true, "target_ok": true}
	if not _snapshot_matches(_snapshot_file(path), existed, entry["before"]):
		compensation = _restore_snapshot_after_replacement(path, previous)
	var restored := _snapshot_matches(_snapshot_file(path), existed, entry["before"])
	if restored:
		if staged_uid > 0 and staged_uid != uid and ResourceUID.has_id(staged_uid) and ResourceUID.get_id_path(staged_uid) == path:
			ResourceUID.remove_id(staged_uid)
		_refresh_resource_uid(path, uid, existed, staged_uid)
		restored = not existed or _resource_uid_matches(path, uid)
	var recovery_paths: Array[String] = []
	for result in [replacement, compensation]:
		var paths: Array = result.get("recovery_paths", []).duplicate()
		paths.append(String(result.get("recovery_path", "")))
		paths.append(String(result.get("backup_path", "")))
		for recovery_path in paths:
			if not String(recovery_path).is_empty() and _path_entry_exists(recovery_path) and not recovery_paths.has(recovery_path):
				recovery_paths.append(recovery_path)
	_record_failure(McpResult.WRITE_FAILED, "The resource save failed after the target changed", "The prior resource state was restored when possible", {"path": path, "replacement": replacement, "compensation": compensation, "changed": true, "rolled_back": restored, "recovery_state": "prior_restored" if restored else "manual_recovery_required", "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths, "cleanup_failures": _cleanup_failures.duplicate(true)})

func _restore_resource_state(path: String, existed: bool, content: PackedByteArray, uid: int, forward_existed: bool, forward_content: PackedByteArray, forward_uid: int) -> Dictionary:
	_reset_action_state()
	var result := _restore_file_state_internal(path, existed, content)
	if bool(result.get("ok", false)):
		var restored_staged_uid := int(result.get("staged_uid", 0))
		if not existed and restored_staged_uid <= 0:
			restored_staged_uid = forward_uid
		_refresh_resource_uid(path, uid, existed, restored_staged_uid)
		if not bool(result.get("cleanup_ok", true)):
			_record_failure(McpResult.WRITE_FAILED, "The resource restore cleanup failed", "The target resource state was restored", {"cleanup_failures": result.get("cleanup_failures", []), "rolled_back": true, "recovery_state": "prior_restored"})
		return result
	var compensation := _restore_file_state_internal(path, forward_existed, forward_content)
	_refresh_resource_uid(path, forward_uid, forward_existed, int(compensation.get("staged_uid", uid)))
	var compensation_ok := bool(compensation.get("target_ok", compensation.get("ok", false)))
	_record_failure(McpResult.WRITE_FAILED, "The resource restore failed", "The resource state was compensated when possible", {"undo_failure": result, "compensation": compensation, "rolled_back": compensation_ok, "recovery_state": "prior_restored" if compensation_ok else "manual_recovery_required", "cleanup_failures": _dedupe_cleanup_failures(result.get("cleanup_failures", []) + compensation.get("cleanup_failures", []))})
	return {"ok": false, "changed": bool(result.get("changed", false))}

func _resource_uid(path: String) -> int:
	if _resource_uids.has(path):
		return int(_resource_uids[path])
	var uid: int = ResourceLoader.get_resource_uid(path)
	if uid > 0:
		_resource_uids[path] = uid
		return uid
	if not FileAccess.file_exists(path):
		return 0
	uid = ResourceUID.create_id()
	ResourceUID.add_id(uid, path)
	_resource_uids[path] = uid
	return uid

func _resource_uid_matches(path: String, expected_uid: int) -> bool:
	if expected_uid <= 0:
		return true
	return ResourceLoader.get_resource_uid(path) == expected_uid and ResourceUID.has_id(expected_uid) and ResourceUID.get_id_path(expected_uid) == path

func _refresh_resource_uid(path: String, expected_uid: int, existed: bool, stale_uid: int = 0) -> int:
	if not existed:
		var uid_to_remove := stale_uid if stale_uid > 0 else expected_uid
		if uid_to_remove > 0 and ResourceUID.has_id(uid_to_remove) and ResourceUID.get_id_path(uid_to_remove) == path:
			ResourceUID.remove_id(uid_to_remove)
		_resource_uids.erase(path)
		return 0
	var uid: int = ResourceLoader.get_resource_uid(path)
	if uid <= 0:
		uid = expected_uid
	if uid <= 0:
		uid = int(_resource_uids.get(path, 0))
	if uid <= 0:
		uid = ResourceUID.create_id()
	if uid > 0:
		var current_uid: int = ResourceLoader.get_resource_uid(path)
		if current_uid > 0 and current_uid != uid:
			ResourceUID.remove_id(current_uid)
		if ResourceUID.has_id(uid) and ResourceUID.get_id_path(uid) == path:
			_resource_uids[path] = uid
			return uid
		if ResourceUID.has_id(uid) and ResourceUID.get_id_path(uid) != path:
			ResourceUID.remove_id(uid)
		ResourceUID.add_id(uid, path)
		_resource_uids[path] = uid
	return uid

func _restore_file_state_internal(path: String, existed: bool, content: PackedByteArray) -> Dictionary:
	var operation := {"path": path, "desired_existed": existed, "desired": content, "rollback_existed": not existed, "rollback": PackedByteArray(), "temp": ""}
	var staged_uid := 0
	if existed:
		var temp_path := _temporary_path(path, true)
		if not _stage_bytes(temp_path, content):
			return {"ok": false, "target_ok": false, "changed": false, "cleanup_ok": true}
		operation["temp"] = temp_path
		staged_uid = ResourceLoader.get_resource_uid(temp_path)
		operation["desired_uid"] = staged_uid
	var cleanup_start := _cleanup_failures.size()
	var replacement := _replace_operation(operation)
	var cleaned := _cleanup_staged([operation])
	var cleanup_failures: Array = _dedupe_cleanup_failures(_cleanup_failures.slice(cleanup_start))
	var final_result := _snapshot_file(path)
	var target_ok := bool(final_result.get("ok", false)) and bool(final_result.get("existed", false)) == existed
	if existed and target_ok:
		target_ok = final_result["content"] == content
	if existed and target_ok and staged_uid > 0:
		target_ok = _resource_uid_matches(path, staged_uid)
	return {"ok": target_ok, "target_ok": target_ok, "changed": bool(replacement.get("changed", false)), "cleanup_ok": cleaned, "cleanup_failures": cleanup_failures, "verification": final_result, "replacement": replacement, "staged_uid": staged_uid}

func _replace_operation(operation: Dictionary) -> Dictionary:
	var path: String = operation["path"]
	var desired_existed: bool = bool(operation["desired_existed"])
	if desired_existed:
		return _replace_from_stage(String(operation["temp"]), path, operation["desired"], int(operation.get("desired_uid", 0)))
	var validation := validate_path(path)
	if not bool(validation.get("ok", false)):
		_record_result_failure(validation)
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var previous := _snapshot_file(path)
	if not bool(previous.get("ok", false)):
		_record_result_failure(previous)
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	if not bool(previous.get("existed", false)):
		return {"ok": true, "changed": false, "recovery_state": "unchanged"}
	var backup_result := _create_verified_backup(path, previous)
	if not bool(backup_result.get("ok", false)):
		_record_failure(McpResult.WRITE_FAILED, "The file backup failed", "The original file remained in place", {"path": path, "backup": backup_result, "rolled_back": false, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var backup_path := String(backup_result.get("path", ""))
	var remove_result := _remove_owned_artifact(path, "remove_target")
	if not bool(remove_result.get("ok", false)):
		_record_failure(McpResult.WRITE_FAILED, "The file removal failed", "The original file remained in place", {"path": path, "backup_path": backup_path, "error": remove_result.get("error", ERR_FILE_CANT_WRITE), "rolled_back": false, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	if _path_entry_exists(path):
		var restore_result := _restore_verified_backup(path, backup_path)
		_record_failure(McpResult.WRITE_FAILED, "The file removal postcondition failed", "The original file was restored when possible", {"path": path, "backup_path": backup_path, "rollback": restore_result, "rolled_back": bool(restore_result.get("target_ok", false)), "recovery_state": "prior_restored" if bool(restore_result.get("target_ok", false)) else "manual_recovery_required", "cleanup_failures": restore_result.get("cleanup_failures", [])})
		return {"ok": false, "changed": true, "recovery_state": "prior_restored" if bool(restore_result.get("target_ok", false)) else "manual_recovery_required"}
	var cleanup_result := _remove_owned_artifact(backup_path, "backup_cleanup")
	if not bool(cleanup_result.get("ok", false)):
		_record_cleanup_failure(backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "backup_cleanup")
		_record_failure(McpResult.WRITE_FAILED, "The file deletion cleanup failed", "The target state changed and the prior bytes remain recoverable", {"path": path, "backup_path": backup_path, "cleanup_failures": _cleanup_failures.duplicate(true), "rolled_back": false, "recovery_state": "manual_recovery_required"})
		return {"ok": false, "changed": true, "recovery_state": "manual_recovery_required"}
	return {"ok": true, "changed": true, "recovery_state": "unchanged"}

func _stage_bytes(temp_path: String, content: PackedByteArray) -> bool:
	if content.size() > MAX_SNAPSHOT_BYTES:
		_record_write_failure(temp_path, ERR_OUT_OF_MEMORY)
		return false
	var validation := validate_path(temp_path)
	if not bool(validation.get("ok", false)):
		_record_result_failure(validation)
		return false
	var absolute := ProjectSettings.globalize_path(temp_path)
	if _path_entry_exists(temp_path) or DirAccess.dir_exists_absolute(absolute):
		_record_write_failure(temp_path, ERR_FILE_CANT_WRITE)
		return false
	var file := FileAccess.open(temp_path, FileAccess.WRITE)
	if file == null:
		_record_write_failure(temp_path, FileAccess.get_open_error())
		_cleanup_staged([{ "temp": temp_path }])
		return false
	file.store_buffer(content)
	file.flush()
	var write_error: Error = file.get_error()
	file.close()
	if write_error != OK:
		_record_write_failure(temp_path, write_error)
		_cleanup_staged([{ "temp": temp_path }])
		return false
	var staged := _snapshot_file(temp_path)
	if not bool(staged.get("ok", false)) or not bool(staged.get("existed", false)) or staged["content"] != content:
		if bool(staged.get("ok", false)):
			_record_write_failure(temp_path, ERR_INVALID_DATA)
		else:
			_record_result_failure(staged)
		_cleanup_staged([{ "temp": temp_path }])
		return false
	return true

func _create_verified_backup(path: String, snapshot: Dictionary) -> Dictionary:
	if not bool(snapshot.get("existed", false)):
		return {"ok": true, "path": ""}
	var backup_path := _temporary_path(path)
	if backup_path.is_empty():
		return {"ok": false, "path": backup_path, "changed": false}
	var cleanup_start := _cleanup_failures.size()
	if not _stage_bytes(backup_path, snapshot["content"]):
		return {"ok": false, "path": backup_path, "changed": false, "cleanup_failures": _dedupe_cleanup_failures(_cleanup_failures.slice(cleanup_start))}
	return {"ok": true, "path": backup_path, "changed": false}

func _replace_from_stage(temp_path: String, path: String, expected: PackedByteArray, expected_uid: int = 0, create_only: bool = false) -> Dictionary:
	var cleanup_start := _cleanup_failures.size()
	var validation := validate_path(path)
	if not bool(validation.get("ok", false)):
		_record_result_failure(validation)
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var stage_validation := validate_path(temp_path)
	if not bool(stage_validation.get("ok", false)):
		_record_result_failure(stage_validation)
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var target_absolute := ProjectSettings.globalize_path(path)
	if DirAccess.dir_exists_absolute(target_absolute):
		_record_write_failure(path, ERR_FILE_CANT_WRITE)
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	if not _path_entry_exists(temp_path):
		_record_write_failure(temp_path, ERR_FILE_NOT_FOUND, {"phase": "stage_missing"})
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var previous := _snapshot_file(path)
	if not bool(previous.get("ok", false)):
		_record_result_failure(previous)
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	if create_only and bool(previous.get("existed", false)):
		_record_failure(McpResult.WRITE_FAILED, "The Resource destination appeared before publication", "Inspect the conflicting file before another creation attempt", {"path": path, "phase": "create_only", "published": false, "retry_safe": false, "changed": false, "conflict_preserved": true, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var backup_result := _create_verified_backup(path, previous)
	if not bool(backup_result.get("ok", false)):
		_record_failure(McpResult.WRITE_FAILED, "The file backup failed", "The original file remained in place", {"path": path, "backup": backup_result, "cleanup_failures": backup_result.get("cleanup_failures", []), "changed": false, "rolled_back": false, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var backup_path := String(backup_result.get("path", ""))
	if create_only and _path_entry_exists(path):
		_record_failure(McpResult.WRITE_FAILED, "The Resource destination appeared at publication", "Inspect the conflicting file before another creation attempt", {"path": path, "phase": "create_only", "published": false, "retry_safe": false, "changed": false, "conflict_preserved": true, "recovery_state": "unchanged"})
		return {"ok": false, "changed": false, "recovery_state": "unchanged"}
	var atomic_error := DirAccess.rename_absolute(ProjectSettings.globalize_path(temp_path), target_absolute)
	if atomic_error != OK:
		var target_state := _snapshot_file(path)
		var unchanged := _snapshot_matches(target_state, bool(previous.get("existed", false)), previous.get("content", PackedByteArray()))
		if unchanged:
			var unchanged_cleanup_start := _cleanup_failures.size()
			var cleanup_result := {"ok": true, "path": backup_path, "phase": "backup_cleanup", "error": OK}
			if not backup_path.is_empty():
				cleanup_result = _remove_owned_artifact(backup_path, "backup_cleanup")
				if not bool(cleanup_result.get("ok", false)):
					_record_cleanup_failure(backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "backup_cleanup")
			var cleanup_failures: Array = _dedupe_cleanup_failures(_cleanup_failures.slice(unchanged_cleanup_start))
			_record_failure(McpResult.WRITE_FAILED, "The direct file replacement failed", "The original file remained in place", {"path": path, "phase": "direct_rename", "replacement": "direct", "error": atomic_error, "backup_path": backup_path, "cleanup_failures": cleanup_failures, "changed": false, "rolled_back": false, "recovery_state": "unchanged"})
			return {"ok": false, "target_ok": true, "changed": false, "recovery_state": "unchanged", "backup_path": backup_path, "recovery_path": backup_path if not bool(cleanup_result.get("ok", false)) else "", "recovery_paths": [backup_path] if not bool(cleanup_result.get("ok", false)) else [], "cleanup_failures": cleanup_failures}
		var restore_result := _restore_verified_backup(path, backup_path)
		var restored := bool(restore_result.get("target_ok", false))
		_record_failure(McpResult.WRITE_FAILED, "The direct file replacement failed after target drift", "The original file was restored when possible", {"path": path, "phase": "direct_rename", "replacement": "direct", "error": atomic_error, "backup_path": backup_path, "rollback": restore_result, "changed": true, "rolled_back": restored, "recovery_state": "prior_restored" if restored else "manual_recovery_required", "cleanup_failures": _dedupe_cleanup_failures(restore_result.get("cleanup_failures", []))})
		return {"ok": false, "target_ok": restored, "changed": true, "recovery_state": "prior_restored" if restored else "manual_recovery_required", "backup_path": backup_path, "recovery_path": restore_result.get("recovery_path", ""), "recovery_paths": restore_result.get("recovery_paths", [])}
	var final_result := _snapshot_file(path)
	var final_uid := ResourceLoader.get_resource_uid(path)
	if expected_uid > 0:
		_refresh_resource_uid(path, expected_uid, true, final_uid)
	var uid_ok := expected_uid <= 0 or (final_uid == expected_uid and _resource_uid_matches(path, expected_uid))
	var final_ok := _snapshot_matches(final_result, true, expected) and uid_ok
	if not final_ok:
		var restore_result := _restore_verified_backup(path, backup_path) if not backup_path.is_empty() else _restore_snapshot_after_replacement(path, previous)
		var restored := bool(restore_result.get("target_ok", restore_result.get("ok", false)))
		var verification_failure: Variant = {"ok": false, "error": ERR_INVALID_DATA, "expected_uid": expected_uid, "actual_uid": final_uid, "uid_mapping": ResourceUID.get_id_path(expected_uid) if expected_uid > 0 and ResourceUID.has_id(expected_uid) else ""} if bool(final_result.get("ok", false)) else final_result
		_record_failure(McpResult.WRITE_FAILED, "The direct replacement verification failed", "The prior file state was restored when possible", {"path": path, "phase": "final_verify", "replacement": "direct", "verification_failure": verification_failure, "rollback": restore_result, "changed": true, "rolled_back": restored, "recovery_state": "prior_restored" if restored else "manual_recovery_required", "backup_path": backup_path, "recovery_path": restore_result.get("recovery_path", ""), "recovery_paths": restore_result.get("recovery_paths", []), "cleanup_failures": _dedupe_cleanup_failures(restore_result.get("cleanup_failures", []))})
		return {"ok": false, "target_ok": restored, "changed": true, "recovery_state": "prior_restored" if restored else "manual_recovery_required", "backup_path": backup_path, "recovery_path": restore_result.get("recovery_path", ""), "recovery_paths": restore_result.get("recovery_paths", [])}
	if not backup_path.is_empty():
		var cleanup_result := _remove_owned_artifact(backup_path, "backup_cleanup")
		if not bool(cleanup_result.get("ok", false)):
			_record_cleanup_failure(backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "backup_cleanup")
			var cleanup_failures: Array = _dedupe_cleanup_failures(_cleanup_failures.slice(cleanup_start))
			_record_failure(McpResult.WRITE_FAILED, "The file backup cleanup failed", "The target bytes are present and the prior bytes remain recoverable", {"path": path, "backup_path": backup_path, "cleanup_failures": cleanup_failures, "changed": true, "rolled_back": false, "recovery_state": "manual_recovery_required"})
			return {"ok": false, "changed": true, "recovery_state": "manual_recovery_required", "backup_path": backup_path, "recovery_path": backup_path, "cleanup_failures": cleanup_failures}
	return {"ok": true, "changed": true, "recovery_state": "unchanged"}

func _snapshot_matches(snapshot: Dictionary, existed: bool, content: PackedByteArray) -> bool:
	if not bool(snapshot.get("ok", false)) or bool(snapshot.get("existed", false)) != existed:
		return false
	return not existed or snapshot.get("content", PackedByteArray()) == content

func _restore_snapshot_after_replacement(path: String, snapshot: Dictionary) -> Dictionary:
	if not bool(snapshot.get("existed", false)):
		var current := _snapshot_file(path)
		if not bool(current.get("ok", false)):
			return {"ok": false, "target_ok": false, "changed": false, "cleanup_ok": true, "error": current, "recovery_state": "manual_recovery_required"}
		if not bool(current.get("existed", false)):
			return {"ok": true, "target_ok": true, "changed": false, "cleanup_ok": true, "recovery_state": "prior_restored"}
		if DirAccess.dir_exists_absolute(ProjectSettings.globalize_path(path)):
			return {"ok": false, "target_ok": false, "changed": false, "cleanup_ok": true, "error": ERR_FILE_CANT_WRITE, "recovery_state": "manual_recovery_required"}
		var backup_result := _create_verified_backup(path, current)
		if not bool(backup_result.get("ok", false)):
			return {"ok": false, "target_ok": false, "changed": false, "cleanup_ok": true, "error": backup_result, "recovery_path": backup_result.get("path", ""), "recovery_state": "manual_recovery_required"}
		var backup_path := String(backup_result.get("path", ""))
		var remove_error := DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
		var target_ok := remove_error == OK and not _path_entry_exists(path)
		if target_ok:
			var cleanup_result := _remove_owned_artifact(backup_path, "backup_cleanup")
			if not bool(cleanup_result.get("ok", false)):
				_record_cleanup_failure(backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "backup_cleanup")
				return {"ok": false, "target_ok": true, "changed": true, "cleanup_ok": false, "cleanup_failures": [{"path": backup_path, "phase": "backup_cleanup", "error": cleanup_result.get("error", ERR_FILE_CANT_WRITE)}], "error": remove_error, "recovery_path": backup_path, "recovery_state": "prior_restored"}
			return {"ok": true, "target_ok": true, "changed": true, "cleanup_ok": true, "cleanup_failures": [], "error": remove_error, "recovery_state": "prior_restored"}
		return {"ok": false, "target_ok": false, "changed": true, "cleanup_ok": true, "error": remove_error, "recovery_path": backup_path, "recovery_state": "manual_recovery_required"}
	var retained_path := _temporary_path(path)
	if retained_path.is_empty() or not _stage_bytes(retained_path, snapshot.get("content", PackedByteArray())):
		return {"ok": false, "target_ok": false, "changed": false, "cleanup_ok": true, "error": _last_failure, "recovery_path": retained_path, "recovery_state": "manual_recovery_required"}
	var restore_path := _temporary_path(path)
	if restore_path.is_empty() or not _stage_bytes(restore_path, snapshot.get("content", PackedByteArray())):
		_cleanup_staged([{ "temp": restore_path }])
		return {"ok": false, "target_ok": false, "changed": false, "cleanup_ok": true, "error": _last_failure, "recovery_path": retained_path, "recovery_state": "manual_recovery_required"}
	var restore_result := _restore_stage_once(restore_path, path, snapshot["content"], retained_path)
	var restore_cleanup_start := _cleanup_failures.size()
	_cleanup_staged([{ "temp": restore_path }])
	if bool(restore_result.get("target_ok", false)):
		var cleanup_result := _remove_owned_artifact(retained_path, "recovery_cleanup")
		if not bool(cleanup_result.get("ok", false)):
			_record_cleanup_failure(retained_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "recovery_cleanup")
			restore_result["cleanup_ok"] = false
			var cleanup_failures: Array = restore_result.get("cleanup_failures", []).duplicate(true)
			cleanup_failures.append_array(_cleanup_failures.slice(restore_cleanup_start))
			restore_result["cleanup_failures"] = _dedupe_cleanup_failures(cleanup_failures)
			restore_result["recovery_path"] = retained_path
			restore_result["recovery_paths"] = [retained_path]
		return restore_result
	return restore_result

func _restore_verified_backup(path: String, backup_path: String) -> Dictionary:
	if backup_path.is_empty() or not _path_entry_exists(backup_path):
		return {"ok": false, "target_ok": false, "changed": false, "phase": "restore_backup", "error": ERR_FILE_NOT_FOUND, "backup_path": backup_path, "recovery_path": backup_path, "recovery_state": "manual_recovery_required"}
	var backup_snapshot := _snapshot_file(backup_path)
	if not bool(backup_snapshot.get("ok", false)) or not bool(backup_snapshot.get("existed", false)):
		return {"ok": false, "target_ok": false, "changed": false, "phase": "restore_backup", "error": backup_snapshot, "backup_path": backup_path, "recovery_path": backup_path, "recovery_state": "manual_recovery_required"}
	var restore_path := _temporary_path(path)
	if restore_path.is_empty() or not _stage_bytes(restore_path, backup_snapshot["content"]):
		return {"ok": false, "target_ok": false, "changed": false, "phase": "restore_backup", "error": _last_failure, "backup_path": backup_path, "recovery_path": backup_path, "recovery_state": "manual_recovery_required"}
	var restore_result := _restore_stage_once(restore_path, path, backup_snapshot["content"], backup_path)
	var restore_cleanup_start := _cleanup_failures.size()
	_cleanup_staged([{ "temp": restore_path }])
	var target_ok := bool(restore_result.get("target_ok", restore_result.get("ok", false)))
	var cleanup_failures: Array = restore_result.get("cleanup_failures", []).duplicate(true)
	cleanup_failures.append_array(_cleanup_failures.slice(restore_cleanup_start))
	if target_ok:
		var cleanup_result := _remove_owned_artifact(backup_path, "backup_cleanup")
		if not bool(cleanup_result.get("ok", false)):
			_record_cleanup_failure(backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "backup_cleanup")
			cleanup_failures.append({"path": backup_path, "phase": "backup_cleanup", "error": cleanup_result.get("error", ERR_FILE_CANT_WRITE)})
	cleanup_failures = _dedupe_cleanup_failures(cleanup_failures)
	var recovery_paths: Array = restore_result.get("recovery_paths", []).duplicate(true)
	if not target_ok and recovery_paths.is_empty() and not backup_path.is_empty() and _path_entry_exists(backup_path):
		recovery_paths.append(backup_path)
	return {"ok": target_ok and cleanup_failures.is_empty(), "target_ok": target_ok, "changed": bool(restore_result.get("changed", false)), "phase": "restore_backup", "backup_path": backup_path, "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths, "cleanup_ok": cleanup_failures.is_empty(), "cleanup_failures": cleanup_failures, "restore": restore_result, "recovery_state": "prior_restored" if target_ok else "manual_recovery_required"}

func _restore_stage_once(restore_path: String, path: String, expected: PackedByteArray, retained_path: String) -> Dictionary:
	var cleanup_start := _cleanup_failures.size()
	var current := _snapshot_file(path)
	if not bool(current.get("ok", false)):
		return {"ok": false, "target_ok": false, "changed": false, "error": current, "recovery_path": retained_path, "recovery_state": "manual_recovery_required"}
	var current_existed := bool(current.get("existed", false))
	var current_backup_path := ""
	if current_existed:
		var current_backup := _create_verified_backup(path, current)
		if not bool(current_backup.get("ok", false)):
			return {"ok": false, "target_ok": false, "changed": false, "error": current_backup, "recovery_path": retained_path, "recovery_state": "manual_recovery_required"}
		current_backup_path = String(current_backup.get("path", ""))
	var rename_error := DirAccess.rename_absolute(ProjectSettings.globalize_path(restore_path), ProjectSettings.globalize_path(path))
	if rename_error != OK:
		if not current_backup_path.is_empty():
			var cleanup_result := _remove_owned_artifact(current_backup_path, "recovery_cleanup")
			if not bool(cleanup_result.get("ok", false)):
				_record_cleanup_failure(current_backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "recovery_cleanup")
		var recovery_paths: Array = []
		if not retained_path.is_empty() and _path_entry_exists(retained_path):
			recovery_paths.append(retained_path)
		if not current_backup_path.is_empty() and _path_entry_exists(current_backup_path):
			recovery_paths.append(current_backup_path)
		return {"ok": false, "target_ok": false, "changed": false, "error": rename_error, "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths, "recovery_state": "manual_recovery_required", "cleanup_failures": _dedupe_cleanup_failures(_cleanup_failures.slice(cleanup_start))}
	var final := _snapshot_file(path)
	if _snapshot_matches(final, true, expected):
		if not current_backup_path.is_empty():
			var cleanup_result := _remove_owned_artifact(current_backup_path, "recovery_cleanup")
			if not bool(cleanup_result.get("ok", false)):
				_record_cleanup_failure(current_backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "recovery_cleanup")
		var cleanup_failures: Array = _dedupe_cleanup_failures(_cleanup_failures.slice(cleanup_start))
		var recovery_paths: Array = []
		if not current_backup_path.is_empty() and _path_entry_exists(current_backup_path):
			recovery_paths.append(current_backup_path)
		return {"ok": true, "target_ok": true, "changed": true, "cleanup_ok": cleanup_failures.is_empty(), "cleanup_failures": cleanup_failures, "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths, "recovery_state": "prior_restored"}
	var recovery_result: Dictionary
	if current_existed and not current_backup_path.is_empty():
		var recovery_error := DirAccess.rename_absolute(ProjectSettings.globalize_path(current_backup_path), ProjectSettings.globalize_path(path))
		var recovery_state := _snapshot_file(path)
		var recovered := recovery_error == OK and _snapshot_matches(recovery_state, true, current["content"])
		var recovery_paths: Array = []
		if not retained_path.is_empty() and _path_entry_exists(retained_path):
			recovery_paths.append(retained_path)
		if not current_backup_path.is_empty() and _path_entry_exists(current_backup_path):
			recovery_paths.append(current_backup_path)
		recovery_result = {"ok": recovered, "target_ok": false, "changed": true, "recovery_error": recovery_error, "recovered_current": recovered, "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths, "recovery_state": "manual_recovery_required"}
	else:
		var unexpected_backup := _create_verified_backup(path, final) if bool(final.get("existed", false)) else {"ok": true, "path": ""}
		var remove_error := DirAccess.remove_absolute(ProjectSettings.globalize_path(path)) if bool(unexpected_backup.get("ok", false)) and bool(final.get("existed", false)) else ERR_FILE_CANT_WRITE
		var absent := remove_error == OK and not _path_entry_exists(path)
		var unexpected_backup_path := String(unexpected_backup.get("path", ""))
		if absent and not unexpected_backup_path.is_empty():
			var cleanup_result := _remove_owned_artifact(unexpected_backup_path, "recovery_cleanup")
			if not bool(cleanup_result.get("ok", false)):
				_record_cleanup_failure(unexpected_backup_path, cleanup_result.get("error", ERR_FILE_CANT_WRITE), "recovery_cleanup")
		var recovery_paths: Array = []
		if not retained_path.is_empty() and _path_entry_exists(retained_path):
			recovery_paths.append(retained_path)
		if not unexpected_backup_path.is_empty() and _path_entry_exists(unexpected_backup_path):
			recovery_paths.append(unexpected_backup_path)
		recovery_result = {"ok": absent, "target_ok": false, "changed": true, "recovery_error": remove_error, "recovered_current": absent, "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths, "recovery_state": "manual_recovery_required"}
	var recovery_paths: Array = recovery_result.get("recovery_paths", []).duplicate(true)
	return {"ok": false, "target_ok": false, "changed": true, "error": {"ok": false, "error": ERR_INVALID_DATA}, "recovery": recovery_result, "recovery_path": recovery_result.get("recovery_path", ""), "recovery_paths": recovery_paths, "recovery_state": "manual_recovery_required", "cleanup_failures": _dedupe_cleanup_failures(_cleanup_failures.slice(cleanup_start))}


func _rollback_operations(operations: Array) -> Dictionary:
	var failures: Array[Dictionary] = []
	var rollbacks: Array[Dictionary] = []
	var recovery_paths: Array = []
	for index in range(operations.size() - 1, -1, -1):
		var operation: Dictionary = operations[index]
		if not bool(operation.get("changed", false)):
			continue
		var rollback := {"path": operation["path"], "desired_existed": operation["rollback_existed"], "desired": operation["rollback"], "temp": ""}
		if bool(rollback["desired_existed"]):
			var temp_path := _temporary_path(String(operation["path"]))
			if _stage_bytes(temp_path, rollback["desired"]):
				rollback["temp"] = temp_path
				rollback["desired_uid"] = ResourceLoader.get_resource_uid(temp_path)
				var recovery_temp := _temporary_path(String(operation["path"]))
				if recovery_temp.is_empty() or not _stage_bytes(recovery_temp, rollback["desired"]):
					rollback["retained_recovery_path"] = temp_path
					_append_unique_path(recovery_paths, temp_path)
					var stage_failure := _rollback_failure_record(String(rollback["path"]), temp_path, {})
					failures.append(stage_failure)
					rollbacks.append({"path": rollback["path"], "ok": false, "target_ok": false, "failure": stage_failure, "recovery_path": temp_path})
					_cleanup_staged([rollback])
					continue
				rollback["recovery_temp"] = recovery_temp
				var replacement := _replace_operation(rollback)
				if not bool(replacement.get("ok", false)):
					var target_state := _snapshot_file(String(rollback["path"]))
					var target_restored := _snapshot_matches(target_state, true, rollback["desired"])
					if target_restored and int(rollback.get("desired_uid", 0)) > 0:
						target_restored = _resource_uid_matches(String(rollback["path"]), int(rollback["desired_uid"]))
					if target_restored:
						rollbacks.append({"path": rollback["path"], "ok": true, "target_ok": true, "replacement": replacement})
					else:
						var retained_path := _retain_verified_rollback_artifact(rollback, replacement)
						if not retained_path.is_empty():
							rollback["retained_recovery_path"] = retained_path
							_append_unique_path(recovery_paths, retained_path)
						var failure := _rollback_failure_record(String(rollback["path"]), retained_path, replacement)
						failures.append(failure)
						rollbacks.append({"path": rollback["path"], "ok": false, "target_ok": false, "failure": failure, "recovery_path": retained_path})
				else:
					rollbacks.append({"path": rollback["path"], "ok": true})
			else:
				var target_state := _snapshot_file(String(rollback["path"]))
				var target_restored := _snapshot_matches(target_state, true, rollback["desired"])
				if target_restored:
					rollbacks.append({"path": rollback["path"], "ok": true, "target_ok": true})
					continue
				var failure := _rollback_failure_record(String(rollback["path"]), "", {})
				failures.append(failure)
				rollbacks.append({"path": rollback["path"], "ok": false, "failure": failure})
			var recovery_item := {"temp": String(rollback.get("recovery_temp", ""))}
			if rollback.has("retained_recovery_path"):
				recovery_item["retained_recovery_path"] = rollback["retained_recovery_path"]
			_cleanup_staged([rollback, recovery_item])
		else:
			var replacement := _replace_operation(rollback)
			if not bool(replacement.get("ok", false)):
				var target_state := _snapshot_file(String(rollback["path"]))
				var target_restored := _snapshot_matches(target_state, false, PackedByteArray())
				if target_restored:
					rollbacks.append({"path": rollback["path"], "ok": true, "target_ok": true, "replacement": replacement})
					continue
				var retained_path := _retain_verified_rollback_artifact(rollback, replacement)
				if not retained_path.is_empty():
					_append_unique_path(recovery_paths, retained_path)
				var failure := _rollback_failure_record(String(rollback["path"]), retained_path, replacement)
				failures.append(failure)
				rollbacks.append({"path": rollback["path"], "ok": false, "target_ok": false, "failure": failure, "recovery_path": retained_path})
			else:
				rollbacks.append({"path": rollback["path"], "ok": true})
	return {"ok": failures.is_empty(), "failures": failures, "rollbacks": rollbacks, "recovery_path": recovery_paths[0] if not recovery_paths.is_empty() else "", "recovery_paths": recovery_paths}

func _retain_verified_rollback_artifact(rollback: Dictionary, replacement: Dictionary) -> String:
	var candidates: Array = []
	var temp_path := String(rollback.get("temp", ""))
	if not temp_path.is_empty():
		candidates.append(temp_path)
	var recovery_temp := String(rollback.get("recovery_temp", ""))
	if not recovery_temp.is_empty():
		candidates.append(recovery_temp)
	for key in ["recovery_path", "backup_path"]:
		var candidate := String(replacement.get(key, ""))
		if not candidate.is_empty():
			candidates.append(candidate)
	var replacement_paths: Variant = replacement.get("recovery_paths", [])
	if replacement_paths is Array:
		candidates.append_array(replacement_paths)
	var target_path := String(rollback["path"])
	for candidate_value in candidates:
		var candidate := String(candidate_value)
		if candidate.is_empty() or candidate == target_path or candidate.get_base_dir() != target_path.get_base_dir() or not _path_entry_exists(candidate):
			continue
		var candidate_snapshot := _snapshot_file(candidate)
		if _snapshot_matches(candidate_snapshot, true, rollback["desired"]):
			return candidate
	return ""

func _rollback_failure_record(path: String, recovery_path: String, replacement: Dictionary) -> Dictionary:
	var failure: Dictionary = _last_failure.duplicate(true)
	if failure.is_empty():
		failure = McpResult.error(McpResult.WRITE_FAILED, "The rollback replacement failed", "Use the retained recovery artifact to restore the prior bytes", {"path": path})
	var error_value: Variant = failure.get("error", {})
	var error: Dictionary = error_value.duplicate(true) if error_value is Dictionary else {}
	var details_value: Variant = error.get("details", {})
	var details: Dictionary = details_value.duplicate(true) if details_value is Dictionary else {}
	details["path"] = path
	details["recovery_path"] = recovery_path
	details["recovery_paths"] = [recovery_path] if not recovery_path.is_empty() else []
	details["replacement"] = replacement
	details["rolled_back"] = false
	details["recovery_state"] = "manual_recovery_required"
	error["details"] = details
	failure["error"] = error
	return {"path": path, "failure": failure, "recovery_path": recovery_path}

func _cleanup_staged(staged: Array) -> bool:
	var success := true
	for item in staged:
		var temp_path := String(item.get("temp", ""))
		var retained_path := String(item.get("retained_recovery_path", ""))
		if temp_path == retained_path:
			continue
		if temp_path.is_empty() or not _path_exists(temp_path):
			continue
		var remove_result := _remove_owned_artifact(temp_path, "staging_cleanup")
		if not bool(remove_result.get("ok", false)):
			_record_cleanup_failure(temp_path, remove_result.get("error", ERR_FILE_CANT_WRITE), "staging_cleanup")
			success = false
	return success

func _remove_owned_artifact(path: String, phase: String) -> Dictionary:
	var absolute := ProjectSettings.globalize_path(path)
	if DirAccess.dir_exists_absolute(absolute):
		return {"ok": false, "path": path, "phase": phase, "error": ERR_FILE_CANT_WRITE}
	var remove_error := DirAccess.remove_absolute(absolute)
	return {"ok": remove_error == OK and not _path_entry_exists(path), "path": path, "phase": phase, "error": remove_error}

func _append_unique_path(paths: Array, path: String) -> void:
	if path.is_empty() or paths.has(path) or paths.size() >= MAX_BATCH_ENTRIES:
		return
	paths.append(path)

func _same_cleanup_failure(left: Dictionary, right: Dictionary) -> bool:
	return String(left.get("path", "")) == String(right.get("path", "")) and String(left.get("phase", "")) == String(right.get("phase", "")) and int(left.get("error", FAILED)) == int(right.get("error", FAILED))

func _dedupe_cleanup_failures(failures: Array) -> Array:
	var unique: Array = []
	for failure in failures:
		if not failure is Dictionary:
			unique.append(failure)
			continue
		var duplicate := false
		for existing in unique:
			if existing is Dictionary and _same_cleanup_failure(existing, failure):
				duplicate = true
				break
		if not duplicate and unique.size() < MAX_BATCH_ENTRIES:
			unique.append(failure)
	return unique

func _record_cleanup_failure(path: String, error: Error, phase: String) -> void:
	var cleanup_failure := {"path": path, "phase": phase, "error": error}
	for existing in _cleanup_failures:
		if existing is Dictionary and _same_cleanup_failure(existing, cleanup_failure):
			return
	if _cleanup_failures.size() < MAX_BATCH_ENTRIES:
		_cleanup_failures.append(cleanup_failure)
	_record_failure(McpResult.WRITE_FAILED, "The owned artifact cleanup failed for %s" % path, "The target recovery details remain separate", {"cleanup_failures": [cleanup_failure], "cleanup_only": true})

func _snapshot_file(path: String) -> Dictionary:
	var validation := validate_path(path)
	if not bool(validation.get("ok", false)):
		return validation
	var absolute := ProjectSettings.globalize_path(path)
	if DirAccess.dir_exists_absolute(absolute):
		return McpResult.error(McpResult.WRITE_FAILED, "The path is a directory, not a file", "Provide a file path", {"path": path})
	if not FileAccess.file_exists(path):
		return {"ok": true, "existed": false, "content": PackedByteArray()}
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		var open_error := FileAccess.get_open_error()
		return McpResult.error(McpResult.WRITE_FAILED, "Cannot open the existing file %s for reading" % path, "Check the file permissions", {"path": path, "error": open_error})
	var length := file.get_length()
	if length < 0 or length > MAX_SNAPSHOT_BYTES:
		file.close()
		return McpResult.error(McpResult.WRITE_FAILED, "The existing file %s exceeds the snapshot limit" % path, "Use a file no larger than 16777216 bytes", {"path": path, "bytes": length, "maximum": MAX_SNAPSHOT_BYTES})
	var content := file.get_buffer(length)
	var read_error: Error = file.get_error()
	file.close()
	if read_error != OK:
		return McpResult.error(McpResult.WRITE_FAILED, "Cannot read the existing file %s" % path, "Check the file contents and permissions", {"path": path, "error": read_error})
	if content.size() != length:
		return McpResult.error(McpResult.WRITE_FAILED, "The existing file %s returned an incomplete read" % path, "Retry after checking the file", {"path": path, "expected_bytes": length, "actual_bytes": content.size()})
	return {"ok": true, "existed": true, "content": content}

func _content_bytes(content: Variant) -> Dictionary:
	if content is PackedByteArray:
		if content.size() > MAX_SNAPSHOT_BYTES:
			return McpResult.error(McpResult.WRITE_FAILED, "The file content exceeds the snapshot limit", "Provide no more than 16777216 bytes", {"bytes": content.size(), "maximum": MAX_SNAPSHOT_BYTES})
		return {"ok": true, "value": content.duplicate()}
	if content is String:
		var bytes: PackedByteArray = content.to_utf8_buffer()
		if bytes.size() > MAX_SNAPSHOT_BYTES:
			return McpResult.error(McpResult.WRITE_FAILED, "The file content exceeds the snapshot limit", "Provide no more than 16777216 bytes", {"bytes": bytes.size(), "maximum": MAX_SNAPSHOT_BYTES})
		return {"ok": true, "value": bytes}
	return McpResult.error(McpResult.INVALID_ARGUMENT, "File content must be text or bytes", "Provide a String or PackedByteArray value")

func _copy_input_events(events: Array, enforce_limit: bool = true) -> Dictionary:
	if enforce_limit and events.size() > MAX_BATCH_ENTRIES:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The input action event count exceeds the supported limit", "Provide no more than 64 input events", {"count": events.size(), "maximum": MAX_BATCH_ENTRIES})
	var copies: Array = []
	for index in range(events.size()):
		var event: Variant = events[index]
		if not event is InputEvent:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An input action event is invalid", "Provide InputEvent values", {"index": index})
		var copy: Variant = event.duplicate()
		if not copy is InputEvent:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "An input action event could not be copied", "Provide copyable InputEvent values", {"index": index})
		copies.append(copy)
	return {"ok": true, "value": copies}

func _input_setting_snapshot(action_name: String) -> Variant:
	var setting_name := "input/" + action_name
	if not ProjectSettings.has_setting(setting_name):
		return null
	var setting: Variant = ProjectSettings.get_setting(setting_name)
	return setting.duplicate_deep(Resource.DEEP_DUPLICATE_ALL) if setting is Dictionary else setting

func _input_setting_for_update(previous: Variant, deadzone: float, events: Array) -> Dictionary:
	var setting: Dictionary = previous.duplicate_deep(Resource.DEEP_DUPLICATE_ALL) if previous is Dictionary else {}
	setting["deadzone"] = deadzone
	setting["events"] = events.duplicate(true)
	return setting

func _verify_input_action_state(action_name: String, state: Dictionary) -> bool:
	if state.has("native"):
		var native: Dictionary = state["native"]
		if InputMap.has_action(action_name) != bool(native["existed"]):
			return false
		if bool(native["existed"]) and not _input_settings_equal({"deadzone": InputMap.action_get_deadzone(action_name), "events": InputMap.action_get_events(action_name)}, {"deadzone": native["deadzone"], "events": native["events"]}):
			return false
	var expected_existed := bool(state.get("existed", false))
	var setting_name := "input/" + action_name
	if not expected_existed:
		return not ProjectSettings.has_setting(setting_name)
	if not ProjectSettings.has_setting(setting_name):
		return false
	var expected_setting: Variant = state.get("setting", {})
	var actual_setting: Variant = ProjectSettings.get_setting(setting_name)
	return _input_settings_equal(actual_setting, expected_setting)

static func _input_settings_equal(actual: Variant, expected: Variant) -> bool:
	if not actual is Dictionary or not expected is Dictionary:
		return false
	var actual_dictionary: Dictionary = actual
	var expected_dictionary: Dictionary = expected
	if actual_dictionary.size() != expected_dictionary.size():
		return false
	for key in expected_dictionary:
		if not actual_dictionary.has(key):
			return false
		if key == "events":
			var actual_events: Array = actual_dictionary[key]
			var expected_events: Array = expected_dictionary[key]
			if actual_events.size() != expected_events.size():
				return false
			for index in range(expected_events.size()):
				if not _input_events_equal(actual_events[index], expected_events[index]):
					return false
		elif var_to_bytes_with_objects(actual_dictionary[key]) != var_to_bytes_with_objects(expected_dictionary[key]):
			return false
	return true

static func _input_events_equal(left: Variant, right: Variant) -> bool:
	if left is InputEvent and right is InputEvent:
		if left.get_class() != right.get_class():
			return false
		for property in left.get_property_list():
			var name := String(property["name"])
			if int(property["usage"]) & PROPERTY_USAGE_STORAGE:
				if var_to_bytes_with_objects(left.get(name)) != var_to_bytes_with_objects(right.get(name)):
					return false
		return true
	return left == right

func _apply_input_action(action_name: String, desired_state: Dictionary, previous_state: Dictionary) -> Dictionary:
	_reset_action_state()
	var apply_error := _set_input_action_state(action_name, desired_state)
	if apply_error == OK:
		return {"ok": true, "changed": true}
	var rollback_error := _set_input_action_state(action_name, previous_state)
	var rolled_back := rollback_error == OK
	_record_failure(McpResult.WRITE_FAILED, "The input action update failed", "The input action update was rolled back", {"action": action_name, "error": apply_error, "rolled_back": rolled_back, "rollback_failure": {"ok": false, "changed": true, "error": rollback_error} if not rolled_back else {}, "recovery_state": "prior_restored" if rolled_back else "manual_recovery_required"})
	return {"ok": false, "changed": true}

func _set_input_action_state(action_name: String, state: Dictionary) -> Error:
	var existed := bool(state.get("existed", false))
	var deadzone: float = float(state.get("deadzone", 0.5))
	var events: Array = state.get("events", [])
	var setting_name := "input/" + action_name
	if existed:
		for event in events:
			if not event is InputEvent:
				return ERR_INVALID_DATA
		var setting: Variant = state.get("setting", {"deadzone": deadzone, "events": events})
		if not setting is Dictionary:
			return ERR_INVALID_DATA
		ProjectSettings.set_setting(setting_name, setting.duplicate_deep(Resource.DEEP_DUPLICATE_ALL))
	else:
		ProjectSettings.clear(setting_name)
	if state.has("native"):
		var native: Dictionary = state["native"]
		if InputMap.has_action(action_name):
			InputMap.erase_action(action_name)
		if bool(native["existed"]):
			InputMap.add_action(action_name, float(native["deadzone"]))
			for event in native["events"]:
				InputMap.action_add_event(action_name, event.duplicate_deep(Resource.DEEP_DUPLICATE_ALL))
	var save_error := ProjectSettings.save()
	if save_error != OK:
		return save_error
	if not _verify_input_action_state(action_name, state):
		return ERR_INVALID_DATA
	return OK

func _apply_project_setting(setting: StringName, existed: bool, value: Variant, rollback_existed: bool, rollback_value: Variant) -> Dictionary:
	_reset_action_state()
	if existed:
		ProjectSettings.set_setting(setting, value)
	else:
		ProjectSettings.clear(setting)
	var valid := ProjectSettings.has_setting(setting) == existed
	if existed:
		valid = valid and ProjectSettings.get_setting(setting) == value
	var save_error: Error = ProjectSettings.save() if valid else ERR_INVALID_DATA
	if save_error == OK:
		return {"ok": true, "changed": true}
	ProjectSettings.set_setting(setting, rollback_value) if rollback_existed else ProjectSettings.clear(setting)
	var rollback_error: Error = ProjectSettings.save()
	var rollback_result := {"ok": rollback_error == OK, "changed": true, "error": rollback_error}
	_record_failure(McpResult.WRITE_FAILED, "The project setting update failed", "The project setting update was rolled back", {"setting": String(setting), "error": save_error, "rolled_back": rollback_error == OK, "rollback_failure": rollback_result if rollback_error != OK else {}, "recovery_state": "prior_restored" if rollback_error == OK else "manual_recovery_required"})
	return {"ok": false, "changed": true}

func _apply_method_action(target: Object, method: StringName, arguments: Array, undo_target: Object, undo_method: StringName, undo_arguments: Array) -> Dictionary:
	_reset_action_state()
	var result := _invoke_method(target, method, arguments)
	if bool(result.get("ok", false)):
		return {"ok": true, "changed": bool(result.get("changed", true))}
	var changed := bool(result["changed"]) if result.has("changed") else true
	if bool(result.get("compensation_handled", false)):
		_preserve_handled_failure(result)
		return {"ok": false, "changed": changed, "compensation_handled": true, "reason": get_last_failure()}
	var details: Dictionary = {"method": String(method), "result": result.get("result"), "changed": changed, "rolled_back": false, "recovery_state": "unchanged" if not changed else "manual_recovery_required"}
	if changed and not String(undo_method).is_empty():
		var rollback := _invoke_method(undo_target, undo_method, undo_arguments)
		details["rolled_back"] = bool(rollback.get("ok", false))
		details["recovery_state"] = "prior_restored" if bool(rollback.get("ok", false)) else "manual_recovery_required"
		if not bool(rollback.get("ok", false)):
			details["rollback_failure"] = rollback
	_record_failure(McpResult.WRITE_FAILED, "The mutation method failed", "The method action was rolled back when an undo method was available", details)
	return {"ok": false, "changed": changed}

func _undo_method_action(target: Object, method: StringName, arguments: Array, forward_target: Object = null, forward_method: StringName = StringName(""), forward_arguments: Array = []) -> Dictionary:
	_reset_action_state()
	var result := _invoke_method(target, method, arguments)
	if bool(result.get("ok", false)):
		return {"ok": true, "changed": bool(result.get("changed", true))}
	var changed := bool(result["changed"]) if result.has("changed") else true
	if bool(result.get("compensation_handled", false)):
		_preserve_handled_failure(result)
		return {"ok": false, "changed": changed, "compensation_handled": true, "reason": get_last_failure()}
	var details: Dictionary = {"method": String(method), "result": result.get("result"), "undo_failure": result, "rolled_back": false, "recovery_state": "unchanged" if not changed else "manual_recovery_required"}
	if changed and forward_target != null and not String(forward_method).is_empty():
		var compensation := _invoke_method(forward_target, forward_method, forward_arguments)
		details["compensation"] = compensation
		if bool(compensation.get("ok", false)):
			details["rolled_back"] = true
			details["recovery_state"] = "prior_restored"
	_record_failure(McpResult.WRITE_FAILED, "The mutation undo method failed", "The undo was compensated when possible", details)
	return {"ok": false, "changed": changed}

func _invoke_method(target: Object, method: StringName, arguments: Array) -> Dictionary:
	# Legacy bool and Error returns infer changed state from success. Dictionary returns can override it with changed.
	if target == null or not is_instance_valid(target) or not target.has_method(method):
		return {"ok": false, "changed": false, "result": "invalid_target"}
	var result: Variant = Callable(target, method).callv(arguments)
	if result is Error:
		var error_invocation := {"ok": int(result) == OK, "result": result}
		if int(result) == OK:
			error_invocation["changed"] = true
		return error_invocation
	if result is bool:
		var bool_invocation := {"ok": bool(result), "result": result}
		if bool(result):
			bool_invocation["changed"] = true
		return bool_invocation
	if result is Dictionary and result.has("ok"):
		var invocation := {"ok": bool(result["ok"]), "result": result}
		if result.has("changed"):
			invocation["changed"] = bool(result["changed"])
		if result.has("compensation_handled"):
			invocation["compensation_handled"] = bool(result["compensation_handled"])
		return invocation
	return {"ok": true, "changed": true, "result": result}

func _preserve_handled_failure(invocation: Dictionary) -> void:
	var callback_result: Variant = invocation.get("result")
	if callback_result is Dictionary and callback_result.get("reason") is Dictionary:
		var reason: Dictionary = callback_result["reason"]
		if not bool(reason.get("ok", true)) and reason.get("error") is Dictionary:
			if _last_failure != reason:
				_record_result_failure(reason)
			elif _shared_failure.is_empty():
				_shared_failure = reason.duplicate(true)
				_shared_failure_cleanup_only = false
			return
	if not _last_failure.is_empty():
		return
	if not _shared_failure.is_empty():
		_last_failure = _shared_failure.duplicate(true)
		_last_failure_cleanup_only = _shared_failure_cleanup_only
		return
	if callback_result is Dictionary and not bool(callback_result.get("ok", true)) and callback_result.get("error") is Dictionary:
		_record_result_failure(callback_result)
		return
	_record_failure(McpResult.WRITE_FAILED, "The nested mutation callback failed after handling compensation", "Use the callback recovery details before retrying", {"result": callback_result, "changed": bool(invocation.get("changed", true)), "rolled_back": false, "recovery_state": "manual_recovery_required"})

func _restore_property_values(object: Object, changes: Array) -> bool:
	for index in range(changes.size() - 1, -1, -1):
		var change: Dictionary = changes[index]
		object.set(change["property"], change["previous"])
	return _verify_property_values(object, changes, "previous")

func _verify_property_values(object: Object, changes: Array, value_key: String) -> bool:
	for change in changes:
		if not change is Dictionary or not change.has("property") or not change.has(value_key):
			return false
		var actual: Variant = object.get(change["property"])
		var expected: Variant = change[value_key]
		if actual == expected:
			continue
		if not actual is float or not expected is float or not is_finite(actual) or not is_finite(expected):
			return false
		if actual != PackedFloat32Array([expected])[0]:
			return false
	return true

func _owner_snapshot(node: Node) -> Array[Dictionary]:
	var owners: Array[Dictionary] = []
	_collect_owner_snapshot(node, owners)
	return owners

func _collect_owner_snapshot(node: Node, owners: Array[Dictionary]) -> void:
	owners.append({"node": node, "owner": node.owner})
	for child in node.get_children():
		_collect_owner_snapshot(child, owners)

func _apply_owner_map(owner_map: Array) -> void:
	for entry in owner_map:
		var node: Node = entry["node"]
		if is_instance_valid(node):
			node.set_owner(entry["owner"])

func _restore_owner_map(node: Node, owner_map: Array) -> bool:
	_apply_owner_map(owner_map)
	return _verify_owner_map(owner_map, node, null, false)

func _verify_owner_map(owner_map: Array, root: Node, expected_root: Node = null, use_expected_root: bool = true) -> bool:
	for entry in owner_map:
		var node: Node = entry["node"]
		if not is_instance_valid(node):
			return false
		var expected: Node = expected_root if use_expected_root and node == root else entry["owner"]
		if node.owner != expected:
			return false
	return true

func _verify_detached_owner_map(owner_map: Array, root: Node) -> bool:
	for entry in owner_map:
		var node: Node = entry["node"]
		if not is_instance_valid(node):
			return false
		var expected: Node = entry["owner"]
		if expected != null and expected != root and not root.is_ancestor_of(expected):
			expected = null
		if node.owner != expected:
			return false
	return true

func _remove_added_node(parent: Node, node: Node, owner_map: Array) -> bool:
	if node.get_parent() == parent:
		parent.remove_child(node)
	return node.get_parent() == null and _restore_owner_map(node, owner_map)

func _restore_removed_node(parent: Node, node: Node, index: int, owner_map: Array) -> bool:
	if node.get_parent() == null:
		parent.add_child(node)
		if index >= 0:
			parent.move_child(node, index)
	return node.get_parent() == parent and node.get_index() == index and _restore_owner_map(node, owner_map)

func _add_do_branch_references(owner_map: Array) -> void:
	for entry in owner_map:
		var node: Node = entry["node"]
		if is_instance_valid(node):
			undo_redo.add_do_reference(node)

func _add_undo_branch_references(owner_map: Array) -> void:
	for entry in owner_map:
		var node: Node = entry["node"]
		if is_instance_valid(node):
			undo_redo.add_undo_reference(node)

func _property_is_writable(object: Object, property: StringName) -> bool:
	for item in object.get_property_list():
		if StringName(item.get("name", "")) == property:
			return (int(item.get("usage", 0)) & PROPERTY_USAGE_READ_ONLY) == 0
	return false

func _temporary_path(path: String, preserve_extension: bool = false) -> String:
	var file_name := path.get_file()
	var token := "%d-%d" % [OS.get_process_id(), Time.get_ticks_usec()]
	for attempt in range(64):
		_temporary_counter += 1
		var suffix := ".godot-mcp-%s-%d" % [token, _temporary_counter]
		var candidate := path.get_base_dir().path_join("." + file_name + suffix)
		if preserve_extension and not path.get_extension().is_empty():
			candidate = path.get_base_dir().path_join("." + file_name.get_basename() + suffix + "." + path.get_extension())
		if not _path_entry_exists(candidate):
			return candidate
	_record_write_failure(path, ERR_CANT_CREATE, {"phase": "temporary_collision"})
	return ""

func _path_exists(path: String) -> bool:
	return FileAccess.file_exists(path) or DirAccess.dir_exists_absolute(ProjectSettings.globalize_path(path))

func _path_entry_exists(path: String) -> bool:
	return _path_exists(path) or not _existing_symlink_component(ProjectSettings.globalize_path(path)).is_empty()

static func _existing_symlink_component(absolute: String) -> String:
	var current := "/" if absolute.begins_with("/") else ""
	for component in absolute.split("/"):
		if component.is_empty():
			continue
		var parent := current if not current.is_empty() else "."
		var directory := DirAccess.open(parent)
		if directory != null and directory.is_link(component):
			return current.path_join(component) if not current.is_empty() else component
		current = component if current.is_empty() else current.path_join(component)
	return ""

static func _invalid_path(path: String, reason: String, hint: String, extra: Dictionary = {}) -> Dictionary:
	var details := {"path": path, "reason": reason}
	for key in extra:
		details[key] = extra[key]
	return McpResult.error(McpResult.INVALID_PATH, "The path is invalid", hint, details)

func _reset_action_state() -> void:
	_last_failure = {}
	_last_failure_cleanup_only = false
	_cleanup_failures.clear()

func _history_context(object: Object) -> Object:
	if object is Node and context.editor != null:
		var root := context.editor.get_edited_scene_root()
		if root != null and (object == root or root.is_ancestor_of(object)):
			return root
	return object

func _scene_recovery_gate(object: Object) -> Dictionary:
	if not object is Node or not is_instance_valid(object):
		return McpResult.ok({})
	var node: Node = object
	while node != null:
		if scene_recovery_required(node):
			return McpResult.error(McpResult.WRITE_FAILED, "A prior mutation for this scene requires manual recovery", "Restore the reported native scene state before another mutation", {"scene_instance_id": node.get_instance_id(), "scene_path": node.scene_file_path, "recovery_state": "manual_recovery_required"})
		node = node.get_parent()
	return McpResult.ok({})

func _create_action(action_name: String, history_context: Object = null, mark_unsaved: bool = true) -> void:
	var action_context := _history_context(history_context) if history_context != null else self
	undo_redo.create_action(action_name, UndoRedo.MERGE_DISABLE, action_context, false, mark_unsaved)
	undo_redo.force_fixed_history()
	undo_redo.add_do_reference(self)
	undo_redo.add_undo_reference(self)

func _action_result(data: Dictionary) -> Dictionary:
	if not _last_failure.is_empty():
		return _last_failure.duplicate(true)
	return McpResult.ok(data)

func _record_result_failure(result: Dictionary) -> void:
	var error: Dictionary = result.get("error", {})
	_record_failure(String(error.get("code", McpResult.INTERNAL_ERROR)), String(error.get("message", "The mutation failed")), String(error.get("hint", "Retry the mutation")), error.get("details", {}))

func _record_write_failure(path: String, error: Error, extra: Dictionary = {}) -> void:
	var details := {"path": path, "error": error}
	for key in extra:
		details[key] = extra[key]
	_record_failure(McpResult.WRITE_FAILED, "The mutation failed for %s" % path, "Check the file permissions and retry", details)

func _record_failure(code: String, message: String, hint: String, details: Variant) -> void:
	var failure_details: Variant = details
	var cleanup_only := false
	if details is Dictionary:
		failure_details = details.duplicate(true)
		cleanup_only = bool(failure_details.get("cleanup_only", false))
		failure_details.erase("cleanup_only")
		var recovery_state := String(failure_details.get("recovery_state", "unchanged" if not bool(failure_details.get("changed", false)) else "manual_recovery_required"))
		if recovery_state != "unchanged" and recovery_state != "prior_restored" and recovery_state != "manual_recovery_required":
			recovery_state = "manual_recovery_required"
		if failure_details.has("cleanup_failures") and failure_details["cleanup_failures"] is Array:
			failure_details["cleanup_failures"] = _dedupe_cleanup_failures(failure_details["cleanup_failures"])
		failure_details["rolled_back"] = bool(failure_details.get("rolled_back", recovery_state == "prior_restored"))
		failure_details["recovery_state"] = recovery_state
	var record := {"code": code, "message": message, "hint": hint, "details": failure_details}
	var had_local_failure := not _last_failure.is_empty()
	var local := _aggregate_failure(_last_failure, _last_failure_cleanup_only, record, cleanup_only)
	_last_failure = local["failure"]
	_last_failure_cleanup_only = bool(local["cleanup_only"])
	var shared := _aggregate_failure(_shared_failure, _shared_failure_cleanup_only, record, cleanup_only)
	_shared_failure = shared["failure"]
	_shared_failure_cleanup_only = bool(shared["cleanup_only"])
	push_error("MutationService%s failure [%s]: %s" % [" additional" if had_local_failure else "", code, message])

func _aggregate_failure(existing: Dictionary, existing_cleanup_only: bool, record: Dictionary, cleanup_only: bool) -> Dictionary:
	var failure_details: Variant = record.get("details", {})
	if not cleanup_only and existing_cleanup_only and not existing.is_empty():
		var cleanup_details: Variant = existing.get("error", {}).get("details", {})
		if failure_details is Dictionary and cleanup_details is Dictionary:
			failure_details = failure_details.duplicate(true)
			var cleanup_failures: Array = failure_details.get("cleanup_failures", []).duplicate(true)
			for cleanup_failure in cleanup_details.get("cleanup_failures", []):
				if cleanup_failures.size() >= MAX_BATCH_ENTRIES:
					break
				cleanup_failures.append(cleanup_failure)
			failure_details["cleanup_failures"] = _dedupe_cleanup_failures(cleanup_failures)
		return {"failure": McpResult.error(String(record["code"]), String(record["message"]), String(record["hint"]), failure_details), "cleanup_only": false}
	if existing.is_empty():
		return {"failure": McpResult.error(String(record["code"]), String(record["message"]), String(record["hint"]), failure_details), "cleanup_only": cleanup_only}
	var first_error: Dictionary = existing.get("error", {})
	var existing_details: Variant = first_error.get("details", {})
	var aggregate_details: Dictionary = existing_details.duplicate(true) if existing_details is Dictionary else {}
	var failures: Array = aggregate_details.get("failures", [])
	if failures.is_empty():
		failures.append({"code": first_error.get("code", McpResult.INTERNAL_ERROR), "message": first_error.get("message", "The mutation failed"), "details": first_error.get("details", {})})
	if failures.size() < MAX_BATCH_ENTRIES:
		failures.append(record)
	var aggregate := _merge_failure_details(aggregate_details, failure_details, cleanup_only)
	aggregate["failures"] = failures
	return {"failure": McpResult.error(String(first_error.get("code", record["code"])), String(first_error.get("message", record["message"])), String(first_error.get("hint", record["hint"])), aggregate), "cleanup_only": existing_cleanup_only and cleanup_only}

func _merge_failure_details(aggregate: Dictionary, next: Variant, cleanup_only: bool) -> Dictionary:
	if not next is Dictionary:
		return aggregate
	for key in ["changed", "rollback", "rollback_failure", "rollback_failures", "compensation", "cleanup_failures", "recovery_state", "recovery_path", "recovery_paths"]:
		if not next.has(key):
			continue
		if key in ["rollback", "rollback_failure", "compensation"]:
			var history_key: String = key + "s"
			var history: Array = aggregate.get(history_key, [])
			if aggregate.has(key) and history.size() < MAX_BATCH_ENTRIES:
				history.append(aggregate[key])
			if history.size() < MAX_BATCH_ENTRIES:
				history.append(next[key])
			aggregate[history_key] = history
			if not aggregate.has(key):
				aggregate[key] = next[key]
		elif key == "rollback_failures":
			var rollback_failures: Array = aggregate.get(key, [])
			for rollback_failure in next[key]:
				if rollback_failures.size() < MAX_BATCH_ENTRIES:
					rollback_failures.append(rollback_failure)
			aggregate[key] = rollback_failures
		elif key == "cleanup_failures":
			var cleanup_failures: Array = aggregate.get(key, []).duplicate(true)
			cleanup_failures.append_array(next[key])
			aggregate[key] = _dedupe_cleanup_failures(cleanup_failures)
		elif key == "recovery_state":
			if cleanup_only:
				continue
			var recovery_states: Array = aggregate.get("recovery_states", [])
			if aggregate.has(key) and recovery_states.size() < MAX_BATCH_ENTRIES:
				recovery_states.append(aggregate[key])
			if recovery_states.size() < MAX_BATCH_ENTRIES:
				recovery_states.append(next[key])
			aggregate["recovery_states"] = recovery_states
			aggregate[key] = next[key]
		elif key == "recovery_path" or key == "recovery_paths":
			aggregate[key] = next[key]
		elif key == "changed" and bool(next[key]):
			aggregate[key] = true
	var aggregate_state := String(aggregate.get("recovery_state", "unchanged"))
	if aggregate_state == "manual_recovery_required":
		aggregate["rolled_back"] = false
	elif aggregate_state == "prior_restored":
		aggregate["rolled_back"] = true
	return aggregate

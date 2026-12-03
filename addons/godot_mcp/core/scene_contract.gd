@tool
class_name McpSceneContract
extends RefCounted

const MAX_PATH_LENGTH := 4096
const MAX_ALIAS_LENGTH := 128
const MAX_TARGETS := 256
const MAX_PROPERTIES := 128
const MAX_TOPOLOGY_NODES := 100000
const MAX_VALUE_DEPTH := 6
const MAX_VALUE_ITEMS := 2048
const MAX_VALUE_BLOB_BYTES := 16 * 1024 * 1024
const PACKED_VARIANT_FRAME_BYTES := 8
const PACKED_STRING_FRAME_BYTES := 4
const MAX_FILES := 64
const MAX_FILE_BYTES := 16 * 1024 * 1024
const STALE_STATE := "STALE_STATE"
const LIMIT_EXCEEDED := "LIMIT_EXCEEDED"

static func resolve(root: Node, reference: Dictionary, aliases: Dictionary = {}) -> Dictionary:
	if root == null or not is_instance_valid(root):
		return McpResult.error(McpResult.NOT_FOUND, "The edited scene root is unavailable", "Open a scene before resolving a node")
	if reference.size() != 1 or (not reference.has("path") and not reference.has("alias")):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The node reference is invalid", "Provide exactly one path or alias field", {"field": "reference"})
	var node: Node = null
	if reference.has("alias"):
		var alias_result := _alias(reference["alias"])
		if not bool(alias_result.get("ok", false)):
			return alias_result
		var alias: String = alias_result["value"]
		if not aliases.has(alias) or not aliases[alias] is Node:
			return McpResult.error(McpResult.NOT_FOUND, "The node alias does not resolve to a node", "Use an alias created by the current edit request", {"field": "alias", "alias": alias})
		node = aliases[alias]
	else:
		var path_result := _node_path(reference["path"])
		if not bool(path_result.get("ok", false)):
			return path_result
		var path: String = path_result["value"]
		node = root if path == "." else root.get_node_or_null(NodePath(path))
	if node == null or not is_instance_valid(node):
		return McpResult.error(McpResult.NOT_FOUND, "The node reference was not found", "Use a node below the edited scene root", {"field": "reference"})
	if node != root and not root.is_ancestor_of(node):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The node is outside the edited scene root", "Use a node below the edited scene root", {"field": "reference"})
	return {"ok": true, "node": node}

static func guard(root: Node, history: EditorUndoRedoManager, targets: Array[Node], properties: Dictionary = {}) -> Dictionary:
	if root == null or not is_instance_valid(root):
		return McpResult.error(McpResult.NOT_FOUND, "The edited scene root is unavailable", "Open a scene before computing a guard")
	if history == null or not is_instance_valid(history):
		return McpResult.error(McpResult.NOT_FOUND, "The editor history is unavailable", "Open the scene in the editor before computing a guard")
	if targets.size() > MAX_TARGETS:
		return _limit("targets", MAX_TARGETS, targets.size())
	if properties.size() > MAX_TARGETS:
		return _limit("property_targets", MAX_TARGETS, properties.size())
	if root.scene_file_path.length() > MAX_PATH_LENGTH:
		return _limit("scene_path", MAX_PATH_LENGTH, root.scene_file_path.length())
	var topology_result := _topology(root)
	if not bool(topology_result.get("ok", false)):
		return topology_result
	var targets_result := _targets(root, targets, properties)
	if not bool(targets_result.get("ok", false)):
		return targets_result
	var history_id := history.get_object_history_id(root)
	var scene_history := history.get_history_undo_redo(history_id)
	if scene_history == null:
		return McpResult.error(McpResult.NOT_FOUND, "The scene history is unavailable", "Open the scene in the editor before computing a guard", {"history_id": history_id})
	return {
		"ok": true,
		"value": {
			"scene_id": "%s#%d" % [root.scene_file_path, root.get_instance_id()],
			"history_version": scene_history.get_version(),
			"topology_hash": _hash(topology_result["value"]),
			"targets_hash": _hash(targets_result["value"]),
		},
	}

static func require_guard(root: Node, history: EditorUndoRedoManager, expected: Dictionary, targets: Array[Node], properties: Dictionary = {}) -> Dictionary:
	var actual_result := guard(root, history, targets, properties)
	if not bool(actual_result.get("ok", false)):
		return actual_result
	var actual: Dictionary = actual_result["value"]
	for field in ["scene_id", "history_version", "topology_hash", "targets_hash"]:
		if not expected.has(field) or expected[field] != actual[field]:
			return McpResult.error(STALE_STATE, "The scene guard no longer matches", "Preview the edit again before applying it", {"field": field, "expected": expected.get(field), "actual": actual[field]})
	return actual_result

static func file_guard(paths: PackedStringArray) -> Dictionary:
	if paths.size() > MAX_FILES:
		return _limit("paths", MAX_FILES, paths.size())
	var seen := {}
	var files: Array[Dictionary] = []
	for raw_path in paths:
		if raw_path.length() > MAX_PATH_LENGTH:
			return _limit("path", MAX_PATH_LENGTH, raw_path.length(), {"path_index": files.size()})
		var path_result := MutationService.validate_path(raw_path)
		if not bool(path_result.get("ok", false)):
			return path_result
		var path: String = path_result["value"]
		if seen.has(path):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The file guard contains a duplicate path", "Provide each file path once", {"field": "paths", "path": path})
		seen[path] = true
		if not FileAccess.file_exists(path):
			files.append({"path": path, "exists": false, "sha256": null})
			continue
		var file := FileAccess.open(path, FileAccess.READ)
		if file == null:
			return McpResult.error(McpResult.WRITE_FAILED, "The guarded file cannot be opened for reading", "Check the file permissions", {"field": "paths", "path": path, "error": FileAccess.get_open_error()})
		var length := file.get_length()
		if length < 0:
			file.close()
			return McpResult.error(McpResult.WRITE_FAILED, "The guarded file length is invalid", "Check the file before computing its guard", {"field": "paths", "path": path, "bytes": length})
		if length > MAX_FILE_BYTES:
			file.close()
			return _limit("file_bytes", MAX_FILE_BYTES, length, {"path": path})
		var content := file.get_buffer(length)
		var read_error: Error = file.get_error()
		file.close()
		if read_error != OK:
			return McpResult.error(McpResult.WRITE_FAILED, "The guarded file cannot be read", "Check the file contents and permissions", {"field": "paths", "path": path, "error": read_error})
		if content.size() != length:
			return McpResult.error(McpResult.WRITE_FAILED, "The guarded file returned an incomplete read", "Retry after checking the file", {"field": "paths", "path": path, "expected_bytes": length, "actual_bytes": content.size()})
		var hash_result := _sha256_bytes(content, "file", {"path": path})
		if not bool(hash_result.get("ok", false)):
			return hash_result
		files.append({"path": path, "exists": true, "sha256": hash_result["value"]})
	return {"ok": true, "value": {"files": files}}

static func _topology(root: Node) -> Dictionary:
	var records: Array[Dictionary] = []
	var pending: Array[Node] = [root]
	while not pending.is_empty():
		var node: Node = pending.pop_back()
		if records.size() >= MAX_TOPOLOGY_NODES:
			return _limit("topology_nodes", MAX_TOPOLOGY_NODES, records.size() + 1)
		var groups: Array[String] = []
		for group in node.get_groups():
			groups.append(String(group))
		groups.sort()
		var node_path := _relative_path(root, node)
		if node_path.length() > MAX_PATH_LENGTH:
			return _limit("node_path", MAX_PATH_LENGTH, node_path.length())
		if node.scene_file_path.length() > MAX_PATH_LENGTH:
			return _limit("instance_source", MAX_PATH_LENGTH, node.scene_file_path.length(), {"path": node_path})
		var owner: Node = node.owner
		var owner_path := ""
		if owner != null:
			if owner != root and not root.is_ancestor_of(owner):
				return McpResult.error(McpResult.INVALID_ARGUMENT, "A node owner is outside the edited scene root", "Use scene ownership within the edited scene root", {"field": "owner", "path": _relative_path(root, node)})
			owner_path = _relative_path(root, owner)
			if owner_path.length() > MAX_PATH_LENGTH:
				return _limit("owner_path", MAX_PATH_LENGTH, owner_path.length(), {"path": node_path})
		records.append({
			"path": node_path,
			"class": node.get_class(),
			"instance_source": node.scene_file_path,
			"groups": groups,
			"owner": owner_path,
		})
		var children := node.get_children(true)
		for index in range(children.size() - 1, -1, -1):
			pending.append(children[index])
	return {"ok": true, "value": records}

static func _targets(root: Node, targets: Array[Node], properties: Dictionary) -> Dictionary:
	var records: Array[Dictionary] = []
	var target_paths := {}
	for node in targets:
		if node == null or not is_instance_valid(node) or (node != root and not root.is_ancestor_of(node)):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A guard target is outside the edited scene root", "Use target nodes below the edited scene root", {"field": "targets"})
		var path := _relative_path(root, node)
		if path.length() > MAX_PATH_LENGTH:
			return _limit("target_path", MAX_PATH_LENGTH, path.length())
		if target_paths.has(path):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A guard target is duplicated", "Provide each target node once", {"field": "targets", "path": path})
		target_paths[path] = node
	for key in properties:
		if key is String and String(key).length() > MAX_PATH_LENGTH:
			return _limit("property_target_path", MAX_PATH_LENGTH, String(key).length())
		if not key is String or not target_paths.has(String(key)):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A property target does not match a declared target", "Map root-relative target paths to property-name arrays", {"field": "properties", "target": String(key)})
	var property_count := 0
	var value_state := {"items": 0, "blob_bytes": 0, "active_resources": {}}
	for node in targets:
		var path := _relative_path(root, node)
		var names_value: Variant = properties.get(path, [])
		if not names_value is Array and not names_value is PackedStringArray:
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A target property list is invalid", "Map each target path to an array of property names", {"field": "properties", "target": path})
		var names: Array[String] = []
		for raw_name in names_value:
			if not raw_name is String and not raw_name is StringName:
				return McpResult.error(McpResult.INVALID_ARGUMENT, "A guarded property name is invalid", "Use non-empty property names", {"field": "properties", "target": path})
			var name := String(raw_name)
			if name.length() > MAX_ALIAS_LENGTH:
				return _limit("property_name", MAX_ALIAS_LENGTH, name.length(), {"target": path})
			if name.is_empty() or names.has(name):
				return McpResult.error(McpResult.INVALID_ARGUMENT, "A guarded property name is invalid or duplicated", "Use unique property names of at most 128 characters", {"field": "properties", "target": path, "property": name})
			names.append(name)
			property_count += 1
			if property_count > MAX_PROPERTIES:
				return _limit("properties", MAX_PROPERTIES, property_count)
		names.sort()
		var stored := {}
		for property_name in names:
			if not _is_native_property(node, property_name):
				return McpResult.error(McpResult.INVALID_ARGUMENT, "The guarded property is not a native property-list field", "Use a native or exported property name", {"field": "properties", "target": path, "property": property_name})
			var encoded_result := _canonical_value(node.get(StringName(property_name)), root, 0, value_state, "%s:%s" % [path, property_name])
			if not bool(encoded_result.get("ok", false)):
				return encoded_result
			stored[property_name] = encoded_result["value"]
		var signals_result := _persistent_signals(node, root, value_state, path)
		if not bool(signals_result.get("ok", false)):
			return signals_result
		records.append({
			"path": path,
			"class": node.get_class(),
			"instance_id": node.get_instance_id(),
			"editable_instance": false if node == root else root.is_editable_instance(node),
			"persistent_signals": signals_result["value"],
			"properties": stored,
		})
	return {"ok": true, "value": records}

static func _persistent_signals(source: Node, root: Node, state: Dictionary, source_path: String) -> Dictionary:
	var signal_names: Array[String] = []
	for descriptor in source.get_signal_list():
		if not descriptor is Dictionary:
			continue
		var signal_name := String(descriptor.get("name", ""))
		if signal_name.is_empty() or signal_names.has(signal_name):
			continue
		signal_names.append(signal_name)
	signal_names.sort()
	var records: Array[Dictionary] = []
	for signal_name in signal_names:
		for raw_connection in source.get_signal_connection_list(StringName(signal_name)):
			if not raw_connection is Dictionary or int(raw_connection.get("flags", 0)) & CONNECT_PERSIST == 0:
				continue
			if signal_name.length() > MAX_ALIAS_LENGTH:
				return _limit("signal_name", MAX_ALIAS_LENGTH, signal_name.length(), {"target": source_path})
			state["items"] = int(state["items"]) + 1
			if int(state["items"]) > MAX_VALUE_ITEMS:
				return _limit("value_items", MAX_VALUE_ITEMS, state["items"], {"property": "%s:%s" % [source_path, signal_name]})
			var callable_value: Variant = raw_connection.get("callable")
			if not callable_value is Callable:
				return _unsupported_signal_callable(source_path, signal_name, "The persistent connection has no native Callable")
			var connection_callable: Callable = callable_value
			if not connection_callable.is_valid():
				return _unsupported_signal_callable(source_path, signal_name, "The persistent connection Callable is invalid")
			var bound_arguments := connection_callable.get_bound_arguments()
			var bound_count := connection_callable.get_bound_arguments_count()
			if connection_callable.get_unbound_arguments_count() != 0:
				return _unsupported_signal_callable(source_path, signal_name, "The persistent connection Callable removes arguments")
			if not connection_callable.is_standard() and (bound_count <= 0 or bound_count != bound_arguments.size()):
				return _unsupported_signal_callable(source_path, signal_name, "The custom Callable is not a native bound method Callable")
			var target_object: Object = connection_callable.get_object()
			if target_object == null or not is_instance_valid(target_object) or not target_object is Node:
				return _unsupported_signal_callable(source_path, signal_name, "The persistent connection target is not a live scene node")
			var target := target_object as Node
			if target != root and not root.is_ancestor_of(target):
				return _unsupported_signal_callable(source_path, signal_name, "The persistent connection target is outside the edited scene root")
			var target_path := _relative_path(root, target)
			if target_path.length() > MAX_PATH_LENGTH:
				return _limit("signal_target_path", MAX_PATH_LENGTH, target_path.length(), {"target": source_path, "signal": signal_name})
			var method := String(connection_callable.get_method())
			if method.is_empty():
				return _unsupported_signal_callable(source_path, signal_name, "The persistent connection Callable has no native method identity")
			if method.length() > MAX_ALIAS_LENGTH:
				return _limit("signal_method", MAX_ALIAS_LENGTH, method.length(), {"target": source_path, "signal": signal_name})
			if not connection_callable.is_standard():
				var reconstructed := Callable(target, StringName(method)).bindv(bound_arguments)
				if connection_callable != reconstructed:
					return _unsupported_signal_callable(source_path, signal_name, "The custom Callable does not equal its native bound method representation")
			var binds_result := _canonical_value(bound_arguments, root, 0, state, "%s:%s:binds" % [source_path, signal_name])
			if not bool(binds_result.get("ok", false)):
				return binds_result
			var record := {
				"signal": signal_name,
				"target_path": target_path,
				"target_class": target.get_class(),
				"target_instance_id": target.get_instance_id(),
				"method": method,
				"bound_arguments": binds_result["value"],
				"flags": int(raw_connection.get("flags", 0)),
			}
			record["sort_key"] = JSON.stringify(record, "", true, true)
			records.append(record)
	records.sort_custom(_sort_entry)
	for record in records:
		record.erase("sort_key")
	return {"ok": true, "value": records}

static func _unsupported_signal_callable(source_path: String, signal_name: String, reason: String) -> Dictionary:
	return McpResult.error(McpResult.UNSUPPORTED, "A persistent signal Callable cannot be fingerprinted safely", "Use a live scene-node method Callable with supported bound values", {"field": "signals", "target": source_path, "signal": signal_name, "reason": reason})

static func _canonical_value(value: Variant, root: Node, depth: int, state: Dictionary, field: String) -> Dictionary:
	state["items"] = int(state["items"]) + 1
	if int(state["items"]) > MAX_VALUE_ITEMS:
		return _limit("value_items", MAX_VALUE_ITEMS, state["items"], {"property": field})
	if depth > MAX_VALUE_DEPTH:
		return _limit("value_depth", MAX_VALUE_DEPTH, depth, {"property": field})
	if value == null:
		return {"ok": true, "value": {"variant_type": type_string(typeof(value)), "value": null}}
	if value is Node:
		if value != root and not root.is_ancestor_of(value):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A guarded node reference is outside the edited scene root", "Use node references below the edited scene root", {"field": "properties", "property": field})
		var referenced_path := _relative_path(root, value)
		if referenced_path.length() > MAX_PATH_LENGTH:
			return _limit("node_path", MAX_PATH_LENGTH, referenced_path.length(), {"property": field})
		return {"ok": true, "value": {"variant_type": "Object", "object_kind": "Node", "path": referenced_path, "instance_id": value.get_instance_id()}}
	if value is Script:
		return _canonical_script(value, field)
	if value is Resource:
		return _canonical_resource(value, root, depth, state, field)
	var kind := typeof(value)
	if kind == TYPE_ARRAY:
		if value.is_typed():
			return McpResult.error(McpResult.UNSUPPORTED, "A guarded typed Array cannot be fingerprinted safely", "Use an untyped Array or guard a different property", {"field": "properties", "property": field})
		var array: Array = []
		for child in value:
			var child_result := _canonical_value(child, root, depth + 1, state, field)
			if not bool(child_result.get("ok", false)):
				return child_result
			array.append(child_result["value"])
		return {"ok": true, "value": {"variant_type": "Array", "items": array}}
	if kind == TYPE_DICTIONARY:
		if value.is_typed():
			return McpResult.error(McpResult.UNSUPPORTED, "A guarded typed Dictionary cannot be fingerprinted safely", "Use an untyped Dictionary or guard a different property", {"field": "properties", "property": field})
		var entries: Array[Dictionary] = []
		for key in value:
			var key_result := _canonical_value(key, root, depth + 1, state, field)
			if not bool(key_result.get("ok", false)):
				return key_result
			var item_result := _canonical_value(value[key], root, depth + 1, state, field)
			if not bool(item_result.get("ok", false)):
				return item_result
			var sort_key := JSON.stringify(key_result["value"], "", true, true)
			entries.append({"key": key_result["value"], "value": item_result["value"], "sort_key": sort_key})
		entries.sort_custom(_sort_entry)
		for entry in entries:
			entry.erase("sort_key")
		return {"ok": true, "value": {"variant_type": "Dictionary", "entries": entries}}
	if kind in [TYPE_PACKED_BYTE_ARRAY, TYPE_PACKED_INT32_ARRAY, TYPE_PACKED_INT64_ARRAY, TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_FLOAT64_ARRAY, TYPE_PACKED_STRING_ARRAY, TYPE_PACKED_VECTOR2_ARRAY, TYPE_PACKED_VECTOR3_ARRAY, TYPE_PACKED_VECTOR4_ARRAY, TYPE_PACKED_COLOR_ARRAY]:
		return _canonical_packed(value, kind, state, field)
	if kind in [TYPE_NIL, TYPE_BOOL, TYPE_INT, TYPE_FLOAT, TYPE_STRING, TYPE_STRING_NAME, TYPE_VECTOR2, TYPE_VECTOR2I, TYPE_RECT2, TYPE_RECT2I, TYPE_VECTOR3, TYPE_VECTOR3I, TYPE_TRANSFORM2D, TYPE_VECTOR4, TYPE_VECTOR4I, TYPE_PLANE, TYPE_QUATERNION, TYPE_AABB, TYPE_BASIS, TYPE_TRANSFORM3D, TYPE_PROJECTION, TYPE_COLOR, TYPE_NODE_PATH]:
		var encoded := McpTypeCodec.encode(value)
		if not _encoded_is_finite(encoded):
			return McpResult.error(McpResult.UNSUPPORTED, "A guarded property contains a non-finite number", "Use finite numeric values", {"field": "properties", "property": field})
		return {"ok": true, "value": {"variant_type": type_string(kind), "value": encoded}}
	return McpResult.error(McpResult.UNSUPPORTED, "A guarded property value cannot be serialized safely", "Use values supported by the native MCP type codec", {"field": "properties", "property": field, "type": type_string(kind)})

static func _canonical_packed(value: Variant, kind: int, state: Dictionary, field: String) -> Dictionary:
	var current_bytes := int(state["blob_bytes"])
	var remaining_bytes := MAX_VALUE_BLOB_BYTES - current_bytes
	var minimum_bytes := _packed_minimum_bytes(value, kind)
	if kind == TYPE_PACKED_STRING_ARRAY:
		var minimum_result := _packed_string_minimum_bytes(value, remaining_bytes)
		if not bool(minimum_result.get("ok", false)):
			return _limit("value_blob_bytes", MAX_VALUE_BLOB_BYTES, current_bytes + int(minimum_result["minimum_bytes"]), {"property": field})
		minimum_bytes = int(minimum_result["minimum_bytes"])
	if minimum_bytes > remaining_bytes:
		return _limit("value_blob_bytes", MAX_VALUE_BLOB_BYTES, current_bytes + minimum_bytes, {"property": field})
	if not _packed_is_finite(value, kind):
		return McpResult.error(McpResult.UNSUPPORTED, "A guarded packed array contains a non-finite number", "Use finite numeric values", {"field": "properties", "property": field})
	var bytes := var_to_bytes(value)
	var aggregate_bytes := current_bytes + bytes.size()
	if aggregate_bytes > MAX_VALUE_BLOB_BYTES:
		return _limit("value_blob_bytes", MAX_VALUE_BLOB_BYTES, aggregate_bytes, {"property": field})
	var hash_result := _sha256_bytes(bytes, "packed_value", {"property": field, "variant_type": type_string(kind)})
	if not bool(hash_result.get("ok", false)):
		return hash_result
	state["blob_bytes"] = aggregate_bytes
	return {"ok": true, "value": {"variant_type": type_string(kind), "encoding": "godot_variant_binary", "byte_length": bytes.size(), "sha256": hash_result["value"]}}

static func _packed_minimum_bytes(value: Variant, kind: int) -> int:
	match kind:
		TYPE_PACKED_BYTE_ARRAY:
			return value.size()
		TYPE_PACKED_INT32_ARRAY, TYPE_PACKED_FLOAT32_ARRAY:
			return value.size() * 4
		TYPE_PACKED_INT64_ARRAY, TYPE_PACKED_FLOAT64_ARRAY, TYPE_PACKED_VECTOR2_ARRAY:
			return value.size() * 8
		TYPE_PACKED_VECTOR3_ARRAY:
			return value.size() * 12
		TYPE_PACKED_VECTOR4_ARRAY, TYPE_PACKED_COLOR_ARRAY:
			return value.size() * 16
	return 0

static func _packed_string_minimum_bytes(value: PackedStringArray, remaining_bytes: int) -> Dictionary:
	var minimum_bytes := PACKED_VARIANT_FRAME_BYTES + value.size() * PACKED_STRING_FRAME_BYTES
	if minimum_bytes > remaining_bytes:
		return {"ok": false, "minimum_bytes": minimum_bytes}
	for child in value:
		var characters := String(child).length()
		if characters > remaining_bytes - minimum_bytes:
			return {"ok": false, "minimum_bytes": minimum_bytes + characters}
		minimum_bytes += characters
	return {"ok": true, "minimum_bytes": minimum_bytes}

static func _packed_is_finite(value: Variant, kind: int) -> bool:
	match kind:
		TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_FLOAT64_ARRAY:
			for child in value:
				if not is_finite(child):
					return false
		TYPE_PACKED_VECTOR2_ARRAY:
			for child in value:
				if not is_finite(child.x) or not is_finite(child.y):
					return false
		TYPE_PACKED_VECTOR3_ARRAY:
			for child in value:
				if not is_finite(child.x) or not is_finite(child.y) or not is_finite(child.z):
					return false
		TYPE_PACKED_VECTOR4_ARRAY:
			for child in value:
				if not is_finite(child.x) or not is_finite(child.y) or not is_finite(child.z) or not is_finite(child.w):
					return false
		TYPE_PACKED_COLOR_ARRAY:
			for child in value:
				if not is_finite(child.r) or not is_finite(child.g) or not is_finite(child.b) or not is_finite(child.a):
					return false
	return true

static func _canonical_resource(resource: Resource, root: Node, depth: int, state: Dictionary, field: String) -> Dictionary:
	var instance_id := resource.get_instance_id()
	var active: Dictionary = state["active_resources"]
	if active.has(instance_id):
		return McpResult.error(McpResult.UNSUPPORTED, "A guarded resource graph contains a cycle", "Remove the cycle or guard a different stored property", {"field": "properties", "property": field, "resource_class": resource.get_class()})
	active[instance_id] = true
	var names: Array[String] = []
	for descriptor in resource.get_property_list():
		var name := String(descriptor.get("name", ""))
		if name != "script" and int(descriptor.get("usage", 0)) & PROPERTY_USAGE_STORAGE != 0:
			if name.length() > MAX_ALIAS_LENGTH:
				active.erase(instance_id)
				return _limit("resource_property_name", MAX_ALIAS_LENGTH, name.length(), {"property": field, "resource_class": resource.get_class()})
			names.append(name)
	names.sort()
	var stored := {}
	var script: Variant = resource.get_script()
	if script != null:
		var script_result := _canonical_value(script, root, depth + 1, state, "%s.script" % field)
		if not bool(script_result.get("ok", false)):
			active.erase(instance_id)
			return script_result
		stored["script"] = script_result["value"]
	for name in names:
		var value_result := _canonical_value(resource.get(StringName(name)), root, depth + 1, state, "%s.%s" % [field, name])
		if not bool(value_result.get("ok", false)):
			active.erase(instance_id)
			return value_result
		stored[name] = value_result["value"]
	active.erase(instance_id)
	if resource.resource_path.length() > MAX_PATH_LENGTH:
		return _limit("resource_path", MAX_PATH_LENGTH, resource.resource_path.length(), {"property": field})
	return {"ok": true, "value": {"variant_type": "Object", "object_kind": "Resource", "class": resource.get_class(), "path": resource.resource_path, "instance_id": instance_id, "properties": stored}}

static func _canonical_script(script: Script, field: String) -> Dictionary:
	if script.resource_path.length() > MAX_PATH_LENGTH:
		return _limit("script_path", MAX_PATH_LENGTH, script.resource_path.length(), {"property": field})
	var source_bytes := script.get_source_code().to_utf8_buffer()
	if source_bytes.size() > MAX_FILE_BYTES:
		return _limit("script_bytes", MAX_FILE_BYTES, source_bytes.size(), {"property": field, "path": script.resource_path})
	var hash_result := _sha256_bytes(source_bytes, "script", {"property": field, "path": script.resource_path})
	if not bool(hash_result.get("ok", false)):
		return hash_result
	return {"ok": true, "value": {"variant_type": "Object", "object_kind": "Script", "class": script.get_class(), "path": script.resource_path, "instance_id": script.get_instance_id(), "source_sha256": hash_result["value"]}}

static func _is_native_property(object: Object, property: String) -> bool:
	for descriptor in object.get_property_list():
		if String(descriptor.get("name", "")) == property:
			return true
	return false

static func _node_path(raw_path: Variant) -> Dictionary:
	if not raw_path is String:
		return McpResult.error(McpResult.INVALID_PATH, "The node path is not a string", "Provide a canonical root-relative node path", {"field": "path"})
	var path: String = raw_path
	if path.length() > MAX_PATH_LENGTH:
		return _limit("path", MAX_PATH_LENGTH, path.length())
	if path.is_empty() or path.begins_with("/") or path.contains("\\") or path.contains(":") or _has_control_character(path):
		return McpResult.error(McpResult.INVALID_PATH, "The node path is invalid", "Provide a canonical root-relative node path", {"field": "path", "path": path})
	if path != ".":
		for segment in path.split("/"):
			if segment.is_empty() or segment == "." or segment == "..":
				return McpResult.error(McpResult.INVALID_PATH, "The node path contains a non-canonical segment", "Remove empty, dot, and parent segments", {"field": "path", "path": path})
	return {"ok": true, "value": path}

static func _alias(raw_alias: Variant) -> Dictionary:
	if not raw_alias is String:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The node alias is not a string", "Provide a valid edit-request alias", {"field": "alias"})
	var alias: String = raw_alias
	if alias.length() > MAX_ALIAS_LENGTH:
		return _limit("alias", MAX_ALIAS_LENGTH, alias.length())
	if alias.is_empty() or _has_control_character(alias):
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The node alias is invalid", "Provide a non-empty alias of at most 128 characters", {"field": "alias", "alias": alias})
	return {"ok": true, "value": alias}

static func _relative_path(root: Node, node: Node) -> String:
	return "." if node == root else String(root.get_path_to(node))

static func _hash(value: Variant) -> String:
	return JSON.stringify(value, "", true, true).sha256_text()

static func _sha256_bytes(bytes: PackedByteArray, operation: String, details: Dictionary) -> Dictionary:
	var context := HashingContext.new()
	var start_error := context.start(HashingContext.HASH_SHA256)
	if start_error != OK:
		var start_details := details.duplicate()
		start_details.merge({"operation": operation, "phase": "hash_start", "error": start_error})
		return McpResult.error(McpResult.INTERNAL_ERROR, "The SHA-256 context could not start", "Retry after checking the Godot runtime", start_details)
	if not bytes.is_empty():
		var update_error := context.update(bytes)
		if update_error != OK:
			var update_details := details.duplicate()
			update_details.merge({"operation": operation, "phase": "hash_update", "error": update_error})
			return McpResult.error(McpResult.INTERNAL_ERROR, "The SHA-256 context could not consume bytes", "Retry after checking the Godot runtime", update_details)
	var digest := context.finish()
	if digest.size() != 32:
		var finish_details := details.duplicate()
		finish_details.merge({"operation": operation, "phase": "hash_finish", "actual_bytes": digest.size(), "expected_bytes": 32})
		return McpResult.error(McpResult.INTERNAL_ERROR, "The SHA-256 context returned an invalid digest", "Retry after checking the Godot runtime", finish_details)
	return {"ok": true, "value": digest.hex_encode()}

static func _sort_entry(left: Dictionary, right: Dictionary) -> bool:
	return String(left["sort_key"]) < String(right["sort_key"])

static func _encoded_is_finite(value: Variant) -> bool:
	if value is float:
		return is_finite(value)
	if value is Array:
		for child in value:
			if not _encoded_is_finite(child):
				return false
	if value is Dictionary:
		for key in value:
			if not _encoded_is_finite(value[key]):
				return false
	return true

static func _has_control_character(value: String) -> bool:
	for character in value:
		var code := character.unicode_at(0)
		if code < 32 or code == 127:
			return true
	return false

static func _limit(field: String, maximum: int, actual: int, details: Dictionary = {}) -> Dictionary:
	var output := {"field": field, "maximum": maximum, "actual": actual}
	output.merge(details)
	return McpResult.error(LIMIT_EXCEEDED, "The scene guard exceeds a bounded limit", "Reduce the guarded scope", output)

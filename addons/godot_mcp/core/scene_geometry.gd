@tool
class_name McpSceneGeometry
extends RefCounted

const MAX_PATHS := 256
const MAX_PATH_LENGTH := 4096
const MAX_VISITED := 100000
const MAX_COORDINATE := 1000000000000.0
const MAX_OUTPUT_BYTES := 1048576

static func bounds(root: Node, paths: PackedStringArray, source: String, space: String) -> Dictionary:
	if root == null or not is_instance_valid(root):
		return McpResult.error(McpResult.NOT_FOUND, "The edited scene root is unavailable", "Open a scene before reading geometry")
	if not root is Node3D:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The edited scene root is not three-dimensional", "Use scene geometry with a Node3D scene root")
	if paths.is_empty() or paths.size() > MAX_PATHS:
		return _invalid("paths", "Provide from 1 through 256 unique node paths")
	if source not in ["visual", "collision"]:
		return _invalid("source", "Use visual or collision")
	if space not in ["local", "world"]:
		return _invalid("space", "Use local or world")
	var output_from_world := Transform3D.IDENTITY if space == "world" else (root as Node3D).global_transform.affine_inverse()
	var entries: Array[Dictionary] = []
	var missing: Array[Dictionary] = []
	var aggregate := AABB()
	var has_aggregate := false
	var seen := {}
	var state := {"visited": 0}
	for path in paths:
		if path.length() > MAX_PATH_LENGTH:
			return McpResult.error("LIMIT_EXCEEDED", "A node path exceeds the supported limit", "Use paths of at most 4,096 characters", {"field": "paths", "limit": MAX_PATH_LENGTH, "actual": path.length()})
		if seen.has(path):
			return _invalid("paths", "Provide each node path once", {"path": path})
		seen[path] = true
		var resolved := McpSceneContract.resolve(root, {"path": path})
		if not bool(resolved.get("ok", false)):
			return resolved
		var node: Node = resolved["node"]
		var collected := _node_bounds(node, source, output_from_world, state)
		if not bool(collected.get("ok", false)):
			return collected
		if not collected["unsupported"].is_empty():
			missing.append({"path": path, "class": node.get_class(), "reason": "unsupported_geometry", "details": {"shape_classes": collected["unsupported"]}})
		if not bool(collected["found"]):
			if collected["unsupported"].is_empty():
				missing.append({"path": path, "class": node.get_class(), "reason": String(collected["reason"])})
			continue
		var aabb: AABB = collected["aabb"]
		if not _finite_vector(aabb.position) or not _finite_vector(aabb.end):
			return McpResult.error(McpResult.UNSUPPORTED, "The native geometry bounds are not finite or bounded", "Repair the geometry resource or node transform", {"path": path, "maximum_absolute_coordinate": MAX_COORDINATE})
		entries.append(_entry(path, node.get_class(), aabb))
		aggregate = aabb if not has_aggregate else aggregate.merge(aabb)
		has_aggregate = true
	var value := {
		"source": source,
		"space": space,
		"bounds": entries,
		"aggregate": _aabb_fields(aggregate) if has_aggregate else null,
		"missing": missing,
		"traversal": {"visited": state["visited"], "truncated": false},
	}
	var output_bytes := JSON.stringify({"ok": true, "data": McpTypeCodec.encode(value)}, "", true, true).to_utf8_buffer().size()
	if output_bytes > MAX_OUTPUT_BYTES:
		return McpResult.error("LIMIT_EXCEEDED", "The encoded geometry result exceeds the supported output limit", "Select fewer or shorter node paths", {"field": "output_bytes", "limit": MAX_OUTPUT_BYTES, "actual": output_bytes, "visited": state["visited"], "truncated": true})
	return {"ok": true, "value": value}

static func _node_bounds(node: Node, source: String, output_from_world: Transform3D, state: Dictionary) -> Dictionary:
	var pending: Array[Node] = [node]
	var combined := AABB()
	var found := false
	var missing_resource := false
	var unsupported: Array[String] = []
	while not pending.is_empty():
		var current: Node = pending.pop_back()
		state["visited"] = int(state["visited"]) + 1
		if int(state["visited"]) > MAX_VISITED:
			return McpResult.error("LIMIT_EXCEEDED", "The geometry scan exceeds the supported limit", "Select smaller scene branches", {"field": "visited", "limit": MAX_VISITED, "actual": state["visited"], "truncated": true})
		var local_result := _geometry_aabb(current, source)
		if bool(local_result.get("supported", false)):
			if bool(local_result.get("found", false)):
				var node3d := current as Node3D
				var transformed := _transform_aabb(local_result["aabb"], output_from_world * node3d.global_transform)
				combined = transformed if not found else combined.merge(transformed)
				found = true
			else:
				if local_result.has("unsupported"):
					var shape_class := String(local_result["unsupported"])
					if not unsupported.has(shape_class):
						unsupported.append(shape_class)
				else:
					missing_resource = true
		var children := current.get_children(true)
		for index in range(children.size() - 1, -1, -1):
			pending.append(children[index])
	return {
		"ok": true,
		"found": found,
		"aabb": combined,
		"reason": "geometry_resource_missing" if missing_resource else "no_supported_geometry",
		"unsupported": unsupported,
	}

static func _geometry_aabb(node: Node, source: String) -> Dictionary:
	if source == "visual" and node is MeshInstance3D:
		var mesh := (node as MeshInstance3D).mesh
		return {"supported": true, "found": mesh != null, "aabb": mesh.get_aabb() if mesh != null else AABB()}
	if source == "collision" and node is CollisionShape3D:
		var collision := node as CollisionShape3D
		if collision.shape == null:
			return {"supported": true, "found": false}
		if collision.shape is WorldBoundaryShape3D:
			return {"supported": true, "found": false, "unsupported": collision.shape.get_class()}
		var debug_mesh := collision.shape.get_debug_mesh()
		return {"supported": true, "found": debug_mesh != null, "aabb": debug_mesh.get_aabb() if debug_mesh != null else AABB(), "unsupported": collision.shape.get_class() if debug_mesh == null else null}
	return {"supported": false, "found": false}

static func _transform_aabb(local: AABB, transform: Transform3D) -> AABB:
	var first := transform * local.get_endpoint(0)
	var result := AABB(first, Vector3.ZERO)
	for index in range(1, 8):
		result = result.expand(transform * local.get_endpoint(index))
	return result

static func _entry(path: String, class_type: String, aabb: AABB) -> Dictionary:
	var output := _aabb_fields(aabb)
	output["path"] = path
	output["class"] = class_type
	return output

static func _aabb_fields(aabb: AABB) -> Dictionary:
	return {
		"aabb": aabb,
		"min": aabb.position,
		"center": aabb.get_center(),
		"max": aabb.end,
	}

static func _finite_vector(value: Vector3) -> bool:
	return is_finite(value.x) and is_finite(value.y) and is_finite(value.z) and absf(value.x) <= MAX_COORDINATE and absf(value.y) <= MAX_COORDINATE and absf(value.z) <= MAX_COORDINATE

static func _invalid(field: String, hint: String, details: Dictionary = {}) -> Dictionary:
	details["field"] = field
	return McpResult.error(McpResult.INVALID_ARGUMENT, "The scene geometry arguments are invalid", hint, details)

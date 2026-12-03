@tool
class_name McpTypeCodec
extends RefCounted

const ALLOWED_TYPES := [
	"Vector2", "Vector2i", "Vector3", "Vector3i", "Vector4", "Vector4i",
	"Rect2", "Rect2i", "Transform2D", "Transform3D", "Basis", "Quaternion",
	"AABB", "Plane", "Projection", "Color", "NodePath"
]
static func decode(value: Variant) -> Dictionary:
	if value is Dictionary:
		var output: Dictionary = {}
		for key in value:
			var item: Dictionary = decode(value[key])
			if not bool(item.get("ok", false)):
				return item
			output[String(key)] = item["value"]
		return {"ok": true, "value": output}
	if value is Array:
		var output: Array = []
		for child in value:
			var item: Dictionary = decode(child)
			if not bool(item.get("ok", false)):
				return item
			output.append(item["value"])
		return {"ok": true, "value": output}
	if value is String:
		return _decode_string(value)
	return {"ok": true, "value": value}

static func encode(value: Variant) -> Variant:
	if value == null or value is bool or value is int or value is float or value is String:
		return value
	if value is Vector2:
		return {"type": "Vector2", "x": value.x, "y": value.y}
	if value is Vector2i:
		return {"type": "Vector2i", "x": value.x, "y": value.y}
	if value is Vector3:
		return {"type": "Vector3", "x": value.x, "y": value.y, "z": value.z}
	if value is Vector3i:
		return {"type": "Vector3i", "x": value.x, "y": value.y, "z": value.z}
	if value is Vector4:
		return {"type": "Vector4", "x": value.x, "y": value.y, "z": value.z, "w": value.w}
	if value is Vector4i:
		return {"type": "Vector4i", "x": value.x, "y": value.y, "z": value.z, "w": value.w}
	if value is Rect2:
		return {"type": "Rect2", "position": encode(value.position), "size": encode(value.size)}
	if value is Rect2i:
		return {"type": "Rect2i", "position": encode(value.position), "size": encode(value.size)}
	if value is Transform2D:
		return {"type": "Transform2D", "x": encode(value.x), "y": encode(value.y), "origin": encode(value.origin)}
	if value is Transform3D:
		return {"type": "Transform3D", "basis": encode(value.basis), "origin": encode(value.origin)}
	if value is Basis:
		return {"type": "Basis", "x": encode(value.x), "y": encode(value.y), "z": encode(value.z)}
	if value is Quaternion:
		return {"type": "Quaternion", "x": value.x, "y": value.y, "z": value.z, "w": value.w}
	if value is AABB:
		return {"type": "AABB", "position": encode(value.position), "size": encode(value.size)}
	if value is Plane:
		return {"type": "Plane", "normal": encode(value.normal), "d": value.d}
	if value is Projection:
		return {"type": "Projection", "x": encode(value.x), "y": encode(value.y), "z": encode(value.z), "w": encode(value.w)}
	if value is Color:
		return {"type": "Color", "r": value.r, "g": value.g, "b": value.b, "a": value.a}
	if value is NodePath:
		return {"type": "NodePath", "path": String(value)}
	if value is Resource:
		var resource: Dictionary = {"type": "Resource", "class": value.get_class(), "path": value.resource_path}
		if not value.resource_name.is_empty():
			resource["name"] = value.resource_name
		return resource
	if value is Dictionary:
		var dictionary: Dictionary = {}
		for key in value:
			dictionary[String(key)] = encode(value[key])
		return dictionary
	if value is Array:
		var array: Array = []
		for child in value:
			array.append(encode(child))
		return array
	if value is PackedByteArray or value is PackedInt32Array or value is PackedInt64Array or value is PackedFloat32Array or value is PackedFloat64Array or value is PackedStringArray or value is PackedVector2Array or value is PackedVector3Array or value is PackedVector4Array or value is PackedColorArray:
		var packed: Array = []
		for child in value:
			packed.append(encode(child))
		return packed
	return String(value)

static func _decode_string(value: String) -> Dictionary:
	if _is_hex_color(value):
		return {"ok": true, "value": Color.html(value)}
	var open := value.find("(")
	if open <= 0 or not value.ends_with(")"):
		return {"ok": true, "value": value}
	var type_name := value.substr(0, open)
	if not ALLOWED_TYPES.has(type_name):
		return {"ok": true, "value": value}
	var parsed: Variant = str_to_var(value)
	if type_string(typeof(parsed)) != type_name:
		return {"ok": false, "error": {"code": McpResult.INVALID_ARGUMENT, "message": "Invalid typed value", "hint": "Use an allowlisted Godot value type", "details": {"type": type_name}}}
	return {"ok": true, "value": parsed}

static func _is_hex_color(value: String) -> bool:
	if value.length() != 7 and value.length() != 9:
		return false
	if not value.begins_with("#"):
		return false
	return Color.html_is_valid(value)

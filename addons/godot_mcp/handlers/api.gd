@tool
class_name McpApiHandler
extends McpHandler

# Version-matched API lookup from the ClassDB of the running editor.
# ClassDB has no documentation text, no built-in Variant types, and no global utility functions.

const TOOL := "api_describe_class"
const ARGUMENTS := ["class_name", "member", "kinds", "include_inherited", "limit"]
const KINDS := ["methods", "properties", "signals", "constants", "enums"]
const DEFAULT_LIMIT := 200
const MAX_LIMIT := 1000
const MAX_NAME_LENGTH := 128
const METHOD_FLAG_CONST := 4
const METHOD_FLAG_VIRTUAL := 8
const METHOD_FLAG_VARARG := 16
const METHOD_FLAG_STATIC := 32

func tool_names() -> PackedStringArray:
	return PackedStringArray([TOOL])

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	if String(tool) != TOOL:
		return McpResult.error(McpResult.UNSUPPORTED, "The API handler does not support this tool", "Use api_describe_class", {"tool": String(tool)})
	for key in arguments:
		if not ARGUMENTS.has(String(key)):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "The API tool received an unknown argument", "Use only the documented arguments", {"argument": String(key)})
	var class_value: Variant = arguments.get("class_name", "")
	var member_value: Variant = arguments.get("member", "")
	if not class_value is String or not member_value is String or String(class_value).length() > MAX_NAME_LENGTH or String(member_value).length() > MAX_NAME_LENGTH:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The class or member filter is invalid", "Provide strings of at most 128 characters")
	var limit_value: Variant = arguments.get("limit", DEFAULT_LIMIT)
	if not (limit_value is int or limit_value is float) or int(limit_value) < 1 or int(limit_value) > MAX_LIMIT:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The limit is invalid", "Provide limit from 1 through 1000")
	var kinds: Array[String] = []
	var kinds_value: Variant = arguments.get("kinds", KINDS)
	if not kinds_value is Array:
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The kinds filter must be an array", "Use any of methods, properties, signals, constants, enums")
	for kind in kinds_value:
		if not kind is String or not KINDS.has(String(kind)):
			return McpResult.error(McpResult.INVALID_ARGUMENT, "A kind is invalid", "Use any of methods, properties, signals, constants, enums", {"kind": str(kind)})
		if not kinds.has(String(kind)):
			kinds.append(String(kind))
	var target := String(class_value)
	var member := String(member_value).to_lower()
	var limit := int(limit_value)
	if target.is_empty():
		return _search(member, limit)
	if ClassDB.class_exists(target):
		return McpResult.ok(_describe_native(target, member, kinds, bool(arguments.get("include_inherited", false)), limit))
	for entry in ProjectSettings.get_global_class_list():
		if String(entry.get("class", "")) == target:
			return _describe_script(entry, member, kinds, limit)
	var suggestions := _class_matches(target.to_lower(), 8)
	return McpResult.error(McpResult.NOT_FOUND, "The class is not registered in ClassDB or as a script class", "Built-in Variant types such as Vector3 and global functions are not in ClassDB. Call without class_name to search names", {"class_name": target, "suggestions": suggestions})

func _search(member: String, limit: int) -> Dictionary:
	if member.is_empty():
		return McpResult.error(McpResult.INVALID_ARGUMENT, "The search needs a class_name or a member filter", "Provide class_name to describe one class, or member to search class and member names")
	var classes := _class_matches(member, limit)
	var members: Array[String] = []
	var truncated := classes.size() >= limit
	var names := ClassDB.get_class_list()
	names.sort()
	for name in names:
		if members.size() >= limit:
			truncated = true
			break
		for method in ClassDB.class_get_method_list(name, true):
			if String(method["name"]).to_lower().contains(member):
				members.append("%s.%s" % [name, _method_signature(method)])
				if members.size() >= limit:
					break
		if members.size() >= limit:
			continue
		for property in ClassDB.class_get_property_list(name, true):
			if _is_real_property(property) and String(property["name"]).to_lower().contains(member):
				members.append("%s.%s: %s" % [name, property["name"], _type_name(property, false)])
				if members.size() >= limit:
					break
		if members.size() >= limit:
			continue
		for signal_info in ClassDB.class_get_signal_list(name, true):
			if String(signal_info["name"]).to_lower().contains(member):
				members.append("%s.signal %s" % [name, _signal_signature(signal_info)])
				if members.size() >= limit:
					break
	return McpResult.ok({"query": member, "classes": classes, "members": members, "truncated": truncated, "engine_version": Engine.get_version_info()["string"]})

func _class_matches(query: String, limit: int) -> Array[String]:
	var matches: Array[String] = []
	var names := ClassDB.get_class_list()
	names.sort()
	for name in names:
		if name.to_lower().contains(query):
			matches.append(name)
			if matches.size() >= limit:
				return matches
	for entry in ProjectSettings.get_global_class_list():
		var script_class := String(entry.get("class", ""))
		if script_class.to_lower().contains(query):
			matches.append(script_class)
			if matches.size() >= limit:
				return matches
	return matches

func _describe_native(target: String, member: String, kinds: Array[String], inherited: bool, limit: int) -> Dictionary:
	var inheritance: Array[String] = []
	var parent := target
	while not parent.is_empty():
		inheritance.append(parent)
		parent = ClassDB.get_parent_class(parent)
	var api_names := ["core", "editor", "extension", "editor_extension", "none"]
	var data := {
		"class_name": target,
		"source": "ClassDB",
		"engine_version": Engine.get_version_info()["string"],
		"inherits": inheritance.slice(1),
		"instantiable": ClassDB.can_instantiate(target),
		"api_type": api_names[clampi(ClassDB.class_get_api_type(target), 0, 4)],
		"singleton": Engine.has_singleton(target),
		"include_inherited": inherited,
		"truncated": false,
	}
	var budget := {"left": limit}
	if kinds.has("methods"):
		var methods: Array[String] = []
		for method in ClassDB.class_get_method_list(target, not inherited):
			if _take(String(method["name"]), member, budget, data):
				methods.append(_method_signature(method))
		data["methods"] = methods
	if kinds.has("properties"):
		var properties: Array[String] = []
		for property in ClassDB.class_get_property_list(target, not inherited):
			if _is_real_property(property) and _take(String(property["name"]), member, budget, data):
				properties.append("%s: %s" % [property["name"], _type_name(property, false)])
		data["properties"] = properties
	if kinds.has("signals"):
		var signals: Array[String] = []
		for signal_info in ClassDB.class_get_signal_list(target, not inherited):
			if _take(String(signal_info["name"]), member, budget, data):
				signals.append(_signal_signature(signal_info))
		data["signals"] = signals
	var enum_constants := {}
	if kinds.has("enums"):
		var enums := {}
		for enum_name in ClassDB.class_get_enum_list(target, not inherited):
			var values: Array[String] = []
			for constant in ClassDB.class_get_enum_constants(target, enum_name, not inherited):
				enum_constants[constant] = true
				if _take(String(constant), member, budget, data):
					values.append("%s = %d" % [constant, ClassDB.class_get_integer_constant(target, constant)])
			if not values.is_empty():
				enums[enum_name] = values
		data["enums"] = enums
	if kinds.has("constants"):
		var constants: Array[String] = []
		for constant in ClassDB.class_get_integer_constant_list(target, not inherited):
			if ClassDB.class_get_integer_constant_enum(target, constant, not inherited).is_empty() and _take(String(constant), member, budget, data):
				constants.append("%s = %d" % [constant, ClassDB.class_get_integer_constant(target, constant)])
		data["constants"] = constants
	return data

func _describe_script(entry: Dictionary, member: String, kinds: Array[String], limit: int) -> Dictionary:
	var path := String(entry.get("path", ""))
	var resource: Variant = ResourceLoader.load(path) if ResourceLoader.exists(path) else null
	if not resource is Script:
		return McpResult.error(McpResult.PARSE_ERROR, "The script class could not be loaded", "Fix the script, then retry", {"path": path})
	var script: Script = resource
	var data := {
		"class_name": String(entry.get("class", "")),
		"source": "script",
		"script_path": path,
		"inherits": [String(entry.get("base", ""))],
		"native_base": String(script.get_instance_base_type()),
		"is_tool": script.is_tool(),
		"truncated": false,
	}
	var budget := {"left": limit}
	if kinds.has("methods"):
		var methods: Array[String] = []
		for method in script.get_script_method_list():
			if _take(String(method["name"]), member, budget, data):
				methods.append(_method_signature(method))
		data["methods"] = methods
	if kinds.has("properties"):
		var properties: Array[String] = []
		for property in script.get_script_property_list():
			if _is_real_property(property) and _take(String(property["name"]), member, budget, data):
				properties.append("%s: %s" % [property["name"], _type_name(property, false)])
		data["properties"] = properties
	if kinds.has("signals"):
		var signals: Array[String] = []
		for signal_info in script.get_script_signal_list():
			if _take(String(signal_info["name"]), member, budget, data):
				signals.append(_signal_signature(signal_info))
		data["signals"] = signals
	if kinds.has("constants"):
		var constants: Array[String] = []
		var constant_map := script.get_script_constant_map()
		for constant in constant_map:
			if _take(String(constant), member, budget, data):
				constants.append("%s = %s" % [constant, var_to_str(constant_map[constant]).left(256)])
		data["constants"] = constants
	return McpResult.ok(data)

func _take(name: String, member: String, budget: Dictionary, data: Dictionary) -> bool:
	if not member.is_empty() and not name.to_lower().contains(member):
		return false
	if int(budget["left"]) <= 0:
		data["truncated"] = true
		return false
	budget["left"] = int(budget["left"]) - 1
	return true

func _is_real_property(property: Dictionary) -> bool:
	var usage := int(property.get("usage", 0))
	return (usage & (PROPERTY_USAGE_CATEGORY | PROPERTY_USAGE_GROUP | PROPERTY_USAGE_SUBGROUP)) == 0

func _type_name(info: Dictionary, is_return: bool) -> String:
	var type := int(info.get("type", TYPE_NIL))
	var declared_class := String(info.get("class_name", ""))
	if type == TYPE_NIL:
		if (int(info.get("usage", 0)) & PROPERTY_USAGE_NIL_IS_VARIANT) != 0 or not is_return:
			return "Variant"
		return "void"
	if not declared_class.is_empty():
		return declared_class
	if type == TYPE_ARRAY and int(info.get("hint", 0)) == PROPERTY_HINT_ARRAY_TYPE and not String(info.get("hint_string", "")).is_empty():
		return "Array[%s]" % String(info["hint_string"])
	return type_string(type)

func _method_signature(method: Dictionary) -> String:
	var arguments: Array = method.get("args", [])
	var defaults: Array = method.get("default_args", [])
	var first_default := arguments.size() - defaults.size()
	var parts: Array[String] = []
	for index in range(arguments.size()):
		var argument: Dictionary = arguments[index]
		var part := "%s: %s" % [argument.get("name", "arg%d" % index), _type_name(argument, false)]
		if index >= first_default:
			part += " = %s" % var_to_str(defaults[index - first_default]).left(64)
		parts.append(part)
	var flags := int(method.get("flags", 0))
	if (flags & METHOD_FLAG_VARARG) != 0:
		parts.append("...")
	var signature := "%s(%s) -> %s" % [method["name"], ", ".join(parts), _type_name(method.get("return", {}), true)]
	if (flags & METHOD_FLAG_STATIC) != 0:
		signature += " [static]"
	if (flags & METHOD_FLAG_VIRTUAL) != 0:
		signature += " [virtual]"
	if (flags & METHOD_FLAG_CONST) != 0:
		signature += " [const]"
	return signature

func _signal_signature(signal_info: Dictionary) -> String:
	var parts: Array[String] = []
	var arguments: Array = signal_info.get("args", [])
	for index in range(arguments.size()):
		var argument: Dictionary = arguments[index]
		parts.append("%s: %s" % [argument.get("name", "arg%d" % index), _type_name(argument, false)])
	return "%s(%s)" % [signal_info["name"], ", ".join(parts)]

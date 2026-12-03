@tool
class_name McpHandler
extends RefCounted

var context: McpContext

func _init(value: McpContext) -> void:
	context = value

func tool_names() -> PackedStringArray:
	return []

func execute(tool: StringName, arguments: Dictionary) -> Dictionary:
	return McpResult.error("UNSUPPORTED", "Unsupported tool", "Check the tool name")

func process_frame() -> void:
	pass

func shutdown() -> void:
	pass

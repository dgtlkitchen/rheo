@tool
class_name McpContext
extends RefCounted

const MAX_SUGGESTION_CANDIDATES := 512
const MAX_SUGGESTIONS := 5

var plugin: EditorPlugin
var editor: EditorInterface
var undo_redo: EditorUndoRedoManager

func _init(value: EditorPlugin) -> void:
	plugin = value
	editor = value.get_editor_interface()
	undo_redo = value.get_undo_redo()

func node_suggestions(query: String, limit: int = 3) -> Array[String]:
	if query.is_empty() or editor == null:
		return []
	var root := editor.get_edited_scene_root()
	if root == null:
		return []
	var candidates: Array[String] = []
	_collect_node_paths(root, candidates)
	return _rank_suggestions(query, candidates, limit)

func scene_path(node: Node) -> String:
	var root := editor.get_edited_scene_root()
	if root == null or node == null or not is_instance_valid(node):
		return ""
	if node != root and not root.is_ancestor_of(node):
		return ""
	return String(root.get_path_to(node))

func property_suggestions(node: Object, query: String, limit: int = 3) -> Array[String]:
	if node == null or not is_instance_valid(node) or query.is_empty():
		return []
	var candidates: Array[String] = []
	for item in node.get_property_list():
		if candidates.size() >= MAX_SUGGESTION_CANDIDATES:
			break
		var property_name := String(item.get("name", ""))
		if not property_name.is_empty():
			candidates.append(property_name)
	return _rank_suggestions(query, candidates, limit)

func _collect_node_paths(node: Node, candidates: Array[String]) -> void:
	if candidates.size() >= MAX_SUGGESTION_CANDIDATES:
		return
	candidates.append(scene_path(node))
	for child in node.get_children():
		if candidates.size() >= MAX_SUGGESTION_CANDIDATES:
			return
		_collect_node_paths(child, candidates)

func _rank_suggestions(query: String, candidates: Array[String], limit: int) -> Array[String]:
	var scored: Array[Dictionary] = []
	for candidate in candidates:
		scored.append({"value": candidate, "score": query.similarity(candidate)})
	scored.sort_custom(Callable(self, "_sort_suggestions"))
	var output: Array[String] = []
	var count := clampi(limit, 1, MAX_SUGGESTIONS)
	for index in range(mini(count, scored.size())):
		output.append(String(scored[index]["value"]))
	return output

func _sort_suggestions(left: Dictionary, right: Dictionary) -> bool:
	return float(left["score"]) > float(right["score"])

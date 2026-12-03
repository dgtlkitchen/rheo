extends RefCounted
## The example scenes that exist, found in the family folders (RQ-63). No list file: each
## scene `ex_<nnn>_<slug>.tscn` carries its own title on its root node.

const ROOT := "res://examples"


## Every example, ordered by number: `id`, `number`, `title`, `family`, `path`.
static func scan() -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	for folder in DirAccess.get_directories_at(ROOT):
		# The family folders are the numbered ones.
		if not folder.get_slice("_", 0).is_valid_int():
			continue
		for listed in DirAccess.get_files_at(ROOT.path_join(folder)):
			# An exported project lists a scene as `<name>.tscn.remap`.
			var file := listed.trim_suffix(".remap")
			if file.begins_with("ex_") and file.ends_with(".tscn"):
				found.append(_describe(folder, file))
	found.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["number"] < b["number"])
	return found


## "800_steam_smoke_dust" reads "800 · Steam smoke dust".
static func family_title(folder: String) -> String:
	var parts := folder.split("_", true, 1)
	if parts.size() < 2:
		return folder
	var words := parts[1].replace("_", " ")
	return "%s · %s%s" % [parts[0], words.left(1).to_upper(), words.substr(1)]


static func _describe(folder: String, file: String) -> Dictionary:
	var path := ROOT.path_join(folder).path_join(file)
	var number := file.get_slice("_", 1).to_int()
	var title := title_of(path)
	return {
		"id": "EX-%d" % number,
		"number": number,
		"title": title if title else file.get_basename(),
		"family": folder,
		"path": path
	}


## The `title` of a scene's root node. It is read from the scene's text, so that listing the
## examples loads none of them and their resources.
static func title_of(path: String) -> String:
	var text := FileAccess.get_file_as_string(path)
	if not text.begins_with("[gd_scene"):
		return _title_of_packed(path)
	var in_root := false
	for line in text.split("\n"):
		if line.begins_with("[node "):
			if in_root:
				break
			in_root = true
		elif in_root and line.begins_with("title = "):
			return str(str_to_var(line.trim_prefix("title = ")))
	return ""


## The same for an exported scene, which has no text to read.
static func _title_of_packed(path: String) -> String:
	var scene: PackedScene = load(path)
	if scene != null:
		var state := scene.get_state()
		for index in state.get_node_property_count(0):
			if state.get_node_property_name(0, index) == &"title":
				return state.get_node_property_value(0, index)
	return ""

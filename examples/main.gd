extends Control
## The examples start scene: lists every example by family and id (WT-092).

const EXAMPLES_DIR := "res://examples"


func _ready() -> void:
	var list := ItemList.new()
	list.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(list)
	for family in DirAccess.get_directories_at(EXAMPLES_DIR):
		if family.begins_with("_") or family == "shared":
			continue
		for file in DirAccess.get_files_at(EXAMPLES_DIR.path_join(family)):
			if file.begins_with("ex_") and file.ends_with(".tscn"):
				var path := EXAMPLES_DIR.path_join(family).path_join(file)
				var index := list.add_item("%s / %s" % [family, file.get_basename()])
				list.set_item_metadata(index, path)
	list.item_activated.connect(
		func(index: int) -> void: get_tree().change_scene_to_file(list.get_item_metadata(index))
	)

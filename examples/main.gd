extends Control
## The examples menu (WT-092, RQ-63): every example scene that exists, in collapsible
## families, with search and the physics engine. Double-click or Enter opens an example.

const Index := preload("res://examples/shared/example_index.gd")
## Remembered across scene changes, as `Engine` metadata.
const COLLAPSED := &"rheo_menu_collapsed"
const STARTED := &"rheo_menu_started"

var _examples: Array[Dictionary] = []

@onready var _search: LineEdit = %Search
@onready var _tree: Tree = %List
@onready var _open_button: Button = %Open


func _ready() -> void:
	_examples = Index.scan()
	_search.text_changed.connect(_fill)
	_search.text_submitted.connect(func(_text: String) -> void: _open_selected())
	_tree.item_activated.connect(_open_selected)
	_tree.item_selected.connect(_update_open_button)
	_tree.item_collapsed.connect(_remember_collapsed)
	_open_button.pressed.connect(_open_selected)
	_fill("")
	_search.grab_focus()
	_open_requested()


## Fills the list with the examples whose id, title or family contains `filter`.
func _fill(filter: String) -> void:
	_tree.clear()
	var root := _tree.create_item()
	var families := {}
	var collapsed: Array = Engine.get_meta(COLLAPSED, [])
	var needle := filter.strip_edges().to_lower()
	var first: TreeItem = null
	for example in _examples:
		var family: String = example["family"]
		var text := "%s   %s" % [example["id"], example["title"]]
		if needle and not (text + " " + family).to_lower().contains(needle):
			continue
		if not families.has(family):
			var group := _tree.create_item(root)
			group.set_text(0, Index.family_title(family))
			group.set_metadata(0, {"family": family})
			group.collapsed = needle.is_empty() and collapsed.has(family)
			families[family] = group
		var item := _tree.create_item(families[family])
		item.set_text(0, text)
		item.set_metadata(0, {"path": example["path"]})
		if first == null:
			first = item
	if first != null and needle:
		first.select(0)
	_update_open_button()


func _selected_path() -> String:
	var item := _tree.get_selected()
	return "" if item == null else item.get_metadata(0).get("path", "")


func _update_open_button() -> void:
	_open_button.disabled = _selected_path().is_empty()


func _remember_collapsed(item: TreeItem) -> void:
	var data: Variant = item.get_metadata(0)
	if not _search.text.is_empty() or not data is Dictionary or not data.has("family"):
		return
	var collapsed: Array = Engine.get_meta(COLLAPSED, []).duplicate()
	collapsed.erase(data["family"])
	if item.collapsed:
		collapsed.append(data["family"])
	Engine.set_meta(COLLAPSED, collapsed)


func _open_selected() -> void:
	var path := _selected_path()
	if not path.is_empty():
		get_tree().change_scene_to_file(path)


## Opens the example named by `--example=<path>` once, after a physics engine restart.
func _open_requested() -> void:
	if Engine.has_meta(STARTED) or get_tree().current_scene != self:
		return
	Engine.set_meta(STARTED, true)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--example="):
			var path := argument.trim_prefix("--example=")
			get_tree().change_scene_to_file.call_deferred(path)

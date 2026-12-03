extends CanvasLayer
## The navigation of a running example (RQ-63): back to the menu (Esc), the previous and next
## example ([ and ]), a quick-jump list and the physics engine. The template adds it only when
## the example is the running scene and the examples menu exists, so image tests and copied
## examples show none.

const Index := preload("res://examples/shared/example_index.gd")
const EnginePicker := preload("res://examples/shared/engine_picker.gd")
const MENU := "res://examples/main.tscn"

var _examples: Array[Dictionary] = []
var _current := 0


func _ready() -> void:
	var path := get_tree().current_scene.scene_file_path
	_examples = Index.scan()
	for index in _examples.size():
		if _examples[index]["path"] == path:
			_current = index
	var panel := PanelContainer.new()
	panel.position = Vector2(12, 12)
	add_child(panel)
	var row := HBoxContainer.new()
	panel.add_child(row)
	row.add_child(_button("← Menu", "Esc", _open_menu))
	row.add_child(_button("‹ Prev", "[ or Page Up", _step.bind(-1)))
	row.add_child(_jump_list())
	row.add_child(_button("Next ›", "] or Page Down", _step.bind(1)))
	var picker := EnginePicker.new()
	picker.reopen = path
	row.add_child(picker)


## `[` and `]` are matched by the character typed, so they work on any keyboard layout;
## Page Up and Page Down do the same.
func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo:
		return
	var typed := char(key.unicode) if key.unicode else ""
	var action := Callable()
	if key.keycode == KEY_ESCAPE:
		action = _open_menu
	elif typed == "[" or key.keycode == KEY_BRACKETLEFT or key.keycode == KEY_PAGEUP:
		action = _step.bind(-1)
	elif typed == "]" or key.keycode == KEY_BRACKETRIGHT or key.keycode == KEY_PAGEDOWN:
		action = _step.bind(1)
	else:
		return
	# Before the action: changing the scene takes this node out of the tree.
	get_viewport().set_input_as_handled()
	action.call()


func _button(text: String, tooltip: String, pressed: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.tooltip_text = tooltip
	button.focus_mode = Control.FOCUS_NONE
	button.pressed.connect(pressed)
	return button


func _jump_list() -> MenuButton:
	var button := MenuButton.new()
	button.flat = false
	button.focus_mode = Control.FOCUS_NONE
	var popup := button.get_popup()
	var family := ""
	for index in _examples.size():
		var example := _examples[index]
		if example["family"] != family:
			family = example["family"]
			popup.add_separator(Index.family_title(family))
		popup.add_item("%s  %s" % [example["id"], example["title"]], index)
	if _current < _examples.size():
		button.text = "%s ▾" % _examples[_current]["id"]
	popup.id_pressed.connect(_open)
	return button


func _step(by: int) -> void:
	if not _examples.is_empty():
		_open(posmod(_current + by, _examples.size()))


func _open(index: int) -> void:
	get_tree().change_scene_to_file(_examples[index]["path"])


func _open_menu() -> void:
	get_tree().change_scene_to_file(MENU)

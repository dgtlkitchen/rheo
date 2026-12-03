@tool
extends Control

signal mode_changed(visual: bool)

var _selection := Panel.new()
var _index := 0
var _tween: Tween

func _init(visual: Button, terminal: Button) -> void:
	var theme := EditorInterface.get_editor_theme()
	var color := theme.get_color("font_color", "Button")
	var icon_size := visual.icon.get_width()
	custom_minimum_size = Vector2((icon_size + 16) * 2 + 6, icon_size + 12)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var track := Panel.new()
	track.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var track_style := StyleBoxFlat.new()
	track_style.bg_color = Color(color, 0.05)
	track_style.border_color = Color(color, 0.12)
	track_style.set_border_width_all(1)
	track_style.set_corner_radius_all(8)
	track.add_theme_stylebox_override("panel", track_style)
	add_child(track)
	track.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_selection.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var selected_style := StyleBoxFlat.new()
	selected_style.bg_color = Color(color, 0.16)
	selected_style.set_corner_radius_all(6)
	_selection.add_theme_stylebox_override("panel", selected_style)
	add_child(_selection)
	var buttons := HBoxContainer.new()
	buttons.add_theme_constant_override("separation", 0)
	add_child(buttons)
	buttons.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	buttons.offset_left = 3
	buttons.offset_top = 3
	buttons.offset_right = -3
	buttons.offset_bottom = -3
	var group := ButtonGroup.new()
	for button in [visual, terminal]:
		button.toggle_mode = true
		button.button_group = group
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.custom_minimum_size = Vector2(icon_size + 16, icon_size + 6)
		button.expand_icon = false
		button.add_theme_constant_override("align_to_largest_stylebox", 0)
		button.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
		button.vertical_icon_alignment = VERTICAL_ALIGNMENT_CENTER
		button.add_theme_constant_override("icon_max_width", icon_size)
		for state in ["normal", "pressed", "hover_pressed"]:
			button.add_theme_stylebox_override(state, StyleBoxEmpty.new())
		var hover := StyleBoxFlat.new()
		hover.bg_color = Color(color, 0.05)
		hover.set_corner_radius_all(6)
		button.add_theme_stylebox_override("hover", hover)
		buttons.add_child(button)
	visual.button_pressed = true
	visual.pressed.connect(_choose.bind(0))
	terminal.pressed.connect(_choose.bind(1))
	resized.connect(_move_selection.bind(false))

func _ready() -> void:
	_move_selection(false)

func _choose(index: int) -> void:
	if _index == index:
		return
	_index = index
	_move_selection(true)
	mode_changed.emit(_index == 0)

func _move_selection(animate: bool) -> void:
	if _tween != null:
		_tween.kill()
	_selection.size = Vector2((size.x - 6) / 2, size.y - 6)
	var destination := Vector2(3 + _index * _selection.size.x, 3)
	if not animate or DisplayServer.accessibility_should_reduce_animation() == 1:
		_selection.position = destination
		return
	_tween = create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_tween.tween_property(_selection, "position", destination, 0.16)

@tool
extends VBoxContainer

signal restart_requested()

const MAX_ENTRIES := 500
const MAX_CHARACTERS := 1024 * 1024

var _status := Label.new()
var _indicator := PanelContainer.new()
var _indicator_style := StyleBoxFlat.new()
var _endpoint := Label.new()
var _log := RichTextLabel.new()
var _visual := Tree.new()
var _empty := Label.new()
var _entries: Array[Dictionary] = []
var _characters := 0
var _drag_column := -1

func _init() -> void:
	custom_minimum_size.y = 220
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 2)
	var toolbar := HBoxContainer.new()
	toolbar.add_theme_constant_override("separation", 12)
	add_child(toolbar)
	var inset := MarginContainer.new()
	inset.add_theme_constant_override("margin_left", 12)
	toolbar.add_child(inset)
	_indicator.custom_minimum_size = Vector2(10, 10)
	_indicator.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_indicator_style.set_corner_radius_all(5)
	_indicator.add_theme_stylebox_override("panel", _indicator_style)
	inset.add_child(_indicator)
	toolbar.add_child(_status)
	toolbar.add_child(VSeparator.new())
	_endpoint.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_endpoint.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	toolbar.add_child(_endpoint)
	var settings := _icon_button("Settings", "MCP settings")
	settings.pressed.connect(_open_settings)
	toolbar.add_child(settings)
	var restart := _icon_button("Reload", "Restart MCP server")
	restart.pressed.connect(func() -> void: restart_requested.emit())
	toolbar.add_child(restart)
	var log_area := Control.new()
	log_area.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(log_area)
	var surface := Panel.new()
	surface.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var surface_style := StyleBoxFlat.new()
	surface_style.bg_color = EditorInterface.get_editor_theme().get_color("dark_color_2", "Editor")
	surface.add_theme_stylebox_override("panel", surface_style)
	log_area.add_child(surface)
	surface.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var content := MarginContainer.new()
	log_area.add_child(content)
	content.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var views := Control.new()
	content.add_child(views)
	_log.selection_enabled = true
	_log.context_menu_enabled = true
	_log.scroll_following = true
	_log.add_theme_stylebox_override("normal", StyleBoxEmpty.new())
	_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	views.add_child(_log)
	_log.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_log.hide()
	views.add_child(_visual)
	_visual.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_visual.hide_root = true
	_visual.columns = 4
	_visual.column_titles_visible = true
	_visual.set_column_title(0, "Tool / field")
	_visual.set_column_title(1, "Result")
	_visual.set_column_title(2, "Duration")
	_visual.set_column_title(3, "Time")
	for column in _visual.columns:
		_visual.set_column_clip_content(column, true)
		_visual.set_column_expand_ratio(column, [57, 13, 13, 17][column])
		_visual.set_column_custom_minimum_width(column, 64)
	_visual.add_theme_constant_override("v_separation", 8)
	_visual.add_theme_stylebox_override("panel", StyleBoxEmpty.new())
	var theme := EditorInterface.get_editor_theme()
	for state in ["normal", "hover", "pressed"]:
		var header := StyleBoxFlat.new()
		header.bg_color = surface_style.bg_color.lerp(theme.get_color("font_color", "Tree"), 0.05 if state == "normal" else 0.08)
		header.content_margin_top = 6
		header.content_margin_bottom = 6
		header.content_margin_left = 8
		header.content_margin_right = 8
		_visual.add_theme_stylebox_override("title_button_%s" % state, header)
	_visual.item_collapsed.connect(_queue_expand_result)
	_visual.gui_input.connect(_resize_columns)
	_visual.draw.connect(_draw_column_guides)
	_empty.text = "No tool calls yet"
	_empty.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_empty.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_empty.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_empty.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_empty.add_theme_color_override("font_color", Color(theme.get_color("font_color", "Label"), 0.45))
	views.add_child(_empty)
	_empty.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var modes := preload("res://addons/godot_mcp/core/mode_switch.gd").new(_icon_button("Object", "Visual log"), _icon_button("Terminal", "Terminal log"))
	modes.mode_changed.connect(_set_mode)
	var clear := _icon_button("Clear", "Clear log")
	clear.pressed.connect(_clear)
	toolbar.add_child(clear)
	toolbar.add_child(modes)
	_clear()

func _icon_button(icon_name: String, label: String) -> Button:
	var button := Button.new()
	var theme := EditorInterface.get_editor_theme()
	var texture: Texture2D = preload("res://addons/godot_mcp/core/icons/settings.svg") if icon_name == "Settings" else theme.get_icon(icon_name, "EditorIcons")
	var pixels := texture.get_image()
	pixels.convert(Image.FORMAT_RGBA8)
	var icon_size := theme.get_icon("Reload", "EditorIcons").get_width()
	pixels.resize(icon_size, icon_size, Image.INTERPOLATE_LANCZOS)
	for y in pixels.get_height():
		for x in pixels.get_width():
			pixels.set_pixel(x, y, Color(1, 1, 1, pixels.get_pixel(x, y).a))
	button.icon = ImageTexture.create_from_image(pixels)
	for state in ["normal", "hover", "pressed", "hover_pressed", "focus"]:
		button.add_theme_color_override("icon_%s_color" % state, theme.get_color("font_color", "Button"))
	button.flat = true
	button.custom_minimum_size = Vector2(icon_size + 12, icon_size + 12)
	button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	button.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	button.vertical_icon_alignment = VERTICAL_ALIGNMENT_CENTER
	button.add_theme_constant_override("align_to_largest_stylebox", 0)
	button.add_theme_stylebox_override("normal", StyleBoxEmpty.new())
	button.tooltip_text = label
	button.accessibility_name = label
	for state in ["hover", "pressed", "hover_pressed"]:
		var feedback := StyleBoxFlat.new()
		feedback.bg_color = Color(theme.get_color("font_color", "Button"), 0.08 if state == "hover" else 0.14)
		feedback.set_corner_radius_all(6)
		button.add_theme_stylebox_override(state, feedback)
	button.self_modulate.a = 0.8
	button.mouse_entered.connect(_animate_icon.bind(button, 1.0))
	button.mouse_exited.connect(_animate_icon.bind(button, 0.8))
	return button

func _animate_icon(button: Button, opacity: float) -> void:
	var previous: Tween = button.get_meta("hover_tween") if button.has_meta("hover_tween") else null
	if previous != null:
		previous.kill()
	if DisplayServer.accessibility_should_reduce_animation() == 1:
		button.self_modulate.a = opacity
		return
	var tween := button.create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	button.set_meta("hover_tween", tween)
	tween.tween_property(button, "self_modulate:a", opacity, 0.12)

func _resize_columns(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		if not event.pressed:
			_drag_column = -1
		elif _column_boundary(event.position) != -1:
			_drag_column = _column_boundary(event.position)
			var widths: Array[int] = []
			for column in _visual.columns:
				widths.append(_visual.get_column_width(column))
			for column in _visual.columns:
				_visual.set_column_expand(column, column == _visual.columns - 1)
				_visual.set_column_custom_minimum_width(column, widths[column])
			_visual.accept_event()
	elif event is InputEventMouseMotion:
		if (event.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
			_drag_column = -1
		if _drag_column != -1:
			var left := _visual.get_column_width(_drag_column)
			var right := _visual.get_column_width(_drag_column + 1)
			var change := clampi(int(event.relative.x), 64 - left, right - 64)
			_visual.set_column_custom_minimum_width(_drag_column, left + change)
			_visual.set_column_custom_minimum_width(_drag_column + 1, right - change)
			_visual.accept_event()
		_visual.mouse_default_cursor_shape = Control.CURSOR_HSIZE if _drag_column != -1 or _column_boundary(event.position) != -1 else Control.CURSOR_ARROW

func _column_boundary(point: Vector2) -> int:
	if not _visual.column_titles_visible or point.y > _column_header_height():
		return -1
	var edge := -_visual.get_scroll().x
	for column in _visual.columns - 1:
		edge += _visual.get_column_width(column)
		if absf(point.x - edge) <= 5:
			return column
	return -1

func _column_header_height() -> float:
	return _visual.get_theme_font("title_button_font").get_height(_visual.get_theme_font_size("title_button_font_size")) + _visual.get_theme_stylebox("title_button_normal").get_minimum_size().y

func _draw_column_guides() -> void:
	if not _visual.column_titles_visible:
		return
	var color := _visual.get_theme_color("font_color")
	var height := _column_header_height()
	_visual.draw_line(Vector2(0, height), Vector2(_visual.size.x, height), Color(color, 0.15))
	var edge := -_visual.get_scroll().x
	for column in _visual.columns - 1:
		edge += _visual.get_column_width(column)
		if edge < 0 or edge > _visual.size.x:
			continue
		_visual.draw_line(Vector2(edge, height), Vector2(edge, _visual.size.y), Color(color, 0.12))
		_visual.draw_line(Vector2(edge, 5), Vector2(edge, height - 5), Color(color, 0.5), 2)

func _set_mode(visual: bool) -> void:
	_visual.visible = visual
	_log.visible = not visual
	if visual:
		_render_visual()
	else:
		_render_terminal()

func update_status(value: Dictionary) -> void:
	_status.text = value["label"]
	_status.tooltip_text = value["details"]
	_indicator.tooltip_text = value["label"]
	_indicator_style.bg_color = get_theme_color(value["color"], "Editor")
	_endpoint.text = value["endpoint"]
	_endpoint.tooltip_text = value["endpoint"]

func _open_settings() -> void:
	# EditorInterface has no public method to open Project Settings.
	for node in EditorInterface.get_base_control().find_children("*", "PopupMenu", true, false):
		var menu := node as PopupMenu
		for index in menu.item_count:
			if menu.get_item_text(index) in ["Project Settings...", tr("Project Settings...")]:
				menu.id_pressed.emit(menu.get_item_id(index))
				_filter_settings()
				return
	push_error("Cannot open Project Settings: the editor menu action was not found. Use the Project menu.")

func _filter_settings() -> void:
	for dialog in EditorInterface.get_base_control().find_children("*", "ProjectSettingsEditor", true, false):
		for node in dialog.find_children("*", "LineEdit", true, false):
			var filter := node as LineEdit
			if filter.placeholder_text not in ["Filter Settings", tr("Filter Settings")]:
				continue
			var section := filter.get_parent()
			while section != dialog and not section.get_parent() is TabContainer:
				section = section.get_parent()
			if section.get_parent() is TabContainer:
				var tabs := section.get_parent() as TabContainer
				tabs.current_tab = tabs.get_tab_idx_from_control(section)
			filter.text = "godot_mcp"
			filter.text_changed.emit(filter.text)
			_select_server(dialog)
			filter.grab_focus()
			filter.select_all()
			return
	push_error("Cannot filter Project Settings: the settings search field was not found. Enter godot_mcp in Filter Settings.")

func _select_server(dialog: Node) -> void:
	for node in dialog.find_children("*", "Tree", true, false):
		var tree := node as Tree
		var item := tree.get_root()
		while item != null:
			if item.get_metadata(0) == "godot_mcp/server":
				item.select(0)
				tree.scroll_to_item(item)
				return
			item = item.get_next_in_tree()
	push_error("Cannot select MCP Server settings: the category was not found. Select Server under Godot MCP.")

func record(message: Dictionary) -> void:
	var timestamp := Time.get_time_string_from_system()
	var tool := String(message.get("tool", "unknown"))
	var phase := String(message.get("phase", ""))
	var header := "[%s] %s | %s" % [timestamp, tool, phase]
	var body := ""
	var color := "accent_color"
	if phase == "finished":
		header += " | %s ms" % message.get("duration_ms", 0)
		body = String(message.get("result", ""))
		color = "error_color" if bool(message.get("is_error", false)) else "success_color"
		if bool(message.get("truncated", false)):
			body += "\n[Result truncated at 32,768 characters]"
	var entry := {"id": String(message.get("id", "")), "tool": tool, "phase": phase, "time": timestamp, "duration": message.get("duration_ms", 0), "header": header, "body": body, "color": color, "length": header.length() + body.length()}
	_entries.append(entry)
	_characters += int(entry["length"])
	while _entries.size() > MAX_ENTRIES or _characters > MAX_CHARACTERS:
		_characters -= int(_entries.pop_front()["length"])
	if _visual.visible:
		_render_visual()
	else:
		_render_terminal()

func _render_terminal() -> void:
	_log.clear()
	_empty.visible = _entries.is_empty()
	if _entries.is_empty():
		return
	_log.push_mono()
	for item in _entries:
		_log.push_color(get_theme_color(item["color"], "Editor"))
		_log.add_text(item["header"] + "\n")
		_log.pop()
		if not String(item["body"]).is_empty():
			_log.add_text(item["body"] + "\n")
		_log.newline()
	_log.pop()

func _render_visual() -> void:
	_visual.column_titles_visible = not _entries.is_empty()
	var expanded: Array[String] = []
	if _visual.get_root() != null:
		for row in _visual.get_root().get_children():
			if not row.collapsed and row.get_metadata(0) is Dictionary:
				expanded.append(row.get_metadata(0)["id"])
	_visual.clear()
	var root := _visual.create_item()
	_empty.visible = _entries.is_empty()
	if _entries.is_empty():
		return
	var calls := {}
	for entry in _entries:
		var id: String = entry["id"]
		if not calls.has(id):
			calls[id] = _visual.create_item(root)
		var row: TreeItem = calls[id]
		row.set_metadata(0, entry)
		row.set_text(0, entry["tool"])
		row.set_text(1, "Running" if entry["phase"] == "started" else ("Failed" if entry["color"] == "error_color" else "Complete"))
		row.set_custom_color(1, get_theme_color(entry["color"], "Editor"))
		row.set_text(2, "" if entry["phase"] == "started" else "%s ms" % entry["duration"])
		row.set_text(3, entry["time"])
		row.set_custom_font(0, get_theme_font("bold", "EditorFonts"))
	for row in root.get_children():
		if not String(row.get_metadata(0)["body"]).is_empty():
			row.set_collapsed_recursive(true)
			_visual.create_item(row)
			if row.get_metadata(0)["id"] in expanded:
				row.collapsed = false
	if expanded.is_empty():
		_visual.scroll_to_item(root.get_children()[-1])

func _queue_expand_result(row: TreeItem) -> void:
	_expand_result.call_deferred(row.get_instance_id())

func _expand_result(instance_id: int) -> void:
	var item := instance_from_id(instance_id)
	if not item is TreeItem:
		return
	var row: TreeItem = item
	if row.collapsed or not row.get_metadata(0) is Dictionary:
		return
	var child := row.get_first_child()
	if child == null or not child.get_text(0).is_empty():
		return
	child.free()
	var body: String = row.get_metadata(0)["body"]
	var json := JSON.new()
	if json.parse(body) != OK:
		var text := _visual.create_item(row)
		text.set_text(0, "Text result")
		text.set_text(1, body)
		text.set_tooltip_text(1, body)
		return
	var value: Variant = json.data
	if value is Dictionary and value.get("result") is Dictionary:
		value = value["result"].get("structuredContent", value["result"])
	_add_fields(row, value, [128], 0)

func _add_fields(parent: TreeItem, value: Variant, budget: Array, depth: int) -> void:
	# Limit expanded JSON to 128 fields and eight levels; terminal mode retains the full logged text.
	var keys: Array = value.keys() if value is Dictionary else (range(value.size()) if value is Array else ["value"])
	for key in keys:
		if budget[0] == 0:
			var remainder := _visual.create_item(parent)
			remainder.set_text(0, "More fields in terminal mode")
			return
		budget[0] -= 1
		var field: Variant = value[key] if value is Dictionary or value is Array else value
		var item := _visual.create_item(parent)
		item.set_text(0, str(key))
		if (field is Dictionary or field is Array) and depth < 8:
			item.set_text(1, "%s %s" % [field.size(), "fields" if field is Dictionary else "items"])
			_add_fields(item, field, budget, depth + 1)
			item.collapsed = true
		else:
			var text := JSON.stringify(field)
			item.set_text(1, text)
			item.set_tooltip_text(1, text)

func _clear() -> void:
	_entries.clear()
	_characters = 0
	_render_terminal()
	_visual.clear()
	_render_visual()

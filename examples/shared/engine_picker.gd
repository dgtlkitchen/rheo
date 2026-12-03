extends HBoxContainer
## A dropdown of Godot's physics engines (RQ-63). Choosing one restarts the project, because
## the engine is picked at startup, and reopens the example named by `reopen`.
## It hides itself in a project that has no settings override file to write.

const PhysicsEngine := preload("res://examples/shared/physics_engine.gd")

## The scene to open after the restart; empty for the menu.
var reopen := ""

var _options := OptionButton.new()
var _current := 0


func _ready() -> void:
	visible = PhysicsEngine.can_select()
	var label := Label.new()
	label.text = "Physics"
	add_child(label)
	for engine in PhysicsEngine.available():
		# "GodotPhysics3D" is the default under its own name; "Dummy" simulates nothing.
		if engine == PhysicsEngine.GODOT_PHYSICS or engine == "Dummy":
			continue
		_options.add_item("Default" if engine == PhysicsEngine.DEFAULT else engine)
		_options.set_item_metadata(_options.item_count - 1, engine)
		if engine == PhysicsEngine.normalised(PhysicsEngine.current()):
			_current = _options.item_count - 1
			_options.select(_current)
	_options.focus_mode = Control.FOCUS_NONE
	_options.item_selected.connect(_on_item_selected)
	add_child(_options)


## The command line of the restarted project. Godot does not report `--path` or `--headless`
## among its arguments, so both are added; a scene given on the command line is dropped, so
## that the restart goes through the menu, which opens `scene`.
static func restart_arguments(
	project_dir: String, headless: bool, engine_arguments: PackedStringArray, scene: String
) -> PackedStringArray:
	var arguments := PackedStringArray()
	if headless:
		arguments.append("--headless")
	if not project_dir.is_empty():
		arguments.append_array(PackedStringArray(["--path", project_dir]))
	var skip := false
	for argument in engine_arguments:
		var scene_file := argument.ends_with(".tscn") or argument.ends_with(".scn")
		if not (skip or scene_file or argument == "--scene"):
			arguments.append(argument)
		skip = argument == "--scene"
	if not scene.is_empty():
		arguments.append_array(PackedStringArray(["--", "--example=" + scene]))
	return arguments


func _on_item_selected(index: int) -> void:
	var engine: String = _options.get_item_metadata(index)
	if engine == PhysicsEngine.normalised(PhysicsEngine.current()):
		return
	var error := PhysicsEngine.select(engine)
	if error != OK:
		push_error("cannot select %s: %s" % [engine, error_string(error)])
		_options.select(_current)
		return
	var arguments := restart_arguments(
		ProjectSettings.globalize_path("res://"),
		DisplayServer.get_name() == "headless",
		OS.get_cmdline_args(),
		reopen
	)
	OS.set_restart_on_exit(true, arguments)
	get_tree().quit()

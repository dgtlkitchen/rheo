extends "res://tests/itest/rheo_test.gd"
## WT-092: the examples menu lists every example scene, and each one runs with no errors.

const Index := preload("res://examples/shared/example_index.gd")
const EnginePicker := preload("res://examples/shared/engine_picker.gd")
const PhysicsEngine := preload("res://examples/shared/physics_engine.gd")
const MENU := "res://examples/main.tscn"
const FRAMES := 30


func test_menu_lists_every_example() -> void:
	var menu := _open(MENU)
	var listed := _listed(menu)
	var found := Index.scan().map(func(e: Dictionary) -> String: return e["path"])
	check(not found.is_empty(), "no examples found")
	check_equal(listed, found, "listed examples")


func test_menu_search_filters() -> void:
	var menu := _open(MENU)
	var search: LineEdit = menu.get_node("%Search")
	search.text_changed.emit("ex-101")
	check_equal(_listed(menu).size(), 1, "matches for ex-101")
	search.text_changed.emit("no such example")
	check_equal(_listed(menu).size(), 0, "matches for nonsense")


func test_every_example_runs() -> void:
	for example in Index.scan():
		var scene := _open(example["path"])
		for frame in FRAMES:
			await root.get_tree().process_frame
		check_equal(scene.get("example_id"), example["id"], "id of %s" % example["path"])
		var camera: Camera3D = scene.get_viewport().get_camera_3d()
		check(camera != null, "%s has no camera" % example["id"])
		scene.free()


func test_physics_engine_can_be_selected() -> void:
	# Its own file: other runs read the project's real override.
	var path := "user://rheo_itest_override.cfg"
	check(PhysicsEngine.available().has("Jolt Physics"), "Jolt Physics is not offered")
	check_equal(PhysicsEngine.select("Jolt Physics", path), OK, "select Jolt")
	check(FileAccess.get_file_as_string(path).contains("Jolt Physics"), "not written")
	check_equal(PhysicsEngine.select(PhysicsEngine.GODOT_PHYSICS, path), OK, "Godot's own")
	check(not FileAccess.file_exists(path), "the override file remains")


func test_titles_are_read_from_the_scene_text() -> void:
	var path := "res://examples/100_sky/ex_101_day_in_one_minute.tscn"
	check_equal(Index.title_of(path), "A day in one minute", "title")


func test_navigation_in_a_running_example() -> void:
	var tree := root.get_tree()
	var runner := tree.current_scene
	var path: String = Index.scan()[0]["path"]
	var scene: Node = (load(path) as PackedScene).instantiate()
	# The template adds the navigation only to the running scene, so make it one before ready.
	var make_current := func(node: Node) -> void:
		if node == scene:
			tree.current_scene = scene
	tree.root.child_entered_tree.connect(make_current)
	tree.root.add_child(scene)
	tree.root.child_entered_tree.disconnect(make_current)
	_check_navigation(scene)

	await _press(KEY_NONE, "]")
	var next := tree.current_scene
	check(next != null and next != runner, "] opened nothing")
	_check_navigation(next)
	await _press(KEY_PAGEUP, "")
	_check_navigation(tree.current_scene)
	await _press(KEY_ESCAPE, "")
	var menu := tree.current_scene
	check(menu != null and menu.scene_file_path == MENU, "Esc did not open the menu")

	if menu != null and menu != runner:
		menu.free()
	tree.current_scene = runner


func _check_navigation(scene: Node) -> void:
	if scene == null:
		check(false, "no running example")
		return
	var texts := scene.find_children("*", "Button", true, false).map(
		func(button: Button) -> String: return button.text
	)
	var engine := PhysicsEngine.normalised(PhysicsEngine.current())
	var shown := "Default" if engine == PhysicsEngine.DEFAULT else engine
	for text: String in ["← Menu", "‹ Prev", "Next ›", shown]:
		check(texts.has(text), "%s lacks the %s control" % [scene.name, text])


func _press(keycode: Key, typed: String) -> void:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.unicode = typed.unicode_at(0) if typed else 0
	event.pressed = true
	root.get_viewport().push_input(event)
	for frame in 3:
		await root.get_tree().process_frame


func test_restart_reopens_the_example() -> void:
	var arguments := EnginePicker.restart_arguments(
		"/p", true, PackedStringArray(["--scene", "res://other.tscn", "--verbose"]), "res://a.tscn"
	)
	check_equal(
		Array(arguments),
		["--headless", "--path", "/p", "--verbose", "--", "--example=res://a.tscn"],
		"arguments"
	)


func _open(path: String) -> Node:
	var scene: PackedScene = load(path)
	var node := scene.instantiate()
	root.add_child(node)
	return keep(node)


func _listed(menu: Node) -> Array:
	var tree: Tree = menu.get_node("%List")
	var paths := []
	for family in tree.get_root().get_children():
		for item in family.get_children():
			paths.append(item.get_metadata(0)["path"])
	return paths

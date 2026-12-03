extends "res://tests/itest/rheo_test.gd"
## WT-001: the extension loads, and enabling and disabling the plugin registers Rheo's global
## shader values and project settings, removes nothing a project uses and leaves the project clean.

const GLOBALS: Array[StringName] = [&"rheo_view_state"]
const SETTINGS: Array[String] = ["rheo/quality/default_tier", "rheo/data/folder"]


func test_classes_registered() -> void:
	for name: StringName in [&"RheoRig", &"RheoPhysics", &"RheoCore", &"RheoEditorPlugin", &"Rheo"]:
		check(ClassDB.class_exists(name), "class %s is missing" % name)


func test_enable_and_disable() -> void:
	var project_file := FileAccess.get_file_as_bytes("res://project.godot")
	check(project_file.size() > 0, "project.godot is empty")

	# Start from a project without Rheo's globals, as before the plugin was first enabled.
	for global in GLOBALS:
		ProjectSettings.clear("shader_globals/" + global)
		RenderingServer.global_shader_parameter_remove(global)
		check(not ProjectSettings.has_setting("shader_globals/" + global), "not cleared")

	var plugin: RefCounted = ClassDB.instantiate(&"RheoEditorPlugin")
	check(plugin.call(&"enable", null), "the first enable adds the globals")
	_check_registered("after enable")

	check(not plugin.call(&"enable", null), "enabling again adds nothing")

	# Disabling removes nothing a project may still use.
	plugin.call(&"disable", null)
	_check_registered("after disable")

	# Only the known rheo_ globals exist, and nothing was written to project.godot.
	for property in ProjectSettings.get_property_list():
		var name: String = property["name"]
		if name.begins_with("shader_globals/rheo_"):
			var global := StringName(name.trim_prefix("shader_globals/"))
			check(GLOBALS.has(global), "unknown global %s" % name)
	check(
		FileAccess.get_file_as_bytes("res://project.godot") == project_file, "project.godot changed"
	)


func test_settings_start_at_defaults() -> void:
	check_equal(ProjectSettings.get_setting("rheo/quality/default_tier"), "medium", "default tier")
	check_equal(ProjectSettings.get_setting("rheo/data/folder"), "res://rheo_data/", "data folder")


func test_singleton_is_always_on() -> void:
	# Named bare: this script fails to compile if the singleton is not registered at load.
	check(not Rheo.version().is_empty(), "Rheo.version() is empty")
	check(Engine.has_singleton(&"Rheo"), "the Rheo singleton is missing")


func _check_registered(when: String) -> void:
	var server_globals := RenderingServer.global_shader_parameter_get_list()
	for global in GLOBALS:
		var setting := "shader_globals/" + global
		if not ProjectSettings.has_setting(setting):
			check(false, "%s: %s is missing" % [when, setting])
			continue
		var value: Dictionary = ProjectSettings.get_setting(setting)
		check_equal(value["type"], "sampler2D", "%s: type of %s" % [when, setting])
		check(server_globals.has(global), "%s: the server lacks %s" % [when, global])
	for setting in SETTINGS:
		check(ProjectSettings.has_setting(setting), "%s: %s is missing" % [when, setting])

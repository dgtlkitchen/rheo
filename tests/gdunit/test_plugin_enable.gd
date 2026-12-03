extends GdUnitTestSuite
## WT-001: the extension loads, and enabling and disabling the plugin registers Rheo's global
## shader values and project settings, removes nothing a project uses and leaves the project clean.

const GLOBALS: Array[StringName] = [&"rheo_view_state"]
const SETTINGS: Array[String] = ["rheo/quality/default_tier", "rheo/data/folder"]


func test_classes_registered() -> void:
	for name in [&"RheoRig", &"RheoPhysics", &"RheoCore", &"RheoEditorPlugin", &"Rheo"]:
		assert_bool(ClassDB.class_exists(name)).override_failure_message(str(name)).is_true()


func test_enable_and_disable() -> void:
	var project_file := FileAccess.get_file_as_bytes("res://project.godot")
	assert_int(project_file.size()).is_greater(0)

	# Start from a project without Rheo's globals, as before the plugin was first enabled.
	for global in GLOBALS:
		ProjectSettings.clear("shader_globals/" + global)
		RenderingServer.global_shader_parameter_remove(global)
		assert_bool(ProjectSettings.has_setting("shader_globals/" + global)).is_false()

	var plugin: RefCounted = ClassDB.instantiate(&"RheoEditorPlugin")
	assert_bool(plugin.call(&"enable", null)).override_failure_message("first enable").is_true()
	_assert_registered("after enable")

	# Enabling again adds nothing.
	assert_bool(plugin.call(&"enable", null)).override_failure_message("second enable").is_false()

	# Disabling removes nothing a project may still use.
	plugin.call(&"disable", null)
	_assert_registered("after disable")

	# Only the known rheo_ globals exist, and nothing was written to project.godot.
	for property in ProjectSettings.get_property_list():
		var name: String = property["name"]
		if name.begins_with("shader_globals/rheo_"):
			var global := StringName(name.trim_prefix("shader_globals/"))
			assert_bool(GLOBALS.has(global)).override_failure_message(name).is_true()
	assert_array(FileAccess.get_file_as_bytes("res://project.godot")).is_equal(project_file)


func test_settings_start_at_defaults() -> void:
	assert_str(ProjectSettings.get_setting("rheo/quality/default_tier")).is_equal("medium")
	assert_str(ProjectSettings.get_setting("rheo/data/folder")).is_equal("res://rheo_data/")


func test_singleton_is_always_on() -> void:
	# Named bare: this script fails to parse if the singleton is not registered at load.
	assert_str(Rheo.version()).is_not_empty()
	assert_bool(Engine.has_singleton(&"Rheo")).is_true()


func _assert_registered(when: String) -> void:
	var server_globals := RenderingServer.global_shader_parameter_get_list()
	for global in GLOBALS:
		var setting := "shader_globals/" + global
		(
			assert_bool(ProjectSettings.has_setting(setting))
			. override_failure_message(when + ": " + setting)
			. is_true()
		)
		var value: Dictionary = ProjectSettings.get_setting(setting)
		assert_str(value["type"]).is_equal("sampler2D")
		(
			assert_bool(server_globals.has(global))
			. override_failure_message(when + ": server " + global)
			. is_true()
		)
	for setting in SETTINGS:
		(
			assert_bool(ProjectSettings.has_setting(setting))
			. override_failure_message(when + ": " + setting)
			. is_true()
		)

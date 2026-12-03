extends RefCounted
## Selects the 3D physics engine of the next start (RQ-63).
##
## Godot picks the engine before any script runs, so a choice is written to the settings
## override file that `project.godot` names in `application/config/project_settings_override`,
## and takes effect after a restart.

const SETTING := "physics/3d/physics_engine"
const OVERRIDE_SETTING := "application/config/project_settings_override"
const DEFAULT := "DEFAULT"
## The name Godot also gives its default engine.
const GODOT_PHYSICS := "GodotPhysics3D"


## The engine this run uses.
static func current() -> String:
	return ProjectSettings.get_setting(SETTING)


## Every engine registered with Godot, including those of other extensions.
static func available() -> PackedStringArray:
	for property in ProjectSettings.get_property_list():
		if property["name"] == SETTING:
			return String(property["hint_string"]).split(",", false)
	return PackedStringArray([DEFAULT])


## Whether the project lets a choice be written.
static func can_select() -> bool:
	return not String(ProjectSettings.get_setting(OVERRIDE_SETTING, "")).is_empty()


## The same engine under one name: Godot's own is `DEFAULT`, whether named or not.
static func normalised(engine: String) -> String:
	return DEFAULT if engine == GODOT_PHYSICS else engine


## Writes `engine` for the next start; Godot's own engine removes the override file.
## `path` is the file written, by default the one the project names; tests pass their own.
static func select(engine: String, path := "") -> Error:
	if path.is_empty():
		if not can_select():
			return ERR_UNCONFIGURED
		path = ProjectSettings.get_setting(OVERRIDE_SETTING)
	if normalised(engine) == DEFAULT:
		return DirAccess.remove_absolute(path) if FileAccess.file_exists(path) else OK
	var file := ConfigFile.new()
	file.set_value("physics", "3d/physics_engine", engine)
	return file.save(path)

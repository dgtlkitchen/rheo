extends SceneTree
## Selects the physics engine of the next run, for tests and CI (RQ-60):
##   godot --headless --path . -s res://tests/itest/physics_engine.gd -- "Jolt Physics"
## Without an argument, or with DEFAULT, the choice is removed.

const PhysicsEngine := preload("res://examples/shared/physics_engine.gd")


func _initialize() -> void:
	var arguments := OS.get_cmdline_user_args()
	var engine := arguments[0] if arguments else PhysicsEngine.DEFAULT
	if not PhysicsEngine.available().has(engine):
		printerr("unknown physics engine %s; known: %s" % [engine, PhysicsEngine.available()])
		quit(1)
		return
	var error := PhysicsEngine.select(engine)
	if error != OK:
		printerr("cannot select %s: %s" % [engine, error_string(error)])
		quit(1)
		return
	print("physics engine of the next run: %s" % engine)
	quit(0)

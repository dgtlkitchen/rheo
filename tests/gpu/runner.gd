extends Node
## Runs the windowed GPU tests of rheo_itest (WT-079) and quits with the failure count.
## Started by `cargo xtask gpu-test` and `cargo xtask bench`; needs a window and a GPU (spec E13).

const PhysicsEngine := preload("res://examples/shared/physics_engine.gd")


func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		push_error("GPU tests need a window: headless Godot has no rendering device (spec E13).")
		get_tree().quit(1)
		return
	var engine := PhysicsEngine.normalised(PhysicsEngine.current())
	if engine != PhysicsEngine.DEFAULT:
		# A choice left over from the examples menu would change the captures (RQ-63).
		push_error("GPU tests run on the default physics engine, not %s: reset the menu." % engine)
		get_tree().quit(1)
		return
	if not ClassDB.class_exists(&"RheoGpuBench"):
		push_error("rheo_itest is not built; run `cargo xtask gpu-test`.")
		get_tree().quit(1)
		return
	add_child(ClassDB.instantiate(&"RheoGpuBench"))

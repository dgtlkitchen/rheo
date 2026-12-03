extends Node
## Runs the Rust integration tests of rheo_itest and quits with the failure count (RQ-28).


func _ready() -> void:
	if not ClassDB.class_exists(&"RheoItestRunner"):
		push_error("rheo_itest is not built; run `cargo xtask test`.")
		get_tree().quit(1)
		return
	var runner: RefCounted = ClassDB.instantiate(&"RheoItestRunner")
	var failures: int = runner.call(&"run_all")
	get_tree().quit(failures)

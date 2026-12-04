extends Node
## A cost scene for `cargo xtask bench --scene` (WT-078): the stand-in field steps in every frame,
## and the frame driver brackets it with the timestamps `rheo:stand_in:begin` and `:end`.
## Settings come from RHEO_STAND_IN_BENCH="cells=256,steps=4,slots=1".
## A frame's figure divided by its steps is the cost of one step of one window per slot.

var steps := 4


func _ready() -> void:
	var settings := {"cells": 256, "steps": 4, "slots": 1}
	for pair: String in OS.get_environment("RHEO_STAND_IN_BENCH").split(",", false):
		var parts := pair.split("=")
		if parts.size() == 2 and settings.has(parts[0]):
			settings[parts[0]] = int(parts[1])
	steps = settings["steps"]
	# Frames must not wait for the display: the GPU lowers its clock when it idles (E25).
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	if not RheoGpu.start():
		push_error("stand_in_bench: no rendering device")
		return
	RheoGpu.stand_in_start_sized(settings["cells"])
	if settings["slots"] > 1:
		RheoGpu.set_second_view_slot(true)


func _process(_delta: float) -> void:
	# The stand-in runs at most four steps per frame and carries the rest, so never ask for more
	# than one frame's worth.
	RheoGpu.stand_in_step(mini(steps, 4))


func _exit_tree() -> void:
	RheoGpu.stop()

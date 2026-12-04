extends Node
## Runs a list of probe settings one after the other in ONE Godot process, so a sweep opens one
## small window instead of one per setting (the default for every spike: see the godot-spike
## skill). Built for WT-031. A test tool, never shipped.
##
##   RHEO_SWEEP_SCENE=<res:// path>  the probe scene to host
##   RHEO_SWEEP_LIST=<list file>     one run per line: "<name>: <settings>"; "#" starts a comment
##   RHEO_SWEEP_OUT=<folder>         each run gets "out=<folder>/<name>.json" added to its settings
##   RHEO_SWEEP_REPEATS=<n>          runs the whole list n times, as r1_<name>, r2_<name>, ...
##                                   (interleaved, so drift over time shows as a spread)
##   RHEO_SWEEP_ONLY=<name,name>     runs only these names of the list
## A run whose report already exists is skipped, so a stopped sweep can be resumed. A hosted
## probe must therefore write its report only when its run has finished.
##
## What a hosted probe scene must have on its root node:
##   var hosted_settings: String   set here before the scene enters the tree; when it is not
##                                 empty the probe reads its settings from it, not from its
##                                 environment variable;
##   signal finished(code: int)    emitted instead of quitting when hosted. The probe frees its
##                                 GPU resources when it leaves the tree.


func _ready() -> void:
	var scene := load(OS.get_environment("RHEO_SWEEP_SCENE")) as PackedScene
	var folder := OS.get_environment("RHEO_SWEEP_OUT")
	var repeats := maxi(int(OS.get_environment("RHEO_SWEEP_REPEATS")), 1)
	var only := OS.get_environment("RHEO_SWEEP_ONLY").split(",", false)
	var runs := _read_list(OS.get_environment("RHEO_SWEEP_LIST"), only)
	if scene == null or runs.is_empty() or not folder.is_absolute_path():
		push_error("sweep: set RHEO_SWEEP_SCENE, RHEO_SWEEP_LIST and an absolute RHEO_SWEEP_OUT")
		get_tree().quit(1)
		return
	var failures := 0
	for repeat in repeats:
		for run: Array in runs:
			var label: String = run[0] if repeats == 1 else "r%d_%s" % [repeat + 1, run[0]]
			var out := folder.path_join(label + ".json")
			if FileAccess.file_exists(out):
				continue
			var probe := scene.instantiate()
			probe.hosted_settings = "%s,out=%s" % [run[1], out]
			add_child(probe)
			var code: int = await probe.finished
			failures += 1 if code != 0 else 0
			print("sweep: %s done (%d)" % [label, code])
			probe.queue_free()
			await get_tree().process_frame
			await get_tree().process_frame
	get_tree().quit(mini(failures, 1))


func _read_list(path: String, only: PackedStringArray) -> Array:
	var runs: Array = []
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return runs
	while not file.eof_reached():
		var line := file.get_line().get_slice("#", 0).strip_edges()
		var colon := line.find(":")
		if colon <= 0:
			continue
		var label := line.left(colon).strip_edges()
		if only.is_empty() or only.has(label):
			runs.append([label, line.substr(colon + 1).strip_edges()])
	return runs

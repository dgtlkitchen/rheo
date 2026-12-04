extends Node
## Field probe scene (WT-031): the shared field on the main rendering device, with three
## readers and a gas card, in a 1280×800 SubViewport (a fixed size, whatever the window).
##
## Settings come from the environment, so `cargo xtask bench --scene` needs no extra arguments:
##   RHEO_FIELD_PROBE="tier=low,scene=skate,pressure=rb,ab=reps,reps=4:36,quit=1500,out=/tmp/x.json"
## Keys and values are listed in DEFAULTS and TIERS below and in WT-031's task file.
## Everything depends on the frame count only: one frame is 1/60 s of scene time. A test, never
## shipped.
##
## Cost figures: one setting is switched between two values every `period` frames ("ab"), and
## the cost is the difference of the viewport's measured GPU time between the two phases. For
## `ab=reps` the field step runs reps_a or reps_b times a frame, and the difference divided by
## (reps_b - reps_a) is the cost of one step. Both phases share one run, one GPU clock state and
## one baseline.

## Emitted instead of quitting when a sweep hosts this scene (tests/gpu/probes/sweep.gd).
signal finished(code: int)

const SIZE := Vector2i(1280, 800)
const SIM := preload("res://tests/gpu/probes/field_probe/field_sim.gd")
const EFFECT := preload("res://tests/gpu/probes/field_probe/probe_effect.gd")
const WORLD := preload("res://tests/gpu/probes/field_probe/probe_world.gd")
const DIAG := preload("res://tests/gpu/probes/field_probe/probe_diag.gd")
const FIT := preload("res://tests/gpu/probes/field_probe/fit_filter.gd")
const TIERS := {
	"low": [256, 0.25, 30, 8, 256, 32, 0],
	"medium": [256, 0.2, 60, 12, 512, 64, 0],
	"high": [256, 0.2, 60, 16, 1024, 64, 1],
	"very_high": [512, 0.125, 60, 16, 2048, 64, 1],
	"ultra": [512, 0.1, 60, 24, 2048, 64, 1],
}
const TIER_KEYS := ["n", "cell", "rate", "iters", "floaters", "dist", "detail"]
const DEFAULTS := {
	"tier": "low",
	"scene": "skate",
	"speed": "12.5",
	"lead": "0.25",
	"ground": "street",
	"pressure": "rb",
	"pscale": "1",
	"walls": "hard",
	"omega": "1.6",
	"filter": "5:8",
	"leak": "0.98",
	"fpasses": "1",
	"fmt": "half",
	"press16": "0",
	"shift": "copy",
	"layers": "shift+inject+ripples+velocity+scalars+publish",
	"readers": "water+ground+particles",
	"cam": "chase",
	"card": "small",
	"csteps": "16",
	"lsteps": "2",
	"gas_n": "128",
	"flood_n": "128",
	"cheap": "0",
	"downhill": "0",
	"reps": "1",
	"ab": "none",
	"period": "40",
	"hook": "effect",
	"vsync": "0",
	"timed": "all",
	"diag": "none",
	"shot_at": "240",
}
const WARMUP := 120
const SKIP := 8

## Set by the sweep before the scene enters the tree: the settings, instead of the environment.
var hosted_settings := ""

var _raw := {}
var _s := {}
var _sim: RefCounted
var _effect: CompositorEffect
var _world: Node
var _diag: RefCounted
var _frame := 0
var _step_clock := 0
var _bound := 0
var _last_stamp_frame := -1
var _last_ticks := 0
var _phases := {"a": [[], []], "b": [[], []]}
var _stamps := {}
var _prev_anchor := Vector2.ZERO
var _coverage := {}


func _ready() -> void:
	var text := hosted_settings
	if text == "":
		text = OS.get_environment("RHEO_FIELD_PROBE")
	_raw = _parse(text)
	if _raw.vsync == "0":
		# Uncapped frames keep the GPU's clock high, so timings compare across runs (WT-081).
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
		Engine.max_fps = 0
	_s = _derive(_raw)
	_sim = SIM.new()
	_sim.settings = _s
	_sim.frame = _frame_command(0, 0, "")
	_effect = EFFECT.new()
	_effect.sim = _sim
	_effect.active = _raw.hook == "effect"
	_world = WORLD.new()
	_world.build(self, _s, _raw, _effect, SIZE)
	_diag = DIAG.new()
	_diag.sim = _sim
	_diag.settings = _s
	RenderingServer.call_on_render_thread(_sim.setup)
	if _raw.hook == "predraw":
		RenderingServer.frame_pre_draw.connect(_on_pre_draw)
	print("field_probe: settings ", _raw)


func _exit_tree() -> void:
	_effect.sim = null
	if _raw.hook == "predraw":
		RenderingServer.frame_pre_draw.disconnect(_on_pre_draw)
	_world.unbind()
	RenderingServer.call_on_render_thread(_sim.free_all)


func _on_pre_draw() -> void:
	RenderingServer.call_on_render_thread(_sim.run_frame)


func _process(_delta: float) -> void:
	if _sim.failure != "":
		push_error("field probe: " + _sim.failure)
		_finish(1)
		return
	if _bound == 1:
		_world.show_readers()
		_bound = 2
	if _bound == 0 and _sim.tex.has("pub"):
		_sim.multimesh_buffer = _world.bind(_sim)
		_bound = 1
	_diag.after_frame(_frame, _raw.diag)
	_frame += 1
	var phase := _phase()
	var reps: int = _s.reps_b if phase == "b" else _s.reps_a
	var stepping: bool = _s.rate == 60 or _frame % 2 == 0 or _raw.ab == "reps"
	var steps := reps if stepping else 0
	_step_clock += 1 if stepping else 0
	_sim.frame = _frame_command(_frame, steps, "_" + phase if _raw.ab != "none" else "")
	var fraction := 1.0 if _s.rate == 60 else 0.5 + 0.5 * (_frame % 2)
	_world.update(_frame, _anchor(_frame), _sim.frame.origin, fraction, phase)
	_collect(phase)
	if _frame % 60 == 0:
		for reach: int in [20, 40, 80]:
			_coverage[str(reach)] = _world.coverage(_sim.frame.origin, reach)
	if _raw.has("shot") and _frame == int(_raw.shot_at):
		_world.save_view(_raw.shot)
	if _raw.has("lshot") and _frame == int(_raw.shot_at):
		_diag.save_layer(_raw.lshot, _raw.get("layer", "dye"), int(_raw.get("crop", _raw.n)))
	# Under a sweep the report is written once, at the end: a report on disk then always means
	# a finished run, which is what lets a stopped sweep resume.
	if _raw.has("out") and _frame % 120 == 0 and hosted_settings == "":
		_write_report(_raw.out)
	if _raw.has("quit") and _frame >= int(_raw.quit):
		_finish(0)


func _finish(code: int) -> void:
	if _raw.has("out"):
		_write_report(_raw.out)
	set_process(false)
	if hosted_settings == "":
		get_tree().quit(code)
	else:
		finished.emit(code)


# --- settings ------------------------------------------------------------------------------------


func _parse(text: String) -> Dictionary:
	var given := {}
	for pair in text.split(",", false):
		var kv := pair.split("=", true, 1)
		if kv.size() == 2:
			given[kv[0].strip_edges()] = kv[1].strip_edges()
	var out := DEFAULTS.duplicate()
	var tier: Array = TIERS[given.get("tier", DEFAULTS.tier)]
	for i in TIER_KEYS.size():
		out[TIER_KEYS[i]] = str(tier[i])
	out.merge(given, true)
	return out


func _derive(raw: Dictionary) -> Dictionary:
	var n := int(raw.n)
	var cell := float(raw.cell)
	var rate := int(raw.rate)
	var dt := 1.0 / rate
	var reps: PackedStringArray = raw.reps.split(":")
	var filter: PackedStringArray = raw.filter.split(":")
	var fit: Dictionary = FIT.fit(int(filter[0]), int(filter[1]), float(raw.get("fcap", "1")))
	var on := {}
	var asked: PackedStringArray = raw.layers.split("+")
	for layer: String in [
		"shift", "inject", "ripples", "velocity", "scalars", "publish", "flood", "gas", "floaters"
	]:
		on[layer] = asked.has(layer) or asked.has("all")
	var detail: bool = raw.get("mac", raw.detail) == "1"
	var flood_n := int(raw.flood_n)
	var flood_cell := 0.25
	var ground := DIAG.ground(raw.ground, cell)
	var s := {
		"n": n,
		"cell": cell,
		"rate": rate,
		"dt": dt,
		"fmt": "rg16f" if raw.fmt == "half" else "rg32f",
		"press_fmt": "r16f" if raw.press16 == "1" else "r32f",
		"pressure": raw.pressure,
		"pscale": int(raw.pscale),
		"walls": raw.walls,
		"iters": int(raw.iters),
		"gas_iters": int(raw.get("gas_iters", raw.iters)),
		"omega": float(raw.omega),
		"leak": float(raw.leak),
		"filter_passes": int(raw.fpasses),
		"filter_r": fit.radius,
		"filter_taps": fit.taps,
		"filter_gain": -float(fit.gain),
		"filter_fit": fit,
		"mac": detail,
		"vort": raw.get("vort", raw.detail) == "1",
		"vort_gain": 0.3,
		"downhill": raw.downhill == "1",
		"downhill_accel": 9.81 * 4.0,
		"cheap": raw.cheap == "1",
		"shiftmode": raw.shift,
		"layers": on,
		"reps_a": int(reps[0]),
		"reps_b": int(reps[reps.size() - 1]),
		"dist": mini(int(raw.dist), SIM.MAX_DISTURBERS),
		"floaters": int(raw.floaters),
		"timed": raw.timed,
		"lean": raw.get("lean", "0") == "1",
		"wave_speed": 3.0,
		"ripple_keep": pow(0.25, dt),
		"impulse": 1.0,
		"vel_keep": pow(0.5, dt),
		"dye_keep": pow(0.9, dt),
		"wall_damp": 0.9,
		"gas_n": int(raw.gas_n),
		"gas_cell": 4.0 / int(raw.gas_n),
		"gas_rate": 0.25 * dt * 30.0,
		"gas_lift": 14.0,
		"gas_weight": 1.5,
		"gas_keep": pow(0.55, dt),
		"heat_keep": pow(0.3, dt),
		"flood_n": flood_n,
		"flood_cell": flood_cell,
		"flood_rate": 0.02 * dt * 30.0,
		"flux_keep": 0.995,
		"ground_data": ground[0],
		"ground_floats": ground[0].to_float32_array(),
		"ground_half_data": ground[1],
		"flood_ground_data": DIAG.flood_ground(flood_n, flood_cell),
		"floater_data": DIAG.floater_seed(int(raw.floaters)),
		"speed": float(raw.speed),
		"lead": float(raw.lead),
		"scene": raw.scene,
	}
	if raw.scene == "marks":
		s.dye_keep = 1.0
	if raw.scene == "jet":
		s.vel_keep = pow(0.9, dt)
	# Shallow-water substeps (spec 5.3): n = ceil(dt / dt_max), dt_max = 0.5 dx / (u + sqrt(g h)).
	var dt_max := 0.5 * flood_cell / (2.0 + sqrt(9.81 * 0.5))
	s.flood_sub = clampi(ceili(dt / dt_max), 1, 4)
	return s


# --- the scripted scene --------------------------------------------------------------------------


## The anchor's world x, z at a frame. "skate" rides along +x at the set speed with a slow weave.
func _anchor(frame: int) -> Vector2:
	if _s.scene != "skate" and _s.scene != "marks":
		return Vector2.ZERO
	var t := frame / 60.0
	return Vector2(_s.speed * t, 3.0 * sin(t * 0.3))


func _origin(frame: int) -> Vector2i:
	var cell: float = _s.cell
	var width: float = _s.n * cell
	var a := _anchor(frame)
	var heading := (_anchor(frame + 1) - a).normalized() if _s.scene == "skate" else Vector2.ZERO
	var lead: float = _s.lead
	var centre: Vector2 = a + heading * (lead * width)
	var corner: Vector2 = (centre - Vector2(width, width) * 0.5) / cell
	var snap: int = _s.pscale
	return Vector2i(floori(corner.x / snap) * snap, floori(corner.y / snap) * snap)


func _frame_command(frame: int, steps: int, phase: String) -> Dictionary:
	var a := _anchor(frame)
	var list := PackedFloat32Array()
	list.resize(SIM.MAX_DISTURBERS * 8)
	var count := 0
	var dt: float = _s.dt
	match _s.scene:
		"skate":
			var radius := float(_raw.get("drad", "0.45"))
			count = _put(list, count, _prev_anchor, a, [radius, 0.012, 0.15, 0.12])
			var half: float = _s.n * _s.cell * 0.5
			var centre: Vector2 = Vector2(_origin(frame)) * float(_s.cell) + Vector2.ONE * half
			for i in range(1, _s.dist):
				count = _put_wanderer(list, count, i, frame, centre)
		"still":
			for i in _s.dist:
				count = _put_wanderer(list, count, i, frame, Vector2.ZERO)
		"jet":
			# A steady push toward +x, 2.5 m in front of the wall of ground "kerb1" or "kerb2".
			var from := Vector2(1.5, 0.0)
			count = _put(list, count, from, from + Vector2(3.0 * dt, 0.0), [1.0, 0.0, 0.2, 0.02])
		"spill":
			var at := Vector2(-4.0, 0.0)
			count = _put(list, count, at, at, [0.8, 0.0, 0.0, 0.08])
		"marks":
			if _step_clock < 12:
				for i in 5:
					var at := Vector2(6.0 + 5.0 * i, -8.0 + 4.0 * i)
					count = _put(list, count, at, at, [0.6, 0.0, 0.0, 0.1])
	if steps > 0:
		_prev_anchor = a
	return {
		"origin": _origin(frame),
		"steps": steps,
		"phase": phase,
		"count": count,
		"disturbers": list.to_byte_array(),
	}


func _put(list: PackedFloat32Array, count: int, a: Vector2, b: Vector2, shape: Array) -> int:
	var o := count * 8
	list[o] = a.x
	list[o + 1] = a.y
	list[o + 2] = b.x
	list[o + 3] = b.y
	for i in 4:
		list[o + 4 + i] = shape[i]
	return count + 1


## A slow walker on a small circle at a fixed place of the window (deterministic per index).
func _put_wanderer(
	list: PackedFloat32Array, count: int, i: int, frame: int, centre: Vector2
) -> int:
	var span: float = _s.n * _s.cell * 0.4
	var home := (
		centre
		+ (
			Vector2(
				fposmod(i * 0.6180339, 1.0) * 2.0 - 1.0, fposmod(i * 0.7548776, 1.0) * 2.0 - 1.0
			)
			* span
		)
	)
	var w := 0.8 + 0.1 * (i % 7)
	var t := frame / 60.0
	var dt: float = _s.dt
	var at := home + Vector2(cos(t * w + i), sin(t * w + i)) * 1.5
	var before := home + Vector2(cos((t - dt) * w + i), sin((t - dt) * w + i)) * 1.5
	return _put(list, count, before, at, [0.35, 0.006, 0.1, 0.03])


# --- measuring -----------------------------------------------------------------------------------


func _phase() -> String:
	if _raw.ab == "none":
		return "a"
	return "b" if (_frame / int(_raw.period)) % 2 == 1 else "a"


## Frame time comes from the clock, not from `delta`: Godot smooths delta to the display's
## refresh steps, which hides the real pace.
func _collect(phase: String) -> void:
	var now := Time.get_ticks_usec()
	var last := _last_ticks
	_last_ticks = now
	_read_stamps()
	if last == 0:
		return
	if _frame <= WARMUP:
		return
	if _raw.ab != "none" and _frame % int(_raw.period) < SKIP:
		return
	_phases[phase][0].append(_world.gpu_ms())
	_phases[phase][1].append((now - last) / 1000.0)


## Reads this probe's own timestamp pairs (they report a few frames late, E5).
func _read_stamps() -> void:
	var rd := RenderingServer.get_rendering_device()
	var captured := rd.get_captured_timestamps_frame()
	if captured == _last_stamp_frame or _frame <= WARMUP:
		_last_stamp_frame = captured
		return
	_last_stamp_frame = captured
	var open := {}
	for i in rd.get_captured_timestamps_count():
		var parts := rd.get_captured_timestamp_name(i).split(":")
		if parts.size() != 3 or parts[0] != "rheo":
			continue
		var time := rd.get_captured_timestamp_gpu_time(i)
		if parts[2] == "begin":
			open[parts[1]] = time
		elif open.has(parts[1]):
			var ms: float = (time - open[parts[1]]) / 1.0e6
			open.erase(parts[1])
			if not _stamps.has(parts[1]):
				_stamps[parts[1]] = [0.0, 0]
			_stamps[parts[1]][0] += ms
			_stamps[parts[1]][1] += 1


func _write_report(path: String) -> void:
	var a := _summary("a")
	var b := _summary("b")
	var stamps := {}
	for group: String in _stamps:
		var sum: Array = _stamps[group]
		stamps[group] = {"mean_ms_per_frame": sum[0] / maxi(sum[1], 1), "pairs": sum[1]}
	var report := {
		"settings": _raw,
		"driver": RenderingServer.get_current_rendering_driver_name(),
		"adapter": RenderingServer.get_video_adapter_name(),
		"api": RenderingServer.get_video_adapter_api_version(),
		"godot": Engine.get_version_info().string,
		"frames": _frame,
		"steps_run": _sim.steps_run,
		"flood_substeps": _s.flood_sub,
		"a": a,
		"b": b,
		"delta_gpu_p50_ms": b.gpu_p50 - a.gpu_p50,
		"delta_frame_p50_ms": b.frame_p50 - a.frame_p50,
		"timestamps": stamps,
		"formats": _sim.format_report,
		"memory": _sim.memory,
		"filter_fit": _fit_report(),
		"diag": _diag.results,
		"window_coverage": _coverage,
		"failure": _sim.failure,
	}
	if _raw.ab == "reps":
		var span: int = _s.reps_b - _s.reps_a
		report.step_gpu_ms = report.delta_gpu_p50_ms / span
		report.step_frame_ms = report.delta_frame_p50_ms / span
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(report, "  "))


func _fit_report() -> Dictionary:
	var fit: Dictionary = _s.filter_fit
	return {
		"radius": fit.radius,
		"sweeps": fit.sweeps,
		"gain": fit.gain,
		"mean_factor": fit.mean_factor,
		"worst_factor": fit.worst_factor,
		"largest_x": fit.largest_x,
		"taps": Array(fit.taps),
	}


func _summary(phase: String) -> Dictionary:
	var gpu := PackedFloat64Array(_phases[phase][0])
	var frames := PackedFloat64Array(_phases[phase][1])
	gpu.sort()
	frames.sort()
	return {
		"frames": gpu.size(),
		"gpu_p50": _pct(gpu, 50),
		"gpu_p95": _pct(gpu, 95),
		"frame_p50": _pct(frames, 50),
		"frame_p95": _pct(frames, 95),
	}


func _pct(sorted: PackedFloat64Array, p: int) -> float:
	if sorted.is_empty():
		return 0.0
	var rank := maxi(ceili(p * sorted.size() / 100.0), 1)
	return sorted[rank - 1]

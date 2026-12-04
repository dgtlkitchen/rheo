extends Node
## Cloud cost probe scene (WT-081). Renders a 1280×800 SubViewport (a fixed size, whatever the
## window) with a city block, a probe sky and the cloud passes of probe_effect.gd.
##
## Settings come from the environment, so `cargo xtask bench --scene` needs no extra arguments:
##   RHEO_CLOUD_PROBE="scale=2,steps=64,light=4,lmode=march,cycle=16,skip=1,flow=1,..."
## Keys and values are listed in DEFAULTS and in WT-081's task file. Optional keys:
##   out=<json path>   writes settings, sizes, memory, viewport GPU time and stats;
##   shot=<png path>   saves the probe image at frame 240;
##   quit=<frames>     quits by itself (runs outside the bench).
##   vsync=1           keeps vsync on (default off: see _ready);
##   timed=<group>     times only that pass group, plus cloud_total (default: all);
##   clouds=0          runs no cloud pass: the baseline for the viewport GPU time.
## The camera path depends on the frame count only. A test, never shipped.
##
## A sweep of many settings runs in one process and one small window through
## tests/gpu/probes/sweep.tscn (see the list sweep_table_a.txt), never one Godot run per setting.

## Emitted instead of quitting when a sweep hosts this scene (tests/gpu/probes/sweep.gd).
signal finished(code: int)

const SIZE := Vector2i(1280, 800)
const EFFECT := preload("res://tests/gpu/probes/cloud_probe/probe_effect.gd")
const SKY_SHADER := preload("res://tests/gpu/probes/cloud_probe/probe_sky.gdshader")
const DEFAULTS := {
	"scale": "2",
	"steps": "64",
	"light": "4",
	"lmode": "march",
	"cycle": "16",
	"skip": "1",
	"flow": "1",
	"camera": "roof",
	"cover": "broken",
	"sun": "high",
	"rule": "length",
	"horizon": "1",
	"layer2": "0",
	"ms": "octave",
	"noise": "128r8",
	"geo": "0",
	"exit": "0.01",
	"composite": "1",
	"stats": "0",
	"sslice": "1",
	"vsync": "0",
	"timed": "all",
	"clouds": "1",
}
const COVERS := {"clear": 0.3, "broken": 0.55, "overcast": 0.92}
const SUN_ELEVATION := {"high": 60.0, "low": 6.0}
const LIGHT_MODES := {"march": 0, "shadow": 1, "shadow1": 2}
const RULES := {"fixed": 0, "length": 1, "grow": 2}
const BLOCKS := {"1": 1, "4": 2, "16": 4}
const TIMING_FROM := 120

## Set by the sweep before the scene enters the tree: the settings, instead of the environment.
var hosted_settings := ""

var _raw := {}
var _viewport: SubViewport
var _camera: Camera3D
var _effect: CompositorEffect
var _gpu_ms := PackedFloat64Array()
var _frame_ms := PackedFloat64Array()
var _frame := 0


func _ready() -> void:
	var text := hosted_settings
	if text == "":
		text = OS.get_environment("RHEO_CLOUD_PROBE")
	_raw = _parse(text)
	if _raw.vsync == "0":
		# Uncapped frames keep the GPU busy, so its clock stays high and timings are comparable.
		# Under a 60 fps cap the M1 drops its GPU clock and pass times swing by up to 1.8x.
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
		Engine.max_fps = 0
	_effect = EFFECT.new()
	_effect.settings = _derive(_raw)
	_effect.output_texture = Texture2DRD.new()
	_build_viewport()
	_build_world()
	var rect := TextureRect.new()
	rect.texture = _viewport.get_texture()
	rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	rect.stretch_mode = TextureRect.STRETCH_SCALE
	add_child(rect)
	RenderingServer.viewport_set_measure_render_time(_viewport.get_viewport_rid(), true)
	print("cloud_probe: settings ", _raw)


## The sky lets go of the effect's output before the effect frees it.
func _exit_tree() -> void:
	_effect.output_texture.texture_rd_rid = RID()


func _process(delta: float) -> void:
	_frame += 1
	_move_camera()
	if _frame > TIMING_FROM:
		_frame_ms.append(delta * 1000.0)
		_gpu_ms.append(
			RenderingServer.viewport_get_measured_render_time_gpu(_viewport.get_viewport_rid())
		)
	if _raw.has("shot") and _frame == 240:
		_viewport.get_texture().get_image().save_png(_raw.shot)
	# Under a sweep the report is written once, at the end, so a report on disk means a finished run.
	if _raw.has("out") and _frame % 60 == 0 and hosted_settings == "":
		_write_report(_raw.out)
	if _raw.has("quit") and _frame >= int(_raw.quit):
		if _raw.has("out"):
			_write_report(_raw.out)
		set_process(false)
		var code := 0 if _effect.failure == "" else 1
		if hosted_settings == "":
			get_tree().quit(code)
		else:
			finished.emit(code)


func _parse(text: String) -> Dictionary:
	var out := DEFAULTS.duplicate()
	for pair in text.split(",", false):
		var kv := pair.split("=", true, 1)
		if kv.size() == 2:
			out[kv[0].strip_edges()] = kv[1].strip_edges()
	return out


func _derive(raw: Dictionary) -> Dictionary:
	var elevation := deg_to_rad(float(SUN_ELEVATION[raw.sun]))
	var azimuth := deg_to_rad(35.0)
	var sun := Vector3(
		cos(elevation) * sin(azimuth), sin(elevation), -cos(elevation) * cos(azimuth)
	)
	var noise: String = raw.noise
	return {
		"scale": int(raw.scale),
		"k": BLOCKS[raw.cycle],
		"steps": int(raw.steps),
		"light": int(raw.light),
		"light_mode": LIGHT_MODES[raw.lmode],
		"rule": RULES[raw.rule],
		"skip": raw.skip == "1",
		"flow": raw.flow == "1",
		"horizon": raw.horizon == "1",
		"layer2": raw.layer2 == "1",
		"ms": 0 if raw.ms == "octave" else 1,
		"noise_size": int(noise.left(noise.find("r"))),
		"noise_rgba": noise.ends_with("rgba8"),
		"geo": raw.geo == "1",
		"exit": float(raw.exit),
		"cover": COVERS[raw.cover],
		"stats": raw.stats == "1",
		"shadow_slices": int(raw.sslice),
		"timed": raw.timed,
		"clouds": raw.clouds == "1",
		"sun_dir": sun,
		"sun_intensity": 8.0,
	}


func _build_viewport() -> void:
	_viewport = SubViewport.new()
	_viewport.size = SIZE
	_viewport.own_world_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	_viewport.msaa_3d = Viewport.MSAA_DISABLED
	_viewport.use_taa = false
	_viewport.scaling_3d_scale = 1.0
	add_child(_viewport)
	_camera = Camera3D.new()
	_camera.fov = 70.0
	_camera.near = 0.2
	_camera.far = 6000.0
	var compositor := Compositor.new()
	compositor.compositor_effects = [_effect]
	_camera.compositor = compositor
	_viewport.add_child(_camera)
	_camera.make_current()


func _build_world() -> void:
	var material := ShaderMaterial.new()
	material.shader = SKY_SHADER
	material.set_shader_parameter(&"clouds", _effect.output_texture)
	material.set_shader_parameter(&"composite", _raw.composite == "1")
	var sky := Sky.new()
	sky.sky_material = material
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	_viewport.add_child(world_env)

	var light := DirectionalLight3D.new()
	var sun: Vector3 = _effect.settings.sun_dir
	light.look_at_from_position(Vector3.ZERO, -sun, Vector3.UP)
	_viewport.add_child(light)

	var ground := MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(12000.0, 12000.0)
	ground.mesh = plane
	_viewport.add_child(ground)
	_viewport.add_child(_city())


## Blocks of boxes on both sides of a 40 m street along x, 15 to 90 m tall, out to about 1 km.
func _city() -> MultiMeshInstance3D:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.mesh = BoxMesh.new()
	var transforms: Array[Transform3D] = []
	for i in range(-25, 26):
		for j in range(-12, 13):
			if j == 0:
				continue
			var z := signf(j) * (absf(j) * 45.0 - 10.0)
			var h := 15.0 + float((i * 7919 + j * 104729) & 1023) / 1023.0 * 75.0
			var basis := Basis.from_scale(Vector3(32.0, h, 32.0))
			transforms.append(Transform3D(basis, Vector3(i * 45.0, h * 0.5, z)))
	mm.instance_count = transforms.size()
	for n in transforms.size():
		mm.set_instance_transform(n, transforms[n])
	var node := MultiMeshInstance3D.new()
	node.multimesh = mm
	return node


func _move_camera() -> void:
	var f := float(_frame)
	var street: bool = _raw.camera == "street"
	var height := 1.7 if street else 95.0
	var pitch := 0.28 if street else 0.08
	var yaw := sin(f * 0.004) * (0.35 if street else 0.8)
	_camera.position = Vector3(f * 0.15, height, 0.0)
	_camera.rotation = Vector3(pitch, -PI * 0.5 + yaw, 0.0)


func _write_report(path: String) -> void:
	var sorted := _gpu_ms.duplicate()
	sorted.sort()
	var frames := _frame_ms.duplicate()
	frames.sort()
	var report := {
		"settings": _raw,
		"recon": [_effect._recon.x, _effect._recon.y],
		"trace": [_effect._trace.x, _effect._trace.y],
		"memory": _effect.memory,
		"viewport_gpu_frames": sorted.size(),
		"viewport_gpu_p50_ms": _pct(sorted, 50),
		"viewport_gpu_p95_ms": _pct(sorted, 95),
		"frame_ms_p50": _pct(frames, 50),
		"stats": Array(_effect.stats_values),
		"failure": _effect.failure,
		"driver": RenderingServer.get_current_rendering_driver_name(),
	}
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(report, "  "))


func _pct(sorted: PackedFloat64Array, p: int) -> float:
	if sorted.is_empty():
		return -1.0
	var rank := maxi(ceili(p * sorted.size() / 100.0), 1)
	return sorted[rank - 1]

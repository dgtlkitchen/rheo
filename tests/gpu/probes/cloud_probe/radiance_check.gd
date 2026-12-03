extends Node3D
## WT-081 (spec §15.3): does changing a global shader parameter that the sky shader reads refresh
## the sky's radiance (the ambient light and reflections taken from the sky)?
##
## A sky shader tints the sky with a global vec3 and, as a control, with a material uniform. A
## mirror sphere shows reflections and a matte sphere shows ambient light. For each sky process
## mode the check changes the global, waits, reads the pixels back, then changes the uniform and
## reads again. The directly visible sky shows that each change reached the shader.
## Prints one line per mode and writes JSON to RHEO_RADIANCE_OUT if set. A test, never shipped.

const GLOBAL := &"rheo_probe_sky_tint"
const WAIT := 90
const MODES := {
	"automatic": Sky.PROCESS_MODE_AUTOMATIC,
	"quality": Sky.PROCESS_MODE_QUALITY,
	"incremental": Sky.PROCESS_MODE_INCREMENTAL,
	"realtime": Sky.PROCESS_MODE_REALTIME,
}
const SKY_CODE := """
shader_type sky;
global uniform vec3 rheo_probe_sky_tint;
uniform vec3 material_tint = vec3(0.0);
void sky() {
	COLOR = vec3(0.2) + rheo_probe_sky_tint + material_tint;
}
"""

var _sky: Sky
var _material: ShaderMaterial
var _camera: Camera3D
var _results: Array = []


func _ready() -> void:
	RenderingServer.global_shader_parameter_add(
		GLOBAL, RenderingServer.GLOBAL_VAR_TYPE_VEC3, Vector3(0.8, 0.0, 0.0)
	)
	var shader := Shader.new()
	shader.code = SKY_CODE
	_material = ShaderMaterial.new()
	_material.shader = shader
	_sky = Sky.new()
	_sky.sky_material = _material
	_sky.radiance_size = Sky.RADIANCE_SIZE_256
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	env.sky = _sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	add_child(world_env)
	_camera = Camera3D.new()
	_camera.position = Vector3(0.0, 0.0, 4.0)
	add_child(_camera)
	_camera.make_current()
	_sphere(Vector3(-1.1, -0.4, 0.0), 1.0, 0.0)
	_sphere(Vector3(1.1, -0.4, 0.0), 0.0, 1.0)
	_run.call_deferred()


func _sphere(at: Vector3, metallic: float, roughness: float) -> void:
	var mesh := MeshInstance3D.new()
	mesh.mesh = SphereMesh.new()
	var m := StandardMaterial3D.new()
	m.albedo_color = Color(1, 1, 1)
	m.metallic = metallic
	m.roughness = roughness
	mesh.material_override = m
	mesh.position = at
	add_child(mesh)


func _run() -> void:
	for mode_name: String in MODES:
		_sky.process_mode = MODES[mode_name]
		RenderingServer.global_shader_parameter_set(GLOBAL, Vector3(0.8, 0.0, 0.0))
		_material.set_shader_parameter(&"material_tint", Vector3.ZERO)
		await _frames(WAIT)
		var before := _sample()
		RenderingServer.global_shader_parameter_set(GLOBAL, Vector3(0.0, 0.0, 0.8))
		await _frames(WAIT)
		var after_global := _sample()
		_material.set_shader_parameter(&"material_tint", Vector3(0.0, 0.6, 0.0))
		await _frames(WAIT)
		var after_uniform := _sample()
		var row := {
			"mode": mode_name,
			"before": before,
			"after_global": after_global,
			"after_uniform": after_uniform,
			"sky_changed_by_global": _changed(before.sky, after_global.sky),
			"radiance_changed_by_global":
			(
				_changed(before.mirror, after_global.mirror)
				or _changed(before.matte, after_global.matte)
			),
			"radiance_changed_by_uniform":
			(
				_changed(after_global.mirror, after_uniform.mirror)
				or _changed(after_global.matte, after_uniform.matte)
			),
		}
		_results.append(row)
		print(
			(
				(
					"radiance_check: driver=%s mode=%s sky_by_global=%s radiance_by_global=%s"
					+ " radiance_by_uniform=%s"
				)
				% [
					RenderingServer.get_current_rendering_driver_name(),
					mode_name,
					row.sky_changed_by_global,
					row.radiance_changed_by_global,
					row.radiance_changed_by_uniform,
				]
			)
		)
	var out := OS.get_environment("RHEO_RADIANCE_OUT")
	if out != "":
		var file := FileAccess.open(out, FileAccess.WRITE)
		file.store_string(JSON.stringify(_results, "  "))
	get_tree().quit()


func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame


func _sample() -> Dictionary:
	var image := get_viewport().get_texture().get_image()
	var size := Vector2(image.get_size())
	var at := func(world: Vector3) -> Color:
		var px := _camera.unproject_position(world).clamp(Vector2.ZERO, size - Vector2.ONE)
		return image.get_pixelv(Vector2i(px))
	return {
		"mirror": _rgb(at.call(Vector3(-1.1, -0.4, 0.45))),
		"matte": _rgb(at.call(Vector3(1.1, -0.4, 0.45))),
		"sky": _rgb(image.get_pixelv(Vector2i(int(size.x * 0.5), 4))),
	}


func _rgb(c: Color) -> Array:
	return [snappedf(c.r, 0.001), snappedf(c.g, 0.001), snappedf(c.b, 0.001)]


func _changed(a: Array, b: Array) -> bool:
	for i in 3:
		if absf(a[i] - b[i]) > 0.02:
			return true
	return false

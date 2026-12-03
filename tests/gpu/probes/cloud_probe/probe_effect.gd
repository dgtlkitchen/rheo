extends CompositorEffect
## Cloud cost probe (WT-081): the cloud passes as one CompositorEffect before the opaque pass.
## Passes: cloud shadow map, sky classification, trace, reconstruction. Each runs inside main-device
## timestamps named rheo:<group>:begin and rheo:<group>:end, which `cargo xtask bench` reads.
## Our own code, from research 14 §4.1 and public material (TQ-27). A test, never shipped.

const DIR := "res://tests/gpu/probes/cloud_probe/"
const PLANET_R := 6360000.0
const L1_TOP := 4000.0
const SHADOW_SIZE := 256
const SHADOW_HALF := 30000.0
const COVERAGE_SIZE := 512
const FLOW_SIZE := 128
const STATS_FROM := 120
const STATS_TO := 180
const BAYER_2 := [Vector2i(0, 0), Vector2i(1, 1), Vector2i(1, 0), Vector2i(0, 1)]
const BAYER_4 := [
	Vector2i(0, 0),
	Vector2i(2, 2),
	Vector2i(2, 0),
	Vector2i(0, 2),
	Vector2i(1, 1),
	Vector2i(3, 3),
	Vector2i(3, 1),
	Vector2i(1, 3),
	Vector2i(1, 0),
	Vector2i(3, 2),
	Vector2i(3, 0),
	Vector2i(1, 2),
	Vector2i(0, 1),
	Vector2i(2, 3),
	Vector2i(2, 1),
	Vector2i(0, 3),
]

## Set by probe.gd before the first frame.
var settings: Dictionary = {}
var output_texture: Texture2DRD
## Filled at set-up: [name, width, height, depth, bytes per texel].
var memory: Array = []
## Stats mode: rays, samples, noise reads, rays skipped by geometry, frames counted.
var stats_values := PackedInt64Array()
var failure := ""

var _rd: RenderingDevice
var _ready_gpu := false
var _shaders := {}
var _pipelines := {}
var _tex := {}
var _linear: RID
var _params: RID
var _stats: RID
var _frame := 0
var _prev: Array = []
var _recon := Vector2i.ZERO
var _trace := Vector2i.ZERO
var _k := 1


func _init() -> void:
	effect_callback_type = EFFECT_CALLBACK_TYPE_PRE_OPAQUE


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE and _rd != null:
		for rid: RID in _tex.values():
			if rid.is_valid():
				_rd.free_rid(rid)
		for rid: RID in _shaders.values():
			_rd.free_rid(rid)
		for rid: RID in [_linear, _params, _stats]:
			if rid.is_valid():
				_rd.free_rid(rid)


func _render_callback(_type: int, render_data: RenderData) -> void:
	if failure != "" or not settings.clouds:
		return
	var buffers := render_data.get_render_scene_buffers() as RenderSceneBuffersRD
	if buffers == null:
		return
	var full := buffers.get_internal_size()
	if not _ready_gpu:
		_setup(full)
		if failure != "":
			push_error("cloud probe: " + failure)
			return
	var scene := render_data.get_render_scene_data()
	_write_params(scene, full)
	var light_mode: int = settings.light_mode
	var geo: bool = settings.geo
	_rd.capture_timestamp("rheo:cloud_total:begin")
	if light_mode != 0:
		var slices: int = settings.shadow_slices
		var band := Vector2i(SHADOW_SIZE, SHADOW_SIZE / slices)
		_pass("cloud_shadow", "shadow", _shadow_uniforms(), _groups(band))
	if geo:
		var depth := buffers.get_depth_layer(0)
		_pass("cloud_classify", "classify", _classify_uniforms(depth), _groups(_recon))
	_pass("cloud_trace", "trace", _trace_uniforms(), _groups(_trace))
	if _k > 1:
		_pass("cloud_reconstruct", "reconstruct", _reconstruct_uniforms(), _groups(_recon))
	_rd.capture_timestamp("rheo:cloud_total:end")
	_stats_step()
	_frame += 1


func _groups(size: Vector2i) -> Vector3i:
	return Vector3i(ceili(size.x / 8.0), ceili(size.y / 8.0), 1)


func _pass(group: String, kernel: String, uniforms: Array[RDUniform], groups: Vector3i) -> void:
	var uset := UniformSetCacheRD.get_cache(_shaders[kernel], 0, uniforms)
	var timed: bool = settings.timed == "all" or settings.timed == group
	if timed:
		_rd.capture_timestamp("rheo:%s:begin" % group)
	var list := _rd.compute_list_begin()
	_rd.compute_list_bind_compute_pipeline(list, _pipelines[kernel])
	_rd.compute_list_bind_uniform_set(list, uset, 0)
	_rd.compute_list_dispatch(list, groups.x, groups.y, groups.z)
	_rd.compute_list_end()
	if timed:
		_rd.capture_timestamp("rheo:%s:end" % group)


# --- set-up ---------------------------------------------------------------------------------------


func _setup(full: Vector2i) -> void:
	_rd = RenderingServer.get_rendering_device()
	_ready_gpu = true
	var scale: int = settings.scale
	_k = settings.k
	_recon = Vector2i(ceili(full.x / float(scale)), ceili(full.y / float(scale)))
	_trace = Vector2i(ceili(_recon.x / float(_k)), ceili(_recon.y / float(_k)))
	for kernel: String in ["shadow", "classify", "trace", "reconstruct"]:
		_load_kernel(kernel, kernel, &"")
	var rgba: bool = settings.noise_rgba
	_load_kernel("noise", "noise", &"rgba8" if rgba else &"r8")
	if failure != "":
		return
	var sampler_state := RDSamplerState.new()
	sampler_state.min_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	sampler_state.mag_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	sampler_state.repeat_u = RenderingDevice.SAMPLER_REPEAT_MODE_REPEAT
	sampler_state.repeat_v = RenderingDevice.SAMPLER_REPEAT_MODE_REPEAT
	sampler_state.repeat_w = RenderingDevice.SAMPLER_REPEAT_MODE_REPEAT
	_linear = _rd.sampler_create(sampler_state)
	_params = _rd.uniform_buffer_create(18 * 16)
	_stats = _rd.storage_buffer_create(16)
	_make_textures()
	_generate_noise()
	output_texture.set_deferred(&"texture_rd_rid", _tex.output)


func _load_kernel(key: String, file: String, version: StringName) -> void:
	var source := load(DIR + file + ".glsl") as RDShaderFile
	var spirv := source.get_spirv(version)
	if spirv.compile_error_compute != "":
		failure = "%s.glsl: %s" % [file, spirv.compile_error_compute]
		return
	_shaders[key] = _rd.shader_create_from_spirv(spirv, "cloud_probe_" + key)
	_pipelines[key] = _rd.compute_pipeline_create(_shaders[key])


func _make_textures() -> void:
	var n: int = settings.noise_size
	var rgba: bool = settings.noise_rgba
	var noise_format := (
		RenderingDevice.DATA_FORMAT_R8G8B8A8_UNORM if rgba else RenderingDevice.DATA_FORMAT_R8_UNORM
	)
	_texture("noise", Vector3i(n, n, n), noise_format, 4 if rgba else 1)
	var cov := Vector3i(COVERAGE_SIZE, COVERAGE_SIZE, 1)
	_texture("coverage", cov, RenderingDevice.DATA_FORMAT_R8_UNORM, 1)
	var flow := Vector3i(FLOW_SIZE, FLOW_SIZE, 1)
	_texture("flow", flow, RenderingDevice.DATA_FORMAT_R16G16_SFLOAT, 4)
	var light_mode: int = settings.light_mode
	var shadow_size := SHADOW_SIZE if light_mode != 0 else 1
	var shadow := Vector3i(shadow_size, shadow_size, 1)
	_texture("shadow", shadow, RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, 8)
	var geo: bool = settings.geo
	var mask := Vector3i(_recon.x, _recon.y, 1) if geo else Vector3i.ONE
	_texture("mask", mask, RenderingDevice.DATA_FORMAT_R8_UNORM, 1)
	var recon := Vector3i(_recon.x, _recon.y, 1)
	_texture("output", recon, RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, 8)
	var trace := Vector3i(_trace.x, _trace.y, 1)
	if _k > 1:
		_texture("trace_color", trace, RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, 8)
		_texture("history_0", recon, RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, 8)
		_texture("history_1", recon, RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, 8)
	else:
		_tex.trace_color = _tex.output
	_texture("trace_depth", trace, RenderingDevice.DATA_FORMAT_R32_SFLOAT, 4)


func _texture(key: String, size: Vector3i, format: int, bytes: int) -> void:
	var tf := RDTextureFormat.new()
	tf.format = format
	tf.texture_type = (
		RenderingDevice.TEXTURE_TYPE_3D if size.z > 1 else RenderingDevice.TEXTURE_TYPE_2D
	)
	tf.width = size.x
	tf.height = size.y
	tf.depth = size.z
	tf.usage_bits = (
		RenderingDevice.TEXTURE_USAGE_SAMPLING_BIT
		| RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
		| RenderingDevice.TEXTURE_USAGE_CAN_COPY_TO_BIT
	)
	_tex[key] = _rd.texture_create(tf, RDTextureView.new())
	if size.z == 1:
		_rd.texture_clear(_tex[key], Color(0, 0, 0, 1), 0, 1, 0, 1)
	if size != Vector3i.ONE:
		memory.append([key, size.x, size.y, size.z, bytes])


func _generate_noise() -> void:
	var uniforms: Array[RDUniform] = [
		_image(0, _tex.noise), _image(1, _tex.coverage), _image(2, _tex.flow)
	]
	var uset := _rd.uniform_set_create(uniforms, _shaders.noise, 0)
	var n: int = settings.noise_size
	var jobs := [[0, n, n], [1, COVERAGE_SIZE, 1], [2, FLOW_SIZE, 1]]
	for job: Array in jobs:
		var push := PackedInt32Array([job[0], job[1], 7, 0]).to_byte_array()
		var list := _rd.compute_list_begin()
		_rd.compute_list_bind_compute_pipeline(list, _pipelines.noise)
		_rd.compute_list_bind_uniform_set(list, uset, 0)
		_rd.compute_list_set_push_constant(list, push, push.size())
		var g := ceili(job[1] / 4.0)
		_rd.compute_list_dispatch(list, g, g, ceili(job[2] / 4.0))
		_rd.compute_list_end()
	_rd.free_rid(uset)


# --- uniforms -------------------------------------------------------------------------------------


func _image(binding: int, rid: RID) -> RDUniform:
	var u := RDUniform.new()
	u.uniform_type = RenderingDevice.UNIFORM_TYPE_IMAGE
	u.binding = binding
	u.add_id(rid)
	return u


func _sampled(binding: int, rid: RID) -> RDUniform:
	var u := RDUniform.new()
	u.uniform_type = RenderingDevice.UNIFORM_TYPE_SAMPLER_WITH_TEXTURE
	u.binding = binding
	u.add_id(_linear)
	u.add_id(rid)
	return u


func _buffer(binding: int, rid: RID, type: int) -> RDUniform:
	var u := RDUniform.new()
	u.uniform_type = type
	u.binding = binding
	u.add_id(rid)
	return u


func _style_uniforms() -> Array[RDUniform]:
	return [
		_buffer(0, _params, RenderingDevice.UNIFORM_TYPE_UNIFORM_BUFFER),
		_sampled(1, _tex.noise),
		_sampled(2, _tex.coverage),
		_sampled(3, _tex.flow),
	]


func _shadow_uniforms() -> Array[RDUniform]:
	var u := _style_uniforms()
	u.append(_image(9, _tex.shadow))
	return u


func _classify_uniforms(depth: RID) -> Array[RDUniform]:
	return [
		_buffer(0, _params, RenderingDevice.UNIFORM_TYPE_UNIFORM_BUFFER),
		_sampled(10, depth),
		_image(11, _tex.mask),
	]


func _trace_uniforms() -> Array[RDUniform]:
	var u := _style_uniforms()
	u.append(_sampled(4, _tex.shadow))
	u.append(_sampled(5, _tex.mask))
	u.append(_image(6, _tex.trace_color))
	u.append(_image(7, _tex.trace_depth))
	u.append(_buffer(8, _stats, RenderingDevice.UNIFORM_TYPE_STORAGE_BUFFER))
	return u


func _reconstruct_uniforms() -> Array[RDUniform]:
	var cur: RID = _tex["history_%d" % (_frame % 2)]
	var prev: RID = _tex["history_%d" % ((_frame + 1) % 2)]
	return [
		_buffer(0, _params, RenderingDevice.UNIFORM_TYPE_UNIFORM_BUFFER),
		_sampled(12, _tex.trace_color),
		_sampled(13, _tex.trace_depth),
		_sampled(14, prev),
		_image(15, cur),
		_image(16, _tex.output),
	]


# --- per-frame parameters -------------------------------------------------------------------------


func _write_params(scene: RenderSceneData, full: Vector2i) -> void:
	var t := scene.get_cam_transform()
	var proj := scene.get_cam_projection()
	var pos := t.origin + Vector3(0.0, PLANET_R, 0.0)
	var cam := [
		Vector4(pos.x, pos.y, pos.z, _frame / 60.0),
		_v4(t.basis.x, 1.0 / absf(proj.x.x)),
		_v4(t.basis.y, 1.0 / absf(proj.y.y)),
		_v4(-t.basis.z, 0.0),
	]
	if _prev.is_empty():
		_prev = cam
	var sun: Vector3 = settings.sun_dir
	var right := sun.cross(Vector3.FORWARD).normalized()
	var up := right.cross(sun).normalized()
	var plane := Vector3(pos.x, PLANET_R + L1_TOP, pos.z) + sun * 20000.0
	var offset := Vector2i.ZERO
	if _k == 2:
		offset = BAYER_2[_frame % 4]
	elif _k == 4:
		offset = BAYER_4[_frame % 16]
	var floats := PackedFloat32Array()
	for v: Vector4 in cam + _prev:
		floats.append_array(PackedFloat32Array([v.x, v.y, v.z, v.w]))
	floats.append_array(PackedFloat32Array([sun.x, sun.y, sun.z, settings.sun_intensity]))
	floats.append_array(PackedFloat32Array([plane.x, plane.y, plane.z, SHADOW_HALF]))
	floats.append_array(PackedFloat32Array([right.x, right.y, right.z, SHADOW_SIZE]))
	floats.append_array(PackedFloat32Array([up.x, up.y, up.z, settings.shadow_slices]))
	floats.append_array(PackedFloat32Array([_recon.x, _recon.y, _trace.x, _trace.y]))
	floats.append_array(PackedFloat32Array([full.x, full.y, _k, _frame]))
	floats.append_array(PackedFloat32Array([settings.exit, settings.cover, offset.x, offset.y]))
	var ints := PackedInt32Array(
		[
			settings.steps,
			settings.light,
			settings.light_mode,
			settings.rule,
			int(settings.skip),
			int(settings.flow),
			int(settings.horizon),
			int(settings.layer2),
			settings.ms,
			int(settings.noise_rgba),
			int(settings.geo),
			int(settings.stats),
		]
	)
	var bytes := floats.to_byte_array()
	bytes.append_array(ints.to_byte_array())
	_rd.buffer_update(_params, 0, bytes.size(), bytes)
	_prev = cam


func _v4(v: Vector3, w: float) -> Vector4:
	return Vector4(v.x, v.y, v.z, w)


func _stats_step() -> void:
	if not settings.stats:
		return
	if _frame == STATS_FROM:
		_rd.buffer_clear(_stats, 0, 16)
	elif _frame == STATS_TO:
		var data := _rd.buffer_get_data(_stats)
		stats_values = PackedInt64Array(
			[
				data.decode_u32(0),
				data.decode_u32(4),
				data.decode_u32(8),
				data.decode_u32(12),
				STATS_TO - STATS_FROM,
			]
		)

extends RefCounted
## Field probe (WT-031): the GPU side of the spike. Owns every texture, buffer and pipeline and
## runs the passes of one field step in the order of spec 5.2, on the main rendering device.
## The passes run on the render thread (called by probe_effect.gd or the pre-draw hook). The
## read-back diagnostics are called from `_process`, which is the same thread under the "Safe"
## thread model (E10) and would not be under "Separate".
## Pass groups sit inside timestamps named rheo:<group>:begin and :end, which
## `cargo xtask bench --scene` reads. Our own code. A test, never shipped.

const DIR := "res://tests/gpu/probes/field_probe/"
const GROUND_SIZE := 512
const MAX_DISTURBERS := 64
const FLAG_GAS := 1
const FLAG_HARD_WALLS := 2
const FLAG_WALL_MASK := 4
const FLAG_DOWNHILL := 8
const FLAG_CHEAP_FLOATERS := 16
const FLAG_FORCES_LATER := 32
const FORMATS := {
	"r16f": [RenderingDevice.DATA_FORMAT_R16_SFLOAT, 2],
	"rg16f": [RenderingDevice.DATA_FORMAT_R16G16_SFLOAT, 4],
	"rgba16f": [RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, 8],
	"r32f": [RenderingDevice.DATA_FORMAT_R32_SFLOAT, 4],
	"rg32f": [RenderingDevice.DATA_FORMAT_R32G32_SFLOAT, 8],
	"rgba32f": [RenderingDevice.DATA_FORMAT_R32G32B32A32_SFLOAT, 16],
	"rgba8": [RenderingDevice.DATA_FORMAT_R8G8B8A8_UNORM, 4],
}

## Set by probe.gd before the first frame: the derived settings (see probe.gd).
var settings: Dictionary = {}
## Set by probe.gd every frame: target origin in cells, disturbers, steps to run, phase suffix.
var frame: Dictionary = {}
## The MultiMesh buffer the floater pass writes (E12). Set by probe.gd, may stay invalid.
var multimesh_buffer: RID
## Filled at set-up: [name, width, height, bytes per texel].
var memory: Array = []
## Filled at set-up: one row per format of spec 5.3 with what this device supports.
var format_report: Array = []
var failure := ""
## Published textures, read by the materials through Texture2DRD.
var tex: Dictionary = {}
## Window origin in cells after the last step.
var origin := Vector2i.ZERO
var steps_run := 0

var _rd: RenderingDevice
var _shaders := {}
var _pipelines := {}
var _linear: RID
var _ubo := {}
var _disturbers: RID
var _floaters: RID
var _vel := {}
var _cur := {}
var _flags := 0


func setup() -> void:
	_rd = RenderingServer.get_rendering_device()
	if _rd == null:
		failure = "no main rendering device"
		return
	_check_formats()
	var vf: String = settings.fmt
	var kernels := [
		["inject", ""],
		["shift", vf],
		["shift", settings.press_fmt],
		["shift", "rgba8"],
		["ripples", vf],
		["advect", vf],
		["maccormack", vf],
		["vorticity", "curl"],
		["vorticity", "apply_" + vf],
		["divergence", ""],
		["pressure_rb", settings.press_fmt],
		["pressure_filter", "across"],
		["pressure_filter", "down"],
		["project", vf],
		["scalars", "dye"],
		["scalars", "gas_" + vf],
		["flood_flux", ""],
		["flood_depth", ""],
		["floaters", ""],
		["publish", ""],
	]
	for k: Array in kernels:
		_load_kernel(k[0], k[1])
	if failure != "":
		return
	var state := RDSamplerState.new()
	state.min_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	state.mag_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	_linear = _rd.sampler_create(state)
	_disturbers = _rd.storage_buffer_create(MAX_DISTURBERS * 32)
	_make_window()
	_make_gas()
	_make_flood()
	_make_floaters()
	origin = frame.get("origin", Vector2i.ZERO)


func free_all() -> void:
	if _rd == null:
		return
	var seen := {}
	var all: Array = tex.values() + _ubo.values() + _shaders.values()
	for rid: RID in all + [_linear, _disturbers, _floaters]:
		if rid.is_valid() and not seen.has(rid):
			seen[rid] = true
			_rd.free_rid(rid)


## Runs this frame's field work: `frame.steps` steps (each `reps` times when amplified).
func run_frame() -> void:
	if failure != "" or _rd == null:
		return
	var suffix: String = frame.get("phase", "")
	var steps: int = frame.get("steps", 0)
	_stamp("field_total" + suffix, true, true)
	for i in steps:
		var target: Vector2i = frame.origin
		var shift := target - origin if i == 0 else Vector2i.ZERO
		origin = target
		# With a folded shift the shift sits in the parameters, so the second repeat uploads
		# them once more with no shift; otherwise every repeat would shift again.
		var fold: bool = settings.shiftmode == "fold"
		var upload: bool = i == 0 or not settings.lean or (fold and i == 1)
		_step_window(shift, suffix, upload)
		_step_gas(suffix, upload)
		_step_flood(suffix, upload)
		_step_floaters(suffix)
		steps_run += 1
	_stamp("field_total" + suffix, false, true)


# --- the window ----------------------------------------------------------------------------------


func _step_window(shift: Vector2i, suffix: String, upload: bool) -> void:
	var on: Dictionary = settings.layers
	var n: int = settings.n
	var g := _groups(n, n)
	_flags = _wall_flags()
	if settings.downhill:
		_flags |= FLAG_DOWNHILL
	if settings.cheap:
		_flags |= FLAG_CHEAP_FLOATERS
	var fold: bool = settings.shiftmode == "fold"
	# One upload of the disturbers and one of the parameters per step. In copy mode the shift
	# travels in the shift kernel's push constant, so the parameters need no second upload.
	if upload:
		_rd.buffer_update(_disturbers, 0, frame.disturbers.size(), frame.disturbers)
		_write_ubo("window", shift if fold else Vector2i.ZERO)
	if on.shift:
		_begin("field_shift" + suffix)
		var scale: int = settings.pscale
		_shift_pressure(_groups(n / scale, n / scale), scale, shift)
		if not fold:
			_shift_pair("ripple", settings.fmt, g, shift)
			_shift_pair("vel", settings.fmt, g, shift)
			_shift_pair("dye", "rgba8", g, shift)
		_end("field_shift" + suffix)
	if on.inject:
		_begin("field_inject" + suffix)
		var u: Array[RDUniform] = [
			_params("window"),
			_buffer(2, _disturbers, RenderingDevice.UNIFORM_TYPE_STORAGE_BUFFER),
			_image(3, tex.input),
		]
		_run("inject", u, g)
		_end("field_inject" + suffix)
	if on.ripples:
		_begin("field_ripples" + suffix)
		var src: RID = tex["ripple_%d" % _cur.ripple]
		var dst: RID = tex["ripple_%d" % (1 - _cur.ripple)]
		var u: Array[RDUniform] = [
			_params("window"),
			_sampled(1, tex.ground),
			_sampled(2, src),
			_sampled(3, tex.input),
			_image(4, dst),
		]
		_run("ripples:" + settings.fmt, u, g)
		_cur.ripple = 1 - _cur.ripple
		_end("field_ripples" + suffix)
	if on.velocity:
		_flow("window", "field", suffix, tex["dye_%d" % _cur.dye], tex.input)
	if on.scalars:
		_begin("field_scalars" + suffix)
		var src: RID = tex["dye_%d" % _cur.dye]
		var dst: RID = tex["dye_%d" % (1 - _cur.dye)]
		var u: Array[RDUniform] = [
			_params("window"),
			_sampled(1, tex.ground),
			_sampled(2, _vel.window[_cur.window]),
			_sampled(3, src),
			_sampled(4, tex.input),
			_image(5, dst),
		]
		_run("scalars:dye", u, g)
		_cur.dye = 1 - _cur.dye
		_end("field_scalars" + suffix)
	if on.publish:
		_begin("field_publish" + suffix)
		var u: Array[RDUniform] = [
			_params("window"),
			_sampled(2, tex["ripple_%d" % _cur.ripple]),
			_sampled(3, _vel.window[_cur.window]),
			_sampled(4, tex["dye_%d" % _cur.dye]),
			_image(5, tex.pub),
			_image(6, tex.pub_dye),
		]
		_run("publish", u, g)
		_end("field_publish" + suffix)


## Advection, forces, pressure and projection of one flow domain ("window" or "gas").
func _flow(domain: String, group: String, suffix: String, scal: RID, input: RID) -> void:
	var gas := domain == "gas"
	var n: int = settings.gas_n if gas else settings.n
	var g := _groups(n, n)
	var vf: String = settings.fmt
	var ground: RID = tex.ground_none if gas else tex.ground
	var list: Array = _vel[domain]
	var old: RID = list[_cur[domain]]
	_begin(group + "_velocity" + suffix)
	var hat := _free_of(list, [old])
	var u: Array[RDUniform] = [
		_params(domain),
		_sampled(1, ground),
		_sampled(2, old),
		_sampled(3, input),
		_sampled(4, scal),
		_image(5, hat),
	]
	_run("advect:" + vf, u, g)
	var state := hat
	if settings.mac:
		var out := _free_of(list, [old, hat])
		u = [
			_params(domain),
			_sampled(1, ground),
			_sampled(2, old),
			_sampled(3, input),
			_sampled(4, scal),
			_sampled(5, hat),
			_image(6, out),
		]
		_run("maccormack:" + vf, u, g)
		state = out
	var scratch: RID = tex[domain + "_scratch"]
	if settings.vort:
		u = [_params(domain), _sampled(2, state), _image(3, scratch)]
		_run("vorticity:curl", u, g)
		var out := _free_of(list, [state])
		u = [_params(domain), _sampled(2, state), _sampled(3, scratch), _image(4, out)]
		_run("vorticity:apply_" + vf, u, g)
		state = out
	_end(group + "_velocity" + suffix)
	_begin(group + "_pressure" + suffix)
	var method: String = settings.pressure
	var scale: int = 1 if gas else settings.pscale
	var pg := _groups(n / scale, n / scale)
	var pressure: RID = tex[domain + "_pressure"]
	var div: RID = tex[domain + "_div"]
	if method != "none":
		var residual := 1 if method == "filter" else 0
		u = [_params(domain), _sampled(2, state), _sampled(3, pressure), _image(4, div)]
		_run("divergence", u, pg, PackedInt32Array([scale, residual, 0, 0]))
	if method == "rb":
		var pground: RID = ground if scale == 1 else tex.ground_half
		u = [_params(domain), _sampled(1, pground), _sampled(2, div), _image(3, pressure)]
		var half := Vector2i(ceili(n / scale / 16.0), pg.y)
		var iters: int = settings.gas_iters if gas else settings.iters
		for i in iters:
			_run("pressure_rb:" + settings.press_fmt, u, half, PackedInt32Array([0, scale, 0, 0]))
			_run("pressure_rb:" + settings.press_fmt, u, half, PackedInt32Array([1, scale, 0, 0]))
	elif method == "filter":
		var across: RID = tex[domain + "_across"]
		var push := PackedInt32Array([scale, 0, 0, 0])
		for i: int in settings.filter_passes:
			if i > 0:
				u = [_params(domain), _sampled(2, state), _sampled(3, pressure), _image(4, div)]
				_run("divergence", u, pg, PackedInt32Array([scale, 1, 0, 0]))
			u = [_params(domain), _sampled(2, div), _image(3, across)]
			_run("pressure_filter:across", u, pg, push)
			u = [_params(domain), _sampled(2, across), _image(3, pressure)]
			_run("pressure_filter:down", u, pg, push)
	var result := _free_of(list, [state])
	u = [
		_params(domain),
		_sampled(1, ground),
		_sampled(2, state),
		_sampled(3, pressure),
		_image(4, result),
	]
	_run("project:" + vf, u, g, PackedInt32Array([scale, 0, 0, 0]))
	_cur[domain] = list.find(result)
	_end(group + "_pressure" + suffix)


# --- gas, flood, floaters ------------------------------------------------------------------------


func _step_gas(suffix: String, upload: bool) -> void:
	if not settings.layers.gas:
		return
	var n: int = settings.gas_n
	if upload:
		_flags = FLAG_GAS
		_write_ubo("gas", Vector2i.ZERO)
	var scal: RID = tex["gas_scal_%d" % _cur.gas_scal]
	_flow("gas", "gas", suffix, scal, tex.zero)
	_begin("gas_scalars" + suffix)
	var dst: RID = tex["gas_scal_%d" % (1 - _cur.gas_scal)]
	var u: Array[RDUniform] = [
		_params("gas"),
		_sampled(1, tex.ground_none),
		_sampled(2, _vel.gas[_cur.gas]),
		_sampled(3, scal),
		_sampled(4, tex.zero),
		_image(5, dst),
	]
	_run("scalars:gas_" + settings.fmt, u, _groups(n, n))
	_cur.gas_scal = 1 - _cur.gas_scal
	# The card reads a texture that never changes its RID: the tile's own publish copy.
	u = [_params("gas"), _sampled(2, dst), _image(3, tex.gas_pub)]
	_run("shift:" + settings.fmt, u, _groups(n, n), PackedInt32Array([1, 0, 0, 0]))
	_end("gas_scalars" + suffix)


func _step_flood(suffix: String, upload: bool) -> void:
	if not settings.layers.flood:
		return
	var n: int = settings.flood_n
	if upload:
		_flags = FLAG_HARD_WALLS
		_write_ubo("flood", Vector2i.ZERO)
	_begin("field_flood" + suffix)
	for i: int in settings.flood_sub:
		var src: RID = tex["flux_%d" % _cur.flux]
		var dst: RID = tex["flux_%d" % (1 - _cur.flux)]
		var u: Array[RDUniform] = [
			_params("flood"),
			_sampled(1, tex.flood_ground),
			_sampled(2, tex.flood_depth),
			_sampled(3, src),
			_image(4, dst),
		]
		_run("flood_flux", u, _groups(n, n))
		u = [_params("flood"), _sampled(2, dst), _image(3, tex.flood_depth)]
		_run("flood_depth", u, _groups(n, n))
		_cur.flux = 1 - _cur.flux
	_end("field_flood" + suffix)


func _step_floaters(suffix: String) -> void:
	if not settings.layers.floaters or not multimesh_buffer.is_valid():
		return
	_begin("field_floaters" + suffix)
	var u: Array[RDUniform] = [
		_params("window"),
		_sampled(1, tex.ground),
		_sampled(2, tex.pub),
		_buffer(3, _floaters, RenderingDevice.UNIFORM_TYPE_STORAGE_BUFFER),
		_buffer(4, multimesh_buffer, RenderingDevice.UNIFORM_TYPE_STORAGE_BUFFER),
	]
	var count: int = settings.floaters
	_run("floaters", u, Vector2i(ceili(count / 64.0), 1))
	_end("field_floaters" + suffix)


# --- diagnostics (never inside a timed run) ------------------------------------------------------


## The divergence of the window's (or the gas tile's) velocity, per fine cell.
func read_divergence(domain: String) -> PackedFloat32Array:
	var n: int = settings.gas_n if domain == "gas" else settings.n
	_flags = 0
	_write_ubo(domain, Vector2i.ZERO)
	var u: Array[RDUniform] = [
		_params(domain),
		_sampled(2, _vel[domain][_cur[domain]]),
		_sampled(3, tex[domain + "_pressure"]),
		_image(4, tex[domain + "_scratch"]),
	]
	_run("divergence", u, _groups(n, n), PackedInt32Array([1, 0, 0, 0]))
	return _rd.texture_get_data(tex[domain + "_scratch"], 0).to_float32_array()


## A layer as floats: "ripple", "vel", "gas" and "gas_vel" give 2 per cell, "dye" and "input" 4,
## "flood" 1.
func read_layer(layer: String) -> PackedFloat32Array:
	var n: int = settings.n
	var gas_n: int = settings.gas_n
	var pairs := {
		"ripple": [tex["ripple_%d" % _cur.ripple], n],
		"vel": [_vel.window[_cur.window], n],
		"gas_vel": [_vel.gas[_cur.gas], gas_n],
		"gas": [tex["gas_scal_%d" % _cur.gas_scal], gas_n],
	}
	var out := PackedFloat32Array()
	if pairs.has(layer):
		out = _read_pair(pairs[layer][0], pairs[layer][1])
	elif layer == "dye":
		var bytes := _rd.texture_get_data(tex["dye_%d" % _cur.dye], 0)
		out.resize(bytes.size())
		for i in bytes.size():
			out[i] = bytes[i] / 255.0
	elif layer == "input":
		var data := _rd.texture_get_data(tex.input, 0)
		var image := Image.create_from_data(n, n, false, Image.FORMAT_RGBAH, data)
		image.convert(Image.FORMAT_RGBAF)
		out = image.get_data().to_float32_array()
	else:
		out = _rd.texture_get_data(tex.flood_depth, 0).to_float32_array()
	return out


func _read_pair(rid: RID, n: int) -> PackedFloat32Array:
	var data := _rd.texture_get_data(rid, 0)
	if settings.fmt == "rg32f":
		return data.to_float32_array()
	var image := Image.create_from_data(n, n, false, Image.FORMAT_RGH, data)
	image.convert(Image.FORMAT_RGF)
	return image.get_data().to_float32_array()


# --- set-up --------------------------------------------------------------------------------------


func _check_formats() -> void:
	var usage := (
		RenderingDevice.TEXTURE_USAGE_SAMPLING_BIT | RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
	)
	for key: String in FORMATS:
		var format: int = FORMATS[key][0]
		var storage := _rd.texture_is_format_supported_for_usage(format, usage)
		var linear := _rd.sampler_is_format_supported_for_filter(
			format, RenderingDevice.SAMPLER_FILTER_LINEAR
		)
		format_report.append([key, storage, linear])
		if not storage:
			failure = "format %s is not a sampled storage image on this device" % key


func _load_kernel(file: String, version: String) -> void:
	var source := load(DIR + file + ".glsl") as RDShaderFile
	var spirv := source.get_spirv(StringName(version))
	var key := file if version == "" else file + ":" + version
	if spirv == null or spirv.compile_error_compute != "":
		failure = (
			"%s: %s" % [key, "no such version" if spirv == null else spirv.compile_error_compute]
		)
		return
	_shaders[key] = _rd.shader_create_from_spirv(spirv, "field_probe_" + key)
	_pipelines[key] = _rd.compute_pipeline_create(_shaders[key])
	var made: bool = _shaders[key].is_valid() and _pipelines[key].is_valid()
	if not made or not _rd.compute_pipeline_is_valid(_pipelines[key]):
		failure = "%s: pipeline is not valid" % key


func _make_window() -> void:
	var n: int = settings.n
	var vf: String = settings.fmt
	var scale: int = settings.pscale
	_texture("ground", GROUND_SIZE, GROUND_SIZE, "rg32f", settings.ground_data)
	_texture("ground_half", GROUND_SIZE / 2, GROUND_SIZE / 2, "rg32f", settings.ground_half_data)
	_texture("ground_none", 1, 1, "rg32f")
	_texture("zero", 1, 1, "rgba16f")
	_texture("input", n, n, "rgba16f")
	_texture("ripple_0", n, n, vf)
	_texture("ripple_1", n, n, vf)
	_texture("dye_0", n, n, "rgba8")
	_texture("dye_1", n, n, "rgba8")
	_texture("pub", n, n, "rgba16f")
	_texture("pub_dye", n, n, "rgba8")
	_make_flow("window", n, scale, settings.press_fmt)
	_texture("window_pressure_spare", n / scale, n / scale, settings.press_fmt)
	_cur.ripple = 0
	_cur.dye = 0
	_ubo.window = _rd.uniform_buffer_create(192)


func _make_flow(domain: String, n: int, scale: int, press_fmt: String) -> void:
	var vf: String = settings.fmt
	var list: Array = []
	for i in 3 if settings.mac else 2:
		var key := "%s_vel_%d" % [domain, i] if domain != "window" else "vel_%d" % i
		_texture(key, n, n, vf)
		list.append(tex[key])
	_vel[domain] = list
	_cur[domain] = 0
	_texture(domain + "_pressure", n / scale, n / scale, press_fmt)
	_texture(domain + "_div", n / scale, n / scale, "r32f")
	_texture(domain + "_scratch", n, n, "r32f")
	if settings.pressure == "filter":
		_texture(domain + "_across", n / scale, n / scale, "r32f")


func _make_gas() -> void:
	var n: int = settings.gas_n
	_make_flow("gas", n, 1, "r32f")
	_texture("gas_scal_0", n, n, settings.fmt)
	_texture("gas_scal_1", n, n, settings.fmt)
	_texture("gas_pub", n, n, settings.fmt)
	_cur.gas_scal = 0
	_ubo.gas = _rd.uniform_buffer_create(192)


func _make_flood() -> void:
	var n: int = settings.flood_n
	_texture("flood_ground", n, n, "rg32f", settings.flood_ground_data)
	_texture("flood_depth", n, n, "r32f")
	_texture("flux_0", n, n, "rgba32f")
	_texture("flux_1", n, n, "rgba32f")
	_cur.flux = 0
	_ubo.flood = _rd.uniform_buffer_create(192)


func _make_floaters() -> void:
	var data: PackedByteArray = settings.floater_data
	_floaters = _rd.storage_buffer_create(data.size(), data)


func _texture(key: String, w: int, h: int, fmt: String, data := PackedByteArray()) -> void:
	var tf := RDTextureFormat.new()
	tf.format = FORMATS[fmt][0]
	tf.width = w
	tf.height = h
	tf.usage_bits = (
		RenderingDevice.TEXTURE_USAGE_SAMPLING_BIT
		| RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
		| RenderingDevice.TEXTURE_USAGE_CAN_UPDATE_BIT
		| RenderingDevice.TEXTURE_USAGE_CAN_COPY_FROM_BIT
		| RenderingDevice.TEXTURE_USAGE_CAN_COPY_TO_BIT
	)
	var bytes: int = FORMATS[fmt][1]
	if data.is_empty():
		data.resize(w * h * bytes)
	tex[key] = _rd.texture_create(tf, RDTextureView.new(), [data])
	if w > 1 and not key.begins_with("ground"):
		memory.append([key, w, h, bytes])


# --- parameters ----------------------------------------------------------------------------------


func _wall_flags() -> int:
	match settings.walls:
		"hard":
			return FLAG_HARD_WALLS
		"mask":
			return FLAG_WALL_MASK
	return 0


func _write_ubo(domain: String, shift: Vector2i) -> void:
	var s: Dictionary = settings
	var n: int = s.n
	var ground_mask := GROUND_SIZE - 1
	var world := origin
	var flags := _flags
	var dt: float = s.dt
	var cell: float = s.cell
	var emit := Vector4.ZERO
	if domain == "gas":
		n = s.gas_n
		ground_mask = 0
		world = Vector2i.ZERO
		cell = s.gas_cell
		emit = Vector4(n * 0.5, n * 0.12, n * 0.06, s.gas_rate)
	elif domain == "flood":
		n = s.flood_n
		ground_mask = n - 1
		world = Vector2i.ZERO
		cell = s.flood_cell
		emit = Vector4(n * 0.3, n * 0.7, n * 0.05, s.flood_rate)
	if s.mac and domain != "flood":
		flags |= FLAG_FORCES_LATER
	var courant := minf(s.wave_speed * dt / cell, 0.5)
	var sub: float = dt / s.flood_sub
	var taps: PackedFloat32Array = s.filter_taps
	var bytes := (
		PackedInt32Array([n, n, shift.x, shift.y, world.x, world.y, ground_mask, flags])
		. to_byte_array()
	)
	var floats := PackedFloat32Array(
		[
			dt,
			cell,
			1.0 / cell,
			steps_run,
			courant * courant,
			s.ripple_keep,
			s.impulse,
			8.0,
			s.vel_keep,
			s.dye_keep,
			s.downhill_accel,
			s.wall_damp,
			s.gas_lift,
			s.gas_weight,
			s.gas_keep,
			s.heat_keep,
			emit.x,
			emit.y,
			emit.z,
			emit.w,
			9.81 * cell * cell * sub / cell,
			sub / (cell * cell),
			s.flux_keep,
			0.001,
			s.omega,
			s.leak,
			s.filter_gain,
			s.vort_gain,
		]
	)
	bytes.append_array(floats.to_byte_array())
	var disturbers: int = frame.get("count", 0)
	bytes.append_array(PackedInt32Array([disturbers, s.floaters, s.filter_r, 0]).to_byte_array())
	bytes.append_array(taps.to_byte_array())
	_rd.buffer_update(_ubo[domain], 0, bytes.size(), bytes)


func _shift_pair(layer: String, fmt: String, groups: Vector2i, shift: Vector2i) -> void:
	var list: Array = _vel.window
	var src: RID
	var dst: RID
	if layer == "vel":
		src = list[_cur.window]
		dst = _free_of(list, [src])
		_cur.window = list.find(dst)
	else:
		src = tex["%s_%d" % [layer, _cur[layer]]]
		dst = tex["%s_%d" % [layer, 1 - _cur[layer]]]
		_cur[layer] = 1 - _cur[layer]
	var u: Array[RDUniform] = [_params("window"), _sampled(2, src), _image(3, dst)]
	_run("shift:" + fmt, u, groups, PackedInt32Array([1, 0, shift.x, shift.y]))


## Pressure is relaxed in place, so it has one texture and a spare that only the shift uses.
func _shift_pressure(groups: Vector2i, scale: int, shift: Vector2i) -> void:
	var spare: RID = tex.window_pressure_spare
	var u: Array[RDUniform] = [
		_params("window"), _sampled(2, tex.window_pressure), _image(3, spare)
	]
	var push := PackedInt32Array([scale, 0, shift.x, shift.y])
	_run("shift:" + settings.press_fmt, u, groups, push)
	tex.window_pressure_spare = tex.window_pressure
	tex.window_pressure = spare


# --- small helpers -------------------------------------------------------------------------------


func _run(
	kernel: String, uniforms: Array[RDUniform], groups: Vector2i, push := PackedInt32Array()
) -> void:
	var uset := UniformSetCacheRD.get_cache(_shaders[kernel], 0, uniforms)
	if not uset.is_valid():
		failure = "%s: no uniform set at step %d" % [kernel, steps_run]
		return
	var list := _rd.compute_list_begin()
	_rd.compute_list_bind_compute_pipeline(list, _pipelines[kernel])
	_rd.compute_list_bind_uniform_set(list, uset, 0)
	if not push.is_empty():
		var bytes := push.to_byte_array()
		_rd.compute_list_set_push_constant(list, bytes, bytes.size())
	_rd.compute_list_dispatch(list, groups.x, groups.y, 1)
	_rd.compute_list_end()


func _groups(w: int, h: int) -> Vector2i:
	return Vector2i(ceili(w / 8.0), ceili(h / 8.0))


func _free_of(list: Array, used: Array) -> RID:
	for rid: RID in list:
		if not used.has(rid):
			return rid
	return RID()


func _begin(group: String) -> void:
	_stamp(group, true, false)


func _end(group: String) -> void:
	_stamp(group, false, false)


func _stamp(group: String, begin: bool, total: bool) -> void:
	var timed: String = settings.timed
	var wanted := timed == "all" or group.begins_with(timed) or (total and timed != "none")
	if wanted:
		_rd.capture_timestamp("rheo:%s:%s" % [group, "begin" if begin else "end"])


func _params(domain: String) -> RDUniform:
	return _buffer(0, _ubo[domain], RenderingDevice.UNIFORM_TYPE_UNIFORM_BUFFER)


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

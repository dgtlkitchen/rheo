extends RefCounted
## Field probe (WT-031): the synthetic inputs (ground maps, floater seeds) and the diagnostics
## that read the field back: divergence left after a step, the leak through a wall, whether
## marks stay fixed in the world, how even the injection is, and the flood's water volume.
## Readbacks stall the device, so a diagnostic run is never a timed run. A test, never shipped.

const GROUND := 512
const DIV_STEPS := [1, 2, 3, 5, 10, 20, 30, 60, 120, 240]

var sim: RefCounted
var settings: Dictionary = {}
var results := {}

var _last_step := -1


## The world's ground map as rg32f bytes (height in m, wall flag), full and half resolution.
## "street": kerbs one cell thick along the path and benches two cells thick.
## "kerb1", "kerb2": one wall across the whole window, one or two cells thick, 4 m ahead.
## "slope": an 8 % slope along x.
static func ground(kind: String, cell: float) -> Array:
	var data := PackedFloat32Array()
	data.resize(GROUND * GROUND * 2)
	if kind == "street":
		var kerb := roundi(5.0 / cell)
		for x in GROUND:
			_wall(data, x, kerb)
			_wall(data, x, -kerb)
		var bench := roundi(3.0 / cell)
		for start in range(0, GROUND, 64):
			for x in range(start, start + 8):
				_wall(data, x, bench)
				_wall(data, x, bench + 1)
	elif kind.begins_with("kerb"):
		var at := roundi(4.0 / cell)
		for z in GROUND:
			for t in int(kind.right(1)):
				_wall(data, at + t, z)
	elif kind == "slope":
		for z in GROUND:
			for x in range(-GROUND / 2, GROUND / 2):
				data[((z & (GROUND - 1)) * GROUND + (x & (GROUND - 1))) * 2] = -0.08 * x * cell
	var half := GROUND / 2
	var coarse := PackedFloat32Array()
	coarse.resize(half * half * 2)
	for z in half:
		for x in half:
			var height := 0.0
			var wall := 0.0
			for o: Vector2i in [Vector2i(0, 0), Vector2i(1, 0), Vector2i(0, 1), Vector2i(1, 1)]:
				var i := ((2 * z + o.y) * GROUND + 2 * x + o.x) * 2
				height += data[i] * 0.25
				wall = maxf(wall, data[i + 1])
			coarse[(z * half + x) * 2] = height
			coarse[(z * half + x) * 2 + 1] = wall
	return [data.to_byte_array(), coarse.to_byte_array()]


## A flood patch's ground: a shallow tilted bowl with a wall around it.
static func flood_ground(n: int, cell: float) -> PackedByteArray:
	var data := PackedFloat32Array()
	data.resize(n * n * 2)
	for z in n:
		for x in n:
			var off := Vector2(x - n * 0.5, z - n * 0.5) / (n * 0.5)
			var i := (z * n + x) * 2
			data[i] = 0.5 * off.length_squared() + 0.02 * x * cell
			data[i + 1] = 1.0 if (x == 0 or z == 0 or x == n - 1 or z == n - 1) else 0.0
	return data.to_byte_array()


## Floaters as 12 floats each: position and radius, velocity and density, spin.
static func floater_seed(count: int) -> PackedByteArray:
	var data := PackedFloat32Array()
	data.resize(maxi(count, 1) * 12)
	for i in count:
		var a := fposmod(i * 0.6180339, 1.0)
		var b := fposmod(i * 0.7548776, 1.0)
		var o := i * 12
		data[o] = -6.0 + a * 14.0
		data[o + 1] = 0.4
		data[o + 2] = (b * 2.0 - 1.0) * 4.5
		data[o + 3] = 0.08 + 0.1 * fposmod(i * 0.371, 1.0)
		data[o + 7] = 0.3 + 0.5 * fposmod(i * 0.529, 1.0)
	return data.to_byte_array()


static func _wall(data: PackedFloat32Array, x: int, z: int) -> void:
	data[((z & (GROUND - 1)) * GROUND + (x & (GROUND - 1))) * 2 + 1] = 1.0


## Called once per frame, after the last frame's field work has run.
func after_frame(frame: int, kind: String) -> void:
	if kind == "none" or sim.steps_run == _last_step or not sim.tex.has("pub"):
		return
	_last_step = sim.steps_run
	var step: int = sim.steps_run
	for part in kind.split("+"):
		match part:
			"div":
				if DIV_STEPS.has(step):
					_append("div", [step] + _norms(sim.read_divergence("window")))
					if settings.layers.gas:
						_append("gas_div", [step] + _norms(sim.read_divergence("gas")))
			"leak":
				if step in [30, 60, 120, 240]:
					_append("leak", _leak(step))
			"marks":
				if step in [14, 20, 40, 50]:
					_append("marks", _marks(step))
			"inject":
				if step >= 20 and step < 140:
					_inject()
			"flood":
				if step % 30 == 0:
					_append("flood", _flood(step))
			"wake":
				if frame in [300, 600]:
					_append("wake", _wake(frame))


## Saves the middle of the window as an image, walls in red: "dye" (density), "vel" (speed,
## white at 2 m/s), "ripple" (height around grey) or "both" (dye beside speed). `crop` is the
## side of the saved square in cells.
func save_layer(path: String, layer: String, crop: int) -> void:
	var n: int = settings.n
	crop = clampi(crop, 8, n)
	var first := (n - crop) / 2
	var parts: Array = ["dye", "vel"] if layer == "both" else [layer]
	var image := Image.create(crop * parts.size(), crop, false, Image.FORMAT_RGB8)
	for part: int in parts.size():
		var values: PackedFloat32Array = sim.read_layer(parts[part])
		var per: int = values.size() / (n * n)
		for z in crop:
			for x in crop:
				var i: int = ((z + first) * n + x + first) * per
				var colour := Color.BLACK
				match parts[part]:
					"dye":
						var v: float = values[i + 3] * 3.0
						colour = Color(v, v * 0.85, v * 0.55)
					"vel":
						var v := Vector2(values[i], values[i + 1]).length() * 0.5
						colour = Color(v * 0.6, v * 0.9, v)
					_:
						var v: float = 0.5 + values[i] * 10.0
						colour = Color(v, v, v)
				if _is_wall(x + first, z + first):
					colour = Color(0.9, 0.1, 0.1)
				image.set_pixel(part * crop + x, z, colour)
	var scale := maxi(768 / crop, 1)
	image.resize(image.get_width() * scale, crop * scale, Image.INTERPOLATE_NEAREST)
	image.save_png(path)


func _append(key: String, row: Variant) -> void:
	if not results.has(key):
		results[key] = []
	results[key].append(row)


func _is_wall(x: int, z: int) -> bool:
	var floats: PackedFloat32Array = settings.ground_floats
	var wx: int = (x + sim.origin.x) & (GROUND - 1)
	var wz: int = (z + sim.origin.y) & (GROUND - 1)
	return floats[(wz * GROUND + wx) * 2 + 1] > 0.5


## [rms, max] of a field of floats.
func _norms(values: PackedFloat32Array) -> Array:
	var sum := 0.0
	var worst := 0.0
	for v in values:
		sum += v * v
		worst = maxf(worst, absf(v))
	return [sqrt(sum / maxi(values.size(), 1)), worst]


## The flow and the dye on both sides of the wall of ground "kerb1" or "kerb2".
func _leak(step: int) -> Dictionary:
	var n: int = settings.n
	var wall_x: int = roundi(4.0 / settings.cell) - sim.origin.x
	var vel: PackedFloat32Array = sim.read_layer("vel")
	var dye: PackedFloat32Array = sim.read_layer("dye")
	var energy := [0.0, 0.0]
	var fastest := [0.0, 0.0]
	var mass := [0.0, 0.0]
	for z in n:
		for x in n:
			if x >= wall_x - 1 and x <= wall_x + 3:
				continue
			var side := 0 if x < wall_x else 1
			var i := z * n + x
			var speed2: float = vel[i * 2] * vel[i * 2] + vel[i * 2 + 1] * vel[i * 2 + 1]
			energy[side] += speed2
			fastest[side] = maxf(fastest[side], speed2)
			mass[side] += dye[i * 4 + 3]
	return {
		"step": step,
		"energy_behind_over_front": energy[1] / maxf(energy[0], 1e-12),
		"speed_front_max": sqrt(fastest[0]),
		"speed_behind_max": sqrt(fastest[1]),
		"dye_behind_share": mass[1] / maxf(mass[0] + mass[1], 1e-12),
		"dye_total": mass[0] + mass[1],
	}


## Where the dye marks are in the world, and how much dye they hold.
func _marks(step: int) -> Dictionary:
	var n: int = settings.n
	var dye: PackedFloat32Array = sim.read_layer("dye")
	var mass := 0.0
	var peak := 0.0
	var centre := Vector2.ZERO
	var cells := 0
	for z in n:
		for x in n:
			var v: float = dye[(z * n + x) * 4 + 3]
			if v <= 0.0:
				continue
			mass += v
			peak = maxf(peak, v)
			cells += 1
			centre += Vector2(x + sim.origin.x + 0.5, z + sim.origin.y + 0.5) * v
	centre = centre / maxf(mass, 1e-12) * settings.cell
	return {
		"step": step,
		"origin": [sim.origin.x, sim.origin.y],
		"centre_x_m": centre.x,
		"centre_z_m": centre.y,
		"mass": mass,
		"peak": peak,
		"cells": cells,
	}


## The sum of the injected ripple impulse per step: it should not depend on where inside a
## cell the disturber is.
func _inject() -> void:
	var values: PackedFloat32Array = sim.read_layer("input")
	var sum := 0.0
	for i in range(0, values.size(), 4):
		sum += values[i]
	_append("inject_sums", sum)
	var sums: Array = results.inject_sums
	var mean := 0.0
	for v: float in sums:
		mean += v / sums.size()
	var spread := 0.0
	for v: float in sums:
		spread += (v - mean) * (v - mean) / sums.size()
	results.inject = {"steps": sums.size(), "mean": mean, "variation": sqrt(spread) / mean}


func _flood(step: int) -> Dictionary:
	var depth: PackedFloat32Array = sim.read_layer("flood")
	var volume := 0.0
	var deepest := 0.0
	var wet := 0
	for d in depth:
		volume += d
		deepest = maxf(deepest, d)
		wet += 1 if d > 0.001 else 0
	var area: float = settings.flood_cell * settings.flood_cell
	return {"step": step, "volume_m3": volume * area, "deepest_m": deepest, "wet_cells": wet}


## The ripple height (rms per metre) along the path behind and ahead of the anchor.
func _wake(frame: int) -> Dictionary:
	var n: int = settings.n
	var cell: float = settings.cell
	var ripple: PackedFloat32Array = sim.read_layer("ripple")
	var anchor_x: float = settings.speed * frame / 60.0
	var bins := {}
	for z in n:
		for x in n:
			var h: float = ripple[(z * n + x) * 2]
			var metre := floori((x + sim.origin.x + 0.5) * cell - anchor_x)
			if not bins.has(metre):
				bins[metre] = [0.0, 0]
			bins[metre][0] += h * h
			bins[metre][1] += 1
	var profile := {}
	var keys := bins.keys()
	keys.sort()
	for metre: int in keys:
		profile[str(metre)] = sqrt(bins[metre][0] / bins[metre][1])
	return {"frame": frame, "rms_height_by_metre_from_anchor": profile}

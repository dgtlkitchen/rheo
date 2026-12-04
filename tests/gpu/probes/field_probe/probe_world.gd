extends Node
## Field probe (WT-031): the drawn side of the spike. Builds the 1280×800 viewport, the camera
## that carries the field's CompositorEffect, and the readers: a water surface, an opaque wet
## ground, a particle shader, floaters in a MultiMesh and the gas card. Each reader gets the
## field through Texture2DRD (E6). A test, never shipped.

const DIR := "res://tests/gpu/probes/field_probe/"

var _viewport: SubViewport
var _camera: Camera3D
var _s := {}
var _raw := {}
var _materials: Array[ShaderMaterial] = []
var _readers := {}
var _particles_material: ShaderMaterial
var _card: MeshInstance3D
var _card_material: ShaderMaterial
var _flood_material: ShaderMaterial
var _multimesh: MultiMesh
var _textures := {}
var _shown := false


func build(
	host: Node, settings: Dictionary, raw: Dictionary, effect: CompositorEffect, size: Vector2i
) -> void:
	_s = settings
	_raw = raw
	host.add_child(self)
	_viewport = SubViewport.new()
	_viewport.size = size
	_viewport.own_world_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	_viewport.msaa_3d = Viewport.MSAA_DISABLED
	_viewport.use_taa = false
	add_child(_viewport)
	_camera = Camera3D.new()
	_camera.fov = 70.0
	_camera.near = 0.1
	_camera.far = 800.0
	var compositor := Compositor.new()
	compositor.compositor_effects = [effect]
	_camera.compositor = compositor
	_viewport.add_child(_camera)
	_camera.make_current()
	var rect := TextureRect.new()
	rect.texture = _viewport.get_texture()
	rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	rect.stretch_mode = TextureRect.STRETCH_SCALE
	host.add_child(rect)
	RenderingServer.viewport_set_measure_render_time(_viewport.get_viewport_rid(), true)
	for key: String in ["pub", "pub_dye", "gas_pub", "flood_depth"]:
		_textures[key] = Texture2DRD.new()
	_build_sky()
	_readers.ground = _plane("wet_ground", 0.0)
	_readers.water = _plane("water" if raw.get("refract", "1") == "1" else "water_plain", 0.05)
	_readers.particles = _build_particles()
	_readers.floaters = _build_floaters()
	_readers.card = _build_card()
	# Hidden until `bind` gives the materials their textures.
	for key: String in _readers:
		_readers[key].visible = false


## Points the Texture2DRDs at the field's textures once the GPU side exists. Returns the
## MultiMesh buffer on the rendering device, which the floater pass writes (E12).
func bind(sim: RefCounted) -> RID:
	for key: String in _textures:
		_textures[key].texture_rd_rid = sim.tex[key]
	return RenderingServer.multimesh_get_buffer_rd_rid(_multimesh.get_rid())


## Gives the materials their textures and shows the readers, one frame after `bind`.
## Known and harmless [unverified cause]: on Godot 4.7.2 each material logs one "Texture
## (binding: 1) is not a valid texture" error in the frame it first gets a Texture2DRD, then
## draws correctly from the next frame on. The order and the delay do not change it.
func show_readers() -> void:
	for material in _materials:
		material.set_shader_parameter(&"field_pub", _textures.pub)
		material.set_shader_parameter(&"field_dye", _textures.pub_dye)
	_card_material.set_shader_parameter(&"gas_tex", _textures.gas_pub)
	if _flood_material != null:
		_flood_material.set_shader_parameter(&"flood_depth", _textures.flood_depth)
	var wanted: PackedStringArray = _raw.readers.split("+")
	for key: String in _readers:
		_readers[key].visible = wanted.has(key)
	_shown = true


## Before the field's textures are freed: the Texture2DRDs let go of them.
func unbind() -> void:
	for key: String in _textures:
		_textures[key].texture_rd_rid = RID()


func update(frame: int, anchor: Vector2, origin: Vector2i, fraction: float, phase: String) -> void:
	var cell: float = _s.cell
	var width: float = _s.n * cell
	var window := Vector4(origin.x * cell, origin.y * cell, 1.0 / width, _s.n)
	var time := Vector2(fraction, frame / 60.0)
	for material in _materials:
		material.set_shader_parameter(&"field_window", window)
		material.set_shader_parameter(&"field_time", time)
	var at := Vector3(anchor.x, 0.0, anchor.y)
	_particles_material.set_shader_parameter(&"anchor", at)
	_readers.particles.position = at
	if _raw.cam == "top":
		_camera.position = at + Vector3(0.0, 14.0, 0.0)
		_camera.rotation = Vector3(-PI * 0.5, -PI * 0.5, 0.0)
	else:
		_camera.position = at + Vector3(-6.0, 2.2, 0.0)
		_camera.look_at(at + Vector3(9.0, 0.0, 0.0), Vector3.UP)
	_place_card()
	if _shown and _raw.ab != "none" and _raw.ab != "reps":
		for key: String in _raw.ab.split("+"):
			_readers[key].visible = phase == "b"


func gpu_ms() -> float:
	return RenderingServer.viewport_get_measured_render_time_gpu(_viewport.get_viewport_rid())


## The share of the ground that the camera sees within `reach` metres and that lies inside the
## window: what a lead of the window buys (spec 5.5).
func coverage(origin: Vector2i, reach: float) -> float:
	var cell: float = _s.cell
	var width: float = _s.n * cell
	var window := Rect2(Vector2(origin) * cell, Vector2(width, width))
	var seen := 0
	var inside := 0
	for y in 200:
		for x in 16:
			var at := Vector2((x + 0.5) / 16.0, (y + 0.5) / 200.0) * Vector2(_viewport.size)
			var from := _camera.project_ray_origin(at)
			var dir := _camera.project_ray_normal(at)
			if dir.y > -0.001:
				continue
			var hit := from - dir * (from.y / dir.y)
			if from.distance_to(hit) > reach:
				continue
			seen += 1
			inside += 1 if window.has_point(Vector2(hit.x, hit.z)) else 0
	return float(inside) / maxi(seen, 1)


func save_view(path: String) -> void:
	_viewport.get_texture().get_image().save_png(path)


# --- building ------------------------------------------------------------------------------------


func _build_sky() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	var sky := Sky.new()
	sky.sky_material = ProceduralSkyMaterial.new()
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	_viewport.add_child(world_env)
	var light := DirectionalLight3D.new()
	light.rotation = Vector3(-0.9, 0.6, 0.0)
	light.shadow_enabled = false
	_viewport.add_child(light)
	# Something to refract and to stand in the water: posts along the path.
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	var box := BoxMesh.new()
	box.size = Vector3(0.3, 1.2, 0.3)
	mm.mesh = box
	mm.instance_count = 400
	for i in mm.instance_count:
		var side := 1.0 if i % 2 == 0 else -1.0
		mm.set_instance_transform(i, Transform3D(Basis(), Vector3(i * 4.0, 0.6, side * 5.2)))
	var posts := MultiMeshInstance3D.new()
	posts.multimesh = mm
	_viewport.add_child(posts)


func _field_material(shader: String) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(DIR + shader + ".gdshader")
	_materials.append(material)
	return material


func _plane(shader: String, height: float) -> MeshInstance3D:
	var mesh := PlaneMesh.new()
	mesh.size = Vector2(4000.0, 400.0)
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = Vector3(1900.0, height, 0.0)
	var material := _field_material(shader)
	if shader.begins_with("water") and _s.layers.flood:
		var width: float = _s.flood_n * _s.flood_cell
		_flood_material = material
		material.set_shader_parameter(&"flood_rect", Vector4(-4.0, -width * 0.5, 1.0 / width, 1.0))
	node.material_override = material
	_viewport.add_child(node)
	return node


func _build_particles() -> GPUParticles3D:
	var node := GPUParticles3D.new()
	node.amount = int(_raw.get("flecks", "4096"))
	node.lifetime = 6.0
	node.explosiveness = 0.0
	node.local_coords = false
	node.fixed_fps = 0
	node.interpolate = false
	node.visibility_aabb = AABB(Vector3(-40, -2, -40), Vector3(80, 4, 80))
	_particles_material = _field_material("particles")
	node.process_material = _particles_material
	var quad := QuadMesh.new()
	quad.size = Vector2(0.07, 0.07)
	var look := StandardMaterial3D.new()
	look.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	look.billboard_mode = BaseMaterial3D.BILLBOARD_ENABLED
	look.vertex_color_use_as_albedo = true
	look.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	quad.material = look
	node.draw_pass_1 = quad
	_viewport.add_child(node)
	return node


func _build_floaters() -> MultiMeshInstance3D:
	_multimesh = MultiMesh.new()
	_multimesh.transform_format = MultiMesh.TRANSFORM_3D
	_multimesh.mesh = BoxMesh.new()
	_multimesh.instance_count = _s.floaters
	for i in _multimesh.instance_count:
		_multimesh.set_instance_transform(i, Transform3D(Basis(), Vector3(0.0, -50.0, 0.0)))
	var node := MultiMeshInstance3D.new()
	node.multimesh = _multimesh
	node.custom_aabb = AABB(Vector3(-4000, -50, -400), Vector3(8000, 100, 800))
	var look := StandardMaterial3D.new()
	look.albedo_color = Color(0.9, 0.55, 0.15)
	node.material_override = look
	_viewport.add_child(node)
	return node


func _build_card() -> MeshInstance3D:
	_card = MeshInstance3D.new()
	_card.mesh = QuadMesh.new()
	_card_material = ShaderMaterial.new()
	_card_material.shader = load(DIR + "smoke_card.gdshader")
	_card_material.set_shader_parameter(&"march_steps", int(_raw.csteps))
	_card_material.set_shader_parameter(&"light_steps", int(_raw.lsteps))
	_card.material_override = _card_material
	_viewport.add_child(_card)
	return _card


## The card stands ahead of the camera and turns toward it around the vertical axis only
## (FQ-01). "small" is a 3 m plume 14 m away; "full" stands so close that it fills the screen.
func _place_card() -> void:
	var full: bool = _raw.card == "full"
	var size := 3.0
	var forward := -_camera.global_transform.basis.z
	var flat := Vector3(forward.x, 0.0, forward.z).normalized()
	if _raw.cam == "top":
		flat = Vector3(1.0, 0.0, 0.0)
	var distance := 0.9 if full else 14.0
	var at := _camera.position + flat * distance
	at.y = _camera.position.y if full else size * 0.5
	_card.scale = Vector3(size, size, size)
	_card.position = at
	_card.rotation = Vector3(0.0, atan2(-flat.x, -flat.z), 0.0)

extends "res://examples/_template/ex_template.gd"
## The sky examples (EX-101, EX-102, WT-004): world time runs at `day_seconds` per game day
## and reaches the sky through the scene's `RheoRig`. A slider scrubs the time, a lamp follows
## `RheoSky.darkness_changed`, and EX-102's seek jumps a week away and back.
##
## Time advances by the sum of frame steps, never a clock, so image tests capture the same moment
## everywhere (spec E15). For look reviews, arguments after `--` set the moment and save one frame:
## `--rheo-seed=1 --rheo-day=12 --rheo-time-ms=43200000 --rheo-capture=/abs/path.png`, and
## `--rheo-light-side=0` to look straight into the light (light shafts).

const DAY_MS := 86_400_000
const CAPTURE_FRAMES := 20

## Real seconds per game day: 60 is a day in one minute.
@export_range(1.0, 3600.0) var day_seconds := 60.0
## Whether world time runs.
@export var running := true
## Shows the seek button (EX-102).
@export var seek_demo := false
## The camera circles the scene so it looks past the main light, at this angle to its side, and
## dawn, sunsets and the moon stay in view. Off: the template's fixed camera path.
@export var face_light := true
@export_range(0.0, 90.0) var light_side_degrees := 35.0
@export var camera_distance := 8.0
@export var camera_height := 2.4

var _world_ms := 0.0
var _capture_path := ""
var _capture_wait := 0
var _seek_back_ms := -1.0
# The camera's heading, eased towards the light: the light turns in sky steps, and a camera
# that copied it would jump with every step.
var _heading := Vector3.ZERO

@onready var _rig: Node = $RheoRig
@onready var _sky: Node = $RheoRig/RheoSky
@onready var _slider: HSlider = $Card/Time/Row/Slider
@onready var _clock: Label = $Card/Time/Row/Clock
@onready var _seek: Button = $Card/Time/Row/Seek
@onready var _lamp_light: OmniLight3D = $Lamp/Light
@onready var _bulb: MeshInstance3D = $Lamp/Bulb


func _ready() -> void:
	super()
	_read_args()
	_world_ms = float(_rig.day) * DAY_MS + float(_rig.time_of_day_ms)
	_slider.max_value = DAY_MS - 1
	_slider.drag_started.connect(func() -> void: running = false)
	_slider.drag_ended.connect(func(_changed: bool) -> void: running = _capture_path.is_empty())
	_slider.value_changed.connect(_on_slider)
	_seek.visible = seek_demo
	_seek.pressed.connect(_on_seek)
	_sky.darkness_changed.connect(_on_darkness)
	_apply_time()
	_on_darkness(_sky.is_dark())


func _process(delta: float) -> void:
	super(delta)
	if running:
		_world_ms += delta * DAY_MS / day_seconds
	_apply_time()
	if not _capture_path.is_empty():
		_capture_wait += 1
		if _capture_wait == CAPTURE_FRAMES:
			var image := get_viewport().get_texture().get_image()
			var err := image.save_png(_capture_path)
			print("EX capture %s: %s" % [_capture_path, error_string(err)])
			get_tree().quit(0 if err == OK else 1)


func _move_camera() -> void:
	if not face_light or _sky == null:
		super()
		return
	var towards: Vector3 = -_sky.light_direction()
	towards.y = 0.0
	if towards.length() < 0.01:
		towards = Vector3.FORWARD
	towards = towards.normalized().rotated(Vector3.UP, deg_to_rad(light_side_degrees))
	# A jump (the first light, a seek, the sun handing over to the moon) is taken at once.
	if _heading == Vector3.ZERO or _heading.angle_to(towards) > deg_to_rad(45.0):
		_heading = towards
	else:
		var ease := 1.0 - exp(-4.0 * get_process_delta_time())
		_heading = _heading.slerp(towards, ease).normalized()
	_camera.global_position = camera_target - _heading * camera_distance
	_camera.global_position.y = camera_height
	_camera.look_at(camera_target)


func _apply_time() -> void:
	var day := floori(_world_ms / DAY_MS)
	var time := int(_world_ms - float(day) * DAY_MS)
	if _rig.day != day or _rig.time_of_day_ms != time:
		_rig.day = day
		_rig.time_of_day_ms = time
	_slider.set_value_no_signal(time)
	var minutes := floori(time / 60_000.0)
	_clock.text = "day %d  %02d:%02d" % [day, floori(minutes / 60.0), posmod(minutes, 60)]


func _on_slider(value: float) -> void:
	var day := floorf(_world_ms / DAY_MS)
	_world_ms = day * DAY_MS + value


func _on_seek() -> void:
	# Jump a week ahead, then back to the same moment: the sky lands where it was.
	if _seek_back_ms < 0.0:
		_seek_back_ms = _world_ms
		_world_ms += 7.0 * DAY_MS
		_seek.text = "Seek back"
	else:
		_world_ms = _seek_back_ms
		_seek_back_ms = -1.0
		_seek.text = "Seek a week ahead"
	_apply_time()
	_sky.time_jumped()


func _on_darkness(dark: bool) -> void:
	_lamp_light.visible = dark
	var material := _bulb.get_surface_override_material(0) as StandardMaterial3D
	if material:
		material.emission_energy_multiplier = 3.0 if dark else 0.0


func _read_args() -> void:
	for arg in OS.get_cmdline_user_args():
		var parts := arg.split("=", true, 1)
		if parts.size() != 2:
			continue
		match parts[0]:
			"--rheo-seed":
				_rig.seed = int(parts[1])
			"--rheo-day":
				_rig.day = int(parts[1])
			"--rheo-time-ms":
				_rig.time_of_day_ms = int(parts[1])
			"--rheo-light-side":
				light_side_degrees = float(parts[1])
			"--rheo-capture":
				_capture_path = parts[1]
				running = false

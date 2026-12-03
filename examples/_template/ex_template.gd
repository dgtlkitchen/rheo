extends Node3D
## The root of an example scene (WT-092): a title card, a fixed camera path and, when the
## example runs on its own, the navigation. The start time and seed are the authored
## properties of the scene's `RheoRig` (RQ-25).

const Nav := preload("res://examples/shared/example_nav.gd")
const MENU := "res://examples/main.tscn"

@export var example_id := "EX-000"
@export var title := "Example"
## A short remark on the title card, such as "stub".
@export var note := ""
## The point the camera looks at.
@export var camera_target := Vector3(0.0, 0.6, 0.0)
## How long the camera takes from one end of its path to the other.
@export_range(1.0, 600.0) var camera_pass_seconds := 30.0

var _elapsed := 0.0

@onready var _follow: PathFollow3D = $CameraPath/Follow
@onready var _camera: Camera3D = $CameraPath/Follow/Camera3D
@onready var _title_card: Label = $Card/TitleCard


func _ready() -> void:
	_title_card.text = "%s · %s" % [example_id, title]
	if note:
		_title_card.text += " (%s)" % note
	_move_camera()
	if get_tree().current_scene == self and ResourceLoader.exists(MENU):
		add_child(Nav.new())


func _process(delta: float) -> void:
	_elapsed += delta
	_move_camera()


## The camera follows the sum of the frame steps and reads no clock of its own. Image tests
## run with fixed steps, so a capture after a fixed number of frames is the same everywhere
## (spec E15).
func _move_camera() -> void:
	_follow.progress_ratio = pingpong(_elapsed / camera_pass_seconds, 1.0)
	_camera.look_at(camera_target)

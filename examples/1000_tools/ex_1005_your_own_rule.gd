extends "res://examples/_template/ex_template.gd"
## EX-1005 · Your own rule (WT-084): bodies registered with RheoPhysics by RID, and a custom rule
## added through its extension API. Plain Godot physics bodies, no Area3D: the rule tests its
## column itself on the quantised positions.

const UpdraftRule := preload("res://examples/1000_tools/updraft_rule.gd")

## One proxy point at each body's origin: offset xyz (mm), radius (mm), volume (mm³).
const PROXY := [0, 0, 0, 500, 523_598_776]

@onready var _physics: RheoPhysics = $RheoPhysics
@onready var _bodies: Node3D = $Bodies


func _ready() -> void:
	super._ready()
	var id := 1
	for body in _bodies.get_children():
		if body is RigidBody3D:
			# Stable ids by scene order; the owner id is the game's to choose (0 here).
			_physics.register_body(body.get_rid(), id, 0, PackedInt64Array(PROXY))
			id += 1
	_physics.register_rule(&"updraft", UpdraftRule.new())

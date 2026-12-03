extends "res://tests/itest/rheo_test.gd"
## RheoPhysics adapter API tests (spec §8.2). The runner runs them once per physics engine
## (RQ-60). Filled in by WT-084.


func test_rheo_physics_can_be_created() -> void:
	var node: Node = keep(ClassDB.instantiate(&"RheoPhysics"))
	check(node != null, "no RheoPhysics")

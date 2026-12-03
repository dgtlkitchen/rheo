extends GdUnitTestSuite
## RheoPhysics adapter API tests on GodotPhysics3D (spec §8.2). Filled in by WT-084.


func test_rheo_physics_can_be_created() -> void:
	var node: Node = auto_free(ClassDB.instantiate(&"RheoPhysics"))
	assert_object(node).is_not_null()

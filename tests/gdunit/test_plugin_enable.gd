extends GdUnitTestSuite
## WT-001: the extension loads and its classes exist.


func test_classes_registered() -> void:
	for name in [&"RheoRig", &"RheoPhysics", &"RheoCore", &"RheoEditorPlugin"]:
		assert_bool(ClassDB.class_exists(name)).override_failure_message(str(name)).is_true()

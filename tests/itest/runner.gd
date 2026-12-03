extends Node
## Runs the headless integration tests and quits with the failure count (RQ-28, RQ-60):
## the Rust tests of rheo_itest, then every `test_*.gd` in this folder. An engine or script
## error logged anywhere while it runs is a failure; errors at engine shutdown are not seen.
##
## Arguments after `--`:
##   --only=<name>[,<name>]   run only these GDScript files (the Rust tests always run)
##   --physics-engine=<name>  the `physics/3d/physics_engine` value expected (default "DEFAULT")

const TEST_DIR := "res://tests/itest"
const RheoTest := preload("res://tests/itest/rheo_test.gd")
const PhysicsEngine := preload("res://examples/shared/physics_engine.gd")

var _errors := ErrorCollector.new()


## Collects every engine and script error, so a test cannot pass over one.
class ErrorCollector:
	extends Logger
	var _mutex := Mutex.new()
	var _messages := PackedStringArray()

	func _log_error(
		_function: String,
		file: String,
		line: int,
		code: String,
		rationale: String,
		_editor_notify: bool,
		error_type: int,
		_script_backtraces: Array[ScriptBacktrace]
	) -> void:
		if error_type == ERROR_TYPE_WARNING:
			return
		_mutex.lock()
		_messages.append("%s (%s:%d)" % [rationale if rationale else code, file, line])
		_mutex.unlock()

	## Returns the errors since the last call and forgets them.
	func take() -> PackedStringArray:
		_mutex.lock()
		var taken := _messages
		_messages = PackedStringArray()
		_mutex.unlock()
		return taken


func _ready() -> void:
	OS.add_logger(_errors)
	var result: Variant = await _run(_arguments())
	var failures: int = result if result is int else 1
	failures += _unclaimed()
	OS.remove_logger(_errors)
	print("itest: %d failures" % failures)
	get_tree().quit(mini(failures, 255))


func _arguments() -> Dictionary:
	var arguments := {"only": "", "physics-engine": "DEFAULT"}
	for argument in OS.get_cmdline_user_args():
		var parts := argument.trim_prefix("--").split("=", true, 1)
		if parts.size() == 2 and arguments.has(parts[0]):
			arguments[parts[0]] = parts[1]
		else:
			push_error("itest: unknown argument %s" % argument)
			arguments["only"] = "<unknown argument>"
	return arguments


func _run(arguments: Dictionary) -> int:
	var engine := PhysicsEngine.normalised(PhysicsEngine.current())
	var expected := PhysicsEngine.normalised(arguments["physics-engine"])
	if engine != expected:
		printerr(
			(
				"itest: the physics engine is %s, expected %s (see tests/itest/physics_engine.gd)"
				% [engine, expected]
			)
		)
		return 1
	print("itest: physics engine %s" % engine)
	if not ClassDB.class_exists(&"RheoItestRunner"):
		printerr("itest: rheo_itest is not built (see the rheo-verify skill)")
		return 1
	var failures := _run_rust()
	var files := Array(DirAccess.get_files_at(TEST_DIR)).filter(
		func(file: String) -> bool: return file.begins_with("test_") and file.ends_with(".gd")
	)
	var only: String = arguments["only"]
	if only:
		var wanted := Array(only.split(","))
		for name: String in wanted:
			if not files.has(name + ".gd"):
				printerr("itest: --only names %s, but there is no %s.gd" % [name, name])
				failures += 1
		files = files.filter(func(file: String) -> bool: return wanted.has(file.get_basename()))
	if files.is_empty():
		printerr("itest: no GDScript test file to run")
		return failures + 1
	for file: String in files:
		failures += await _run_file(TEST_DIR.path_join(file))
	return failures


func _run_rust() -> int:
	var rust: RefCounted = ClassDB.instantiate(&"RheoItestRunner")
	var failures := 0
	for name: String in rust.call(&"test_names"):
		failures += _unclaimed()
		var problems := PackedStringArray()
		if not rust.call(&"run", name):
			problems.append("failed")
		failures += _judge("rheo_itest::" + name, problems, rust.call(&"expects_errors", name))
	return failures


func _run_file(path: String) -> int:
	var failures := _unclaimed()
	var script := load(path) as GDScript
	var load_errors := _errors.take()
	if script == null or not script.can_instantiate():
		printerr("itest: FAIL %s does not compile: %s" % [path, load_errors])
		return failures + 1
	var tests := script.get_script_method_list().map(
		func(method: Dictionary) -> String: return method["name"]
	)
	tests = tests.filter(func(name: String) -> bool: return name.begins_with("test_"))
	if tests.is_empty():
		printerr("itest: FAIL %s has no test_ method" % path)
		return failures + 1
	for test: String in tests:
		failures += _unclaimed()
		var instance: Variant = script.new()
		if not instance is RheoTest:
			printerr("itest: FAIL %s does not extend rheo_test.gd" % path)
			_errors.take()
			if instance is Node:
				instance.free()
			return failures + 1
		var suite: RheoTest = instance
		suite.root = self
		await suite.call(test)
		suite.clean_up()
		failures += _judge(
			"%s::%s" % [path.get_file(), test], suite.problems, suite.errors_expected
		)
	return failures


## Reports one finished test with the errors it logged; returns 1 if it failed.
func _judge(label: String, problems: PackedStringArray, errors_expected: bool) -> int:
	var errors := _errors.take()
	if errors_expected and errors.is_empty():
		problems.append("expected a logged error, got none")
	elif not errors_expected:
		problems.append_array(errors)
	if problems.is_empty():
		print("itest: %s passed" % label)
		return 0
	printerr("itest: FAIL %s: %s" % [label, "; ".join(problems)])
	return 1


## Errors logged outside any test are a failure of their own.
func _unclaimed() -> int:
	var errors := _errors.take()
	if errors.is_empty():
		return 0
	printerr("itest: FAIL errors outside any test: %s" % "; ".join(errors))
	return 1

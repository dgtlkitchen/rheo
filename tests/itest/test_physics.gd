extends "res://tests/itest/rheo_test.gd"
## RheoPhysics adapter API tests (spec §8.2, WT-084). The runner runs them once per physics
## engine (RQ-60). The Rust side is `native/crates/rheo_itest/src/physics.rs`; this file covers
## what GDScript does: custom rules, the signal and the node's own tick source.

## 120 000 g·mm per tick: 14.4 m/s on a 1 kg body (the default mass; a mass set through the
## server takes effect only when the space steps, and these spaces are held).
const IMPULSE := 120_000


## A GDScript custom rule: records what it saw, pushes a game event and returns an impulse.
class RecordingRule:
	extends RefCounted
	var label: String
	var order: Array
	var states := PackedInt64Array()
	var events_seen := PackedInt32Array()

	func _init(rule_label: String, shared_order: Array) -> void:
		label = rule_label
		order = shared_order

	func step(
		tick: int, rule_states: PackedInt64Array, _proxies: PackedInt64Array, events: RheoEnvEvents
	) -> PackedInt64Array:
		order.append(label)
		states = rule_states
		events_seen = events.ints()
		events.push(RheoEnvEvents.GAME_KIND_FIRST, rule_states[0], rule_states[1], 2, tick, 0)
		return PackedInt64Array([rule_states[0], 0, 0, 1_000, 0, 0, 0])


## A rule that calls back into the node while it runs (the re-entrancy of spec §8.2).
class CallbackRule:
	extends RefCounted
	var physics: RheoPhysics
	var seen_states := PackedInt64Array()
	var seen_ids := PackedStringArray()
	var nested: RheoEnvEvents
	var try_nested_step := false
	var late: RefCounted

	func step(
		_tick: int, _states: PackedInt64Array, _proxies: PackedInt64Array, _events: RheoEnvEvents
	) -> PackedInt64Array:
		seen_states = physics.get_quantised_states()
		seen_ids = physics.rule_ids()
		physics.depth_at(Vector3i.ZERO)
		if try_nested_step:
			nested = physics.step(99)
		physics.unregister_rule(&"callback")
		if late:
			physics.register_rule(&"late", late)
		return PackedInt64Array()


## A rule that pushes an event, then returns a broken result.
class FailingRule:
	extends RefCounted

	func step(
		tick: int, _states: PackedInt64Array, _proxies: PackedInt64Array, events: RheoEnvEvents
	) -> PackedInt64Array:
		events.push(RheoEnvEvents.GAME_KIND_FIRST + 1, 0, 0, 0, tick, 0)
		return PackedInt64Array([1, 2, 3])


## A rule that is a Node, so it can be freed while registered.
class NodeRule:
	extends Node

	func step(
		_tick: int, _states: PackedInt64Array, _proxies: PackedInt64Array, _events: RheoEnvEvents
	) -> PackedInt64Array:
		return PackedInt64Array()


var _space: RID
var _shape: RID
var _bodies: Array[RID] = []


func test_rheo_physics_can_be_created() -> void:
	var node: Node = keep(ClassDB.instantiate(&"RheoPhysics"))
	check(node != null, "no RheoPhysics")


func test_custom_rules_run_after_the_plugin_rules_and_see_the_same_states() -> void:
	var physics := _physics()
	var body := _body(Vector3(0.0, 0.5, 0.0))
	check(physics.register_body(body, 4, 40, PackedInt64Array([0, 0, 0, 250, 1])), "register")
	var order := []
	var first := RecordingRule.new("first", order)
	var second := RecordingRule.new("second", order)
	check(physics.register_rule(&"first", first), "register_rule first")
	check(physics.register_rule(&"second", second), "register_rule second")
	check_equal(physics.rule_ids(), PackedStringArray(["first", "second"]), "rule ids")

	var events: RheoEnvEvents = physics.step(12)

	check_equal(order, ["first", "second"], "custom rules in registration order")
	check_equal(first.states, physics.get_quantised_states(), "states the rule saw")
	check_equal(second.states, first.states, "both rules saw the same states")
	# The plugin's test_box event was in the batch before the first custom rule ran.
	check_equal(first.events_seen, PackedInt32Array([12, 7, 0, 4, 40, 0, 1, 0]), "events seen")
	check_equal(second.events_seen.size(), 16, "the second rule saw the first rule's event")
	var game := RheoEnvEvents.GAME_KIND_FIRST
	check_equal(
		events.ints(),
		PackedInt32Array(
			[12, 7, 0, 4, 40, 0, 1, 0, 12, game, 1, 4, 40, 2, 12, 0, 12, game, 2, 4, 40, 2, 12, 0]
		),
		"the step's batch, in run order with ids"
	)
	check_equal(
		physics.get_last_impulses(),
		PackedInt64Array([4, 0, IMPULSE, 2_000, 0, 0, 0]),
		"plugin and custom impulses summed into one"
	)
	check_equal(physics.applied_last_step(), 1, "one impulse for the body")
	_free()


func test_a_rule_without_step_is_refused() -> void:
	expect_error()
	var physics := _physics()
	check(not physics.register_rule(&"bad", RefCounted.new()), "a rule with no step method")
	check(physics.last_error().contains("no step method"), "last_error names the problem")
	check(not physics.unregister_rule(&"bad"), "nothing to unregister")


func test_only_game_kinds_may_be_pushed_and_only_during_a_step() -> void:
	var physics := _physics()
	var events: RheoEnvEvents = physics.step(1)
	check(not events.push(RheoEnvEvents.GAME_KIND_FIRST, 0, 0, 0, 0, 0), "closed batch")
	check_equal(RheoEnvEvents.kind_code(&"surface_crossed"), 1, "kind table")
	check_equal(RheoEnvEvents.kind_id(7), "test_box", "kind table")
	check_equal(RheoEnvEvents.kind_id(RheoEnvEvents.GAME_KIND_FIRST), "", "game kinds have no id")
	check_equal(events.version(), 1, "schema version")


func test_auto_step_runs_once_per_physics_tick_and_emits() -> void:
	var physics: RheoPhysics = keep(RheoPhysics.new())
	check(physics.is_auto_step(), "auto step is on by default")
	var batches := []
	physics.stepped.connect(func(events: RheoEnvEvents) -> void: batches.append(events.tick()))
	root.add_child(physics)
	# `physics_frame` comes just before the nodes' physics process of the same tick, so between
	# two resumptions three frames apart the node steps exactly three times.
	await root.get_tree().physics_frame
	var first := batches.size()
	for i in 3:
		await root.get_tree().physics_frame
	check_equal(batches.size() - first, 3, "one step per physics tick: %s" % [batches])
	for i in range(1, batches.size()):
		check_equal(batches[i], batches[i - 1] + 1, "ticks count up by one")
	physics.set_auto_step(false)
	var before := physics.last_tick()
	await root.get_tree().physics_frame
	check_equal(physics.last_tick(), before, "no step after auto step is off")


func test_queries_answer_in_integers() -> void:
	var physics := _physics()
	check_equal(physics.depth_at(Vector3i(0, -100, 0)), 0, "no water rule yet: dry")
	check_equal(physics.current_at(Vector3i.ZERO), Vector3i.ZERO, "no current")
	check(not physics.has_level_at(Vector3i.ZERO), "no level")
	check(not physics.is_node_burning(3), "nothing burns")
	check(not physics.is_cell_burning(-2, 5), "nothing burns")
	check_equal(physics.exposure_q16(1), 0, "no exposure")
	check(physics.set_wind(-1, 0), "calm wind")
	check(not physics.set_wind(8, 0), "direction out of range")


func test_disturbers_come_from_moving_bodies() -> void:
	var physics := _physics()
	var body := _body(Vector3(1.0, 0.0, 0.0))
	physics.register_body(body, 9, 90, PackedInt64Array([0, 0, 0, 300, 1]))
	physics.step(1)
	physics.step(2)
	var segments := physics.get_disturbers()
	check_equal(segments.size(), 16, "one segment for the moving body")
	check_equal(physics.get_disturber_owners(), PackedInt32Array([90]), "its owner")
	if segments.size() == 16:
		check(is_equal_approx(segments[6], 0.3), "radius is the largest proxy radius")
		check(is_equal_approx(segments[8], 14.4), "velocity in m/s")
	_free()


func test_a_rule_may_call_back_into_the_node() -> void:
	var physics := _physics()
	var body := _body(Vector3.ZERO)
	physics.register_body(body, 3, 0, PackedInt64Array())
	var rule := CallbackRule.new()
	rule.physics = physics
	rule.late = RecordingRule.new("late", [])
	check(physics.register_rule(&"callback", rule), "register_rule")
	physics.step(1)
	check_equal(rule.seen_states, physics.get_quantised_states(), "this step's states, read back")
	check_equal(rule.seen_ids, PackedStringArray(["callback"]), "the rule list while it runs")
	# Its own unregistration and the new rule take effect at the next step.
	check_equal(physics.rule_ids(), PackedStringArray(["late"]), "the list after the step")
	physics.step(2)
	check_equal(rule.late.order, ["late"], "the rule registered during a step runs next step")
	check_equal(physics.applied_last_step(), 1, "still one impulse per body")
	_free()


func test_a_step_inside_a_step_is_refused() -> void:
	expect_error()
	var physics := _physics()
	var body := _body(Vector3.ZERO)
	physics.register_body(body, 3, 0, PackedInt64Array())
	var rule := CallbackRule.new()
	rule.physics = physics
	rule.try_nested_step = true
	physics.register_rule(&"callback", rule)
	physics.step(1)
	check_equal(rule.nested.count(), 0, "the nested step returned an empty batch")
	check_equal(physics.last_tick(), 1, "only the outer step ran")
	check_equal(physics.applied_last_step(), 1, "one impulse for the body")
	check(
		is_equal_approx(
			PhysicsServer3D.body_get_state(body, PhysicsServer3D.BODY_STATE_LINEAR_VELOCITY).y, 14.4
		),
		"one impulse, not two"
	)
	_free()


func test_a_failing_rule_adds_neither_impulses_nor_events() -> void:
	expect_error()
	var physics := _physics()
	var body := _body(Vector3.ZERO)
	physics.register_body(body, 3, 0, PackedInt64Array())
	physics.register_rule(&"failing", FailingRule.new())
	physics.register_rule(&"after", RecordingRule.new("after", []))
	var events: RheoEnvEvents = physics.step(5)
	var game := RheoEnvEvents.GAME_KIND_FIRST
	check_equal(
		events.ints(),
		PackedInt32Array([5, 7, 0, 3, 0, 0, 1, 0, 5, game, 1, 3, 0, 2, 5, 0]),
		"test_box's and the next rule's events, not the failing rule's"
	)
	check(physics.last_error().contains("failing"), "last_error names the rule")
	_free()


func test_a_freed_rule_is_unregistered() -> void:
	expect_error()
	var physics := _physics()
	var node_rule := NodeRule.new()
	physics.register_rule(&"node", node_rule)
	physics.register_rule(&"after", RecordingRule.new("after", []))
	node_rule.free()
	physics.step(1)
	check_equal(physics.rule_ids(), PackedStringArray(["after"]), "the freed rule is gone")
	check(physics.last_error().contains("freed"), "and reported")


func test_a_freed_body_is_unregistered_and_never_quantised() -> void:
	expect_error()
	var physics := _physics()
	var kept := _body(Vector3.ZERO)
	var gone := _body(Vector3.ZERO)
	physics.register_body(kept, 1, 0, PackedInt64Array())
	physics.register_body(gone, 2, 0, PackedInt64Array())
	PhysicsServer3D.free_rid(gone)
	_bodies.erase(gone)
	var events: RheoEnvEvents = physics.step(1)
	check_equal(physics.body_count(), 1, "the freed body is unregistered")
	check_equal(events.count(), 1, "only the kept body entered the box")
	check_equal(physics.get_quantised_states().size(), RheoPhysics.STATE_INTS, "one state")
	_free()


func test_a_rid_is_registered_under_one_id_only() -> void:
	expect_error()
	var physics := _physics()
	var body := _body(Vector3.ZERO)
	check(physics.register_body(body, 1, 0, PackedInt64Array()), "first id")
	check(not physics.register_body(body, 2, 0, PackedInt64Array()), "a second id is refused")
	check(physics.register_body(body, 1, 7, PackedInt64Array()), "the same id may replace")
	physics.step(1)
	check_equal(physics.applied_last_step(), 1, "one impulse")
	_free()


func test_caps_drop_the_highest_ids_and_the_last_events() -> void:
	var physics := _physics()
	for id in [5, 2, 9]:
		physics.register_body(_body(Vector3.ZERO), id, 0, PackedInt64Array())
	check(not physics.set_caps(0, 1, 1), "caps are at least 1")
	check(physics.set_caps(2, 1, 1), "set_caps")
	check_equal(physics.body_count(), 2, "two bodies kept")
	check_equal(physics.dropped_bodies(), 1, "one dropped")
	var events: RheoEnvEvents = physics.step(1)
	check_equal(events.ints(), PackedInt32Array([1, 7, 0, 2, 0, 0, 1, 0]), "lowest id, first event")
	check_equal(physics.dropped_events(), 1, "the other event dropped")
	_free()


## A RheoPhysics that steps only by hand, with the stand-in rule on around the origin.
func _physics() -> RheoPhysics:
	var physics: RheoPhysics = keep(RheoPhysics.new())
	physics.set_auto_step(false)
	physics.set_test_box(
		Vector3i(-10_000, -10_000, -10_000),
		Vector3i(10_000, 10_000, 10_000),
		Vector3i(0, IMPULSE, 0)
	)
	return physics


## A 1 kg sphere in a held space.
func _body(position: Vector3) -> RID:
	if not _space.is_valid():
		_space = PhysicsServer3D.space_create()
		PhysicsServer3D.space_set_active(_space, false)
		_shape = PhysicsServer3D.sphere_shape_create()
		PhysicsServer3D.shape_set_data(_shape, 0.25)
	var body := PhysicsServer3D.body_create()
	PhysicsServer3D.body_set_mode(body, PhysicsServer3D.BODY_MODE_RIGID)
	PhysicsServer3D.body_add_shape(body, _shape)
	PhysicsServer3D.body_set_space(body, _space)
	PhysicsServer3D.body_set_state(
		body, PhysicsServer3D.BODY_STATE_TRANSFORM, Transform3D(Basis.IDENTITY, position)
	)
	_bodies.append(body)
	return body


func _free() -> void:
	for body in _bodies:
		PhysicsServer3D.free_rid(body)
	_bodies.clear()
	if _space.is_valid():
		PhysicsServer3D.free_rid(_shape)
		PhysicsServer3D.free_rid(_space)
		_space = RID()

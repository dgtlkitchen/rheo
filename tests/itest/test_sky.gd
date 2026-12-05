extends "res://tests/itest/rheo_test.gd"
## WT-004: the sky clock (`RheoCore.time_of_day_at`, `RheoTimeOfDay`) and `RheoSky` from GDScript.

const SEED := 7
const HOUR := 3_600_000
const SUNSET := 20 * HOUR


func test_time_of_day_is_repeatable() -> void:
	var a: RheoTimeOfDay = RheoCore.time_of_day_at(SEED, 4, 13 * HOUR)
	var b: RheoTimeOfDay = RheoCore.time_of_day_at(SEED, 4, 13 * HOUR)
	check(a != null, "no time of day")
	check(a.equals(b), "two reads differ")
	check_equal(a.checksum(), b.checksum(), "checksum")
	check(not a.equals(null), "equals(null) is true")
	check_equal(a.look_from(), &"day", "noon look")


func test_time_past_midnight_rolls_into_the_next_day() -> void:
	var a: RheoTimeOfDay = RheoCore.time_of_day_at(SEED, 4, HOUR)
	var b: RheoTimeOfDay = RheoCore.time_of_day_at(SEED, 3, RheoCore.DAY_MS + HOUR)
	check(a.equals(b), "the skies differ")


func test_seeds_give_different_sunsets() -> void:
	var looks := {}
	for s in 16:
		var t: RheoTimeOfDay = RheoCore.time_of_day_at(s, 9, SUNSET - HOUR / 2)
		check_equal(t.look_from(), &"dusk", "sunset look of seed %d" % s)
		looks["%d/%d" % [t.look_from_variant(), t.look_from_shade_q16()]] = true
	check_equal(looks.size(), 16, "distinct sunsets")


func test_the_light_angle_stays_readable() -> void:
	for h in 24:
		var t: RheoTimeOfDay = RheoCore.time_of_day_at(SEED, 0, h * HOUR)
		check(t.sun_light_elevation_turn16() >= 2730, "sun light too low at %d:00" % h)
		check(t.moon_light_elevation_turn16() >= 2730, "moon light too low at %d:00" % h)


func test_a_seek_lands_on_the_same_sky() -> void:
	var scene: Node = keep(load("res://examples/100_sky/ex_102_night_sky.tscn").instantiate())
	root.add_child(scene)
	await root.get_tree().process_frame
	var sky: Node = scene.get_node("RheoRig/RheoSky")
	var rig: Node = scene.get_node("RheoRig")
	scene.running = false
	var before := _snapshot(rig, sky)
	scene._on_seek()
	await root.get_tree().process_frame
	check(rig.day != before[0], "the seek did not move the day")
	scene._on_seek()
	await root.get_tree().process_frame
	check_equal(_snapshot(rig, sky), before, "the sky after seeking away and back")
	check(sky.is_dark(), "the night is dark")


func _snapshot(rig: Node, sky: Node) -> Array:
	return [rig.day, rig.time_of_day_ms, sky.step_index(), sky.light_level(), sky.horizon_color()]

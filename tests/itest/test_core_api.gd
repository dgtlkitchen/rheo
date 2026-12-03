extends "res://tests/itest/rheo_test.gd"
## WT-002 and WT-010: RheoCore, RheoState and RheoSpell from GDScript (RQ-49, RQ-50, WX-33).

const SEED := 42
const NOON := 43_200_000


func test_state_at_is_repeatable() -> void:
	var a: RheoState = RheoCore.state_at(SEED, 3, NOON)
	var b: RheoState = RheoCore.state_at(SEED, 3, NOON)
	check(a != null, "no state")
	check(a.equals(b), "two reads differ")
	check_equal(a.checksum(), b.checksum(), "checksum")


func test_time_past_midnight_rolls_into_the_next_day() -> void:
	var a: RheoState = RheoCore.state_at(SEED, 3, NOON)
	var b: RheoState = RheoCore.state_at(SEED, 2, RheoCore.DAY_MS + NOON)
	check(a.equals(b), "the states differ")


func test_negative_time_rolls_into_the_previous_day() -> void:
	var a: RheoState = RheoCore.state_at(SEED, 5, -1)
	var b: RheoState = RheoCore.state_at(SEED, 4, RheoCore.DAY_MS - 1)
	check(a != null, "no state")
	check(a.equals(b), "the states differ")


func test_fractions_are_in_range() -> void:
	var s: RheoState = RheoCore.state_at(SEED, -7, 1_000)
	for value: int in [
		s.cloud_q16(), s.fog_q16(), s.rain_q16(), s.snow_q16(), s.dust_q16(), s.thunder_q16()
	]:
		check(value >= 0 and value <= 65536, "fraction %d is out of range" % value)
	check(s.wind_dir8() >= -1 and s.wind_dir8() <= 7, "wind direction out of range")


func test_equals_null_is_false() -> void:
	check(not RheoCore.state_at(SEED, 0, 0).equals(null), "equals(null) is true")


func test_preset_ids_in_fixed_order() -> void:
	check_equal(
		Array(RheoCore.preset_ids()),
		["clear", "partly_cloudy", "overcast", "fog", "rain", "storm", "snow", "dust"],
		"preset ids"
	)


func test_presets() -> void:
	check(RheoCore.preset("storm") != null, "no storm preset")
	check(RheoCore.preset("storm").thunder_q16() > 0, "a storm without thunder")
	check(RheoCore.preset("nope") == null, "an unknown preset exists")
	check(RheoCore.is_valid_preset_id("my_fog"), "my_fog is rejected")
	check(not RheoCore.is_valid_preset_id("My Fog"), "My Fog is accepted")


func test_unrepresentable_day_returns_null() -> void:
	# The last representable day has no next day for its timeline: null and a logged error,
	# never a crash.
	expect_error()
	check(RheoCore.state_at(SEED, 9223372036854775807, 0) == null, "a state for the last day")


func test_forecast_is_what_then_happens() -> void:
	var spells: Array[RheoSpell] = RheoCore.forecast(SEED, 3, NOON, 6)
	check_equal(spells.size(), 6, "forecast size")
	check(spells[0].start_day() == 3 and spells[0].start_ms() <= NOON, "the first spell runs now")
	for i in spells.size():
		var spell := spells[i]
		var at: RheoState = RheoCore.state_at(SEED, spell.settled_day(), spell.settled_ms())
		check_equal(at.current_preset(), spell.preset(), "spell %d: preset" % i)
		check_equal(at.preset_weight_q16(spell.preset()), 65536, "spell %d: weight" % i)
		check_equal(at.rain_q16(), spell.rain_q16(), "spell %d: rain" % i)
		check_equal(at.rain_class(), spell.rain_class(), "spell %d: rain class" % i)
		check_equal(
			at.temperature_centi_c(), spell.temperature_centi_c(), "spell %d: temperature" % i
		)
		if i > 0:
			check_equal(spell.start_day(), spells[i - 1].end_day(), "spell %d: start day" % i)
			check_equal(spell.start_ms(), spells[i - 1].end_ms(), "spell %d: start" % i)
	check_equal(RheoCore.forecast(SEED, 3, NOON, 0).size(), 0, "an empty forecast")
	check_equal(RheoCore.forecast(SEED, 3, NOON, 1000).size(), 64, "the forecast cap")


func test_weights_surface_and_temperature() -> void:
	var s: RheoState = RheoCore.state_at(SEED, 3, NOON)
	var total := 0
	for id: String in RheoCore.preset_ids():
		total += s.preset_weight_q16(id)
	check_equal(total, 65536, "the preset weights add up to 1")
	check(RheoCore.preset_ids().has(s.current_preset()), "current preset %s" % s.current_preset())
	for value: int in [s.wetness_q16(), s.puddles_q16(), s.snow_cover_q16()]:
		check(value >= 0 and value <= 65536, "surface value %d is out of range" % value)
	# Day 0 is 1 June 2027: summer, and nowhere near freezing.
	check_equal(RheoCore.state_at(SEED, 0, NOON).season(), "summer", "season of day 0")
	check_equal(RheoCore.state_at(SEED, 214, NOON).season(), "winter", "season of 1 January")
	check(RheoCore.state_at(SEED, 0, NOON).temperature_centi_c() > 500, "a cold 1 June")
	check_equal(s.temperature_centi_f(), s.temperature_centi_c() * 9 / 5 + 3200, "fahrenheit")
	check_equal(RheoCore.preset("storm").current_preset(), "storm", "a preset names itself")


func test_schedule_check_and_ambience() -> void:
	check_equal(Array(RheoCore.check_schedule()), [], "the built-in schedule has problems")
	check_equal(
		Array(RheoCore.ambience_ids()), ["steam", "litter", "pollen", "fireflies"], "ambience ids"
	)
	var levels := RheoCore.ambience_at(SEED, 3, NOON)
	check_equal(levels.size(), 4, "ambience levels")
	for level in levels:
		check(level >= 0 and level <= 65536, "ambience level %d is out of range" % level)
	check_equal(RheoCore.ambience_at(SEED, 3, NOON), levels, "ambience is repeatable")


func test_temperature_unit_setting() -> void:
	check_equal(
		ProjectSettings.get_setting("rheo/general/temperature_unit"), "celsius", "the default unit"
	)

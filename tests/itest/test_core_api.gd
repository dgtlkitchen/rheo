extends "res://tests/itest/rheo_test.gd"
## WT-002: RheoCore and RheoState from GDScript (RQ-49, RQ-50).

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

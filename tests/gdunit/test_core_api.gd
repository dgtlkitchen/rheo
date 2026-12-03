extends GdUnitTestSuite
## WT-002: RheoCore and RheoState from GDScript (RQ-49, RQ-50).

const SEED := 42
const NOON := 43_200_000


func test_state_at_is_repeatable() -> void:
	var a: RheoState = RheoCore.state_at(SEED, 3, NOON)
	var b: RheoState = RheoCore.state_at(SEED, 3, NOON)
	assert_object(a).is_not_null()
	assert_bool(a.equals(b)).is_true()
	assert_int(a.checksum()).is_equal(b.checksum())


func test_time_past_midnight_rolls_into_the_next_day() -> void:
	var a: RheoState = RheoCore.state_at(SEED, 3, NOON)
	var b: RheoState = RheoCore.state_at(SEED, 2, RheoCore.DAY_MS + NOON)
	assert_bool(a.equals(b)).is_true()


func test_negative_time_rolls_into_the_previous_day() -> void:
	var a: RheoState = RheoCore.state_at(SEED, 5, -1)
	var b: RheoState = RheoCore.state_at(SEED, 4, RheoCore.DAY_MS - 1)
	assert_object(a).is_not_null()
	assert_bool(a.equals(b)).is_true()


func test_fractions_are_in_range() -> void:
	var s: RheoState = RheoCore.state_at(SEED, -7, 1_000)
	for value in [
		s.cloud_q16(), s.fog_q16(), s.rain_q16(), s.snow_q16(), s.dust_q16(), s.thunder_q16()
	]:
		assert_int(value).is_between(0, 65536)
	assert_int(s.wind_dir8()).is_between(-1, 7)


func test_equals_null_is_false() -> void:
	assert_bool(RheoCore.state_at(SEED, 0, 0).equals(null)).is_false()


func test_preset_ids_in_fixed_order() -> void:
	var ids := RheoCore.preset_ids()
	assert_array(Array(ids)).is_equal(
		["clear", "partly_cloudy", "overcast", "fog", "rain", "storm", "snow", "dust"]
	)


func test_presets() -> void:
	assert_object(RheoCore.preset("storm")).is_not_null()
	assert_int(RheoCore.preset("storm").thunder_q16()).is_greater(0)
	assert_object(RheoCore.preset("nope")).is_null()
	assert_bool(RheoCore.is_valid_preset_id("my_fog")).is_true()
	assert_bool(RheoCore.is_valid_preset_id("My Fog")).is_false()


func test_unrepresentable_day_returns_null() -> void:
	# The last representable day has no next day for its timeline: null and a logged error,
	# never a crash.
	assert_object(RheoCore.state_at(SEED, 9223372036854775807, 0)).is_null()

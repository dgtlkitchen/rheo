---
id: WT-010
title: "Weather schedule, forecast and surface state"
status: done
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-002]
ideas: [WI-002, WI-004, WI-006, WI-007, WI-008, WI-009, WI-010, WI-014, WI-015, WI-017, WI-018, WI-019, WI-020, WI-414, WI-602]
---

# WT-010 · Weather schedule, forecast and surface state

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-002 | WI-002, WI-004, WI-006, WI-007, WI-008, WI-009, WI-010, WI-014, WI-015, WI-017, WI-018, WI-019, WI-020, WI-414, WI-602 |

## Goal

Make the weather run by itself: spells, transitions, forecast, wet ground.

## Work

- [x] Presets gain schedule data (duration range, chance, tags). The generator picks spells of 5 to 15 minutes with transitions of a minute or two, from weighted tables per season with follow rules and limiters; an editor check flags dead ends.
  - `core/presets.rs`: `ScheduleData` (a chance per season, a spell length range, the weakest strength, `Tags`, a temperature shift), `FollowRule` by tag, and the modular `PresetSet` (WX-35). `core/schedule.rs`: an anchor spell per day from (seed, day), the day chained forward to a mild last spell that may come before the next day's anchor; spells of 3 to 9 game hours (bad weather 3 to 6), transitions of 36 to 72 game minutes (WX-34). `schedule/rules.rs`: follow rules, no repeat, a cloud-cover step of at most 62 %, never two bad spells in a row, a pause after bad weather; all of them hold across midnight too, because every day ends on a mild spell. A mild spell may run across midnight when the next day's anchor has its preset (WX-36). `schedule/check.rs`: spell lengths, unreachable presets, dead ends, missing bridges; `RheoCore.check_schedule()` returns the sentences. The editor panel that shows them is WT-008's.
- [x] Two layers: a weight per preset on top, the small state underneath. A curve per module turns state into strength.
  - `schedule::Mix` (at most two presets weigh in; `dominant()` is the current weather), `RheoState.current_preset()`, `next_preset()`, `preset_weight_q16(id)`. `core/curves.rs`: `Curve` (piecewise linear, for a module's strength) and the transition order: clouds lead and rain follows when weather builds, the reverse when it clears; puddles come last through the surface state.
- [x] The slow surface state (wetness, puddle level, snow cover) is stepped once when the day is built and stored as keyframes.
  - `core/surface.rs` (the 15-minute step) and `core/timeline.rs` (97 keyframes per day from two chains that start dry three and two days back, so the day's last keyframe is exactly the next day's first; everything since the start of the day before yesterday is remembered in full). `RheoState.wetness_q16()`, `puddles_q16()`, `snow_cover_q16()`.
- [x] A forecast call, a fixed order of sources, signals with thresholds, rain strength classes, season and temperature inputs with the rain-to-snow shift.
  - `core/forecast.rs` and `RheoCore.forecast(seed, day, time_of_day_ms, count) -> Array[RheoSpell]` (WX-33). `core/sources.rs`: schedule, local, event, condition, override, each pinning single values; `Core::set_pins`. `core/signals.rs`: eight signals with hysteresis in a fixed order, silent on a seek, and `RainClass`. `core/calendar.rs` (day 0 is 2027-06-01, WX-31) and `core/climate.rs` (temperature in `CentiC`, rain to snow between 2 °C and −1 °C). The setting `rheo/general/temperature_unit` and `temperature_centi_f()` (WX-32). `lightning_struck` stays with WT-017 and WT-024; relaying the signals as Godot signals is the rig's (WT-008, WT-019).
- [x] Game-defined values per preset, and a second, lighter ambience schedule.
  - `core/values.rs` (`GameValues`: declare, set per preset, blended by the weights) and `core/ambience.rs` (steam, litter, pollen, fireflies; own PCG stream; gates by time of day, rain, temperature and wind), `RheoCore.ambience_ids()` and `ambience_at(...)`. `GameValues` has no Godot face yet: the Resource that declares them is WT-008's, with the preset Resource (RQ-51).
- [x] Odds that keep bad weather short and rarer than mild weather (WX-06).
  - The chances in `presets::PRESETS`, bad spells of at most 6 game hours, and the pause after bad weather; `presets::tests::bad_weather_is_shorter_and_rarer_than_mild` and the year test below.

## Done when

- [x] A simulated year of days shows the wanted share of each weather type and no forbidden jump (a test prints the table).
  - Evidence [M1]: `tests/schedule_year.rs`, 366 days from day 0 for five seeds: every spell within its length range, every step between spells legal with the pause after bad weather checked across midnight as well, every day ending mild, a spell across midnight only where WX-36 allows it (92 to 131 of 365 midnights per seed), cloud steps within the limit, days full; mild at least 70 %, storm at most 3 %, bad at most 20 %, every bad type rarer than clear in every season, no snow in spring and summer, more dust in summer than in any other season and none in winter (WX-34). Passed on the Mac (Apple M1, macOS 27.3, on top of commit e6e6ada), 2026-12-03: `cargo nextest run -p rheo_sim --test schedule_year --no-capture`. The table for seed 42. Over the five seeds the year's figures are: mild 83.8 to 85.8 %, bad 8.1 to 9.3 %, storm 1.0 to 1.4 %; single seasons spread wider (mild 79.5 to 91.5 %, bad 6.7 to 10.9 %):

    ```
    seed 42: share of game time per weather type, in percent
    preset         spring  summer  autumn  winter    year  spells
    clear           25.59   33.34   21.39   20.77   25.30     393
    partly_cloudy   44.53   43.51   41.08   41.19   42.59     666
    overcast        16.47   10.70   21.04   23.60   17.93     288
    fog              4.68    3.20    9.75    6.82    6.10      96
    rain             5.57    3.63    4.79    3.30    4.32      86
    storm            1.94    2.23    1.06    0.24    1.37      25
    snow             0.00    0.00    0.24    4.04    1.06      23
    dust             1.18    3.35    0.62    0.00    1.29      26
    mild            86.61   87.56   83.52   85.58   85.82
    bad              8.69    9.23    6.72    7.59    8.06
    midnights a spell ran across: 131 of 365
    ```
- [x] The forecast for the next hour equals what then happens, to the tick.
  - Evidence [M1]: `tests/forecast_exact.rs` takes a forecast and walks all 432,001 ticks of one real hour (36 game hours at the game's rate, through `ticks_to_world_ms`) for four seeds and starts (day 0, across two midnights, a negative day, a winter day); the test asserts that at least one walk crosses a midnight a spell runs across. At every tick the running spell, the spell before it, the transition (from the forecast start to the forecast settled time, to the tick), and the current weather (flipping half-way) equal the forecast; a forecast taken half-way names the same spells. Those per-tick checks are independent of how the forecast lists its spells. The check that the state, temperature and rain class at each settled tick equal the forecast's peak is not: the forecast computes its peak with the same `DayTimeline::evaluate`, so it only proves the times line up. A second test does the same through `Core::update` on a running `GameClock`. `tests/itest/test_core_api.gd::test_forecast_is_what_then_happens` checks it from GDScript. `cargo nextest run -p rheo_sim`: 135/135 passed; `rheo_itest` and `tests/itest`: 0 failures (Godot 4.7.2, headless), 2026-12-03.

## Notes

- **Behaviour change.** `state_at` returns new values for every seed: the eight-keyframe timeline of WT-002 is replaced by the spell schedule. No golden value pinned the old ones. The PCG stream id `TIMELINE` is retired and stays taken.
- **Day range.** The calendar handles about ±2^40 days around day 0; beyond that `state_at` returns an error (before: any day below `i64::MAX`).
- **Midnight (WX-36).** A mild spell continues across midnight when the next day's anchor draws its preset; that happens at about three midnights in ten. Such a spell lasts up to 18 game hours (30 real minutes), twice the upper end of WX-15. At the other midnights a new spell starts at 00:00.
- **Snow cover lasts three to four days at most.** The surface remembers everything since the start of the day before yesterday in full; cover that fell the day before that fades out over today, also in a frost that would keep it. A longer lookback costs one more day of spells per day built.
- **Bad weather never runs into midnight.** A day's last spell is mild, so that the pause after bad weather also holds across midnight. This lowered the share of bad weather from about 11 % to about 8 to 9 %.
- **Temperature steps.** Temperature is in hundredths of a degree, so inside the rain-to-snow band rain and snow move in steps of one part in 300.
- **Not exposed to GDScript yet:** a custom `PresetSet` or `Config` (a pinned season, another start date), `GameValues`, `Sources` and the signals. They are in `rheo_sim::core` for the rig and the authoring Resources (WT-008, WT-019, WT-022).

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — In progress (Claude Fable 5.2). User Briefing approved with answers, logged as interview 20 revision R3 (WX-31 to WX-35): a real calendar from 2027-06-01, °C with a °F setting, `RheoSpell` as the forecast type, the eight presets on a modular preset set.
- 2026-12-03 — Code, tests and docs done; status in_review. Checks [M1] (Apple M1, macOS 27.3, Godot 4.7.2, on top of commit e6e6ada): `cargo fmt --all --check`, clippy (default and `-p rheo --no-default-features`), nextest 162/162, doctests 9, `cargo xtask check` all ok, `cargo deny check` ok, gdformat and gdlint on `tests/itest/test_core_api.gd`, `cargo xtask build`, headless import, `rheo_itest` with `tests/itest` 0 failures. GPU tests not run: no shader or GPU code changed. Hot files edited with the user's leave: `frozen_names.toml`, `technical_spec.md` (§2.1, §2.3, §2.3.1, new §2.3.2, §10), the plan README; own rows in `repository_layout.md` (RQ-61). At `done`: move `RheoSpell`, `centi_c` and the `[provisional.weather]` ids to `[frozen]`.
- 2026-12-03 — Review (rheo-reviewer): approve with changes. Fixed: (1) the pause after bad weather was not enforced across midnight (85 cases in 5 seeds × 366 days) and the tests switched it off there: a day now ends on a mild spell, the last step and the candidate filter take the spell before into account, with room for two mild spells after a bad one before a bad anchor; the proptest and the year test check the pause across midnight; (2) snow cover from yesterday faded to nothing by midnight, also in frost: the surface chains now start three and two days back (`timeline::LOOKBACK_DAYS`), with a test against one continuous stepping; (3) `Date::days_from_unix` and `Date::from_unix_days` panicked on `i64::MIN` (`abs()`): now `unsigned_abs()`, with tests. Also: `RheoSpell` gains `fog_q16()`, `dust_q16()`, `thunder_q16()`; the year test asserts more dust in summer than in every other season; the forecast evidence says which checks are independent; `[provisional.weather]` is marked as a record that `xtask` does not check, and its source list matches `Source`; the plan README's interview line names R3. These change generated values again (still no golden values). Checks [M1] rerun, all green: fmt, clippy (both), nextest 163/163, doctests 9, `cargo xtask check`, `cargo deny check`, build, headless import, itest 0 failures. Open for the user: whether a spell may run across midnight (review finding 4). Not changed: `RheoCore.preset(id)` returns a snapshot at 0 °C in `spring` with a dry surface (documented); `settings::shows_fahrenheit()` has no caller until WT-008.
- 2026-12-03 — The user decided review finding 4: "Yes, allow it" (interview 20 revision R4, WX-36). A mild spell now continues across midnight when the next day's anchor has its preset and the spell before was not bad: the last spell takes the anchor's values, the anchor gets no transition (`DaySchedule::continues`), and the forecast lists the two as one spell, also when it starts inside it or ends on it. Tests: the schedule proptests, `forecast::tests::a_spell_across_midnight_is_one_forecast_spell`, and the year test counts the crossed midnights (92 to 131 of 365 per seed). Generated values changed again. Spec §2.3.2 updated. The generator moved to the new `core/schedule/generate.rs` (the 600-line cap; in the layout). Checks [M1] rerun, all green: fmt, clippy (both), nextest 164/164, doctests 9, `cargo xtask check`, `cargo deny check`, build, headless import, itest 0 failures. The fixes after the review have not been reviewed again.
- 2026-12-03 — Second review (rheo-reviewer) of the fixes and of WX-36: approve with changes; the built-in set passed every probe (300 seeds × 800 days: no bad-X-bad, no day ending bad, 28.5 % of midnights crossed, longest spell 18 h; 3,000 random sets that pass the check: no stall). Fixed: (1) a set with a mild `max_len` of a day or more passed the check, and its anchor could be a day's only spell, so a continued spell chained through three days and jumped at midnight: the anchor now never ends its day, and the check requires `max_len` below one day; (2) three `proptest-regressions/core/*.txt` files from failed intermediate runs of this session were left in the tree, not in the layout: deleted; (3) `chain` could overflow on spell lengths the check rejects: it now returns `OutOfRange` unless `0 < min_len <= max_len <= DAY`; a test runs broken sets. Also: `forecast_exact.rs` asserts that a walk crosses a continued midnight; the surface test filters on snow at most two days old; the evidence quotes the real spread over the seeds; the surface memory is stated as three to four days; spec §2.3.2 and the plan README name WX-36. The built-in set's generated values did not change in this round. Checks [M1] rerun, all green: fmt, clippy (both), nextest 168/168 (workspace; `rheo_sim` 135), doctests 9, `cargo xtask check`, `cargo deny check`, build, headless import (no errors), itest 0 failures. Not done: the reviewer's optional note that the check is stricter than needed for mild presets (two reserves) stays as is.
- 2026-12-03 — Done, marked by the task session at the user's word ("You are the one who needs to mark it done.") after two reviews; committed as ecfd56c. `RheoSpell` moved to `[frozen.classes]`, `centi_c` to `[frozen.units]`, and the season, rain class, signal, ambience and source ids to `[frozen.weather]`.

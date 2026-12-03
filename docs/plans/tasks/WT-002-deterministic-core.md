---
id: WT-002
title: "Deterministic core: clock, state, presets, timeline"
status: done
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001]
ideas: [WI-001, WI-003, WI-005, WI-011, WI-012, WI-013, WI-024, WI-025, WI-026, TQI-001, TQI-002]
---

# WT-002 · Deterministic core: clock, state, presets, timeline

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001 | WI-001, WI-003, WI-005, WI-011, WI-012, WI-013, WI-024, WI-025, WI-026, TQI-001, TQI-002 |

## Goal

Build the headless core in Rust, `rheo_sim::core` with `units`, `math`, `rng` and `hash` ([repository_layout.md](../repository_layout.md), RQ-22): a seed and a time go in, a quantised state comes out. `RheoCore` (`rheo/src/core_api.rs`) exposes it to GDScript.

## Work

- [x] A clock interface the host implements. A default UTC clock: day index and time of day for a set day length (40 minutes in the game).
  - `core/clock.rs`: the `WorldClock` trait; `GameClock` (persistent game time advanced by real ms at a rate, remainder carried; the host saves it; the game's free roam, per the user 2026-12-03); `UtcClock` (UTC ms passed in by the host, scaled; WX-14); `ticks_to_world_ms` for spots and replays. `core/world_time.rs`: `WorldTime` (day + time of day, `floor_div`/`posmod`), `Rate::GAME` = 36 (a 40-minute day).
- [x] The state object: cloud, fog, wind, rain, snow, dust, thunder as quantised integers; wind as a small integer vector. No node, no engine time.
  - `core/state.rs`: six `Q16` fractions and `Wind { x, z }` in mm per tick (Godot axes), with `dir8()`, `lerp`, `clamped`, FNV-1a `checksum`. Sun and moon are WT-004's.
- [x] Preset ~~resources~~ tables that hold state values, with stable ids and a "save current state as preset" action. (Narrowed by the user, 2026-12-03: the Godot `Resource` moves to WT-008, RQ-51.)
  - `core/presets.rs`: eight built-in presets with stable ids and weights (clear, partly_cloudy, overcast, fog, rain, storm, snow, dust), `UserPreset::capture` with the `snake_case` id rule; `RheoCore.preset_ids()`, `preset(id)`, `is_valid_preset_id(id)`. The Godot `Resource` that stores presets in a project moves to WT-008 (RQ-51).
- [x] The timeline generator: seeded PCG streams and integer maths only. It builds one day of keyframes from a seed and a day index; evaluation at any tick is a lookup and an integer blend.
  - `core/timeline.rs`: 8 keyframes per day plus the next day's first; each keyframe from its own PCG stream seeded by FNV-1a of (seed, day, index), so days join without a jump; evaluation at any time of day in ms is a lookup and a Q16 blend.
- [x] Fixed phases per tick, an anchor per view for local values, and a seek call every module must honour.
  - `core/state_at.rs`: `state_at(seed, day, time_of_day)`, `Phase::ORDER` (read time, evaluate, apply local, publish, emit signals), `Core::update`, `Core::seek`, `ViewAnchor` per slot (4 slots; stage 1 has no local modifiers, so anchored views see the global state).
- [x] Integer helpers in `rheo_sim::math`, `rng` and `hash` (technical spec §3): `floor_div`, `posmod`, Q16 multiply and divide with stated input ranges, an FNV-1a 64 checksum, and PCG32 on unsigned integers; unit newtypes in `units.rs` (RQ-18).
  - `math/int.rs`, `math/q16.rs` (i32 backing, i64 intermediates, `checked_*`/`saturating_*`, floor rounding), `rng.rs` (`Pcg32`, `next_bounded` without bias, `streams::TIMELINE`), `hash/fnv.rs` (`Fnv64` over little-endian integers), `units.rs`, `error.rs` (`SimError`, a thiserror 2 enum, RQ-19; `thiserror` added to `rheo_sim`, Cargo.lock gains only `thiserror` and `thiserror-impl`).
- [x] Units in `frozen_names.toml`: mm, ticks, world ms, 1/65536 turn, Q16.
  - `[frozen.units]` names `mm`, `ticks`, `world_ms`, `turn16`, `q16`; also `RheoState` under `[provisional.classes]` and the preset ids under `[provisional.presets]` (cleared by the orchestrator 2026-12-03). `cargo xtask check`: all ok.

## Done when

- [x] `state(seed, day, tick)` returns the same values on repeated calls and after any seek order. (Now `state_at(seed, day, time_of_day_ms)`, RQ-49.)
  - Evidence [M1]: proptests `core::state_at::tests::any_seek_order_gives_the_same_values` (random seek orders over ±12 years vs `state_at` and a fresh core) and `days_join`; `cargo nextest run --workspace` 77/77 (after the review fixes) passed on the Mac (macOS, Godot 4.7.2, commit d8bc140), 2026-12-03. GdUnit4 `tests/gdunit/test_core_api.gd` (8 cases: repeat calls, day wrap, negative time, ranges, `equals(null)`, preset order, presets, an `i64::MAX` day returning null without a crash) passed headless: `cargo xtask locked godot -- godot --headless --path . -s res://addons/gdUnit4/bin/GdUnitCmdTool.gd -a res://tests/gdunit --ignoreHeadlessMode`.
- [x] No float maths, no engine time and no `godot` dependency in `rheo_sim` (the clippy deny lists and Cargo prove it, RQ-16).
  - Evidence [M1]: `cargo clippy --workspace --all-targets -- -D warnings` and `cargo clippy -p rheo --no-default-features -- -D warnings` clean with `rheo_sim`'s deny list untouched; `cargo tree -p rheo_sim -e normal --depth 1` lists only `sha2` v0.11.3 and `thiserror` v2.0.21; `cargo tree -p rheo_sim -i godot` finds no `godot`. 2026-12-03.
- [x] nextest and proptest tests cover `floor_div` and `posmod` on negative values, the overflow edges of Q16 products, and PCG32 output against published reference values.
  - Evidence [M1]: `tests/math_vectors.rs` (vectors in `tests/vectors/math.rs`; proptests against an `i128` reference for `floor_div`/`posmod` on all signs, negative cells, `Q16` mul/div overflow edges and saturation, `lerp` bounds) and `tests/rng_vectors.rs` (PCG32 seed 42 stream 54 against the pcg-c reference demo output; FNV-1a 64 against draft-eastlake-fnv-21 table 3; vectors in `tests/vectors/rng.rs`). 77/77 (after the review fixes) passed, 9 doctests passed, 2026-12-03.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): integer rules.
- 2026-12-03 — Edits after interview 24 (RQ-16, RQ-18, RQ-22).
- 2026-12-03 — In progress (Claude Opus 5.5). User Briefing approved with changes: the core preset tables now, the Godot preset Resource left to WT-008 (RQ-51); `RheoState` becomes a RefCounted class; reference values inline in `tests/vectors/math.rs` and `rng.rs`; the core takes world time in ms (`state_at(seed, day, time_of_day_ms)`), not ticks.
- 2026-12-03 — Code and tests done, all checks green except `cargo xtask check names` (`RheoState` not yet listed). Waiting on the orchestrator's hot-file edits: Cargo.lock (`thiserror`, RQ-19), `frozen_names.toml` (units, `RheoState`, preset ids), `repository_layout.md` (`tests/vectors/math.rs`, `rng.rs`), spec §2.3 (ms). Work 7 stays open until then. `time_of_day_at` (WT-004) and `forecast` (stage 2) are not in this task.
- 2026-12-03 — Hot-file edits done with the orchestrator's go: `thiserror` in `rheo_sim` (Cargo.lock), `frozen_names.toml`; the orchestrator edited `repository_layout.md`. Checks [M1]: fmt, clippy (default and `--no-default-features`), nextest 71/71, doctests 9, `cargo xtask check` ok, `cargo deny check` ok, `cargo xtask build`, headless import, `rheo_itest` 0 failures, GdUnit4 6/6. Status in_review. Spec §2.3 (ms) and the WX-14 revision are the orchestrator's.
- 2026-12-03 — Decisions logged by the orchestrator: interview 24 R4 (RQ-49 `state_at` takes `time_of_day_ms`; RQ-50 `RheoState` is a RefCounted class; RQ-51 preset tables here, the preset `Resource` in `authoring/presets.rs` goes to WT-008; RQ-52 inline vectors in `tests/vectors/`) and interview 20 R1 (WX-14 revised: free roam on a saved game clock with one sync at multiplayer join; WI-023 superseded). The code already follows them (`GameClock`, `ticks_to_world_ms`).
- 2026-12-03 — Review fixes (rheo-reviewer, approve with changes): `Pcg32::next_signed` no longer fails at span 2^30 (test at the bound); one `Rate::MAX_TERM` cap (10^8) and corrected range docs in `world_time.rs` and `clock.rs`; a proptest mixing `Core::update` and `Core::seek`; `RheoState.equals(null)` is false; new GdUnit4 suite `tests/gdunit/test_core_api.gd`; Done-when 2 evidence lists `thiserror`; WI-023 dropped from the header (superseded by the WX-14 revision, interview 20 R1). Checks [M1] rerun: see the report.
- 2026-12-03 — Second review (rheo-reviewer, Opus, high effort): approve with changes. Fixed: the input range of `WorldTime::normalised` and `state_at` is documented by the normalised day, not the total ms (important); PCG stream-id doc (low 63 bits); `lerp_i32` comment; `Wind::from_dir8` clamp doc; WT-008 citation in `presets.rs`; clock docs cite the WX-14 revision R1; `timeline.rs` derives 8 from `KEYS_PER_DAY`; test renamed to `update_reports_the_phase_order_and_matches_state_at`; `RheoState` is `no_init` (no `RheoState.new()` in GDScript). Left to the orchestrator: spec §2.3 lists `preset_ids`, `preset`, `is_valid_preset_id`, `DAY_MS`; at `done`, move `RheoState` to `[frozen.classes]` and the preset ids to `[frozen.presets]`.
- 2026-12-03 — Done (orchestrator, Claude Opus 5.5) after two reviews. `RheoState` moved to `[frozen.classes]` and the preset ids to `[frozen.presets]`; spec §2.3 lists `preset_ids()`, `preset(id)`, `is_valid_preset_id(id)` and `DAY_MS`.

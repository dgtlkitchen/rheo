---
id: WT-003
title: "Determinism test suite on every platform"
status: done
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-002]
ideas: [WI-610, TQI-002, TQI-018]
---

# WT-003 · Determinism test suite on every platform

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-002 | WI-610, TQI-002, TQI-018 |

## Goal

Prove the core gives the same result on every platform the game ships on.

## Work

- [x] Golden state hashes for a set of seeds, days and ticks (`rheo_sim/tests/determinism.rs`, vectors in `tests/vectors/`, RQ-15), checked in CI on Linux x64 (on push), and on Windows x64 and macOS arm64 (by hand, RQ-67). macOS x64 is best effort and untested (TQ-07).
  - Passing in CI on all three (rows below). Keys are (seed, day, time_of_day_ms), the hash is `Weather::checksum`: 12 single moments, one digest over a grid (seeds 0, 42, `u64::MAX`; every 5th day of −365..365; 8 times of day), and two straight runs of 10,000 tick reads (consecutive ticks across a midnight; every 997th tick over about a month).
- [x] A test that seeks in random order and compares with a straight run.
  - `seeking_in_random_order_matches_the_straight_run`: one core seeks all 10,000 reads of each run in an order shuffled by a fixed PCG stream and matches the checksum at every stop.
- [x] A small hash call on `RheoCore` that the game's own golden tests can use.
  - Nothing added (User Briefing): it is `RheoCore.state_at(seed, day, time_of_day_ms).checksum()` in `rheo/src/core_api.rs` (RQ-49, RQ-50, WT-002; GDScript use in `tests/itest/test_core_api.gd`). It returns `Weather::checksum`, the value the golden vectors pin, as a signed 64-bit integer. No GDScript test compares it with a golden value.
- [x] Every test here is headless and needs no GPU, so it runs in hosted CI (technical spec E13).
  - Headless: the tests use `rheo_sim` only (no Godot, no GPU). They ran on the hosted runners below. macOS x64: not run: no runner (RQ-67; TQ-07 best effort, untested; User Briefing 2026-12-04).

## Done when

- [x] CI is green on Linux x64, Windows x64 and macOS arm64 with identical hashes.

  | Platform | Where | Result |
  |---|---|---|
  | macOS arm64 | local, Apple M1, macOS 27.3, rustc 1.100.0, shared working copy at ff3cbd4, with this task's and sibling sessions' uncommitted changes, `cargo nextest run --workspace --no-tests=pass` | 182/182 passed, the 5 `determinism` tests among them (2026-12-04). Not a CI run |
  | macOS arm64 | local, the same M1, clean export of ff3cbd4 plus this task's files (rheo-reviewer), `cargo nextest run -p rheo_sim --test determinism`, also with `--release` | 5/5 passed in both (2026-12-04). Not a CI run |
  | Linux x64 | CI, on push: [run 47341035229](https://github.com/dgtlkitchen/rheo/actions/runs/47341035229), `ubuntu-26.04`, rustc 1.100.0, 296d496 | success; nextest 182/182, the 5 `determinism` tests among them (2026-12-04) |
  | Linux x64 | CI, manual `os=all`: [run 47341049690](https://github.com/dgtlkitchen/rheo/actions/runs/47341049690), `ubuntu-26.04`, 296d496 | success; 182/182, the 5 `determinism` tests among them |
  | Windows x64 | CI, the same `os=all` run, `windows-2025-vs2026`, `x86_64-pc-windows-msvc` | success; 182/182, the 5 `determinism` tests among them, against the same committed values |
  | macOS arm64 | CI, the same `os=all` run, `macos-26-arm64`, `aarch64-apple-darwin` | success; 182/182, the 5 `determinism` tests among them, against the same committed values |
  | macOS x64 | CI | not run: no runner (RQ-67; TQ-07 best effort, untested; User Briefing 2026-12-04). The risk stays open |

  - Extra, not counted as macOS x64 evidence: `cargo nextest run -p rheo_sim --test determinism --target x86_64-apple-darwin` on the same M1 under Rosetta: 5/5 passed with the same committed values.
- [x] Changing one preset value changes the hash (the test can fail).
  - `changing_one_preset_value_changes_the_hash` (passes on the M1 row above): for each of the eight built-in presets, changing its fog by 10,000/65,536 in a copy of the set changes the checksum at a moment where that preset holds at least half the weight, and changes the grid digest. Control: the set rebuilt from unchanged copies gives the golden digest.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): headless scope.
- 2026-12-03 — Edits after interview 24 (RQ-15).
- 2026-12-03 — Interview 24 R4 (RQ-49, RQ-50): golden state hashes key on (seed, day, time_of_day_ms); `RheoState.checksum()` is the small hash call.
- 2026-12-04 — Interview 24 R8 (RQ-67): CI runs on Linux on every push; Windows and macOS only by hand (`cargo xtask ci dispatch --os all`). "CI is green on all runners" is shown with such a run. No hosted macOS x64 runner is set up.
- 2026-12-04 — In progress (Claude Sonnet 5.5). User Briefing approved with "no Intel": no macOS x64 CI leg is added, so macOS x64 stays "not run: no runner". No new `RheoCore` method (the 2026-12-03 line above) and no GDScript golden check.
- 2026-12-04 — Tests and golden values written (computed on the M1). A first mutation step of +1,000 fog left the `clear` preset's hash unchanged at the chosen moment: its fog is 0, and a spell's random stray (±5,243) clamped the result back to 0. The step is now 10,000. Golden values change whenever the presets, the schedule or `Weather::checksum` change (WT-011 tunes presets); regenerating them is a behaviour change with a Log line. Checks [M1]: fmt, clippy (workspace, and `rheo --no-default-features`), nextest 182/182, doctests, `cargo xtask check` ok, `cargo deny check bans licenses sources` ok. Not run: advisories (weekly in CI), `rheo_itest` and Godot steps (no Godot-side file changed). Status in_review.
- 2026-12-04 — Reviewed (rheo-reviewer, Opus): approve with changes, applied. Work and Done when reworded to the user's briefing decision (no Intel leg) and spec §12 and §14: CI means Linux x64, Windows x64 and macOS arm64; macOS x64 stays best effort and untested (TQ-07), and WP-0030's runner is no longer asked of this task. The review also holds `done` until a push and a manual `os=all` run fill the CI rows.
- 2026-12-04 — Done. 296d496 pushed to `main`; the push runs of `rust` and `godot` (Linux) and `lint`, and a manual `rust` run with `os=all` (`gh workflow run rust.yml -f os=all`), all succeeded. Linux x64, Windows x64 and macOS arm64 reproduce the committed golden values. macOS x64 stays untested (TQ-07).

---
id: WT-003
title: "Determinism test suite on every platform"
status: todo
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

- [ ] Golden state hashes for a set of seeds, days and ticks (`rheo_sim/tests/determinism.rs`, vectors in `tests/vectors/`, RQ-15), checked in CI on Windows x64, macOS arm64, macOS x64 and Linux x64.
- [ ] A test that seeks in random order and compares with a straight run.
- [ ] A small hash call on `RheoCore` that the game's own golden tests can use.
- [ ] Every test here is headless and needs no GPU, so it runs in hosted CI (technical spec E13). macOS x64 runs on the runner the game uses for it (WP-0030).

## Done when

- [ ] CI is green on all runners with identical hashes.
- [ ] Changing one preset value changes the hash (the test can fail).

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Technical edits after interview 23 (TQ-10): headless scope.
- 2026-12-03 — Edits after interview 24 (RQ-15).
- 2026-12-03 — Interview 24 R4 (RQ-49, RQ-50): golden state hashes key on (seed, day, time_of_day_ms); `RheoState.checksum()` is the small hash call.
- 2026-12-04 — Interview 24 R8 (RQ-67): CI runs on Linux on every push; Windows and macOS only by hand (`cargo xtask ci dispatch --os all`). "CI is green on all runners" is shown with such a run. No hosted macOS x64 runner is set up.

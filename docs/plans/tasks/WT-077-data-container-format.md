---
id: WT-077
title: "Data container format: .ovcd readers, writers and checks"
status: done
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-002]
ideas: [TQI-003]
---

# WT-077 · Data container format: .ovcd readers, writers and checks

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-002 | TQI-003 |

## Goal

Give every file the simulation reads one hashed, versioned, integer-only format (technical spec §4).

## Work

- [x] `rheo_sim::data` (`container.rs`, `reader.rs`, `writer.rs`, `compress.rs`, `kind.rs`, `kinds/*.rs`, RQ-22): the container of spec §4.1. That is magic, container version, kind and kind version, header and payload sizes, compression (none or zstd through `ruzstd`, RQ-21), a header, a little-endian integer payload, and a SHA-256 trailer through `sha2`.
- [x] The reader returns integer types only; `rheo::physics::data_load` loads the bytes with `FileAccess` and exposes `PackedInt32Array`, `PackedInt64Array` (fields stored as `u32`), `PackedByteArray`, plain integers and `String` (the kind and the device name) to GDScript (RQ-55, R5.6). It never returns a `float`, a `Resource` or a `Node`, so `rheo_sim::rules` and `game/sim/` can use the result as data constants (physics §6.1 rule 1).
- [x] Version rules: a reader accepts its own major version only. It rejects a file with a wrong hash, size or magic, with an error that names the file and the field.
- [x] Kind headers for `WVOL`, `FCON`, `SPIL`, `FIRE`, `SPOT` and `GRND` (spec §4.2), each with its units written in the header: mm, ticks, Q16, Q14.
- [x] Provenance fields in every header: tool version, parameter hash, date and device name (TQI-023).
- [x] A command-line tool, `cargo xtask ovcd-dump <file>`, prints any file as text for reviews and diffs (an xtask command to add to repository_layout.md when built).
- [x] The kind table and its versions join the frozen-names list of WT-001.

## Done when

- [x] nextest tests in CI, with proptest round trips (RQ-15):
  - a round trip of every kind;
  - one flipped bit in the payload is caught by the hash check;
  - a wrong major version is rejected;
  - a zstd file reads back the same as an uncompressed one.
  - Evidence [M1], CI not run yet (nothing is committed): `native/crates/rheo_sim/tests/container_roundtrip.rs` holds the six proptest round trips (none and zstd, `AnyKind` equality, flipped bit → `hash: SHA-256 mismatch`, kind and container major +1 with a valid hash → `WrongVersion`, newer minor with extra header and payload bytes reads, every truncation fails), a newer kind minor with an extra unit code, header bytes and payload bytes reads, the same bytes without the minor bump are refused, a newer container minor may set reserved bytes, record lists honour a longer stride only for a newer minor, random bytes never panic, random kind fields behind a valid front, provenance and unit table (kind minor 0 and 1, none and zstd) never panic, and golden tests; `tests/container_hostile.rs` covers crafted files that pass the hash (a header announcing 12.9 GB, a `u32::MAX` node count, longer WVOL and FIRE records of a newer minor, non-zero unused WVOL fields). `container_hostile.rs` also runs 2048 mutated and rehashed golden files (minor 0 and 1, none and zstd) and proves the payload cap (its own field `payload size`), the cut-off of a newer-minor frame at the cap, and that a FIRE count under the cap is checked against the bytes present. `cargo nextest run -p rheo_sim -p xtask`: 157 passed. Tick when `rust.yml` passes on the commit.
  - Evidence [CI] 2026-12-04, commit cecfb74 (contains a72ac2a), all passed: `rust.yml` run 47297082799 (ubuntu-26.04), manual `windows.yml` run 47297138384 (windows-2025-vs2026) and `macos.yml` run 47297143983 (macos-26-arm64). `cargo nextest run --workspace --locked --profile ci`: 168/168 on each OS, with all 13 `rheo_sim::container_roundtrip` tests (the six `*_round_trips` proptests, `random_bytes_never_panic`, `random_kind_fields_never_panic`, `errors_name_the_field`, `versions_match_frozen_names`, `zstd_golden_file_reads_back_the_uncompressed_value` and both golden tests) and the `rheo_sim::container_hostile` tests, `mutated_golden_files_never_panic` included. The Windows and macOS `godot / headless` jobs ran the three `rheo_itest::data_load` tests, all passed, `itest: 0 failures`.
- [x] The same file gives the same SHA-256 on every CI OS (a golden hash in the tests).
  - Evidence [M1]: `tests/vectors/container.rs` pins one uncompressed file per kind by SHA-256, and the SPOT file byte by byte against the documented layout; an independent Python rebuild of those bytes gives the same hash (e1f3f796…). Passes on macOS arm64. Linux CI, and the manual `windows.yml` and `macos.yml` runs (RQ-42), are still to run after the commit.
  - Evidence [CI] 2026-12-04, commit cecfb74: `golden_hashes_are_the_same_on_every_os` and `golden_spot_bytes_match_the_documented_layout` passed on ubuntu-26.04 (run 47297082799), windows-2025-vs2026 (run 47297138384) and macos-26-arm64 (run 47297143983): the same six SHA-256s on Linux, Windows and macOS.
- [x] The clippy deny lists of `rheo_sim` pass on `data` (RQ-16).
  - Evidence [M1]: `cargo clippy --workspace --all-targets -- -D warnings` and `cargo clippy -p rheo --no-default-features -- -D warnings` clean, `rheo_sim`'s deny list in `lib.rs` untouched, no `#[expect]` or `allow` added. 2026-12-03, base commit 9dabb10 plus this change.

## Notes

- The game must export `*.ovcd` as non-resource files (an `export_presets.cfg` revision, a work item of the game task WP-0040; WT-009 is retired).

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): wording.
- 2026-12-03 — Edits after interview 24 (RQ-15, RQ-16, RQ-21, RQ-22).
- 2026-12-03 — Interview 24 R2 (RQ-36): data is loaded from `rheo/data/folder` (default `res://rheo_data/`); `rig` reads the setting and hands the folder to `physics`.
- 2026-12-03 — Started by Opus 5.5 (claude-opus-5-5) after the user approved the briefing; interview 24 R5 (RQ-53 to RQ-59).
- 2026-12-03 — Built by Opus 5.5. Container 1.0 and six kinds at 1.0 (RQ-53): 32-byte front; kind header = provenance (RQ-56) + unit table + fields; little-endian payload; SHA-256 trailer. The reader checks magic, versions, kind, compression, reserved bytes, exact size and the hash before decoding; zstd decoding is bounded by the size the header announces. Errors are `SimError::Data { field, problem }`; `RheoData` and `ovcd-dump` add the path. `Q14` added (RQ-54). `RheoData` (RQ-55) and three `rheo_itest` tests; `cargo xtask ovcd-dump`. Frozen names: `RheoData`, `q14` and the kind versions are provisional; a test keeps the versions in step with `frozen_names.toml`.
- 2026-12-03 — Bench [M1, M1 Mac, `cargo bench -p rheo_sim --bench container_io`]: a 128×128 spill with 40 keyframes is 3 932 635 bytes uncompressed and 95 489 bytes as zstd; write 3.2 ms (none) and 11.0 ms (zstd), read 3.2 ms (none) and 2.8 ms (zstd), of which SHA-256 is 2.1 ms. No extra crate pays for itself here (RQ-59), so none was added.
- 2026-12-03 — Checks [M1], first pass: fmt, clippy (default and `--no-default-features`), nextest 118/118, doctests, `cargo xtask check` (all ok), `cargo deny check` ok, `cargo xtask build`, headless import without errors, `tests/itest/runner.tscn` 0 failures (the three `data_load` tests pass). Jolt run skipped: no physics code changed. Status in_review.
- 2026-12-03 — Format fixes before review (still 1.0, nothing shipped): the unit table is append-only and a newer minor may carry more codes; every fixed-size record list (WVOL volumes, FCON cones, SPIL rectangles, FIRE nodes) carries its record size; a newer container minor may use the reserved bytes. The WVOL, FCON, SPIL and FIRE golden hashes changed with the record sizes; SPOT and GRND did not. `RheoData` returns `u32`-stored lists as `PackedInt64Array` always and narrower fields as `PackedInt32Array`, so a field's type never depends on its values; a folder without a trailing `/` (`res://`) joins correctly. Spec §4.1 says one zstd frame.
- 2026-12-03 — Checks [M1], final: `cargo fmt --all --check` ok; clippy default and `--no-default-features` ok; nextest 119/119; doctests ok; `cargo xtask check` all ok; `cargo deny check` ok; `cargo xtask build`; headless import with 0 errors; `tests/itest/runner.tscn` 0 failures (the 3 `data_load` tests pass). Jolt run skipped: no physics code changed. Open: the CI runs of both Done-when items, and who hands `RheoData` the folder (`rig`, RQ-36; not built yet).
- 2026-12-03 — Interview 24 R5.6: the user keeps `RheoData`'s `PackedInt64Array` for `u32`-stored id lists and the device name as a `String` (RQ-55).
- 2026-12-03 — Review by rheo-reviewer (Opus 5.5, high): changes needed; all findings fixed, nits included. Blocking: no decoded payload may exceed `MAX_PAYLOAD` (256 MiB), checked from the header before decoding and in the writer; FIRE no longer reserves memory from an unchecked count. Should-fix: the fuzz test now keeps a valid provenance and unit table so random bytes reach the kind decoders, at kind minor 0 and 1 and as zstd; SPOT level, valve and cycle records and FCON strength records carry a record size (RQ-53 reading in R5 updated); `RheoData` refuses backslashes and an empty folder; the proptest regressions file is gone and persistence is off; overflow is written `checked_*`/`saturating_*` with ranges stated. Nits: one zstd frame in docs, unused WVOL fields must be zero (one value, one hash), WVOL output carries `current_mode`, SPOT wind is zero or more, doc lines within 100 columns, newer-minor zstd and longer-record tests, the itest removes its files, RQ-55 and Work item 2 list every returned type. The FCON and SPOT golden hashes changed (SPOT bytes re-checked by hand and with Python); the others did not. New file `tests/container_hostile.rs` (layout row added).
- 2026-12-03 — Checks [M1] after the review fixes: clippy default and `--no-default-features` ok; `cargo nextest run --workspace --no-tests=pass` 162/162; doctests ok; `cargo xtask check` all ok; `cargo deny check` ok; fmt clean on WT-077's files (the remaining diffs are WT-010's work in `rheo_sim/src/core`); `cargo xtask build`; headless import with 0 errors; `tests/itest/runner.tscn` 0 failures, the 3 `data_load` tests pass and leave no files in `user://`. Jolt run skipped: no physics code changed. Status stays in_review; the two CI Done-when items wait for a commit.
- 2026-12-03 — Second review by rheo-reviewer (Fable 5.2, medium): changes needed, no blockers; all fixed, nits included. The user lowered the payload cap from 256 MiB to 32 MiB (interview 24 R5.7); the cap check has its own field (`payload size`) and its real worst case is stated in `container.rs`. Tests now prove what they claim: the cap test asserts `payload size`, a newer-minor frame decoding past the cap is cut off, a FIRE count of 1 000 000 under the cap fails `FIRE nodes: Truncated`, and the path-guard itest writes `spots/a.ovcd` first and asserts the guard's own messages. Nits: zstd window limited to the announced size (at least 1 MiB); `ymd` saturates; the check order in `container.rs` corrected; `fire.rs` says its neighbour list and fuel grid have no record size; grid cell sizes must be positive and WVOL half extents not negative; the newer-minor test appends an unknown unit code (200); a mutate-and-rehash fuzz over the golden files. Golden hashes unchanged.
- 2026-12-03 — Checks [M1] after the second review's fixes: clippy default and `--no-default-features` ok; `cargo nextest run --workspace --no-tests=pass` 167/167; doctests ok; `cargo xtask check` all ok; `cargo deny check` ok; fmt clean on WT-077's files; `cargo xtask build`; headless import with 0 errors; `tests/itest/runner.tscn` 0 failures, the 3 `data_load` tests pass and leave no files in `user://`. Status stays in_review; the two CI Done-when items wait for a commit.
- 2026-12-04 — CI on cecfb74 (contains a72ac2a) passed on Linux, Windows and macOS; the nextest, proptest, golden-hash and `data_load` itest runs are confirmed in the logs. Both CI Done-when items ticked. Status done (Opus 5.5).

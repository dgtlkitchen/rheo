---
id: WT-077
title: "Data container format: .ovcd readers, writers and checks"
status: todo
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

- [ ] `rheo_sim::data` (`container.rs`, `reader.rs`, `writer.rs`, `compress.rs`, `kind.rs`, `kinds/*.rs`, RQ-22): the container of spec §4.1. That is magic, container version, kind and kind version, header and payload sizes, compression (none or zstd through `ruzstd`, RQ-21), a header, a little-endian integer payload, and a SHA-256 trailer through `sha2`.
- [ ] The reader returns integer types only; `rheo::physics::data_load` loads the bytes with `FileAccess` and exposes `PackedInt32Array`, `PackedByteArray` and plain integers to GDScript. It never returns a `float`, a `Resource` or a `Node`, so `rheo_sim::rules` and `game/sim/` can use the result as data constants (physics §6.1 rule 1).
- [ ] Version rules: a reader accepts its own major version only. It rejects a file with a wrong hash, size or magic, with an error that names the file and the field.
- [ ] Kind headers for `WVOL`, `FCON`, `SPIL`, `FIRE`, `SPOT` and `GRND` (spec §4.2), each with its units written in the header: mm, ticks, Q16, Q14.
- [ ] Provenance fields in every header: tool version, parameter hash, date and device name (TQI-023).
- [ ] A command-line tool, `cargo xtask ovcd-dump <file>`, prints any file as text for reviews and diffs (an xtask command to add to repository_layout.md when built).
- [ ] The kind table and its versions join the frozen-names list of WT-001.

## Done when

- [ ] nextest tests in CI, with proptest round trips (RQ-15):
  - a round trip of every kind;
  - one flipped bit in the payload is caught by the hash check;
  - a wrong major version is rejected;
  - a zstd file reads back the same as an uncompressed one.
- [ ] The same file gives the same SHA-256 on every CI OS (a golden hash in the tests).
- [ ] The clippy deny lists of `rheo_sim` pass on `data` (RQ-16).

## Notes

- The game must export `*.ovcd` as non-resource files (an `export_presets.cfg` revision, written with WT-009).

## Log

- 2026-12-03 — Written from the technical spec after interview 23 (TQ-10).
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): wording.
- 2026-12-03 — Edits after interview 24 (RQ-15, RQ-16, RQ-21, RQ-22).
- 2026-12-03 — Interview 24 R2 (RQ-36): data is loaded from `rheo/data/folder` (default `res://rheo_data/`); `rig` reads the setting and hands the folder to `physics`.

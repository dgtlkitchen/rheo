---
name: rheo-sim
description: Rules for Rheo's deterministic crate native/crates/rheo_sim (units, integer maths, PCG, checksums, core clock and state, the .ovcd data container, environment rules) and its tests (golden vectors, proptest, insta, divan/criterion benches). Read before editing anything under native/crates/rheo_sim/, writing a rule, a data kind, a vector file, or reviewing determinism.
---

# rheo_sim: the deterministic core

Same inputs, same outputs, on every platform, forever. Spec §3 (integer rules), §4 (data), §8 (rules), §10 (time). Decisions TQ-11 to TQ-15, RQ-06, RQ-21, RQ-22.

## Hard rules (lints enforce them; never silence one)

- **No floats:**
  - no `f32` or `f64` arithmetic (`clippy::float_arithmetic`);
  - no float trig, sqrt, pow, exp or ln (`clippy.toml` `disallowed-methods`).
  - Use `math::trig` (Turn16, generated table), `math::isqrt` and `math::q16`.
- **No unstable order or time:**
  - no `HashMap` or `HashSet`: use `Vec` by stable id or `BTreeMap`;
  - no `Instant` or `SystemTime`;
  - no random numbers except `rng` (PCG streams seeded per system).
- **No panics:**
  - no `unwrap`, `expect`, `panic!` or slice indexing.
  - Use `.get()` and return `Result<_, SimError>`.
- **No `as` casts:**
  - use `From`/`TryFrom`, or `math::int` helpers that name their overflow behaviour.
- **No Godot:**
  - this crate never depends on `godot`.
  - Floats meet the rules only in `rheo::physics::quantise`.

## Units and arithmetic

- **Units:** length in mm, time in ticks (120 per second) and world ms, angles in 1/65536 of a turn (`Turn16`), wind in eight directions (`Dir8`), speed in mm per tick, fractions in Q16 (65536 = 1.0).
  - Each is a newtype in `units.rs`. No API passes a bare integer for a unit.
- **Division:** grid and cell maths on values that can be negative use `floor_div` and `posmod`. Plain `/` and `%` truncate toward zero.
- **Overflow:** say it in code:
  - `wrapping_*` for checksums and PCG;
  - `checked_*` with a `SimError` where overflow is a bug;
  - `saturating_*` where clamping is the rule.
  - A Q16 × Q16 product goes through `i64` and shifts back.
  - Each helper's doc comment states its input range.
- **Checksums:** FNV-1a 64 over little-endian integers (`hash::fnv`). File hashes are SHA-256 (`hash::sha256`, `sha2`).
- **Order:** rules run in a fixed order (`rules::step`). Bodies are processed by stable id, and over-cap items are dropped by the stable rule in `rules::caps` and counted.

## Data (`.ovcd`, spec §4)

- **Layout:** header and versions, then the per-kind header, then a payload of little-endian integers only, then a SHA-256 trailer.
- **Compression:** none or zstd through `ruzstd`.
- **Versions:** a reader accepts its own major version only. A minor version adds fields at the end.
- **New fields** go at the end of a kind; bump the minor and add a round-trip test.

## Tests

| Kind | Where | Tool |
|---|---|---|
| Unit tests | `#[cfg(test)] mod tests` at the bottom of each file | nextest |
| Cross-platform golden vectors | `tests/vectors/*.toml`, read by `tests/math_vectors.rs`, `rng_vectors.rs`, `rules_*.rs` | nextest; the same file must pass on macOS, Linux and Windows CI |
| Property tests | inside the integration tests (`proptest!`) | proptest. Round trips, floor_div/posmod identities, Q16 bounds |
| Snapshots | `tests/snapshots/` | insta. Review with `cargo insta review`; never accept blindly |
| Determinism | `tests/determinism.rs`: same inputs over 10,000 ticks give the same checksum | nextest |
| Benches | `benches/` | divan (`rules_at_caps`, `rng_hash`), criterion (`container_io`); never in CI |

A changed golden vector or snapshot is a **behaviour change**:
- say so in the task Log;
- a rule change that alters results needs the game's replay epoch (host-task, host-task).

## Commands

```sh
cargo clippy -p rheo_sim --all-targets -- -D warnings
cargo nextest run -p rheo_sim
cargo test -p rheo_sim --doc
cargo bench -p rheo_sim --bench rules_at_caps    # on demand
```

# Rust code rules

The code rules of interview 24 (RQ-16, RQ-18, RQ-19). Lints enforce most of them; the rest are review rules.

## Enforced by lints

| Rule | Where | How |
|---|---|---|
| rustfmt, edition 2024, width 100 | all | `rustfmt.toml`, CI `cargo fmt --check` |
| clippy `all` + `pedantic`, no warnings | all | `[workspace.lints]`, CI `-D warnings` |
| No `unsafe`, except per module in `gpu/` and the gdext entry points, each with `// SAFETY:` or a `reason` | all | `unsafe_code = "deny"` |
| Docs on every pub item | all | `missing_docs = "warn"` |
| No floats, no float maths, no `HashMap`/`HashSet`, no wall clock | `rheo_sim` | `clippy.toml` + `#![deny]` in `src/lib.rs` |
| No `unwrap`, `expect`, `panic!`, slice indexing | `rheo_sim` | `#![deny]` in `src/lib.rs` |
| No `as` casts; `From`/`TryFrom` or named checked/wrapping helpers | `rheo_sim` | `clippy::as_conversions`, `cast_*` |
| No glob imports | `rheo_sim`; review elsewhere | `clippy::wildcard_imports` |
| At most 600 lines per `.rs` file, tests excluded | all | `cargo xtask check file-size` |

## Review rules

- **Modules:** `foo.rs` plus `foo/`, never `mod.rs`.
- **Units are newtypes** (`Mm`, `MmPerTick`, `Tick`, `WorldMs`, `Q16`, `Turn16`, `Dir8`, `BodyId`, `OwnerId`). APIs never pass bare `i32`/`i64`/`u32` for a unit.
- **Overflow is spelled out:** `wrapping_*`, `checked_*` or `saturating_*`, with the input range in the doc comment. A product of two Q16 values is computed in 64 bits and shifted back.
- **Order:** iterate by stable id (`Vec`, `BTreeMap`), never by hash order.
- **Errors:** one `thiserror` enum per crate (`SimError`, `RheoError`). `rheo_sim` returns `Result` and never panics. At the Godot boundary an error becomes `godot_error!` or `godot_warn!`, and the module turns itself off (spec §13).
- **Logging:** the godot crate's macros only (`godot_print!`, `godot_warn!`, `godot_error!`). No log window of our own.
- **Panics:** release builds unwind, so gdext can catch a panic and report it. A panic is still a bug.
- **GPU resources:** every `RenderingDevice` RID is owned by a Drop guard (`gpu::resource::OwnedRid`). Nothing calls the main device outside the render thread.
- **Floats** belong to presentation (`rheo` modules) and to the one boundary `rheo::physics::quantise`.

# native/

Rheo's Rust code (interview 24, RQ-03). The workspace manifest is `Cargo.toml` at the repository root; the full file list is [repository_layout.md](../docs/plans/repository_layout.md).

| Crate | What | Godot? | Shipped |
|---|---|---|---|
| `crates/rheo_sim` | Pure deterministic core: units, integer maths, PCG, checksums, core, `.ovcd` data, environment rules | no | inside `librheo` |
| `crates/rheo` | The GDExtension (`librheo`): GPU driver, field, modules, physics adapter, rig, authoring, debug | yes | yes |
| `crates/rheo_editor` | Studio, bottom panel, inspector shortcuts, gizmos, bakes; linked into `rheo` by its `editor` feature | yes | editor builds |
| `crates/rheo_itest` | Rust tests inside headless Godot | yes | never |

## Commands

```sh
cargo xtask build            # host library -> addons/rheo/bin/debug/
cargo xtask build --release  # -> addons/rheo/bin/release/
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo xtask check            # module table, frozen names, references, file size, ...
```

## Rules

- Code rules: [docs/rust_style.md](../docs/rust_style.md).
- `rheo_sim` has no Godot dependency and denies floats, disallowed maths and types (`clippy.toml`), panics, `unwrap`, indexing and `as` casts (`src/lib.rs`).
- `rheo_editor` does not depend on `rheo`. It reaches runtime classes through Godot's object API and shares types through `rheo_sim`. `rheo_itest` talks to Rheo only through Godot's class API, so Rheo's classes are never registered twice.
- x86_64 builds use `target-cpu=x86-64-v3` (`.cargo/config.toml`).
- Third-party crates come only from `[workspace.dependencies]` (the allow-list). Adding one is a logged decision.

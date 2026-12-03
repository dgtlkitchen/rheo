---
name: rheo-rust
description: How Rheo's Rust code is organised and written with gdext (the `godot` crate 0.5.6, api-4-7). Read before creating or editing any .rs file in native/ or xtask/, adding a Godot class, an #[export] property, a #[func], a module, a crate dependency or a lint exception, or when looking up the gdext API.
---

# Rheo Rust

Rules: [docs/rust_style.md](../../../docs/rust_style.md). Layout: [repository_layout.md](../../../docs/plans/repository_layout.md). Decisions: interview 24, `RQ-03` to `RQ-31`.

## Crates and who may use whom

| Crate | Kind | May depend on | Notes |
|---|---|---|---|
| `rheo_sim` | rlib | allow-listed pure crates | No `godot`. Deterministic; see the `rheo-sim` skill |
| `rheo` | cdylib + rlib | `godot`, `rheo_sim`, `rheo_editor` (feature `editor`) | The library Godot loads (`addons/rheo/rheo.gdextension`, entry `rheo_init`) |
| `rheo_editor` | rlib | `godot`, `rheo_sim` | Never `rheo` (that would be a cycle). Reaches runtime classes through Godot's object API |
| `rheo_itest` | cdylib | `godot` | Never links `rheo`: Rheo's classes would register twice. Talks to Rheo through `ClassDB` |
| `xtask` | bin | `clap`, `sha2` (RQ-32) | Dev only |

Inside `rheo`, module dependencies follow spec §2.1: `gpu` uses nothing above it; `field`, `sky`, `clouds`, `water`, `gas`, `floaters`, `fire`, `weather` may use `gpu`, `field` and `rheo_sim`; `rig` uses every runtime module; `authoring` and `debug` may use runtime modules. `cargo xtask check modules` will enforce it.

## Adding things

- **A module:** add it to `repository_layout.md` first, then `foo.rs` with a `//!` doc and `pub mod` lines, and `foo/` for children. Never `mod.rs`.
- **A crate dependency:** only from `[workspace.dependencies]` (`dep.workspace = true`). A crate not listed there needs the user's decision (an interview revision). Never add one yourself.
- **A Godot class:** in the module that owns it; check its name against `frozen_names.toml` (a new class name goes under `[provisional]`).

```rust
use godot::prelude::{Base, GodotClass, Node3D, godot_api};

/// One line on what it is. (`missing_docs` is on.)
#[derive(GodotClass)]
#[class(tool, init, base = Node3D)] // `tool` only if it must run in the editor
pub struct RheoThing {
    base: Base<Node3D>,
}

#[godot_api]
impl RheoThing {
    /// Callable from GDScript.
    #[func]
    fn do_it(&mut self) {}
}
```

- **`#[export]` fields** generate undocumented public accessors. Put such a class in its own file with a module-level `#![expect(missing_docs, reason = "gdext generates undocumented accessors for #[export] fields")]` (see `rheo/src/rig/node.rs`).
- **Import only what you use:** `use godot::prelude::{...}` and `use godot::classes::...`, with no glob imports. `RefCounted` used only inside `#[class(base = ...)]` is not an import.
- **`unsafe`** is denied. The only exceptions are the `entry.rs` files and per-module code in `rheo::gpu`, each with `#![expect(unsafe_code, reason = ...)]` or `#[expect]` plus a `// SAFETY:` comment.
- **Lint exceptions** use `#[expect(lint, reason = "...")]`, so a fixed lint fails the build instead of rotting. Never use a bare `allow` or crate-wide silencing.
- **Errors:** a `thiserror` enum per crate. At the Godot boundary, report with `godot_error!` or `godot_warn!`; the module turns itself off (spec §13). Logs go through `godot_print!`, `godot_warn!` and `godot_error!` only.
- **Editor-only code** lives in `rheo_editor`. Release libraries are built with `--no-default-features` and carry none of it.
- **Floats** are fine in presentation modules. The simulation boundary is `rheo::physics::quantise` only.

## Looking up the gdext API

Use these in order of trust:

1. **rust-analyzer** (LSP tool): `hover` and `goToDefinition` on a gdext item jump into the bindings generated for our exact version and features.
2. **The generated sources**, which are plain Rust and grep well. They are built at `godot 0.5.6`, `api-4-7`:
   ```sh
   out=$(dirname "$(find "$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)/debug/build" -path '*godot-core*' -name node_3d.rs | head -1)")
   grep -n "pub fn " "$out/node_3d.rs" | head      # every Node3D method
   ls "$out"                                        # one file per engine class
   ```
   The macros and core types are in `~/.cargo/registry/src/*/godot-core-0.5.6/` and `godot-macros-0.5.6/`.
3. **docs.rs:** https://docs.rs/godot/0.5.6/godot/, with the exact version and never `latest`. docs.rs builds without our `api-4-7` feature, so a method that depends on the Godot version may differ. Trust 1 and 2 over it.
4. **Concepts:** the godot-rust book, https://godot-rust.github.io/book/ (registering classes, properties, signals, editor plugins, threads).

No docs MCP is installed. The local sources above are exact for our pin; a docs.rs-based MCP would not be (2026-12-03 research).

## After editing

The hook formats each `.rs` file after an edit. Then run the `rheo-verify` checks for what you touched; at minimum:

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

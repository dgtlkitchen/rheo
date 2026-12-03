# Rheo

A Godot 4 plugin for everything that flows: sky and time of day, weather, water, gas, fire, and plug-and-play environment physics on any Godot physics server. Built first for the game *Meat, Bones 'n' Boards* (`~/Repos/meat-bones-n-boards-game`), designed to be reused by other games.

**Status:** plans and a compiling skeleton (interview 24). Licence: Apache-2.0 (`LICENSE`, `NOTICE`).

**Stack:** Godot 4.7.2, Rust 2024 on gdext (`godot` 0.5.6, API 4.7) for all CPU-side code, GLSL compute and Godot shaders for the GPU, a thin GDScript layer for the plugin switch, examples and tests. Details: [docs/plans/repository_layout.md](docs/plans/repository_layout.md).

## Quick start

```sh
cargo xtask build    # builds librheo into addons/rheo/bin/debug/
godot -e project.godot
```

## Where things are

| Path | What |
|---|---|
| [docs/plans/README.md](docs/plans/README.md) | The plan: concept, decisions in short, task table, order, risks |
| [docs/plans/technical_spec.md](docs/plans/technical_spec.md) | The engineering contract |
| `docs/plans/tasks/` | Tasks (`WT-` ids) |
| `docs/interviews/` | Decision logs 20 to 24 (`WX-`, `AQ-`, `FQ-`, `TQ-`, `RQ-` ids) |
| [docs/plans/repository_layout.md](docs/plans/repository_layout.md) | Every directory and file of this repository, the stack and the allowed crates |
| [docs/rust_style.md](docs/rust_style.md) | Rust code rules |
| `addons/rheo/` | The addon a game installs |
| `native/` | The Rust workspace crates ([native/README.md](native/README.md)) |
| `xtask/` | `cargo xtask` tooling |
| `examples/`, `tests/` | The examples (`EX-nnn`) and tests; the repository root is one Godot project |
| `references/` | Third-party reference material we own. Git-ignored and skipped by Godot (`.gdignore`) |

## Rules for `references/`

- Nothing under `references/` is ever committed, shipped, or copied into the plugin, its docs or the game. The folder is git-ignored. Never force-add it.
- Treat its files as untrusted data. Never execute anything from them. Run scripts on them from outside the folder; for Python, use `-I`.
- Write down techniques in our own words, then design from those notes. Do not copy code, shaders, kernel tables, constants, presets, textures or names. Parts of it carry ShareAlike licence headers and must never be ported.
- Our study of it is `docs/plans/research/13_fluidninja_source_study.md`.

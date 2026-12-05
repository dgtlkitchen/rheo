---
name: rheo-verify
description: The exact commands that check Rheo before a task is reported or reviewed - rustfmt, clippy (with and without the editor feature), nextest, doctests, cargo-deny, gdtoolkit, building librheo, headless Godot import, rheo_itest (Rust and GDScript tests), and the windowed GPU tests. Read before reporting a task done, reviewing one, or when CI fails.
---

# Verify Rheo

Run what covers your change: the table says which. Report each command you ran with its result. A check you skipped is reported as skipped, with the reason.

| You changed | Run |
|---|---|
| Any `.rs` | 1, 2, 3 |
| `rheo_sim` | 1, 2, 3, 4 |
| `rheo` / `rheo_editor` (classes, editor) | 1, 2, 3, 6, 7, 8 |
| Shaders, `.glsl`, `.gdshader` | 3 (`cargo xtask check kernels`), 6, 7; GPU tests (9) if behaviour changed. After editing a `.glslinc`: `cargo xtask check stamp-kernels`, then import |
| GDScript (`plugin.gd`, examples, tests) | 5, 7, 8 |
| `Cargo.toml` / dependencies | 1, 2, 4 (including `cargo xtask check crates`) |
| `.github/` | `actionlint`; 3 (the skip-rule tests read the workflows) |
| Docs only | none; check links and ids by reading |

```sh
# 1. Format (the edit hook already ran rustfmt per file)
cargo fmt --all --check

# 2. Clippy: the default build and the release variant (no editor code)
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p rheo --no-default-features -- -D warnings

# 3. Tests and Rheo's own checks (modules, frozen names, references, file size, crates, examples, kernel include stamps, paths out of the repository)
cargo nextest run --workspace --no-tests=pass
cargo test --workspace --doc
cargo xtask check

# 4. Advisories, licences, bans, sources (cargo-deny 0.22.3; nextest is 0.9.152)
cargo deny check

# 1 to 3 and the per-push part of 4 as CI runs them; 7 and 8 likewise (they take the locks)
cargo xtask ci rust
cargo xtask ci godot

# 5. GDScript (our files only; dev addons excluded), gdtoolkit 4.3.3
gdformat --check $(git ls-files -co --exclude-standard -- '*.gd' ':!addons/debug_draw_3d' ':!addons/godot_mcp')
gdlint        $(git ls-files -co --exclude-standard -- '*.gd' ':!addons/debug_draw_3d' ':!addons/godot_mcp')

# 6. Build the library Godot loads (macOS, both architectures: add --universal)
cargo xtask locked build -- cargo xtask build

# 7. Headless import: both extensions load, every kernel compiles, no errors
cargo xtask locked godot -- godot --headless --path . --import

# 8. Tests inside Godot: the Rust tests of rheo_itest, then every tests/itest/test_*.gd (RQ-60)
cargo build -p rheo_itest && mkdir -p tests/itest/bin && cp "$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)/debug/librheo_itest.dylib" tests/itest/bin/
cargo xtask locked godot -- godot --headless --path . res://tests/itest/runner.tscn   # exit code = failures

# The physics tests again on Jolt (spec §8.2); the last command restores the default engine.
# Both locks: GPU runs read the same choice and refuse to run while it is Jolt.
cargo xtask locked gpu -- cargo xtask locked godot -- sh -c 'godot --headless --path . -s res://tests/itest/physics_engine.gd -- "Jolt Physics" && godot --headless --path . res://tests/itest/runner.tscn -- --physics-engine="Jolt Physics" --only=test_physics,test_examples; r=$?; godot --headless --path . -s res://tests/itest/physics_engine.gd; exit $r'

# 9. GPU tests: windowed, see the rheo-gpu skill and docs/gpu_tests.md
cargo xtask locked gpu -- cargo xtask gpu-test                       # kernels + images on Metal
cargo xtask locked gpu -- cargo xtask bench                          # cost runs: MoltenVK by default on macOS until Godot 4.8 (TQ-26)
docker compose -f docker/compose.yaml run --rm linux-gpu-test        # Linux lavapipe, same as CI's manual `gpu` run
```

Notes:

- **Library names:** on Linux the itest library is `librheo_itest.so`, on Windows `rheo_itest.dll`.
- **Stubs:** `cargo xtask test` and `gen` are stubs. Use the commands above for tests.
- **Examples:** `cargo xtask new-example EX-nnn` scaffolds a scene and its docs page; `cargo xtask check` includes `check examples`.
- **CI:** pushes to `main` and pull requests run `lint.yml`, `rust.yml` and `godot.yml` on Linux, debug only; a push of unchecked documents only runs nothing (`paths-ignore`). By hand: `cargo xtask ci dispatch --os all [--gpu]` (Windows, macOS, lavapipe). `deny.yml` checks advisories weekly. `cargo xtask ci audit` shows where runs spend their time.
- **Pre-push hook:** `cargo xtask hooks` installs it (once per clone). It checks the working tree, including other sessions' unfinished work; `git push --no-verify` skips it, Git LFS upload included, so after that run `git lfs push origin main`.
- **Before a release** (a manual step, never automated CI): the release-profile tests and fat-LTO libraries. `gh workflow run release.yml -f tag=v<version>` runs them on all three platforms and makes a draft release; `-f dry_run=true` instead builds and tests the same, GPU tests included, and creates nothing. By hand on one machine:
  ```sh
  cargo nextest run --workspace --release --no-tests=pass
  cargo xtask package                  # this platform's libraries -> target/package/libs/
  cargo xtask package --from <folder>  # with all platforms' release/ and debug/ files: the zip
  ```
- **Import errors:** read the full output of step 7. A `SCRIPT ERROR`, `ERROR:` or shader compile error is a failure even if the exit code is 0.
- **Windows:** never open a window (GPU tests, the editor) unless `debug_draw_3d/settings/telemetry_state = 2` is set in the editor settings ([addons/README.md](../../../addons/README.md)).

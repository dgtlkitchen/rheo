---
name: rheo-verify
description: The exact commands that check Rheo before a task is reported or reviewed - rustfmt, clippy (with and without the editor feature), nextest, doctests, cargo-deny, gdtoolkit, building librheo, headless Godot import, rheo_itest, GdUnit4, and the windowed GPU tests. Read before reporting a task done, reviewing one, or when CI fails.
---

# Verify Rheo

Run what covers your change: the table says which. Report each command you ran with its result. A check you skipped is reported as skipped, with the reason.

| You changed | Run |
|---|---|
| Any `.rs` | 1, 2, 3 |
| `rheo_sim` | 1, 2, 3, 4 |
| `rheo` / `rheo_editor` (classes, editor) | 1, 2, 3, 6, 7, 8, 9 |
| Shaders, `.glsl`, `.gdshader` | 6, 7; GPU tests (10) if behaviour changed |
| GDScript (`plugin.gd`, examples, tests) | 5, 7, 9 |
| `Cargo.toml` / dependencies | 1, 2, 4 |
| Docs only | none; check links and ids by reading |

```sh
# 1. Format (the edit hook already ran rustfmt per file)
cargo fmt --all --check

# 2. Clippy: the default build and the release variant (no editor code)
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p rheo --no-default-features -- -D warnings

# 3. Tests
cargo nextest run --workspace --no-tests=pass
cargo test --workspace --doc

# 4. Licences, bans, sources (advisories need cargo-deny 0.22.3; older versions cannot parse the advisory DB)
cargo deny check

# 5. GDScript (our files only; dev addons excluded), gdtoolkit 4.3.3
gdformat --check $(git ls-files -co --exclude-standard -- '*.gd' ':!addons/gdUnit4' ':!addons/debug_draw_3d' ':!addons/godot_mcp')
gdlint        $(git ls-files -co --exclude-standard -- '*.gd' ':!addons/gdUnit4' ':!addons/debug_draw_3d' ':!addons/godot_mcp')

# 6. Build the library Godot loads
cargo xtask locked build -- cargo xtask build

# 7. Headless import: both extensions load, every kernel compiles, no errors
cargo xtask locked godot -- godot --headless --path . --import

# 8. Rust tests inside Godot
cargo build -p rheo_itest && mkdir -p tests/itest/bin && cp "$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)/debug/librheo_itest.dylib" tests/itest/bin/
cargo xtask locked godot -- godot --headless --path . res://tests/itest/runner.tscn   # exit code = failures

# 9. GdUnit4
cargo xtask locked godot -- godot --headless --path . -s res://addons/gdUnit4/bin/GdUnitCmdTool.gd -a res://tests/gdunit --ignoreHeadlessMode
rm -rf reports

# 10. GPU tests: windowed, Mac only, see the rheo-gpu skill
cargo xtask locked gpu -- cargo xtask gpu-test
```

Notes:

- **Library names:** on Linux the itest library is `librheo_itest.so`, on Windows `rheo_itest.dll`.
- **Stubs:** `cargo xtask test`, `check`, `gpu-test`, `package` and `gen` are stubs until WT-001, WT-079 and WT-090. Use the commands above until then.
- **Import errors:** read the full output of step 7. A `SCRIPT ERROR`, `ERROR:` or shader compile error is a failure even if the exit code is 0.
- **Windows:** never open a window (GPU tests, the editor) unless `debug_draw_3d/settings/telemetry_state = 2` is set in the editor settings ([addons/README.md](../../../addons/README.md)).

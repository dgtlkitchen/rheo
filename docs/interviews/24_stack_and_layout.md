# 24 · Rheo: tech stack, dependencies, assets and repository layout

Decision log for the stack Rheo is built with, its dependencies, its assets and the exact layout of its repository, including file names and placeholder files. `RQ-xx` ids refer to this log.

- **Status:** signed off 2026-12-03 (rounds 1 to 16, RQ-01 to RQ-31). The binding file list is [repository_layout.md](../plans/repository_layout.md).
- **Builds on:** [interview 23](23_overcast_technical.md) and the [technical spec](../plans/technical_spec.md). A decision here that contradicts one of theirs is named as a revision.

**The user's brief (2026-12-03), verbatim:**

> "we need to settle the tech stack we use, dependencies to install, assets we need, directory structure INCLUDING file names and placeholders in an interview session using the question tool"

## Settled before this interview (not asked again)

- Godot 4.7.2 (official), pinned the same way as in the game (`.github/actions/setup-godot`, SHA-512 checked).
- The name Rheo, its own repository, installed as `addons/rheo/` (TQ-19, TQ-20).
- `references/` is git-ignored, holds a `.gdignore`, and nothing from it is copied anywhere.
- The module set of spec §2.1 and its dependency rule, and the frozen `rheo_` prefix for global shader parameters (spec §2.4).
- CI on Windows, macOS and Linux, with Linux GPU correctness on software Vulkan (TQ-21).
- An examples project with numbered `EX-nnn` scenes (TQ-22, TQ-25).

**Checked before the questions (2026-12-03):**

- The game pins GdUnit4 6.2.3, gdtoolkit 4.3.3, clang-format 23.1.5 and Python 3.12. It routes `png`, `exr`, `bin`, `glb`, `gltf`, `fbx` and `blend` through Git LFS.
- The game's godot-cpp is nested in its box3d-godot submodule at `ba0edfe`, built with `api_version` 4.6.
- crates.io: the `godot` crate (gdext) is at 0.5.6 (2026-11-22). It has the features `api-4-2` to `api-4-7` and needs Rust 1.94 or newer. Local toolchain: rustc and cargo 1.100.0.

## Round 1: project root, licence, bindings, `rules/`

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 1.1 | How do the Godot projects sit in the repository? | One root project; `examples/` as its own project with a symlink; `examples/` with a sync script | One root project | "One root project (Recommended)" |
| 1.2 | Which licence? | MIT; Apache-2.0; MPL-2.0; proprietary for now | MIT | "Apache-2.0" |
| 1.3 | How does the native module get godot-cpp? | Submodule at the game's commit; submodule at a 4.7 tag; fetched by the build script | Submodule at the game's commit | "We should be using the "godot" rust crate instead and implement all of this in Rust. No c++." |
| 1.4 | README says `core/`, `data/`, `rules/`; spec §2.1 has no `rules/`. Which is right? | No `rules/`, fix the README; keep `addons/rheo/rules/` | No `rules/`, fix the README | "No rules/ dir; fix README (Recommended)" |

**Reading.**

- **1.1** `project.godot` sits at the repository root. The demo project and the examples project are the same project. `addons/rheo/`, `examples/` and `tests/` live in it, so no symlink or copy step is needed.
- **1.2** Against the recommendation: Apache-2.0, with a `NOTICE` file.
- **1.3** The native code is Rust with the `godot` crate (gdext), not C++. This revises TQ-04 ("No Rust") and the C++ part of TQ-13. How far the Rust reaches was asked in round 2.
- **1.4** There is no GDScript `rules/` folder. The README row is to be corrected (but see RQ-06: the rules now live in a Rust crate).

## Round 2: how far Rust reaches

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 2.1 | How much of Rheo is Rust? | Rules + core + data; only the native module; all CPU-side code | Rules + core + data | "All CPU-side code" |
| 2.2 | Which gdext pin and API level? | `godot =0.5.6` with `api-4-6`; `=0.5.6` with `api-4-7` | `api-4-6` | "godot =0.5.6, api-4-7" |
| 2.3 | How are the Rust crates laid out and checked? | A workspace with a pure crate and a binding crate; one crate | Workspace | "Workspace, pure + binding (Recommended)" |
| 2.4 | How does the game get Rheo's library? | The game builds it with cargo; the game uses Rheo's release binaries | The game builds it with cargo | "Game uses Rheo's release binaries" |

**Reading.**

- **2.1** Against the recommendation: **all CPU-side code is Rust.** That covers core, data, the rules, the GPU frame driver, the field orchestration, the module logic, the rig and the editor tools. GDScript is left with thin glue: `plugin.gd`, example scripts and GdUnit4 tests. The GPU work stays GLSL compute and Godot shaders. This revises WX-12, AQ-31, TQ-04 and TQ-13.
- **2.2** Built against API 4.7, so Rheo needs Godot 4.7 or newer. The `compatibility_minimum` is 4.7.
- **2.3** A Cargo workspace with a pure crate (no `godot` dependency, `cargo test` vectors) and a binding crate. Clippy's `disallowed-methods` and `disallowed-types` ban float maths in the pure crate. The C++ strict-float flag checks of TQ-13 and WT-090 fall away: Rust has no fast-math flag and never fuses a multiply-add on its own.
- **2.4** Against the recommendation: the game vendors Rheo's released libraries (Git LFS, SHA-256 pinned), like its other GDExtension addons. The game needs no Rust toolchain. This revises TQ-14 and changes WT-091.

## Round 3: crates, tooling, dependency policy, dev addons

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 3.1 | How do the §2.1 modules map onto crates? | 3 crates + xtask; one crate per module; 2 crates, Python tooling | 3 crates + xtask | "3 crates + xtask (Recommended)" |
| 3.2 | What language does the repository's tooling use? | `cargo xtask`; Python 3.12 like the game | `cargo xtask` | "cargo xtask (Recommended)" |
| 3.3 | Which third-party crates may Rheo use? | Allow-list + cargo-deny; free use with cargo-deny; `godot` only | Allow-list + cargo-deny | "Allow-list + cargo-deny (Recommended)" |
| 3.4 | Which GDScript-side dev dependencies? (multi-select) | GdUnit4 6.2.3; gdtoolkit 4.3.3; Debug Draw 3D; the Godot MCP bridge | GdUnit4, gdtoolkit | "GdUnit4 6.2.3 (Recommended), gdtoolkit 4.3.3 (Recommended), Debug Draw 3D, Godot MCP bridge" |

**Reading.**

- **3.1** Three crates and a task runner:
  - `rheo_sim`: pure, no `godot` dependency. Holds core, data and rules.
  - `rheo`: the cdylib. Holds the Godot-facing modules of §2.1 as Rust modules.
  - `rheo_editor`: editor-only classes, feature-gated into the same library.
  - `xtask`: the task runner.
  - The full Rust layout is decided in its own category (round 6 onwards).
- **3.2** Every tool is `cargo xtask <command>`: build, package, tree hash, module check, frozen-names check, noise and audio generators, bench runner. Rheo has no Python. Python is needed only for gdtoolkit in CI.
- **3.3** The starting allow-list is `godot =0.5.6` and `sha2`. cargo-deny checks licences, advisories and duplicates. Adding a crate is a logged decision. The Rust category may extend the list (performance crates, nextest).
- **3.4** All four are added:
  - GdUnit4 6.2.3 and gdtoolkit 4.3.3, as in the game.
  - Debug Draw 3D. Its telemetry needs the opt-out written by the host game, and CI must write that editor setting before Godot first runs.
  - The in-house `godot_mcp` bridge, copied from the `godot-mcp` repository.
  - None of the four is part of the vendored tree or its hash.

## Round 4: binaries, generated assets, placeholders

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 4.1 | How does the repository store binaries? | LFS from day one; plain git for now | LFS from day one | "LFS from day one (Recommended)" |
| 4.2 | Where do noise and lookup textures come from? | Generated by our code; generated + CC0 blue noise | Generated by our code | "Generated by our code (Recommended)" |
| 4.3 | What placeholder art and audio do the examples use? (multi-select) | Godot primitives + CSG; procedural sky only, no HDRI; generated audio stubs; CC0 packs | The first three | "Godot primitives + CSG (Recommended), Procedural sky only, no HDRI (Recommended), Generated audio stubs (Recommended)" |
| 4.4 | What do "placeholders" mean now? | Create stub files now; document only; folders + READMEs only | Create stub files now | "Create stub files now (Recommended)" |

**Reading.**

- **4.1** `.gitattributes` is written before the first commit. It routes `*.png *.exr *.ktx2 *.ovcd *.glb *.wav *.ogg *.so *.dll *.dylib` through LFS. Build output in `addons/rheo/bin/` is git-ignored. Release libraries go to GitHub Releases.
- **4.2** `cargo xtask gen-noise` writes every noise texture from a seed: Perlin-Worley 3D, blue noise, curl noise, the weather map. The outputs are committed through LFS and carry provenance. Nothing is downloaded.
- **4.3** No asset is downloaded:
  - Examples use primitives, CSG and flat materials, with a generated checker texture.
  - Rheo's own sky is the only sky. A neutral `ProceduralSkyMaterial` is used only where Rheo's sky is off.
  - `cargo xtask gen-audio` synthesises the rain, wind and thunder stubs.
- **4.4** After the interview, the agreed tree is created with stub files. Nothing is committed until the user says so.

## Round 5: GLSL, examples, library name

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 5.1 | Where do the GLSL compute kernels live? | In the addon, imported; embedded in the Rust binary | In the addon | "In the addon, imported (Recommended)" |
| 5.2 | How is each example and its docs page laid out? | Folder per example; scenes + separate docs | Folder per example | "Scenes + separate docs" |
| 5.3 | Library name and frozen-names list? | `rheo.gdextension` + `frozen_names.toml`; keep `rheo_physics` + `docs/frozen_names.md` | The first | "rheo.gdextension + frozen_names.toml (Recommended)" |

**Reading.**

- **5.1** Kernels are `addons/rheo/shaders/compute/*.glsl`, imported by Godot as `RDShaderFile`. Rust loads them by frozen path, and a shader edit needs no Rust rebuild.
- **5.2** Against the recommendation: scenes at `examples/<family>/ex_nnn_<slug>.tscn`, docs pages at `docs/examples/EX-nnn.md`. This revises the wording of WT-092.
- **5.3** `addons/rheo/rheo.gdextension` loads `librheo` from `addons/rheo/bin/`. `frozen_names.toml` sits at the repository root, and `cargo xtask check-names` checks it. This replaces `rheo_physics.gdextension` of WT-090.

## Round 5b: the first full tree (not accepted)

The full tree was shown for sign-off. The answer, verbatim:

> "We do not need rheo_ before all shader files. We also need to define the entire layout of the entire rust code. This is extensive so we need its own interview category for it. Performance dependencies, nextest, code standards, code preferences, rust edition and much more. We also already need to define each exact directory inside rust with each file but lets move module by module inside the rust code."

**Reading.**

- Shader file names drop the `rheo_` prefix, for example `shaders/globals.gdshaderinc`. Global shader **parameter** names keep `rheo_` (spec §2.4) [assumption, confirm in the Rust category].
- The Rust code gets its own category of rounds:
  - edition, toolchain, test runner (nextest), lints and code standards, code preferences, performance dependencies;
  - then every crate, module by module, with each directory and file.

## Round 6: Rust edition, tests, lints, errors

_Asked 2026-12-03 with the question tool._

**Facts used.** `cargo new` on rustc 1.100.0 accepts editions 2015 to 2024 (2027 is refused). crates.io today: cargo-nextest 0.9.152, cargo-deny 0.22.3. Installed locally: nextest 0.9.103 and deny 0.18.3.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 6.1 | Edition and toolchain? | 2024 pinned 1.100.0; 2024 on stable; 2024 on a pinned nightly | 2024 pinned 1.100.0 | "2024, pin 1.100.0 (Recommended)" |
| 6.2 | Test tooling? (multi-select) | cargo-nextest; proptest; insta; Godot integration tests in Rust | nextest, proptest | "cargo-nextest (Recommended), proptest (Recommended), insta snapshots, Godot integration tests in Rust" |
| 6.3 | Lint level? | Strict + pedantic; default clippy + determinism bans; strict + pedantic + nursery | Strict + pedantic | "Strict + pedantic (Recommended)" |
| 6.4 | Errors and panics? | thiserror enums, no panics; hand-written enums | thiserror | "thiserror enums, no panics (Recommended)" |

## Round 7: performance, profiling, build profile, code rules

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 7.1 | Performance crates? (multi-select) | bytemuck; smallvec; glam; rayon | bytemuck, smallvec | "bytemuck 1.25 (Recommended), smallvec 1.16 (Recommended)" |
| 7.2 | Profiling and benchmarks? (multi-select) | tracy-client feature-gated; divan; criterion; none | tracy, divan | "tracy-client, feature-gated (Recommended), divan micro-benches (Recommended), criterion 0.8" |
| 7.3 | Release profile and CPU baseline? | fat LTO with x86-64-v2; fat LTO with x86-64-v3; thin LTO | x86-64-v2 | "v3 sounds really good. From what CPUs on do we have AVX2 support?" |
| 7.4 | Code rules? (multi-select) | No `mod.rs` + newtypes; no `as` in rheo_sim; no glob imports + docs on pub; 600-line cap | The first three | All four |

**Reading.** On 7.3 the user asked a question instead of choosing. It was answered from memory [unverified]: x86-64-v3 (AVX2, FMA, BMI2) covers Intel Haswell (2013) and later Core CPUs, every AMD Ryzen, AMD Excavator, the Steam Deck and every Intel Mac from 2013 on. It misses budget Pentium and Celeron chips up to about 2020 and Atom-class chips before Gracemont, which is about 5% of Steam machines. The baseline was then asked again in round 8.

## Round 8: CPU baseline and the base of `rheo_sim`

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 8.1 | x86_64 baseline? | x86-64-v3 everywhere; v3 + v2 fallback library; v2 with runtime dispatch | v3 everywhere | "x86-64-v3 everywhere (Recommended)" |
| 8.2 | `rheo_sim` base (units, math, rng, hash, error)? | Accept; change | — | "Accept" |
| 8.3 | `rheo_sim::core`? | Accept; change | — | "Accept" |
| 8.4 | `rheo_sim::data` and compression? | Accept + `zstd` crate; accept without compression; change | Without compression | "Accept, add zstd crate" |

## Round 9: zstd, rules, tests, the `rheo` crate's top level

_Asked 2026-12-03 with the question tool._

**Facts used.** `zstd` 0.14.5 binds the C library libzstd, so every target needs a C compiler. `ruzstd` 0.9.1 is pure Rust.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 9.1 | Which zstd? | ruzstd; zstd everywhere; ruzstd at run time and zstd in xtask | ruzstd | "ruzstd, pure Rust (Recommended)" |
| 9.2 | `rheo_sim::rules`? | Accept; change | — | "Accept" |
| 9.3 | `rheo_sim` tests and benches? | Accept; change | — | "Accept" |
| 9.4 | `rheo` top level? | Accept; change | — | "Accept" |

## Round 10: `gpu`, `field`, `physics`, `rig`

_Asked 2026-12-03 with the question tool. Layouts as shown in [repository_layout.md](../plans/repository_layout.md)._

| # | Question | Answer |
|---|---|---|
| 10.1 | `rheo::gpu` (frame driver, devices, RIDs owned by Drop guards, pipelines, probe, timestamps, local device) | "Accept" |
| 10.2 | `rheo::field` (window, layers, clock, pass order, solvers, inputs, atlas, publish, view slots, rebuild) | "Accept" |
| 10.3 | `rheo::physics` (RheoPhysics; `quantise.rs` is the only float-to-integer boundary) | "Accept" |
| 10.4 | `rheo::rig` (RheoRig, the module trait, batches, history, cues, autoload) | "Accept" |

## Round 11: `sky`, `clouds`, `water`, `gas`

_Asked 2026-12-03 with the question tool._

| # | Question | Answer |
|---|---|---|
| 11.1 | `rheo::sky` | "Accept" |
| 11.2 | `rheo::clouds` | "Accept" |
| 11.3 | `rheo::water` (drawing only) | "Accept" |
| 11.4 | `rheo::gas` | "Accept" |

## Round 12: floaters, fire, weather, debug, editor

_Asked 2026-12-03 with the question tool._

| # | Question | Answer |
|---|---|---|
| 12.1 | `floaters` and `fire_fx` | "RheoFloaters and RheoFire" |
| 12.2 | `rheo::weather` (stage 2) | "Accept" |
| 12.3 | `rheo::debug`, the runtime tools | "Accept" |
| 12.4 | `rheo_editor` with a preview dock and time slider | "I think the time and weather state can be on the main rheo rig so that we can edit that on the component in godot itself. I assume we need to plan out the editor ui better and more reasonable. I wonder if a full plugin tab next to 3D, 2D, Script and such makes sense at the top where we then host the toolings that would drive the "FluidNinja VFX Tools" or if we need those at all if we base all our work on LIVE-2" |

**Reading.**

- **12.1** The drawing module is called `fire` with the class `RheoFire`, not `fire_fx`. The fire rules stay in `rheo_sim::rules::fire`.
- **12.4** Answered with facts: Rheo needs offline bakes whatever it takes from LIVE-2.
  - Spills must be baked so gameplay stays deterministic (AQ-06).
  - Cloud loops are baked for the Deck's cost (FQ-04).
  - Far plumes are baked for cost (WT-068).
  - Ground maps and fire graphs are baked from scenes.
  - VFX Tools' particle capture and painter are not needed. Its live-sim-plus-bake workflow (research 06) is worth keeping.
  - The editor UI was asked again in round 13.

## Round 13: the editor UI and the rig's state

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 13.1 | Shape of the editor UI? | Main-screen "Rheo" tab; bottom panel + inspector only; inspector buttons only | Main-screen tab | "main-screen + bottom panel for a quick bake overview, logs in the godot logger using the godot crate's macros. Explain Inspector buttons as do not understand them. Treat the main-screen as a studio kind of view." |
| 13.2 | Is the time and weather on RheoRig saved in the scene? | Saved as the authored start; preview only; both | Saved as the authored start | "Saved as the authored start (Recommended)" |

**Reading.** The main screen is a studio. A bottom panel gives a quick bake overview. Logging goes through `godot_print!`, `godot_warn!` and `godot_error!`, with no log window of our own. Inspector buttons were explained (an `EditorInspectorPlugin` adds Bake and Open-in-Studio buttons, staleness and a thumbnail under a node's properties) and asked in round 14.

## Round 14: inspector buttons, the editor crate, authoring classes

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 14.1 | Inspector buttons as shortcuts? | Yes; studio only | Yes | "Yes, as shortcuts (Recommended)" |
| 14.2 | The revised `rheo_editor` (studio, panel, inspector, gizmos, bake queue)? | Accept; change | — | "Accept" |
| 14.3 | Where do the authoring classes live? | `rheo/src/authoring/`; inside each module | `authoring/` | "rheo crate, src/authoring/ (Recommended)" |

## Round 15: xtask, shaders, plugin glue, test folders

_Asked 2026-12-03 with the question tool._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 15.1 | xtask layout, with or without clap? | With clap; without clap; change | With clap | "Accept, with clap (Recommended)" |
| 15.2 | Shader files (no prefix; `.glslinc` includes)? | Accept; change | — | "Accept" |
| 15.3 | `plugin.cfg` or Rust only? | `plugin.cfg` + tiny `plugin.gd`; Rust only | `plugin.cfg` | "plugin.cfg + tiny plugin.gd (Recommended)" |
| 15.4 | Where do the integration tests live? | A `rheo_itest` crate + `tests/`; change | `rheo_itest` | "rheo_itest crate + tests/ (Recommended)" |

## Round 16: sign-off

The full layout was written to [repository_layout.md](../plans/repository_layout.md) and put to the user. Answer: "Sign off, then scaffold".

## Agreed (signed off 2026-12-03)

- **RQ-01** One Godot project at the repository root holds `addons/rheo/`, `examples/` and `tests/`. The demo project of WT-001 is the examples project.
- **RQ-02** Licence: Apache-2.0, with a `NOTICE` file, for the plugin and its native code.
- **RQ-03** All CPU-side code is Rust on the `godot` crate (gdext): core, data, rules, GPU driver, field, modules, rig and editor. GDScript is thin glue and tests only. The GPU work is GLSL compute and Godot shaders. No C++. Revises WX-12, AQ-31, TQ-04 and TQ-13.
- **RQ-04** `godot = "=0.5.6"` with the feature `api-4-7`. `compatibility_minimum` is 4.7.
- **RQ-05** The game vendors Rheo's release binaries through Git LFS, pinned by SHA-256. It builds no Rust. Revises TQ-14.
- **RQ-06** No `rules/` GDScript folder. A Cargo workspace holds `rheo_sim` (pure: core, data, rules), `rheo` (the cdylib), `rheo_editor` (feature-gated) and `xtask`. The detailed layout comes from the Rust category.
- **RQ-07** Tooling is `cargo xtask`. Third-party crates come from an allow-list that starts with `godot` and `sha2`, guarded by cargo-deny. Each addition is logged.
- **RQ-08** Dev addons: GdUnit4 6.2.3, Debug Draw 3D (telemetry opt-out required), and the `godot_mcp` bridge. gdtoolkit 4.3.3 runs in CI. None of them is vendored into games.
- **RQ-09** Git LFS from day one. Noise textures and audio stubs are generated by xtask. Examples use primitives and CSG. No HDRI and no downloaded assets.
- **RQ-10** GLSL kernels live in `addons/rheo/shaders/compute/`, imported by Godot. Shader file names carry no `rheo_` prefix.
- **RQ-11** Examples: `examples/<family>/ex_nnn_<slug>.tscn`, with docs at `docs/examples/EX-nnn.md`.
- **RQ-12** `addons/rheo/rheo.gdextension` loads `librheo`. `frozen_names.toml` at the root is checked by `cargo xtask check-names`.
- **RQ-13** The agreed tree is created as stub files after sign-off. Nothing is committed without the user's go-ahead.
- **RQ-14** Rust edition 2024. `rust-toolchain.toml` pins 1.100.0 with clippy, rustfmt, rust-src and the four targets. `rust-version` is 1.100. Bumps happen in their own change.
- **RQ-15** Tests run on cargo-nextest (`.config/nextest.toml`), with doctests, proptest, insta, Rust tests inside headless Godot (`rheo_itest`), GdUnit4 and the windowed GPU tests.
- **RQ-16** Lints are `[workspace.lints]`:
  - rust: `unsafe_code = deny`, allowed per module in `gpu/` only, each block with `// SAFETY:`; `missing_docs = warn`;
  - clippy: `all` and `pedantic`;
  - `rheo_sim` also denies `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `float_arithmetic` and the `cast_*` lints.
  - CI runs `clippy -D warnings` and `rustfmt --check`.
- **RQ-17** The release profile is opt-level 3, fat LTO, codegen-units 1, `panic = "unwind"` and line tables. x86_64 builds use `target-cpu=x86-64-v3`; arm64 uses the default. macOS is universal.
- **RQ-18** Code rules, written in `docs/rust_style.md`:
  - no `mod.rs` files;
  - units are newtypes;
  - no `as` casts in `rheo_sim`;
  - no glob imports;
  - docs on every pub item;
  - `// SAFETY:` on every unsafe block;
  - at most 600 lines per `.rs` file, tests excluded, checked by xtask.
- **RQ-19** Errors are thiserror 2 enums, and `rheo_sim` never panics. At the Godot boundary an error becomes `godot_error!` or `godot_warn!`, and the module turns itself off (spec §13). Logging uses the godot crate's macros only.
- **RQ-20** Performance and profiling crates: bytemuck and smallvec, tracy-client behind the `profiling` feature, and divan and criterion as dev dependencies. No glam and no rayon.
- **RQ-21** `.ovcd` compression is zstd through `ruzstd` (pure Rust). Revises spec §4.1 ("FileAccess compressed mode").
- **RQ-22** The layout of `rheo_sim` (units, math, rng, hash, core, data, rules, tests, benches) is the one in repository_layout.md.
- **RQ-23** The layout of `rheo`: gpu, field, sky, clouds, water, gas, floaters, fire, weather, physics, rig, authoring, debug, plus the top-level files. `fire_fx` becomes `fire`, with the class `RheoFire`.
- **RQ-24** Editor UI:
  - a main-screen "Rheo" studio: live sim views, controls, takes, bake preview, budget page;
  - a bottom panel with a quick overview of bakes and their staleness;
  - inspector shortcuts: Bake, Open in Studio, status, thumbnail;
  - gizmos;
  - a bake job queue spread over frames.
  - Logs go to Godot's logger. The layout of `rheo_editor` is in repository_layout.md.
- **RQ-25** Seed, day, time of day, weather preset, cover, wind and tier are properties of `RheoRig`. It is a tool class that updates live in the editor. The values are saved as the scene's authored start, and at run time `set_clock` overrides them. This replaces WT-008's dock that saved nothing.
- **RQ-26** Authoring nodes and resources (`RheoWaterVolume`, `RheoForceCone`, `RheoSpillSource`, `RheoValve`, `RheoGasContainer`, `RheoFireArea`, `RheoFloaterArea`, `RheoGroundChunk`, `RheoWaterBody`, the preset resources) live in `rheo/src/authoring/`.
- **RQ-27** The xtask commands are build, package, test, gpu-test, bench, hash, check (modules, names, references, file size, fmt, clippy, deny, gdlint), gen (noise, audio, trig table, checker) and new-example. clap 4 is allowed in xtask only.
- **RQ-28** Integration tests:
  - `native/crates/rheo_itest` (never shipped), run by `tests/itest/runner.tscn`;
  - GdUnit4 tests in `tests/gdunit/`;
  - GPU tests in `tests/gpu/`, with reference images in `tests/gpu/reference/` through LFS.
- **RQ-29** `addons/rheo/plugin.cfg` points at a short `plugin.gd`, which calls `RheoEditorPlugin` to register and unregister globals, settings, the studio and the panel.
- **RQ-30** The shader files are listed in repository_layout.md. Compute includes are `.glslinc` [to verify during scaffolding that Godot leaves them alone and `#include` resolves them].
- **RQ-31** [repository_layout.md](../plans/repository_layout.md) is the binding layout. A new file is added there first.

## Applied edits

_2026-12-03, after sign-off (plan documents):_

- `docs/plans/repository_layout.md`: new, the binding layout (RQ-31).
- `docs/plans/technical_spec.md`: status; §2.1 rewritten for the Rust workspace and its dependency rule; §2.2, §2.3 (Rust classes, RheoRig's authored properties) and §2.4 (tree hash, `frozen_names.toml`); §2.5 rewritten for Rust and release binaries; §3 for Rust integer code; §4.1 ruzstd; §5.9 include path; §8, §8.1 and §8.2 Rust and nextest; §12 test table; §15.2 G2, G20, G22 and G23; §15.3 the native-code risk.
- `docs/plans/README.md`: status, interview 24 and the layout file, the technical foundation table (languages, rule maths, the game's build, architecture, tests, and new rows for layout and editor), the water "Shape" row, the `RQ-nn` id, the WT-090 title, risk 18, and a new section "Pending host-game revisions from interview 24".
- `docs/plans/tasks/`: WT-001, WT-002, WT-003, WT-008, WT-034, WT-040, WT-046, WT-077, WT-079, WT-084 to WT-089, WT-090 (rewritten and retitled) and WT-092; a Log line on WT-091 (moved, RQ-05).
- `docs/plans/ideas/15_technical_foundation.md` (TQI-029) and `docs/plans/ACCEPTED.md` (WI-614, AQI-503, TQI-029): revised by RQ-03.
- Not changed: research files and interviews 20 to 23 (historical); the host-game repository.

_2026-12-03, scaffolding (RQ-13), nothing committed:_

- Every file of repository_layout.md was created as a stub: the root configuration, the Cargo workspace (`rheo_sim`, `rheo`, `rheo_editor`, `rheo_itest`, `xtask`), `addons/rheo/`, the examples project with the EX-101 stub, `tests/`, the CI workflows and `docs/rust_style.md`. The dev addons were copied from the game; their pins are in `addons/README.md`.
- Changes found while scaffolding, already in repository_layout.md:
  - the xtask module `gen` is `generate`, because `gen` is a reserved word in edition 2024;
  - `RheoRig` lives in `rig/node.rs`, so the lint exception for gdext's generated accessors stays local;
  - the gdext entry points live in `entry.rs` in `rheo` and `rheo_itest`, the only places `unsafe` is allowed;
  - `rheo_itest/src/runner.rs` and `addons/README.md` were added;
  - `rheo_editor` does not depend on `rheo`, so the editor feature creates no dependency cycle;
  - `rheo_itest` talks to Rheo only through Godot's class API, so no class is registered twice;
  - `cargo xtask build --release` builds without the `editor` feature: release libraries, which games vendor, carry no editor code;
  - `frozen_names.toml` freezes only names already decided; the scaffold's other names sit under `[provisional]` until their tasks land.
- Checked on the M1 (Godot 4.7.2, Rust 1.100.0):
  - `cargo clippy --workspace --all-targets -D warnings` and `cargo fmt --check` are clean;
  - a planted `f32::sin`, float arithmetic and a `HashMap` in `rheo_sim` each fail clippy;
  - cargo-deny 0.18.3 passes on licences, bans and sources, but cannot parse the advisory database (CVSS 4.0), so CI pins 0.22.3;
  - gdtoolkit 4.3.3 is clean;
  - headless `--import` loads both extensions with no errors, and the plugin's enable and disable reach Rust;
  - all 19 GLSL kernels compile through the `.glslinc` include, and Godot does not import `.glslinc` files (RQ-30 verified);
  - `RheoRig` instantiates with its properties;
  - the itest runner exits 0, and GdUnit4 runs 3 tests, 3 passed.

_2026-12-03, agent setup (after the user asked for AGENTS.md, skills, agents, a format hook and godot_mcp; choices made with the question tool: the game's shared-working-copy model, the core 4 skills plus `rheo-plan`, `godot-mcp` and `debug-draw`, all four agents, godot_mcp enabled):_

- `AGENTS.md`: the shared rules for every role. Claude Code loads `AGENTS.md` directly, so there is no `CLAUDE.md` (the user, 2026-12-03).
- `.claude/skills/`: `rheo-rust`, `rheo-sim`, `rheo-gpu`, `rheo-verify`, `rheo-plan`, `debug-draw`, and `godot-mcp` (a symlink into the addon). `.claude/agents/`: `rheo-scout` (haiku), `rheo-implementer`, `rheo-reviewer` (opus), `rheo-gpu-bench` (sonnet).
- `.claude/settings.json` and `.claude/hooks/rustfmt_on_edit.sh`: rustfmt after every `.rs` edit. It was checked live in this session.
- `cargo xtask locked <godot|gpu|build> -- <cmd>` (`xtask/src/locked.rs`): an OS file lock in `.agent_locks/`. It was checked for exit-code pass-through and waiting.
- The rust-analyzer component was added to `rust-toolchain.toml`. The enabled rust-analyzer LSP plugin could not start before, because the pinned toolchain had no rust-analyzer.
- godot_mcp is enabled in `project.godot` (plugin and runtime autoload, dev only). After that, import, rheo_itest and GdUnit4 (3 of 3) were rerun clean.
- **gdext docs:** no MCP is installed, and none dedicated to gdext was found (research 2026-12-03, partly [unverified]).
  - docs.rs builds `godot` without `api-4-7`, so its pages can differ from our pin.
  - The `rheo-rust` skill points agents at rust-analyzer and the generated bindings in the build directory, which are exact for `0.5.6` with `api-4-7`, then at docs.rs with the version in the URL.
  - If a docs MCP is wanted later, the candidate is `snowmead/rust-docs-mcp` (MIT; builds rustdoc JSON locally per version and feature set; needs a pinned nightly). It would be a new dev tool, decided in a revision.

## Revision R1: WT-001 review follow-ups (2026-12-03)

Facts used:
- WT-001 hashed the VERSION tree through `rheo_sim::hash::sha256`, which made `xtask` depend on `rheo_sim`; the `rheo-rust` skill allowed `xtask` only `clap` (RQ-07, RQ-27) [M1].
- WT-001 added `* text=auto eol=lf` to `.gitattributes` so the tree hash is the same on every OS; no tracked file had CRLF (RQ-09, spec §2.4) [M1].
- Godot's settings save reorders `project.godot` and drops comments, so the `; Dev only (RQ-08)` comment above the `godot_mcp` autoload was lost; the same note is in `addons/README.md` [M1].

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R1.1 | How does `xtask` get SHA-256? | Through `rheo_sim`; `sha2` directly; hand-rolled | Through `rheo_sim` | "Make xtask use the official sha256 crate instead of implementing from rheo_sim." |
| R1.2 | Keep the repository-wide `eol=lf` rule? | Keep; only `addons/rheo/`; remove | Keep | ".gitattributes change is fine." |
| R1.3 | Restore the dev-only comment in `project.godot`? | Leave it out; restore it | Leave it out | "The comment in project.godot can stay absent, we have it in the addons/README.md as you said." |

Reading: the official SHA-256 crate is RustCrypto's `sha2`, already on the allow-list. `xtask` uses it directly and no longer depends on `rheo_sim`.

Agreed:
- **RQ-32** `sha2` is allowed in `xtask` as well as in `rheo_sim`. `xtask` computes the VERSION tree hash with it directly and does not depend on `rheo_sim`.
- **RQ-33** `.gitattributes` holds `* text=auto eol=lf` for the whole repository, before the LFS patterns. A game that vendors Rheo needs the same rule for its copy of `addons/rheo/` (WT-009).
- **RQ-34** `project.godot` carries no comments, because Godot's save drops them. Notes about its entries live in `addons/README.md`.

Applied edits:
- `docs/plans/repository_layout.md` (the `sha2` row; `xtask/src/check/rust_text.rs`), `docs/plans/technical_spec.md` §2 (dependencies line), `.claude/skills/rheo-rust/SKILL.md` (the `xtask` crate row), `xtask/Cargo.toml`, `xtask/src/hash.rs`, `docs/plans/tasks/WT-001-repository-and-skeleton.md` (Log).

## Revision R2: project settings, the singleton and the tiers (2026-12-03)

Builds on revision R1 and the WT-001 review. The user's brief, verbatim: "Lets plan through our settings keys and all potential plugin config we could need. Same for the singleton."

Checked before the questions:
- WT-001 registered one setting, `rheo/general/server_singleton`, which turned on an engine singleton `RheoServer` with only `version()` [M1]. No decision gave the singleton a job: the clock, events and rules live on `RheoRig` and `RheoPhysics`, and `RheoCore` is pure functions (spec §2.3).
- WX-27 said "an autoload is optional" (interview 20, item 11.2).
- An inventory of the plan (spec, README, interviews 20 to 24, ideas, tasks) found most candidate values already placed elsewhere: the start state on `RheoRig` (RQ-25), configurations as Resources (WI-606), player options in the game (WI-508, WT-030), profiling as a cargo feature (RQ-20), and budgets as measurement targets (spec §5.11). It found no audio bus, collision layer or back-end setting.
- The tiers were deck, low, medium, high and ultra (spec §5.4, `rheo::tier`). Tiers change only GPU and presentation costs; no rule or cap in `rheo_sim` depends on a tier (spec §5.4, §5.11, §8).

### Round R2.1

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R2.1 | What should the process-wide singleton be? | Always-on facade; opt-in facade as now; autoload node; no singleton | Always-on facade | "Always-on facade (Recommended)" |
| R2.2 | Which values does Rheo own as project settings? | Default quality tier; data folder; flash limiter default; debug overlay toggles (several allowed) | — | "no "Deck" quality level but Low, Medium, High, Very High, Ultra.,Default quality tier,Data folder,Debug overlay toggles" |
| R2.3 | May a project setting change what the simulation computes? | Never; yes, but hashed | Never | "Never (Recommended)" |
| R2.4 | How are the `rheo/` keys grouped? | By concern; by module | By concern | "By concern (Recommended)" |

Reading: the singleton is a thin access point that is always there. Three settings groups were chosen, and the tiers change: there is no Deck tier, and Very High is new. The flash limiter stays out of the project settings.

### Round R2.2

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R2.5 | Which tier does the Deck run? | Low takes the Deck row and budgets, the old rows move up; Low keeps its row; the Deck runs Medium | Low takes the Deck row | "Low = Deck budget (Recommended)" |
| R2.6 | What does Very High get in §5.4? | Between High and Ultra; copy High | Between High and Ultra | "Between High and Ultra (Recommended)" |
| R2.7 | The singleton's name? | `Rheo`; `RheoServer`; `RheoHub` | `Rheo` | "Rheo (Recommended)" |
| R2.8 | The default data folder? | `res://rheo_data/`; `res://data/rheo/`; no default | `res://rheo_data/` | "res://rheo_data/ (Recommended)" |

Reading:
- The §5.4 rows become: Low is the old Deck row, Medium the old Low, High the old Medium, Very High is High's grid with Ultra's atlas (512², 0.125 m, 60 Hz, 2048², 3 patches, 2048 floaters), and Ultra is unchanged. The old High row is gone. All of them stay [target] values that WT-031 sets.
- The Steam Deck stays the hardware the budgets are measured against (TQ-02, TQ-05). It runs the Low tier.
- The debug group was chosen, but no key names were. `rheo/debug/` is reserved; WT-008 and WT-047 name its keys, each in a revision.

### Round R2.3

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R2.9 | Features gated on "High and Ultra" (volumetric fog, screen-space reflections, engine-particle rain and splashes, real fog volumes, mist, MacCormack advection): where do the gates sit now? | Very High and Ultra; High and up | Very High and Ultra | "High and up" |

Reading: the §5.4 grid rows shift as agreed, but feature gates keep their tier name. High, Very High and Ultra get every feature that High had. High therefore costs more than the old Medium row alone; WT-031 and WT-007 measure it. Floater caps are table values, not gates: 2048 on Very High and Ultra.

### Agreed (signed off 2026-12-03)

- **RQ-35** Project settings live under `rheo/`, grouped by concern: `rheo/general/`, `rheo/quality/`, `rheo/data/`, `rheo/accessibility/`, `rheo/debug/`. Each key is marked basic or advanced. Only `rheo::rig`, `rheo::debug`, `rheo::authoring` and the crate root read settings; every other module is handed the value (`cargo xtask check modules`).
- **RQ-36** Two settings exist now: `rheo/quality/default_tier` (an enum of the tier ids, default `medium`), the tier a new rig starts in until the game calls `set_tier`; and `rheo/data/folder` (a folder, default `res://rheo_data/`), where `.ovcd` data and bakes are loaded from. `rig` hands the folder to `physics`. `rheo/debug/` is reserved for WT-008 and WT-047. The flash limiter is not a project setting.
- **RQ-37** No project setting changes what the simulation computes. A value that does lives on the rig or in a Resource and enters the content hash.
- **RQ-38** `Rheo` is an always-on engine singleton and a class of the same name (`rheo/src/rig/autoload.rs`). It is registered when the library loads at the scene stage, so GDScript names it bare, and it needs no autoload scene and no setting. It holds no state: `version()` now, and with WT-008 the active rig, the forwarding of `set_clock` and `set_tier`, and a relay of the rig's signals. This revises WX-27. `rheo/general/server_singleton` and `RheoServer` are dropped.
- **RQ-39** The tiers are `low`, `medium`, `high`, `very_high` and `ultra`. Low is the Steam Deck tier and carries every Deck budget (TQ-02); the §5.4 table is as in the reading above. Tiers change only GPU and presentation costs.
- **RQ-40** Feature gates named "High and Ultra" become "High and up" (High, Very High and Ultra): volumetric fog, screen-space reflections, engine-particle rain and splashes, real fog volumes, mist and MacCormack advection.

### Applied edits

- Code: `native/crates/rheo/src/settings.rs`, `tier.rs`, `entry.rs`, `rig.rs`, `rig/autoload.rs`, `rig/node.rs`; `tests/gdunit/test_plugin_enable.gd`; `frozen_names.toml`.
- Plan: `docs/plans/technical_spec.md` (§2.3, §2.3.1 new, §5.4, §5.11), `docs/plans/README.md` (decisions table, pending host-game revisions), `docs/plans/ACCEPTED.md` (WI-603, WI-617), `docs/plans/examples.md` (EX-303), `docs/plans/ideas/07_plugin_tooling.md` (WI-617 status), interviews 20, 21 and 23 (notes), tasks WT-001 (Work item 2 wording, evidence, Log), WT-006, WT-007, WT-008, WT-014, WT-015, WT-018, WT-044, WT-065, WT-077 and WT-082 (gates and Log lines); `docs/plans/ACCEPTED.md` (WI-109, WI-201, WI-213, WI-510), `docs/plans/README.md` (rain row), spec §5.2 (MacCormack). The idea files keep their wording; the ledger rows carry the change.

## Revision R3: the release package, CI split and tool versions (WT-090, 2026-12-03)

Builds on R2. Asked in the WT-090 User Briefing. The questions were a table in the briefing and the answers a numbered list in the user's next message, not the question tool. Relayed verbatim by the WT-090 session.

Checked before the questions:
- A game's editor loads the library from `bin/debug/`. A package with release libraries only has nothing there, and the release library carries no `RheoEditorPlugin` (RQ-24, RQ-29).
- WT-090's CI ran fat-LTO release builds and release-profile tests on every push, on Windows, macOS and Linux.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R3.1 (WT-090 Q1) | "A game's editor looks for `bin/debug/`. A release-only package has nothing there, and the release library has no `RheoEditorPlugin`. What goes in the zip?" | Both; release only | "**Both:** release libraries without editor code for exports, plus optimised editor-enabled ones in `bin/debug/`. This needs a revision in interview 24. The editor libraries are outside the `VERSION` hash, so only the SHA-256 list pins them. The alternative, release only, means the plugin cannot be enabled in the game's editor." | "Q1: Agreed, implement your recommendation." |
| R3.2 (WT-090 Q2) | How is the crate allow-list enforced? | A cargo-deny rule for `godot` wrappers plus a new `cargo xtask check crates` | That | "Q2: Agreed." |
| R3.3 (WT-090 Q3) | Install cargo-deny 0.22.3 and cargo-nextest 0.9.152? | Yes; no | Yes | "Q3: Yes. In general I would think the latest versions of all dependencies and a check of each crate's features would be ideal before we dive too deep into the production." |
| R3.4 (not asked) | CI cost and platforms | — | — | "9. fat LTO and release-profile tests do not need to run in automated CI, that can be a manual step before a maintainer cuts a release." and "10. Running windows and mac in CI should each be its own workflow that needs to be triggered manually instead." |

Reading: the package serves both the game's export and its editor. Automated CI runs on Linux only; Windows and macOS each get a manually triggered workflow, and the release-profile checks become a manual step before a release. The user's remark on dependency versions is a direction for the WT-090 audit, not a bump decided here. Still open, not decided: public or private repository, ARM platforms, dependency trims and bumps, system zip or a zip crate, a manual release trigger.

Agreed (signed off 2026-12-03):
- **RQ-41** The release zip holds the release libraries (no editor code, for exports) in `bin/release/` and optimised editor-enabled libraries in `bin/debug/`, for every platform. `VERSION`'s tree hash does not cover `bin/debug/`; the package's SHA-256 list pins both sets. Revises the "Releases" line of spec §2.5.
- **RQ-42** Automated CI runs on Linux. Windows and macOS each have their own manually triggered workflow (`windows.yml`, `macos.yml`). Fat-LTO release builds and release-profile tests are a manual step a maintainer runs before cutting a release. Revises the "Checks … on all three platforms" line of spec §2.5.
- **RQ-43** The crate allow-list is enforced by cargo-deny (with `wrappers` for `godot`) and by `cargo xtask check crates`. The tools are cargo-deny 0.22.3 and cargo-nextest 0.9.152. Before production, WT-090 audits every dependency for its latest version and its features; each bump or trim is put to the user.

Applied edits:
- `docs/plans/technical_spec.md` §2.5 (Checks, Releases); `docs/plans/README.md` (the game-build row and a pending host-game revision).
- The WT-090 session edits the workflows, `repository_layout.md` rows, the `rheo-verify` skill and its task file.

### Revision R3, round 2 (2026-12-03)

Asked through the question tool in the orchestrator session after WT-090 made both release choices as recommendations.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R3.5 | Does `release.yml` run only when started by hand, and does the package use the system zip tool? | Manual + system zip; tag trigger + system zip; manual + zip crate | Manual + system zip | "Manual + system zip (Recommended)" |
| R3.6 | Visibility of `dgtlkitchen/rheo`, created with the `gh` CLI once WT-090 is verified | Private; public | Private | "Public" |

Agreed:
- **RQ-44** `release.yml` runs only through `workflow_dispatch`; no tag starts it. `cargo xtask package` builds the zip with the system `zip` tool; no zip crate is added.
- **RQ-45** The repository is `dgtlkitchen/rheo` on GitHub, public. The orchestrator creates it and pushes `main` once WT-090 is verified (the user, WT-090 Q6 and R3.6).

Applied edits: `docs/plans/technical_spec.md` §2.5 (Releases).

Also asked in the WT-090 session, relayed verbatim: "Keep the newer GitHub Actions versions I used in the new workflows?" Answer: "Keep them".
- **RQ-46** The workflows WT-090 wrote use `actions/checkout@v7`, `actions/setup-python@v7`, `actions/upload-artifact@v7` and `actions/download-artifact@v8`. The approval covers only these four; bumping any other action (for example `actions/cache` in `setup-godot`, or the actions in `gpu-lavapipe.yml`) is put to the user (RQ-43).

Asked through the question tool in the orchestrator session after the WT-090 review (2026-12-03):

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R3.7 | Where does the package's `SHA256SUMS` go? | Inside `addons/rheo/`; the zip root | Inside `addons/rheo/` | "Inside addons/rheo/ (Recommended)" |
| R3.8 | A game's debug export loads the `.debug` entries and so ships the editor-enabled library. Acceptable? | Accept for debug exports; keep editor code out of all exports | Accept | "Accept for debug exports (Recommended)" |

- **RQ-47** The package writes `addons/rheo/SHA256SUMS`, which travels with the addon and stays out of the tree hash like `VERSION`.
- **RQ-48** A game's debug export may carry the editor-enabled library from `bin/debug/`; release exports carry only `bin/release/` with no editor code (RQ-41).

## Revision R4: the core API of WT-002 (2026-12-03)

Asked in the WT-002 User Briefing; the answers were relayed verbatim by the WT-002 session.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R4.1 | What does `tick` in `state_at(seed, day, tick)` mean: a world tick within the day, at 120 per second…? | — | — | "4. Can we not use the normal godot tick in process? i think we are overcomplicating but i like to be proven wrong." |
| R4.2 | "Shall the core API take time of day in ms instead of ticks?" | Yes; no | Yes | "Yes, use ms", then "Wait quick check before we use ms. Is this still fully deterministic if we are not using ticks?" and, after the answer, "Handle the implementation of WT-002 but do the ms switch as well." |
| R4.3 | Is `RheoState` a Dictionary or a class? | RefCounted class; Dictionary | — | "2. I prefer RheoState as a refcounted class." |
| R4.4 | Where does the Godot preset Resource live? | Core preset tables and `RheoCore` methods now, the Resource class in `authoring/presets.rs` later; all in WT-002 | The first | "1. Do the godot preset resource as recommended." |
| R4.5 | Where do the golden reference values live? | Inline Rust; TOML files | Inline | "3. I agree with the reference values inline but place them in a nested vectors directory as math.rs and rng.rs." |

Reading: time of day is an integer count of world milliseconds, so the core stays integer-only and deterministic; ticks still drive the simulation, and `ticks_to_world_ms` converts between them.

Agreed:
- **RQ-49** `RheoCore.state_at(seed: int, day: int, time_of_day_ms: int) -> RheoState`. Time of day is integer world milliseconds; simulation ticks convert through `ticks_to_world_ms`.
- **RQ-50** `RheoState` is a `RefCounted` snapshot class in `rheo/src/core_api.rs` with integer getters and a `checksum()`.
- **RQ-51** WT-002 ships the preset tables in `rheo_sim::core::presets` and the `RheoCore` methods. The Godot preset Resource with "save current state as preset" lives in `rheo/src/authoring/presets.rs` and is built by WT-008 (editor preview).
- **RQ-52** Golden reference values are inline Rust in `rheo_sim/tests/vectors/math.rs` and `rng.rs`, included by `math_vectors.rs` and `rng_vectors.rs`.

Applied edits: `docs/plans/technical_spec.md` §2.3; `docs/plans/repository_layout.md` (vectors, `core_api.rs`); tasks WT-003 and WT-008 (Log lines).

## Revision R5: the `.ovcd` container of WT-077 (2026-12-03)

Asked in the WT-077 User Briefing and through the question tool in the WT-077 session.

Facts used: spec §4.1 and §4.2 give field lists but no byte layouts; WT-034 owns SPIL's grid and keyframe rate; `units.rs` has no Q14 type; spec §4.1 (`content/data/...`), WT-080 (`addons/rheo/data/`) and RQ-36 (`res://rheo_data/`) name three data folders; WT-034, WT-040 and spec §4.2 describe SPIL as height, "height, velocity and foam" and depth and velocity; the logs of WT-084 to WT-088 still say C++ (TQ-13, before RQ-03).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R5.1 | Build each kind's header and payload now, from the §4.2 field lists, at version 1.0? | Build now; leave to the consumer tasks | Build now, versions provisional | "build each kind now so they exist when 034 takes over eventually." |
| R5.2 | Add a Q14 unit type for the FCON axis? | Add; keep a bare integer | Add | "Add the q14 type." |
| R5.3 | Where do GDScript's `.ovcd` loading calls live? | Methods on `RheoPhysics`; a new `RheoData` class | `RheoPhysics` | "New RheoData class" |
| R5.4 | How is the bake date stored in provenance? | `YYYYMMDD` u32; days since 1970; Unix seconds | `YYYYMMDD` | "YYYYMMDD u32 (Recommended)" |
| R5.5 | Crates, the shared error file, the plan leftovers | — | — | "run "cargo add" to add ruszstd." "edit error.rs as 010 is currently waiting for my go so you are good to go." "You can add more crates you think would help performance reasonably and prove those with microbenchmarks." "We should also unify the data folder so lets settle on res://rheo_data. Lets settle the SPIL differences so its all unified. Lets fix 084 to 088 C++ mentions, that is a leftover from when the project was planned as c++ earlier." |
| R5.6 | Keep `RheoData`'s 64-bit arrays for `u32`-stored id lists and the device name as a `String`? | Keep; 32-bit and bytes only | Keep | "keep the 64-bit arrays and the String device name" |
| R5.7 | Lower the `.ovcd` payload cap from 256 MiB to 32 MiB? A crafted valid 8 KB file reached about 1 GB of allocation at 256 MiB (second WT-077 review). | 32 MiB; keep 256 MiB and document the worst case | 32 MiB | "32 MiB, fix all" |

Reading: the container, every kind and the loader are built now; consumer tasks extend a kind only by a minor version (fields at the end) or a major version with a revision here. `RheoData` is a `RefCounted` class that GDScript creates with `RheoData.new()`, so tools, tests and the game's simulation code can load data without a physics node. SPIL holds simulation data only, the water depth and velocity of spec §4.2; foam and colour belong to the bake's picture textures. So that a minor version can add fields without breaking older readers, each kind's unit table is append-only (a new field's code goes at its end) and every list of fixed-size records carries its record size (WVOL volumes, FCON cones and strength entries, SPIL rectangles, FIRE nodes, SPOT water level, valve and cycle records); a per-cell array or plain index list (spill cells, grid cells, drag tables, neighbours, burning node and cell indices) changes its layout only with a major version. No decoded payload may exceed 32 MiB (R5.7), so a crafted header cannot make a reader allocate without bound.

Agreed:
- **RQ-53** All six kinds (`WVOL`, `FCON`, `SPIL`, `FIRE`, `SPOT`, `GRND`) are built by WT-077 at kind version 1.0. Their versions are listed under `[provisional]` in `frozen_names.toml` until the consumer task of each kind lands (WT-085, WT-086, WT-034/WT-087, WT-088, a host task, WT-038).
- **RQ-54** `rheo_sim::units::Q14` (16384 = 1.0) joins the unit newtypes, for unit vectors such as the FCON axis.
- **RQ-55** GDScript loads `.ovcd` files through `RheoData`, a `RefCounted` class in `rheo::physics::data_load`. It takes the folder as an argument and reads no setting; `rig` hands it `rheo/data/folder` (RQ-36). It returns only integers, `PackedInt32Array` for fields stored in 32 bits or fewer, `PackedInt64Array` for fields stored as `u32` (id lists, phases), `PackedByteArray`, the kind's four letters and the device name as a `String`, and Dictionaries and Arrays of those; never a float, a `Resource` or a `Node`. The user confirmed the `PackedInt64Array` and `String` cases in R5.6.
- **RQ-56** Provenance stores the bake date as a `YYYYMMDD` u32, checked for a valid month and day on read. The writer is given the date and never reads a clock.
- **RQ-57** Every `.ovcd` file lives under `res://rheo_data/` (the default of `rheo/data/folder`, RQ-36), for example `res://rheo_data/spots/<spot_id>/`. Revises spec §4.1's `content/data/...` example and WT-080's `addons/rheo/data/`.
- **RQ-58** `SPIL` holds keyframed water depth (u16 mm) and velocity (i16, 1/64 mm per tick) only. Foam and other looks are picture textures of the same bake run, not simulation data. "Height" in WT-034 and WT-054 and "foam" in WT-040's data file are revised to this.
- **RQ-59** `ruzstd` joins `rheo_sim`'s dependencies. More crates may be added for performance only when a microbenchmark proves the gain, each logged here.

Applied edits: `docs/plans/technical_spec.md` §4.1, §4.2; `docs/plans/README.md` (pending host-game revision); `frozen_names.toml`; `docs/plans/repository_layout.md`; tasks WT-034, WT-040, WT-054, WT-077, WT-080, WT-084 to WT-088 (Log lines; the C++ wording of TQ-13 is superseded by Rust, RQ-03).

## Revision R6: one headless test setup, layout edits, frozen rig names, the examples menu (WT-092, 2026-12-03)

Asked in the WT-092 User Briefing and its follow-up in the WT-092 session.

Facts used: GdUnit4 carried 4 test files (about 150 lines) for a 2.7 MB vendored addon, enabled as a plugin; `test_physics_jolt.gd` ran on the default engine, because the project sets none [M1]. The rig's `cover_q16` means cloud cover, while `RheoState` calls it `cloud_q16` and WT-012 uses "cover" for shelter; `wind_dir8` of the rig ran 0..7, so it could not say calm, which `RheoState` reports as −1. A fresh project with any GDExtension crashes Godot 4.7.2 on its first one-shot headless import (upstream godot#111645) [M1]. `application/config/project_settings_override` pointing at a `user://` file selects the physics engine at the next start [M1].

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R6.1 | Keep both GdUnit4 and `rheo_itest`? | Remove GdUnit4 in a separate task; keep both | Remove, separate task | "I approve of all defaults except GdUnit removal in a separate task. YOU should remove it before you begin 092 in one turn." |
| R6.2 | Who edits the layout? | The orchestrator only; the implementing agent for its own files | Pattern rows for example scenes and pages | "Yes, every future example will need a layout edit. We need to allow that the implementing agents edit the layout themselves so they dont pester the main session orchestrator." |
| R6.3 | Freeze the provisional names now, with `cover_q16` → `cloud_q16` and `wind_dir8` −1..7? | Freeze with the two changes; wait | Freeze | "I approve of all defaults except GdUnit removal in a separate task. YOU should remove it before you begin 092 in one turn." (asked after "Lets also work through the provisional names, maybe we can do the names already?") |
| R6.4 | What does the examples start scene read, and how is it navigated? | A generated JSON; the catalogue Markdown; the scenes themselves | First a generated JSON; after the answer, the scenes | "The start scene should not read a json nor an md file. We will design a proper menu UI with collapsibles and all in the menu so we can freely navigate example scenes. Each scene will have a back button and ideally a quick navigation as well." then "I approve of all defaults except GdUnit removal in a separate task. YOU should remove it before you begin 092 in one turn." |
| R6.5 | How is the physics engine selected, and what about the first-import crash? | A menu dropdown through a `user://` settings override; a documented one-time CI step | Both | "I approve of all defaults except GdUnit removal in a separate task. YOU should remove it before you begin 092 in one turn." |

Reading: the headless integration tests have one home, `rheo_itest` and its runner. Rust tests and plain GDScript test files run in the same Godot process.

Agreed:
- **RQ-60** GdUnit4 is removed (addon, plugin entry, `tests/gdunit/`, CI steps). Headless integration tests are `rheo_itest` (Rust) and `tests/itest/test_*.gd` (GDScript), both run by `tests/itest/runner.tscn`; any unexpected engine or script error fails the run. The physics tests run once per engine, and the runner fails if the active engine is not the one asked for. Revises RQ-08, RQ-15 and RQ-28.
- **RQ-61** The implementing session of a task edits `repository_layout.md` itself, for the files it creates, removes or renames, with small targeted edits; it does not ask the orchestrator. Every other hot file keeps its rule.
- **RQ-62** Frozen: the entry symbol `rheo_init`, the instance uniform `rheo_view_slot`, and `RheoRig`'s properties `seed`, `day`, `time_of_day_ms`, `weather_preset`, `cloud_q16` (was `cover_q16`), `wind_dir8` (now −1..7, −1 = calm), `wind_mm_per_tick` and `tier`. `rheo_view_state` stays provisional (WT-078, WT-035). How these override a preset is WT-004's.
- **RQ-63** `examples/main.tscn` is a menu with collapsible families, search and a physics engine dropdown. It lists the example scenes that exist, reading each scene's own id and title; it reads no JSON or Markdown file. Each example has back, previous, next and quick navigation. The dropdown writes `user://rheo_examples_override.cfg`, named by `application/config/project_settings_override` in `project.godot`, restarts and reopens the example.
- **RQ-64** The first-import crash is documented in `addons/rheo/README.md` with the one-time step for headless imports of a fresh checkout (write `.godot/extension_list.cfg` first), until Godot ships a fix.

Applied edits: `frozen_names.toml`; `AGENTS.md`; `.claude/skills/rheo-verify/SKILL.md`; `.github/workflows/{godot,release,lint}.yml`; `project.godot`; `.gitignore`; `clippy.toml`; `addons/README.md`; `docs/plans/repository_layout.md`, `technical_spec.md` §2.3, §8.2, §12, `README.md`; tasks WT-092, WT-036; `.claude/agents/rheo-implementer.md`; `addons/rheo/README.md` and `VERSION`; `docs/gpu_tests.md`.

## Revision R7: task sessions commit, record decisions and edit hot files themselves (2026-12-03)

Asked in a separate main session, after task sessions kept asking the user to forward commits and approvals to the orchestrator.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R7.1 | May a task session commit, record decisions and edit shared files without going through the orchestrator? | Change the rule; keep it | Change it, going to the orchestrator only where a sibling's work could be overwritten | "Do the fix now." |

Agreed:
- **RQ-65** When the user asks a main or task session to commit or push, that session does it itself, staging only its own changes. It takes the user's decisions and approvals directly and records them itself. It never asks the user to forward anything to another session.
- **RQ-66** Any main or task session edits hot files itself, with small targeted edits. It messages the other session or the orchestrator itself only when its edit would overwrite or conflict with another session's uncommitted change. Revises the last sentence of RQ-61.

Applied edits: `AGENTS.md`.

## Revision R8: the CI overhaul (WT-097, 2026-12-04)

Discussed with the user in the orchestrator session (quoted in [WT-097](../plans/tasks/done/WT-097-ci-overhaul.md)); the open points were put as twelve defaults in the WT-097 User Briefing and answered "Approve all defaults".

Facts used [2026-12-04]: seven workflows ran four jobs on every push and pull request. A Linux push took about 2 minutes. The Actions cache held 5.0 GB in 31 to 35 entries, with superseded entries kept. Standard runners cost nothing on this public repository (0 billable ms). In a scratch build folder, `cargo build -p rheo -p rheo_itest` after the rust job's commands recompiled only `libc`, `thiserror`, `cpufeatures`, `sha2` and Rheo's own crates [M1]. `xtask check` reads some files under `docs/`. Git LFS owns `.git/hooks/pre-push`. Only cargo-deny enforces the `godot` wrappers ban (RQ-43).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R8.1 | Which workflows, and where do Windows and macOS run? | — | — | "I like the split workflows but we need to handle caching better." "I like the os choice, that makes it simpler." "We CANNOT run mac and windows on every push, that is extremely worthless. We should run cross-os checks only on huge milestones." |
| R8.2 | A release without a release? | — | — | "I like the release dry run as well." |
| R8.3 | Caching and the pinned image | — | — | "yes, the docker build can share the linux cache" and "I like the pinned linux image", then the fastest flow accepted: `godot` beside `rust`, the image only for GPU runs |
| R8.4 | How often does cargo-deny run? | Every push; weekly | Weekly for advisories only (briefing default 2) | "We have little to no security dangers so weekly is fine." then "Approve all defaults" |
| R8.5 | The twelve defaults of the briefing (docs skip, cargo-deny split, toolchain, lavapipe cache, GPU input, Docker actions, concurrency, pre-push hook, checkout, `xtask ci`, dispatch helper, old caches) and the action versions | As briefed | As briefed | "Approve all defaults" |

**Agreed:**
- **RQ-67** The workflows are `lint`, `rust`, `godot`, `release` and the weekly `deny`. Pushes to `main` and pull requests run `lint`, `rust` and `godot` on Linux. Windows and macOS run only by hand, through the `os` input (`linux`, `windows`, `macos`, `all`) of `rust` and `godot`, and in `release`. `windows.yml`, `macos.yml` and `gpu-lavapipe.yml` are removed. Fat-LTO builds and release-profile tests stay in `release.yml`, which gains `dry_run`: it builds and tests without a tag or a release. Replaces RQ-42.
- **RQ-68** A change that touches only documents nothing checks starts no build workflow. A file `xtask check` reads, and anything under `.github/`, never counts as such a document; an xtask test enforces this. A newer push cancels the older run of the same branch; manual runs are never cancelled.
- **RQ-69** `rust` and `godot` start together and share one Linux debug cache: `rust` saves it, `godot` restores it. Only `main` saves, and a save deletes the older entries of the same job and OS. The toolchain is cached or installed slim, whichever measures faster. The lavapipe run shares the downloaded crates and keeps a build entry of its own.
- **RQ-70** `cargo deny check bans licenses sources` runs in `rust` on Linux; `advisories` run weekly in `deny.yml`, which can also be started by hand.
- **RQ-71** `actions/cache` (with `restore` and `save`) moves to `@v6`; the GPU steps use `actions/checkout@v7` and `actions/upload-artifact@v7`; `docker/setup-buildx-action` and `docker/build-push-action` are removed in favour of `docker compose build`. Extends RQ-46.
- **RQ-72** CI steps are `cargo xtask ci …` commands that also run on a developer's machine, except `lint`, which stays plain shell. `cargo xtask ci audit` reports run timings, and `cargo xtask ci dispatch` starts the manual runs.
- **RQ-73** A versioned pre-push hook (`.githooks/pre-push`, installed by `cargo xtask hooks`) runs `cargo fmt --check`, clippy, `cargo xtask check` and gdlint/gdformat on changed `.gd` files, then `git lfs pre-push`. It checks the working tree.
- **RQ-74** Checkouts stay shallow: no CI step reads git history. Git LFS files are fetched only by jobs that load them.

Applied edits: `.github/**`; `.githooks/pre-push`; `xtask/src/`; `docs/plans/repository_layout.md`, `technical_spec.md` §2.5 and §12, `README.md`; `docs/gpu_tests.md`; `.claude/skills/rheo-verify/SKILL.md` and `rheo-gpu/SKILL.md`; `AGENTS.md`; tasks WT-097 and WT-003 (Log line).

## Revision R9: the physics adapter's units, stand-in rule and event table (WT-084, 2026-12-04)

Asked in the WT-084 User Briefing, after the task session found that no plugin rule exists yet (WT-085 to WT-088 all depend on WT-084).

Facts used [2026-12-04]: WT-085 to WT-088 depend on WT-084, so no plugin rule can produce an impulse or an event while WT-084 is built; three of its Done-when items need one. Spec §3 and `[frozen.units]` name no unit for mass or impulse. `rheo_sim::math::trig` and `math::ivec` are one-line stubs, and no task builds them. `rheo::physics` may reference only `rheo_sim` (spec §2.1), while `RheoDisturbers` lives in `rig`. Spec §2.3 `RheoEvents` has a `flags` field where §8.2 `RheoEnvEvents` has the body id. `RheoData` (WT-077) already loads `.ovcd` files.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R9.1 | What produces impulses and events before WT-085? | A stand-in rule in `rheo_sim`, off by default, shipped; the same behind a cargo feature | Shipped, off by default | "Yes, as recommended" |
| R9.2 | Units of mass and impulse? | grams, g·mm/tick and g·mm²·turn16/tick; a Q16 change of velocity | grams and g·mm/tick | "Yes, as recommended" |
| R9.3 | How is orientation quantised? | A Q16 basis plus angular velocity in 1/65536 turn per tick; build the trig table here | Q16 basis | "Yes, as recommended" |
| R9.4 | Event layout and the v1 kind table? | §8.2 layout, all six kinds reserved now; only the kinds emitted | §8.2, all six | "Yes, as recommended" |
| R9.5 | What does "loaded through `data_load.rs`" mean? | `RheoPhysics.load_data` hands a decoded kind to its rule slot; only a pointer to WT-077 | `load_data` | "Yes, as recommended" |
| R9.6 | Disturbers? | Raw §2.3 arrays that `rig` wraps; a `RheoDisturbers` from `physics` | Raw arrays | "Yes, as recommended" |

Reading: the adapter and the rule framework are built and proven now with one stand-in rule; the real rules plug into fixed slots later without changing the API.

Agreed:
- **RQ-75** `rheo_sim::rules::test_box` is a stand-in plugin rule: an axis-aligned box in mm that gives every body whose origin is inside a constant integer impulse each step and emits `test_box` events on entry and exit. It is off until `RheoPhysics.set_test_box` switches it on, runs first in the fixed order, and ships in every library.
- **RQ-76** Mass is quantised to grams (`Grams`), a proxy point's volume is in mm³ (`Mm3`), linear impulses are g·mm per tick (`GMmPerTick`), angular impulses g·mm²·(1/65536 turn) per tick (`AngImpulse`), and angular velocity is 1/65536 turn per tick (`TurnPerTick`). Each body gets at most one linear (`body_apply_central_impulse`) and one angular (`body_apply_torque_impulse`) impulse per step.
- **RQ-77** A body's orientation is quantised to a Q16 3×3 basis; proxy points are rotated with it in integers. This revises the "1/65536 turn" of spec §8.2 for orientation; angular velocity keeps it.
- **RQ-78** `RheoEnvEvents` uses the spec §8.2 layout (tick, kind, event id, body id, owner id, size class, two parameters), event schema version 1. Kind codes: `surface_crossed` 1, `ignited` 2, `extinguished` 3, `valve_changed` 4, `spill_started` 5, `burn_exposure` 6, `test_box` 7; 0 is invalid; codes from 65536 are the game's. Custom rules add events through the batch they are handed.
- **RQ-79** `RheoPhysics.load_data(folder, file)` decodes an `.ovcd` file through `rheo_sim::data` and hands the kind to its rule slot; until WT-085 to WT-088 fill the slots it refuses each kind with a message naming the task.
- **RQ-80** `RheoPhysics.get_disturbers()` and `get_disturber_owners()` return the raw spec §2.3 arrays; `rig` wraps them in `RheoDisturbers`.

Applied edits: `docs/plans/technical_spec.md` §3 and §8.2; `frozen_names.toml` (`[provisional.event_kinds]`, `[provisional.units]`); `docs/plans/README.md` (pending host-game revisions from interview 24); task WT-084. `Mm3` was added to RQ-76 while building: the proxy volume the spec already names needed a unit newtype (spec §3, RQ-18).

## Revision R10: gdext's `experimental-threads` feature (WT-078, 2026-12-04)

Asked in the WT-078 session, after the task session measured how the render thread behaves.

Facts used [M1, Godot 4.7.2, Metal and MoltenVK, 2026-12-04, a scratch project run with `--render-thread safe` and `--render-thread separate`]:
- `RenderingServer.frame_pre_draw` is emitted on the main thread under both thread models.
- Under "Safe" the main thread is the render thread, and `call_on_render_thread` runs its callable at once. Under "Separate" it runs the callable on a second thread.
- gdext 0.5.6 without `experimental-threads` panics on any engine call made from Rust off the main thread ("attempted to access binding from different thread than main thread", `godot-ffi` `binding/single_threaded.rs`), in debug and in release builds, and `Callable::from_fn` refuses a call from another thread. `Callable::from_sync_fn` exists only with the feature [read at the source].
- A Rust `CompositorEffect` (clouds, the underwater view) is called on the render thread too (E18), so it has the same limit.
- With the feature the whole workspace still compiles unchanged (`cargo check --workspace --all-targets`).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R10.1 | How does the frame driver run under "Separate"? | Enable `experimental-threads`; replay the recorded passes as bound `RenderingDevice` calls with no Rust on the render thread; build for "Safe" only and turn the GPU modules off under "Separate" | Enable `experimental-threads` | "Enable experimental-threads (Recommended)" |

Reading: no crate is added. The feature removes gdext's main-thread guard in every Rheo crate, so keeping engine calls on the right thread is now Rheo's own job: only `rheo::gpu` runs code on the render thread, and what it runs there touches the rendering device only.

Agreed:
- **RQ-81** The `godot` workspace dependency enables gdext's `experimental-threads` feature. Code that runs on the render thread lives in `rheo::gpu` (and later in a module's `CompositorEffect`), is handed over as a `Send` value, and calls nothing but the `RenderingDevice` and the `RenderingServer`. No other module starts or uses a second thread. Revises RQ-03's feature list.

Applied edits: `Cargo.toml` (`[workspace.dependencies]`); `docs/plans/technical_spec.md` §2.5; task WT-078 (Log).

## Revision R11: gdext's `experimental-godot-api` feature (WT-004, 2026-12-04)

Asked in the WT-004 session.

Facts used:
- WT-004's light shafts (WI-131) and fog pass (WI-132) run in a `CompositorEffect` after opaque geometry; WT-078 routes no compositor passes through its driver, so a module writes its own effect with `gpu/`'s building blocks (E18, RQ-81).
- gdext 0.5.6 leaves Godot's experimental classes out of its bindings unless the feature `experimental-godot-api` is on; `Compositor` and `CompositorEffect` are among them (`godot-codegen` special cases). WT-005's cloud pass needs the same classes.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R11.1 | Enable gdext's `experimental-godot-api`? | Enable it; not now (Godot's fog only, no shafts or fog pass) | Enable it | "Enable it (Recommended)" |

Reading: no crate is added. Godot's experimental classes become callable from Rust. The crate and Godot are pinned, so a change in those classes only matters at an upgrade.

Agreed:
- **RQ-82** The `godot` workspace dependency also enables gdext's `experimental-godot-api` feature, so Rheo's modules can subclass `CompositorEffect` (WT-004, WT-005). Revises RQ-03's feature list with RQ-81.

Applied edits: `Cargo.toml` (`[workspace.dependencies]`); `docs/plans/technical_spec.md` §2.5; task WT-004 (Log).

## Revision R12: worker threads for CPU-only table builds (WT-004, 2026-12-04)

Asked in the WT-004 session, after its review.

Facts used:
- WT-004's physical atmosphere (WX-37) builds its tables on the CPU: transmittance 64×32 and multiple scattering 32×32 once per day's aerosols, and the sky view 128×64 once per sky step. `sky/physical/luts.rs` spreads the rows over up to 8 scoped threads, which call no engine API and are joined before the build returns.
- RQ-81 says "No other module starts or uses a second thread." It was written to keep engine calls on the right thread under the "Separate" thread model.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R12.1 | May the atmosphere build its tables on worker threads? | Single-thread it (keep RQ-81); revise RQ-81 to allow scoped worker threads that call no engine API | Single-thread it | "Revise RQ-81" |

Reading: the rule about engine calls stays as it is. A module may split pure Rust computation across scoped threads, but those threads never call Godot, never outlive the call that started them, and never hold Godot objects.

Agreed:
- **RQ-83** Besides `rheo::gpu`'s render-thread code (RQ-81), a module may run pure Rust computation on scoped worker threads (`std::thread::scope`) that call no engine API, hold no Godot object and are joined before the call that started them returns. A thread the OS refuses is not an error: the work runs on the calling thread instead. First use: WT-004's atmosphere tables (`sky/physical/luts.rs`). Revises RQ-81.

Applied edits: `docs/plans/technical_spec.md` §2.5; `native/crates/rheo/src/sky/physical/luts.rs`; task WT-004 (Log).

## Revision R13: a task is set done in the commit that lands it (2026-12-05)

Asked in the WT-084 session, after WT-003 and WT-084 each landed as a change commit followed by a separate "WT-nnn done" commit once CI had run.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R13.1 | When does a task session set its task to `done`? | After CI on the pushed commit, in a commit of its own; before committing, in the commit that lands the task | Before committing | "we need to change instructions so that orchestrator agents now mark their task done before comitting and pushing." |

Agreed:
- **RQ-84** When the user asks a task session to commit and push its finished task, the session sets `status: done`, fills the evidence, ticks the Done-when items and adds the Log line before committing, so the done flip lands in the same commit as the task's changes, never in a separate one. A Done-when item that names CI is ticked on the same checks run locally beforehand (for example the itest on both physics engines), with the evidence saying CI confirms it on the pushed commit. After the push the session follows the CI runs. If one fails, it sets the task back to `in_progress`, fixes the cause, and the fix commit sets `done` again. Revises step 5 of "How a task runs" in `AGENTS.md` (RQ-65).

Applied edits: `AGENTS.md`; `docs/plans/README.md` (the interview line).

## Revision R14: Rheo names no project that uses it (2026-12-05)

Asked in a main session. Brief, verbatim except for the bracketed name: "Okay, so next we need to make sure that NOTHING in rheo is pointing to anything of [the host game] because those project, while [the host game] CONSUMES rheo, are not meant to point to one another since [the host game] is closed source and also multiple devs are working on these projects soon which is why we need to get rid of any all absolute links or any fully qualified links like ~/[checkouts]/ in this entire repo."

Facts used: the repository is public on GitHub [API].

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R14.1 | How far does the removal go, frozen interviews included? | Every trace; links and paths only | Every trace | "Every trace (Recommended)" |
| R14.2 | What happens to the 26 task files that only forwarded to the host game? | Delete them; keep neutral stubs | Delete them | "Delete them (Recommended)" |
| R14.3 | What about the earlier commits, which hold the references? | Current files only; plan a history rewrite | — | "Plan a history rewrite" |
| R14.4 | What happens to WT-021 to WT-030 and WT-064, host-game work held for after v1? | Delete and retire; keep, worded neutrally | Delete and retire | "Keep, worded neutrally" |

Reading: "a host game" stands wherever the meaning needs a consumer. Standard home paths of tools (Cargo, rustup, Godot's editor settings) are not checkouts and stay. Quotes of the user keep their wording, with the replaced words in brackets. Task ids of removed files stay retired.

Agreed:
- **RQ-85** The repository never names or links a project that uses Rheo: no name, path, link, task id or plan of it, and no path into anyone's home folder. `cargo xtask check paths` refuses home-folder paths and Markdown links that leave the repository. Revises TQ-24 (the forwarding files no longer stay) and TQ-20 (interviews 20 to 23 were edited in place for this, once).

Applied edits: interviews 20 to 24; `docs/plans/` (README, spec, ledgers, ideas, research, tasks, layout); the 26 retired task files, deleted; `AGENTS.md`, `README.md`, `addons/README.md`; `.claude/skills/` (`rheo-plan`, `rheo-sim`, `rheo-verify`); `frozen_names.toml` (a comment); comments in `native/`; `xtask/src/check.rs` and `check/paths.rs`.

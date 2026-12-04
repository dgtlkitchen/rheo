---
id: WT-097
title: "CI overhaul: split workflows, shared caches, an OS choice and a release dry run"
status: in_progress
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-090, WT-079, WT-092]
ideas: []
---

# WT-097 · CI overhaul: split workflows, shared caches, an OS choice and a release dry run

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-090, WT-079, WT-092 | none |

## Goal

Make CI cheaper, faster and easier to run, without losing a check. The workflows stay split by concern. Linux runs automatically; Windows and macOS run only when a maintainer asks, because their runners are expensive and the project is worked on directly on `main` by one developer (the user, 2026-12-04). CI and the Mac run the same steps through `cargo xtask`.

The design is agreed: [interview 24 R8](../../interviews/24_stack_and_layout.md) (RQ-67 to RQ-74, replacing RQ-42 and extending RQ-46) and interview 23 R9 (TQ-30). Where the Work list below and those decisions differ, the decisions win.

## Starting point (2026-12-04, at `cecfb74`)

- Seven workflows, 669 lines with the two composite actions:
  - `lint`, `rust`, `godot` and `gpu-lavapipe` run on every push and pull request;
  - `windows` and `macos` are manual wrappers that call `rust` and `godot` on another OS (RQ-42);
  - `release` is manual and always creates a draft GitHub Release (RQ-44).
- Each Linux job checks out, installs the toolchain and compiles largely the same crates on its own runner. `cargo xtask check` runs in both `lint` and `rust`.
- Every push to any branch runs everything, including docs-only commits. A pull request runs it all twice (push and pull_request). A new push does not cancel the run still going for the same branch.
- `gpu-lavapipe.yml` uses `actions/checkout@v4` and `upload-artifact@v4`; the others use the versions of RQ-46.
- `godot.yml` carries the macOS universal build, which only a release needs.
- **The cache after one day: 5.0 GB of GitHub's 10 GB, 35 entries** [M1, `gh api …/actions/cache/usage`, 2026-12-04].
  - Linux holds three copies of largely the same dependencies: `rust` (652 and 502 MB), `godot` (312 and 247 MB), `lavapipe` (311 and 247 MB).
  - Superseded entries are never deleted: each Linux job keeps two.
  - Windows and macOS entries take about 1.6 GB; release entries about 64 MB.

## Direction from the discussion (the user, 2026-12-04)

- **Keep the workflows split:** lint, rust, godot and gpu-lavapipe stay separate workflows. "I like the split workflows but we need to handle caching better."
- **An OS choice** replaces `windows.yml` and `macos.yml`: a manual run picks `linux`, `windows`, `macos` or `all`. "I like the os choice, that makes it simpler."
- **Windows and macOS never run on a push** to `main`, even though they are free: "We CANNOT run mac and windows on every push, that is extremely worthless. We should run cross-os checks only on huge milestones." They run by hand (the `os` choice) and in the release dry run.
- **Earlier reason, now superseded:** cost. "Mac and Windows CIs are extremely expensive so we cannot potentially run them on all commits to main since for now we are working directly on main as a single dev."
- **A release dry run:** `release.yml` gets a `dry_run` input that builds and tests the three platforms without a tag or a draft release. "I like the release dry run as well."
- **`godot` runs alongside `rust`**, both restoring `main`'s cache; only `rust` saves. Speed comes first because the runners are free (the user, 2026-12-04, accepting the "fastest clean flow"; this replaces the earlier "godot should wait for rust, yeah.").
- **Lavapipe's Docker build shares the Linux cache:** "yes, the docker build can share the linux cache". The user also asked why both a Docker and a plain Linux run exist, and why the GPU tests are a workflow of their own (answered 2026-12-04; see Notes).
- **Lavapipe leaves push CI:** the kernel and image tests on lavapipe run only by hand (a `gpu` option on a manual run, and the release dry run); the Docker image and `docker compose … linux-gpu-test` stay. "Yes, manual only." Revises TQ-21 (interview 23 needs a revision).
- **The pinned Linux image is used only for the manual GPU runs.** `rust` and `godot` run on the plain runner with the toolchain cached, because pulling the image would cost more than the 16 s toolchain install (the user, 2026-12-04, accepting the fastest flow; earlier: "I like the pinned linux image").
- **cargo-deny weekly:** in its own scheduled workflow. "We have little to no security dangers so weekly is fine."

## Work

- [x] Log the agreed design as a revision of interview 24 (replaces RQ-42; any new action or version under RQ-46) and of interview 23 (TQ-21), then update the spec, the plan README and this file.
- [ ] **Caching**, one Linux debug cache shared by jobs that build the same thing:
  - `rust` saves it; `godot` restores it and does not save. Lavapipe builds inside Docker and keeps one entry of its own.
  - Only `main` saves. Pull requests and other branches restore only.
  - After a save, older entries of the same job and OS are deleted, so each keeps one.
  - The Rust toolchain is cached instead of installed on every run.
  - The Windows and macOS entries are left to GitHub's 7-day eviction.
- [ ] **Triggers:** pushes to `main` and pull requests, no double runs; `concurrency` cancels a superseded run; docs-only changes skip the build workflows.
- [ ] **GPU tests manual only:** delete `gpu-lavapipe.yml`; a manual run with `gpu: true` (and the release dry run) runs `cargo xtask gpu-test` on lavapipe in the pinned image. Revise TQ-21 in interview 23 first.
- [x] **OS choice:** `workflow_dispatch` with `os` (`linux`, `windows`, `macos`, `all`) on `rust` and `godot`; delete `windows.yml` and `macos.yml`.
- [x] **lint** runs only gdlint and gdformat (about 15 s); `cargo xtask check` moves into `rust`, where xtask is already built (5 s instead of 37 s).
- [ ] `cargo xtask check` runs once; `cargo deny` moves to a weekly `deny.yml` (plus `workflow_dispatch`).
- [ ] `release.yml`: a `dry_run` input; the macOS universal build moves out of `godot.yml` into the release path.
- [x] CI steps call `cargo xtask` commands that a developer can run on the Mac (for example `cargo xtask ci <job>`), so the shell in the workflows stays thin.
- [x] Every workflow uses the same, approved action versions (RQ-46), `gpu-lavapipe.yml` included.
- [ ] **Timing audit (6a):** `cargo xtask ci-audit` (or a script under `xtask`) pulls the last N runs through `gh api` and splits every job into waiting, setup and running. Run it before and after the change; the numbers go in this file.
- [ ] **Cache seeded from `main` (6b):** pull-request runs restore `main`'s entries (GitHub scopes caches to the branch, with the base branch as fallback), and only `main` saves. A test pull request shows a cache hit.
- [ ] **Checkout (6d):** blobless (`filter: blob:none`) instead of shallow wherever a step reads git history (for example `xtask hash` and its commit parent); Git LFS only in jobs that need the LFS files.
- [ ] **Skip rules are tested (8):** docs-only pushes skip the build workflows, and a check proves that a change to code, shaders, scenes, `Cargo.lock` or the workflows themselves is never skipped (a deliberate test change must fail, not pass as skipped).
- [ ] **Pre-push hook (9):** a versioned git hook (installed by `cargo xtask hooks`) runs `cargo fmt --check`, clippy and `cargo xtask check` before every push, and gdlint/gdformat on changed `.gd` files. A hook, not an AGENTS.md line, because agents skip steps. Target: under 30 s on a warm build [target].
- [x] Update `repository_layout.md`, `docs/gpu_tests.md`, the `rheo-verify` skill and any doc that names `windows.yml` or `macos.yml`.

## Done when

- [ ] A Linux push finishes in about 60 to 70 s wall clock, from about 2 minutes [target]; the timing audit shows it.
- [ ] A push to `main` runs only the Linux workflows, and a second push with no change to `Cargo.lock` restores the shared cache in every Linux job (cache hit in the log, build time recorded before and after).
- [ ] A docs-only push starts no build workflow.
- [ ] A manual run with `os=all` passes on Linux, Windows and macOS (run URLs recorded).
- [ ] A release dry run passes on the three platforms and creates no tag and no release (run URL recorded).
- [ ] The cache holds one entry per job and OS after two pushes, and its total size is recorded.
- [ ] `deny.yml` passes when started by hand.
- [ ] No check of the current workflows is lost: a table maps every old step to its new place.

## Where every old check went

| Check before | Now |
|---|---|
| `lint`: gdlint, gdformat | `lint.yml` |
| `lint`: nothing under `references/` tracked | `lint.yml`, and `check references` in `rust.yml` |
| `lint` and `rust`: `cargo xtask check` | `rust.yml`, once |
| `rust`: fmt, clippy (default and release variant), nextest, doctests | `rust.yml` (`cargo xtask ci rust …`) |
| `rust`: `cargo deny check` | bans, licences, sources: `rust.yml` (Linux); advisories: `deny.yml`, weekly and by hand |
| `godot`: build `librheo` and `rheo_itest`, import without errors, `project.godot` unchanged, `rheo_itest`, Jolt run | `godot.yml` (`cargo xtask ci godot …`) |
| `godot` on macOS: universal build and `lipo -verify_arch` | `release.yml`: `xtask package` builds universal; a `lipo` step checks both libraries |
| `gpu-lavapipe`: image, kernel and image tests, report upload | `.github/actions/lavapipe-tests`: manual `godot.yml` with `gpu`, and the release dry run. **Not on push, on purpose (TQ-30)** |
| `windows.yml`, `macos.yml` | the `os` input of `rust.yml` and `godot.yml` |
| `release`: tests, clippy, package, both headless loads, zip, draft release | `release.yml`; the loads are `cargo xtask ci release-load`; the draft is the `publish` job, which a dry run skips; the tag is checked first |

## Notes

- **Why the GPU tests need lavapipe and Docker** (orchestrator, 2026-12-04):
  - `godot` runs Godot with `--headless`, which uses a dummy renderer: there is no `RenderingDevice`, so no compute kernel or shader runs. It proves the library loads and runs the integration and physics tests.
  - GitHub's runners have no GPU. The kernel and image tests (WT-079) need real Vulkan, so they run windowed under Xvfb on Mesa's lavapipe, a Vulkan driver that runs on the CPU. It is the only place CI runs a shader at all.
  - Image tests compare pixels with reference images per driver (`*.lavapipe.png`). Those must come from one exact Mesa version, or they drift when GitHub updates its Ubuntu image. The Docker image pins Ubuntu 24.04, Mesa, Godot and Rust, and the same image runs on the Mac through `docker compose`, which is how lavapipe references are blessed.
  - Today the plain Linux jobs and the Docker job build in different environments (paths, `CARGO_HOME`), so Cargo cannot reuse one build for the other.
- **Agreed direction:** the pinned image runs only the manual GPU tests. `gpu-lavapipe.yml` goes; the GPU tests become an opt-in step of a manual run. Whether that run shares the Linux cache (same paths inside and outside the container) is checked during the task.
- GPU tests stay Linux only: the Windows and macOS runners have no GPU either.
- Proving the cache needs real pushes and runs on GitHub, not local checks.

## Timing audit (2026-12-04, 50 runs, 60 jobs) [M1, `gh api …/runs/{id}/jobs`]

| Job | Runner | Jobs | Wait (median) | Total (median) | Biggest steps |
|---|---|---|---|---|---|
| lint | ubuntu | 11 | 2 s | 47 s | `xtask check` compiles xtask without a cache: 37 s |
| rust | ubuntu | 11 | 2 s | 53 s | nextest 26 s, toolchain 16 s |
| godot | ubuntu | 11 | 2 s | 55 s | build librheo 19 s, toolchain 16 s |
| gpu-lavapipe | ubuntu | 10 | 2 s | 112 s | image build 43 s, tests 47 s |
| rust | windows | 2 | 3 s | 568 s | nextest 345 s, clippy 183 s (cold cache) |
| godot | windows | 2 | 2 s | 408 s | build librheo 321 s (cold) |
| rust | macos | 2 | up to 302 s | 610 s | nextest 490 s, clippy 136 s (cold) |
| godot | macos | 2 | up to 303 s | 1148 s | universal build 860 s |
| release | mac / win / linux | 2 each | 2 s | 1798 / 1064 / 630 s | fat-LTO builds |

- Linux jobs start within 2 to 3 s; waiting is not our problem (unlike the article's item 1). Setup is: the toolchain install takes 16 s in every Linux job.
- A Linux push takes about 2 minutes, set by gpu-lavapipe; without it, about 80 s, set by `rust`.
- **Billing:** the timing API reports 0 billable ms for the Linux, Windows and macOS runs of 2026-12-04 (`dgtlkitchen/rheo` is public). Standard runners cost nothing here.

## Evidence

### Before the change, `cargo xtask ci audit --runs 100` (44 successful runs, 2026-12-04, up to `cecfb74`)

Seconds, medians per job. Setup is every checkout, toolchain, cache, install, image and post step.

| Workflow | Job | Jobs | Wait | Setup | Running | Total |
|---|---|---|---|---|---|---|
| godot | headless | 10 | 2 | 29 | 20 | 57 |
| gpu-lavapipe | lavapipe | 10 | 2 | 108 | 1 | 112 |
| lint | lint | 10 | 2 | 20 | 23 | 46 |
| rust | rust | 9 | 2 | 30 | 21 | 57 |
| macos | godot / headless | 2 | 303 | 57 | 1087 | 1147 |
| macos | rust / rust | 2 | 151 | 38 | 570 | 610 |
| windows | godot / headless | 2 | 1 | 62 | 343 | 408 |
| windows | rust / rust | 2 | 3 | 60 | 505 | 568 |

Push wall clock: `cecfb74` 124 s, `22f89c6` 106 s, `9dabb10` 92 s, `aafdb16` 98 s. The slowest were after cache changes (up to 517 s). The lavapipe job's split counts its test step as setup in this table, because its name contains "image".

### Local checks [M1], on `cecfb74` + uncommitted, 2026-12-04

| Check | Result |
|---|---|
| `cargo xtask ci rust` (all steps) | pass: fmt, both clippy runs, nextest 177 of 177, doctests, `xtask check` six of six, `cargo deny check bans licenses sources` ok |
| `cargo xtask ci godot` (all steps, Godot 4.7.2) | pass: import without errors, `rheo_itest` 0 failures, Jolt run 0 failures, default engine restored |
| `cargo xtask ci release-load debug`, then `release`, with the host debug library standing in for both packaged ones | 0 failures. The real packaged libraries wait for the dry run |
| `actionlint` | pass |
| `cargo clippy -p xtask --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | pass |
| The skip-rule tests before `rust.yml` had its lists | 2 of 3 failed, as they must |
| Pre-push checks, warm (`cargo xtask hooks pre-push`, 8 `.gd` files) | 2.1 s (target: under 30 s) |
| Throwaway clone with a local bare remote: `cargo xtask hooks`, push a new LFS file | checks ran (cold build, 53 s), LFS object arrived in the remote, push succeeded |
| Same clone: push a mis-formatted `.rs` file | refused by `cargo fmt --check`; the remote did not move |
| Scratch target folder: `cargo build -p rheo -p rheo_itest` after the rust job's commands | recompiled only `libc`, `thiserror`, `cpufeatures`, `sha2` and Rheo's crates |

### CI

Not run yet: nothing is pushed.

## Log

- 2026-12-04 — Started by the task session (Claude Sonnet 5.5) after the User Briefing; the user answered "Approve all defaults". Design logged as interview 24 R8 (RQ-67 to RQ-74) and interview 23 R9 (TQ-30).
- 2026-12-04 — The user picked the article items 6a, 6b, 6d, 8 and 9 (Owen Gretzinger, "How I made our CI 20x faster", X, 2026-10-30) and asked to investigate item 7 (everything in parallel) with speed first, since public runners are free. Timing audit added.
- 2026-12-04 — Drafted by the orchestrator (Claude Opus 5.5) from the CI discussion with the user; status `todo`, design not yet agreed.
- 2026-12-04 — Claude Sonnet 5.5: built. The toolchain action installs a slim host toolchain; caching it instead is to be measured on a test branch before the choice is final (RQ-69). 6d: checkouts stay shallow, no step reads history (RQ-74). Added beyond the Work list: `cargo xtask ci release-load`, and a `tag` job that fails a wrong release tag before the builds. `git push --no-verify` also skips the LFS upload; the verify skill says so. Local evidence above; no CI run yet.
- 2026-12-04 — The user: "commit and push it, and install the hook". Claude Sonnet 5.5 installed it with `cargo xtask hooks` in the shared working copy (every session's pushes now run its checks), then committed and pushed its own files.

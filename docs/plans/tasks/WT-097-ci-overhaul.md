---
id: WT-097
title: "CI overhaul: split workflows, shared caches, an OS choice and a release dry run"
status: done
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
- [x] **Caching**, one Linux debug cache shared by jobs that build the same thing: Evidence: push `79125ff` under Evidence.
  - `rust` saves it; `godot` restores it and does not save. Lavapipe builds inside Docker and keeps one entry of its own.
  - Only `main` saves. Pull requests and other branches restore only.
  - After a save, older entries of the same job and OS are deleted, so each keeps one.
  - The Rust toolchain is cached instead of installed on every run.
  - The Windows and macOS entries are left to GitHub's 7-day eviction.
- [x] **Triggers:** pushes to `main` and pull requests, no double runs; `concurrency` cancels a superseded run; docs-only changes skip the build workflows. Evidence: rheo#1.
- [x] **GPU tests manual only:** delete `gpu-lavapipe.yml`; a manual run with `gpu: true` (and the release dry run) runs `cargo xtask gpu-test` on lavapipe in the pinned image. Revise TQ-21 in interview 23 first.
- [x] **OS choice:** `workflow_dispatch` with `os` (`linux`, `windows`, `macos`, `all`) on `rust` and `godot`; delete `windows.yml` and `macos.yml`.
- [x] **lint** runs only gdlint and gdformat (about 15 s); `cargo xtask check` moves into `rust`, where xtask is already built (5 s instead of 37 s).
- [x] `cargo xtask check` runs once; `cargo deny` moves to a weekly `deny.yml` (plus `workflow_dispatch`).
- [x] `release.yml`: a `dry_run` input; the macOS universal build moves out of `godot.yml` into the release path.
- [x] CI steps call `cargo xtask` commands that a developer can run on the Mac (for example `cargo xtask ci <job>`), so the shell in the workflows stays thin.
- [x] Every workflow uses the same, approved action versions (RQ-46), `gpu-lavapipe.yml` included.
- [x] **Timing audit (6a):** `cargo xtask ci-audit` (or a script under `xtask`) pulls the last N runs through `gh api` and splits every job into waiting, setup and running. Run it before and after the change; the numbers go in this file. Evidence: both tables under Evidence.
- [x] **Cache seeded from `main` (6b):** pull-request runs restore `main`'s entries (GitHub scopes caches to the branch, with the base branch as fallback), and only `main` saves. A test pull request shows a cache hit. Evidence: rheo#1.
- [x] **Checkout (6d):** blobless (`filter: blob:none`) instead of shallow wherever a step reads git history (for example `xtask hash` and its commit parent); Git LFS only in jobs that need the LFS files.
- [x] **Skip rules are tested (8):** docs-only pushes skip the build workflows, and a check proves that a change to code, shaders, scenes, `Cargo.lock` or the workflows themselves is never skipped (a deliberate test change must fail, not pass as skipped). Evidence: the `xtask` skip-rule tests and rheo#1.
- [x] **Pre-push hook (9):** a versioned git hook (installed by `cargo xtask hooks`) runs `cargo fmt --check`, clippy and `cargo xtask check` before every push, and gdlint/gdformat on changed `.gd` files. A hook, not an AGENTS.md line, because agents skip steps. Target: under 30 s on a warm build [target].
- [x] Update `repository_layout.md`, `docs/gpu_tests.md`, the `rheo-verify` skill and any doc that names `windows.yml` or `macos.yml`.

## Done when

- [x] A Linux push finishes in about 60 to 70 s wall clock, from about 2 minutes [target]; the timing audit shows it. Evidence: `1343bd3`, 56 s.
- [x] A push to `main` runs only the Linux workflows, and a second push with no change to `Cargo.lock` restores the shared cache in every Linux job (cache hit in the log, build time recorded before and after). Evidence: `60aad24`, `debug` exact hit in `rust` and `godot`; `rust` 287 s cold, 84 s warm; `godot` 179 s, 57 s.
- [x] A docs-only push starts no build workflow. Evidence: `530d0ba`, 0 runs.
- [x] A manual run with `os=all` passes on Linux, Windows and macOS (run URLs recorded). Evidence: runs [47317605978](https://github.com/dgtlkitchen/rheo/actions/runs/47317605978) and [47317611899](https://github.com/dgtlkitchen/rheo/actions/runs/47317611899).
- [x] A release dry run passes on the three platforms and creates no tag and no release (run URL recorded). Evidence: run [47317617472](https://github.com/dgtlkitchen/rheo/actions/runs/47317617472); 0 tags and 0 releases afterwards.
- [x] The cache holds one entry per job and OS after two pushes, and its total size is recorded. Evidence: 11 entries, 2287 MB after `60aad24`.
- [x] `deny.yml` passes when started by hand. Evidence: run [47314318449](https://github.com/dgtlkitchen/rheo/actions/runs/47314318449) on `7104b91`.
- [x] No check of the current workflows is lost: a table maps every old step to its new place. Evidence: "Where every old check went", and the runs under Evidence.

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
- Only the `rust-cache` entries have a step that deletes what they supersede. The Linux toolchain entry (keyed by version, runner image and the action file, 199 MB) and the Godot downloads leave an old entry behind at each change, until GitHub evicts it after 7 days unused.
- Not run yet: a real release. The `tag` check against a real tag and the split `package` and `publish` jobs, with `gh release create` in a job without a checkout, first run at the next release.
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

Push 1, `7104b91`, 2026-12-04, `ubuntu-latest` (image `ubuntu26`). No `rust-v2` entry existed, so both caches started empty. The pre-push hook ran on this push: passed in 0.7 s [M1].

| Run | Job time | Largest steps | Result |
|---|---|---|---|
| [rust](https://github.com/dgtlkitchen/rheo/actions/runs/47313211226) | 287 s | nextest 158 s, clippy 76 s, rustfmt with the xtask build 28 s, toolchain 9 s (was 16 s) | success; saved `rust-v2-debug-Linux-…`, 543 MB |
| [godot](https://github.com/dgtlkitchen/rheo/actions/runs/47313211259) | 179 s | build `librheo` and `rheo_itest` 155 s, toolchain 9 s | success; 0 failures on both physics engines; `lavapipe` job skipped |
| [lint](https://github.com/dgtlkitchen/rheo/actions/runs/47313211244) | 18 s (was 46 s, median) | install gdtoolkit 4 s, checkout 4 s | success |

No `windows`, `macos`, `gpu-lavapipe` or `deny` run started.

Manual runs on `7104b91`, 2026-12-04:

| Run | Job time | Detail | Result |
|---|---|---|---|
| [godot, `os=linux`, `gpu=true`](https://github.com/dgtlkitchen/rheo/actions/runs/47314313287): headless | 62 s | warm: `debug` exact hit; cache restore 18 s, build `librheo` and `rheo_itest` 16 s (155 s cold) | success |
| same run: lavapipe | 290 s | cold: image build 59 s without a layer cache (43 s before, with one); restore of the Linux entry for its downloads 21 s; container builds 27 s and 120 s; saved `rust-v2-lavapipe-…`, 291 MB | 3 tests, 0 failures: kernel error 0 (tolerance 1e-5), both images mean difference 0.000; report uploaded |
| [deny](https://github.com/dgtlkitchen/rheo/actions/runs/47314318449) | 37 s | `debug` exact hit | success |

The lavapipe GPU row: GitHub `ubuntu-latest`, container Ubuntu 24.04, llvmpipe (LLVM 20.1.2), Vulkan 1.4.318, Godot 4.7.2-stable, commit `7104b91`, `cargo xtask gpu-test --driver vulkan`.

Three-OS runs and the release dry run on `7104b91`, 2026-12-04:

| Run | Jobs (job time) | Result |
|---|---|---|
| [rust, `os=all`](https://github.com/dgtlkitchen/rheo/actions/runs/47317605978) | Linux 65 s (warm), macOS 389 s and Windows 502 s (cold) | success; nextest 177 of 177 on all three |
| [godot, `os=all`](https://github.com/dgtlkitchen/rheo/actions/runs/47317611899) | Linux 51 s (warm), Windows 228 s and macOS 557 s (cold) | success; 0 failures on both physics engines on all three; `lavapipe` skipped |
| [release, `dry_run=true`](https://github.com/dgtlkitchen/rheo/actions/runs/47317617472) | tag 9 s, gpu 178 s, libraries: Linux 541 s, Windows 1131 s, macOS 2158 s, package 57 s | success; release-profile nextest 177 of 177 on each; `lipo` check passed; both packaged libraries load with 0 failures; `rheo-0.1.0.zip`, 79 files; lavapipe 3 tests, 0 failures; `publish` skipped |

Before and after the dry run: 0 tags (`git ls-remote --tags`), 0 releases (`gh release list`).

Both `os=all` runs were started with `cargo xtask ci dispatch --os all`.

Caches: before the cleanup 38 entries, 6511 MB. Once the new keys had worked, the 28 old entries (`rust-v1-*`, `buildkit-blob-*`, `index-buildkit-*`) were deleted: **10 entries, 2087 MB**, one per job and OS (`debug` ×3, `release` ×3, `lavapipe`, Godot ×3). The "after two pushes" check is still open.

Test pull request [rheo#1](https://github.com/dgtlkitchen/rheo/pull/1), from a throwaway clone, 2026-12-04; closed without merging, its branch and caches deleted:

| Commit on the branch | Seen |
|---|---|
| `1e24a85`: one document under `docs/plans/research/` | no workflow run at all (0 checks) |
| `1435733`: a failing test planted in `rheo_sim`, plus a temporary toolchain-timing workflow | `rust` and `godot` started, then were cancelled by the next push ("a higher priority waiting request for rust-pull_request-refs/pull/1/merge exists") |
| `a51498c`: a newer commit, 35 s later | one run per workflow, event `pull_request`. [rust](https://github.com/dgtlkitchen/rheo/actions/runs/47324376043) **failed** on the planted test (177 passed, 1 failed), 63 s; `godot` passed, 50 s; `lint` passed, 13 s |

- Cache from `main`: `rust` and `godot` on the pull request both logged `Rust cache debug: exact hit`. No `rust-v2` entry appeared under `refs/pull/1/merge`. The save step was skipped because of the exact hit, so the `main`-only guard itself was not exercised.
- Toolchain, six samples each on `ubuntu-latest` (runs [47324280906](https://github.com/dgtlkitchen/rheo/actions/runs/47324280906), [47324375990](https://github.com/dgtlkitchen/rheo/actions/runs/47324375990)): slim install 7, 9, 9, 9, 10, 10 s (median 9); restore from a 199 MB entry plus the confirming step 2, 3, 4, 3, 4, 6 s (median 3.5). **Cached is faster**, so the toolchain action now caches it on Linux (RQ-69); not yet run on `main`.

Push 2 to `main`, `60aad24`, 2026-12-04, `Cargo.lock` unchanged. Only `lint`, `rust` and `godot` started. Wall clock 87 s (124 s at `cecfb74`).

| Run | Job time (push 1, cold) | Largest steps | Result |
|---|---|---|---|
| [rust](https://github.com/dgtlkitchen/rheo/actions/runs/47325826093) | 84 s (287 s) | cache restore 25 s (`debug` exact hit), nextest 19 s (158 s), toolchain 12 s (no entry yet; saved, 199 MB), xtask build in the rustfmt step 10 s, clippy 4 s (76 s) | success |
| [godot](https://github.com/dgtlkitchen/rheo/actions/runs/47325825581) | 57 s (179 s) | build 15 s (155 s), cache restore 11 s (`debug` exact hit), toolchain 11 s | success; its toolchain save lost the race to `rust` ("Unable to reserve cache"), as expected |
| [lint](https://github.com/dgtlkitchen/rheo/actions/runs/47325826166) | 15 s | install gdtoolkit 6 s | success |

Caches after push 2: **11 entries, 2287 MB**, one per name and OS (`debug` ×3, `release` ×3, `lavapipe`, Godot ×3, Linux toolchain). The step that deletes superseded entries has had nothing to delete yet: no key has changed since the new names began. Its listing and selection, run against the real cache without deleting, pick the old entry when a newer key is assumed [M1].

Push 3, `1343bd3` (the task file only), 2026-12-04, `Cargo.lock` unchanged, every cache warm: **wall clock 56 s** (124 s at `cecfb74`). [rust](https://github.com/dgtlkitchen/rheo/actions/runs/47326426128) 53 s (toolchain 4 s, `debug` exact hit 12 s, nextest 17 s), [godot](https://github.com/dgtlkitchen/rheo/actions/runs/47326426077) 45 s (toolchain 3 s, cache 9 s, build 18 s), [lint](https://github.com/dgtlkitchen/rheo/actions/runs/47326426241) 12 s. Both build jobs restored the toolchain and `debug` entries.

Documents-only push to `main`, `530d0ba` (`docs/gpu_tests.md` only): **0 workflow runs** (`gh api …/actions/runs?head_sha=…`), read 60 s after the push.

### After the change, `cargo xtask ci audit` (pushes `60aad24` and `1343bd3`)

Seconds, medians of two jobs.

| Workflow | Job | Wait | Setup | Running | Total | Before: total (setup) |
|---|---|---|---|---|---|---|
| lint | lint | 2 | 8 | 2 | 13 | 46 (20) |
| rust | rust | 1 | 33 | 32 | 68 | 57 (30), without the xtask check that `lint` ran |
| godot | headless | 1 | 24 | 24 | 51 | 57 (29) |

Push wall clock: 86 s (`60aad24`, toolchain entry not yet there) and 55 to 56 s (`1343bd3`), against 92 to 124 s for the warm pushes before. This is one fully warm push. The cache restore of the 543 MB entry has taken 9 to 25 s, so a slow restore can put a push above 70 s.

Cache replacement, `79125ff` (a comment in `xtask/Cargo.toml`, so a new key; `Cargo.lock` unchanged), 2026-12-04: [rust](https://github.com/dgtlkitchen/rheo/actions/runs/47328146704) restored the older `debug` entry (partial hit), saved the new one and logged `Deleted rust-v2-debug-Linux-…-12dead98…`. Afterwards one `debug` Linux entry; 11 entries, 2287 MB. `lint`, `rust` and `godot` passed, wall clock 79 s, `rust` job 76 s.

Open point: without its own entry, the lavapipe job spends 21 s restoring the 543 MB Linux entry only to copy the downloaded crates. Downloading them in the container is likely quicker [unverified].


## Log

- 2026-12-04 — Started by the task session (Claude Sonnet 5.5) after the User Briefing; the user answered "Approve all defaults". Design logged as interview 24 R8 (RQ-67 to RQ-74) and interview 23 R9 (TQ-30).
- 2026-12-04 — The user picked the article items 6a, 6b, 6d, 8 and 9 (Owen Gretzinger, "How I made our CI 20x faster", X, 2026-10-30) and asked to investigate item 7 (everything in parallel) with speed first, since public runners are free. Timing audit added.
- 2026-12-04 — Drafted by the orchestrator (Claude Opus 5.5) from the CI discussion with the user; status `todo`, design not yet agreed.
- 2026-12-04 — Claude Sonnet 5.5: built. The toolchain action installs a slim host toolchain; caching it instead is to be measured on a test branch before the choice is final (RQ-69). 6d: checkouts stay shallow, no step reads history (RQ-74). Added beyond the Work list: `cargo xtask ci release-load`, and a `tag` job that fails a wrong release tag before the builds. `git push --no-verify` also skips the LFS upload; the verify skill says so. Local evidence above; no CI run yet.
- 2026-12-04 — The user: "commit and push it, and install the hook". Claude Sonnet 5.5 installed it with `cargo xtask hooks` in the shared working copy (every session's pushes now run its checks), then committed and pushed its own files.
- 2026-12-04 — Claude Sonnet 5.5: pushed `7104b91`; all three push runs pass (Evidence). Checkout ticked on RQ-74, the hook on its local and real-push evidence.
- 2026-12-04 — The user: "Start both runs". Claude Sonnet 5.5 started the GPU run and `deny.yml`; both pass (Evidence).
- 2026-12-04 — The user: "Start all three". Both `os=all` runs and the release dry run pass (Evidence). Claude Sonnet 5.5 then deleted the 28 superseded cache entries, as approved in the briefing (default 12).
- 2026-12-04 — The user: "Yes, open test PR", then "Read results". Claude Sonnet 5.5 recorded rheo#1, closed it, deleted its branch and two temporary caches, and made the toolchain action cache the toolchain on Linux (faster than the slim install).
- 2026-12-04 — The user: "commit and push it". Claude Sonnet 5.5 committed the toolchain cache and the evidence so far.
- 2026-12-04 — Claude Sonnet 5.5: push 2 (`60aad24`) recorded. 87 s wall clock, above the 60 to 70 s target; the toolchain entry did not exist yet.
- 2026-12-04 — The user: "commit and push the task file, and add the lavapipe note". Claude Sonnet 5.5 pushes this file (the third push, `Cargo.lock` unchanged) and then the note in `docs/gpu_tests.md` on its own, as the documents-only push.
- 2026-12-04 — Claude Sonnet 5.5: `1343bd3` ran in 56 s; the documents-only push `530d0ba` started nothing; audit recorded. Status in_review. Unticked: Work "Caching", because deleting a superseded entry has not happened on GitHub yet (no cache key has changed); it does at the next change of `Cargo.lock` or a manifest.
- 2026-12-04 — The user: "commit and push the 3 remaining task file and 097 should probably be marked as done now". Status done (Claude Sonnet 5.5). The Caching item stays unticked: deleting a superseded cache entry is still unproven on GitHub. Committed with the pending changes to WT-077 and WT-092, at the user's request.
- 2026-12-04 — The user asked to do the remaining verification and approved a manifest comment with two pushes. Claude Sonnet 5.5: `79125ff` replaced the Linux `debug` cache and deleted the old one. Caching ticked; every box is ticked. The statements above that the deletion is unproven are superseded.

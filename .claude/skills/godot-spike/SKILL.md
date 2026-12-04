---
name: godot-spike
description: How to build, run and measure a GPU spike or cost probe in Rheo's Godot project (tests/gpu/probes/<name>/) - the probe scene contract, the one-window sweep runner (the default for every sweep), how to get a trustworthy GPU cost on the Mac (MoltenVK), diagnostics by readback, captures, and the Godot and MoltenVK pitfalls found by WT-081 and WT-031. Read before writing or running a spike, a cost probe or any sweep of windowed Godot runs.
---

# Godot spikes and cost probes

A spike answers a question with a measurement before anything is built on it. Its code is a probe under `tests/gpu/probes/<name>/` and is kept, so the next task can run the same benchmark again. First built for WT-081 (clouds) and WT-031 (field). Read `rheo-gpu` for devices, kernels and the evidence protocol; this skill is about the probe itself.

## Rules

- **One window per sweep, never one per setting.** Every sweep runs through `tests/gpu/probes/sweep.tscn`: one Godot process, one small window in a corner. Launching Godot once per setting takes the user's focus every few seconds and is not allowed.
- **Headless is not an option.** Headless Godot has no rendering device (E13). The window must stay on top, because a covered window draws no frames on macOS; keep it small instead.
- **Locks:** `cargo xtask locked gpu -- cargo xtask locked godot -- godot ...`. A sweep holds both for its whole length, so tell the user how long it runs.
- **Clean room.** A probe is written from the spec, the research notes and public papers, in our own words. Nothing from `references/`.
- **A probe is GDScript and GLSL under `tests/`.** It never edits `addons/rheo/` or `native/`: stubs there belong to their tasks.
- **The layout lists every probe file** (`repository_layout.md`, your own rows).

## The probe scene

`tests/gpu/probes/<name>/probe.tscn` with `probe.gd` on its root. Copy the shape of `field_probe/probe.gd`.

| Part | Rule |
|---|---|
| Settings | One string of `key=value` pairs, from the environment variable `RHEO_<NAME>_PROBE`. Defaults for every key in a `DEFAULTS` table at the top of the script |
| Hosting | `var hosted_settings := ""` and `signal finished(code: int)`. When `hosted_settings` is not empty, read the settings from it and emit `finished` instead of quitting. Free every GPU resource in `_exit_tree` |
| Time | Everything depends on the frame count only: one frame is 1/60 s of scene time. Never `TIME`, never wall time (E15) |
| View | A `SubViewport` of the size the question names (1280×800 for the Low tier), shown by a `TextureRect`. The window's own size then changes nothing |
| Passes | A `CompositorEffect` on the viewport's camera at `PRE_OPAQUE` runs the compute work on the main device. The viewport's measured GPU time then includes it, and materials of the same frame read the result |
| Report | `out=<path>` writes one JSON: settings, driver, adapter, Godot version, both phases' p50 and p95, the difference, memory per texture, the format check, diagnostics, `failure` |
| Other keys | `quit=<frames>`, `shot=<png>` with `shot_at=<frame>`, `vsync=0` by default |

Check a script before a windowed run, because a headless import does not parse scripts:

```sh
godot --headless --path . --check-only -s res://tests/gpu/probes/<name>/probe.gd
```

## Running a sweep

A list file holds one run per line, `<name>: <settings>`; `#` starts a comment. Keep the list next to the probe (`field_probe/sweep_cost.txt`), so the evidence row can name it.

```sh
RHEO_SWEEP_SCENE=res://tests/gpu/probes/<name>/probe.tscn \
RHEO_SWEEP_LIST=tests/gpu/probes/<name>/sweep_cost.txt \
RHEO_SWEEP_OUT=<folder outside the repository> RHEO_SWEEP_REPEATS=3 \
cargo xtask locked gpu -- cargo xtask locked godot -- godot --rendering-driver vulkan \
  --resolution 320x200 --position 0,60 --always-on-top --path . res://tests/gpu/probes/sweep.tscn
```

- Run it in the background and do not edit the probe's files while it runs: each run loads them fresh.
- A run whose report exists is skipped, so a stopped sweep resumes where it was. A hosted probe therefore writes its report only when its run has finished, never while it runs.
- `RHEO_SWEEP_OUT` must be an absolute path outside the repository.
- `RHEO_SWEEP_REPEATS=3` runs the list three times, interleaved, as `r1_<name>` to `r3_<name>`. Report the median and the range.
- `RHEO_SWEEP_ONLY=<name,name>` runs only those names of the list.
- The window's size and position do not change the figures (WT-031, finding 7: four window setups within 4 %).

## Getting a cost you can trust (Mac, MoltenVK, Godot 4.7.2)

Metal has no GPU timestamps before Godot 4.8 (E23), so Mac costs come from `--rendering-driver vulkan` and are labelled MoltenVK (TQ-26). They are relative figures and never Deck figures (TQ-05). What WT-081 and WT-031 found [M1]:

- **A timestamp is not free.** Each `capture_timestamp` costs about 0.03 ms of GPU time. A pair around one small pass reads more than twice the pass. Many pairs in a frame also overflow Godot's timestamp list. So: no per-pass pairs in a cost run (`timed=none`), at most one pair around a whole module.
- **A buffer upload is not free.** Each `buffer_update` costs about 0.02 to 0.06 ms of GPU time. Upload parameters once per frame and pass per-pass values in push constants.
- **Through MoltenVK a pass has a fixed cost.** A compute pass that depends on the pass before it has a fixed cost of about 0.036 to 0.041 ms up to 256²; at 512² the per-cell part dominates. Passes that do not depend on each other seem far cheaper (one data point), and independent domains cost less together than apart. Up to 256² the number of dependent passes decides the cost, not the grid. **Native Metal shows no such cost** (under 0.004 ms a pass), so MoltenVK figures overstate settings with many passes by at least 1.3 to 2.4 times. Report the pass count beside every figure, and measure at two grid sizes to split the fixed part from the per-cell part.
- **A bound on native Metal.** Metal has no GPU timing, but with many repeats per frame the frame time bounds the GPU time: one repeat cannot take longer than the frame time divided by the repeats (`field_probe/sweep_metal_bound.txt`). It is wall clock, so it is a bound and a cross-check, never a budget figure (E11).
- **Measure by switching inside one run.** One setting flips between two values every 40 frames; the cost is the difference of the viewport's measured GPU time (`RenderingServer.viewport_get_measured_render_time_gpu`) between the two phases. Skip the first 8 frames after each flip and the first 120 frames of the run. Both phases then share one baseline and one clock state.
  - For compute work, flip the number of repeats per frame (`reps=8:24`) and divide the difference by the difference in repeats.
  - For a reader, flip its visibility, and keep a constant compute load in both phases so the GPU stays busy.
- **Keep the GPU busy and frames uncapped.** With vsync on, the M1 lowers its GPU clock and the same work reads 0.57 or 1.0 ms. With too little load the same happens. Choose the repeats so that the low phase is itself bound by the GPU: in WT-031 about 9 ms of GPU time was enough and 5 ms was not.
- **Cross-check with the frame time.** When the GPU bounds the frame, the frame time is the viewport's GPU time plus a constant, and both differences agree within a few percent. If they disagree, the figure is not valid. Take the frame time from `Time.get_ticks_usec()`, not from `delta`: Godot smooths `delta` to the display's refresh steps.
- **A setting that steps every second frame** (30 Hz on a 60 fps scene) gives two kinds of frames, and a median over both means nothing. Step every frame in a cost run and state the rate separately.
- **The machine must be quiet.** Other GPU work (a sibling session's tests, the user's own apps) moves a figure by 30 % or more. Interleaved repeats show it as a spread; a wide spread means run again.

## Diagnostics and captures

- **A readback stalls the device**, so a run that reads back is never a timed run. Keep diagnostics behind a `diag=` key.
- Read a half-float texture through `Image.create_from_data` and `convert` to the float format.
- State what a check proves in numbers: a bound, a ratio against the run without the feature, a conserved sum.
- **Captures** are evidence images for a "no visible loss" decision: the same scene, frame and camera with one option off and on. They go to `tests/gpu/probes/<name>/captures/` (LFS, with a `.gdignore`) and are never compared by a test.

## Pitfalls [M1, Godot 4.7.2]

- **Build every kernel on both back ends.** MoltenVK and native Metal reject different things, and each accepts what the other rejects.
- **After editing a kernel, run a headless import** (`cargo xtask locked godot -- godot --headless --path . --import`). A windowed run uses the imported copy and would run the old kernel.
- **After editing a `.glslinc`, remove the imported copies of the kernels that include it** (the `path=` in each kernel's `.import` file, with its `.md5`), then import. Godot re-imports a kernel only when the kernel's own text changes, so an edited include is otherwise ignored without a word.
- **No function named `component` in a kernel.** Native Metal has its own `metal::component` and fails to compile the kernel ("reference to 'component' is ambiguous"); MoltenVK accepts it. Expect the same for other names of Metal's shading language.
- **No dynamic vector index in a kernel.** MoltenVK cannot translate `v[axis]` (SPIR-V `OpVectorExtractDynamic`): the pipeline is not created, and the only hint is one log line. Use a helper that picks the component with `?:`.
- **Check both RIDs** after `shader_create_from_spirv` and `compute_pipeline_create`, and `compute_pipeline_is_valid`. Stop the probe with its `failure` text; a missing pipeline otherwise only logs errors per frame.
- **A folded read needs every stale texture shifted.** When a shift (or any change of frame) is folded into a pass's reads, every texture that still holds the last state must be read at the shifted position. Add a check that compares the folded result with the plain one while things move, not only at rest.
- **One compute list per dispatch.** A texture cannot be written by one dispatch and sampled by the next inside one list.
- **Reading and writing one image in a pass:** use `r32f` only. It is the one float format every back end reads and writes in place.
- **Every binding a kernel declares must be bound**, also one a branch does not use. Bind a 1×1 texture.
- **`Texture2DRD`:** give a material its texture only after the texture has its RID, and clear the RID before freeing the device texture. In a probe started on its own, each material still logs one "not a valid texture" error in the frame it first gets one, then draws correctly; hosted by the sweep runner it logs none [unverified cause].
- **Particle shaders:** built-ins such as `TRANSFORM` exist only inside `start()` and `process()`, not in helper functions.
- **Shaders with `hint_screen_texture`** make Godot copy the screen; that copy is part of the reader's cost.
- **`cargo xtask` may not build** while a sibling session is in the middle of a Rust edit. The last built binary in the Cargo target folder runs the same locks; say so in the evidence row.

## Reporting

- An evidence row per sweep, in the format of `docs/gpu_tests.md`: machine, OS, GPU and driver, Godot, commit, the exact command with the list file, and where the figures are.
- A back end with no machine reads "not run: no machine (TQ-05)".
- Write every figure with its pass count and grid, the median and the range of the repeats, and what it is relative to (a share of TQ-02, a baseline).
- A finding that later tasks rely on becomes an engine fact (spec §1) through the task's report, not silently.

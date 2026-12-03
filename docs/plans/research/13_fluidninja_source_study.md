# Research 13: FluidNinja source study (LIVE-2, LIVE-1, VFX Tools)

A study of the FluidNinja files the user owns, made on 2026-12-03 to harden the Rheo plans ([interview 23](../../interviews/23_overcast_technical.md), revision R3). It replaces guesses in [research 06](06_fluidninja.md) and [research 12](12_fluidninja_gas_and_performance.md) with what the files show. Only techniques are described, in our own words.

## Sources and method

- **What was read.** The three products as the user owns them on Fab: LIVE-2, LIVE-1 and VFX Tools. We read the compute code the engine had translated and stored with the assets, and printable strings (labels, comments and tooltips) in the asset packages. A small reader of our own read property values from the packages. It lives outside both repositories and is not kept.
- **What was not done.** Nothing from the downloads was executed. No Unreal editor was opened. Nothing was run on Windows, so LIVE-2 was still not seen running.
- **What this note holds.** Mechanisms only. It holds no code, kernel weights, constants, preset data, parameter names or asset names from the products, and no default values beyond rough counts needed to judge cost. Where a size helps, the number comes from the public manual already cited in research 12.
- **Licence.**
  - The full Fab licence was not read, so porting or translating their code is not cleared.
  - Two parts carry a Creative Commons Attribution-ShareAlike 4.0 header: LIVE-1's separable pressure function, and LIVE-2's smoke ray-march modules. Adapting that code would bring share-alike duties, which is one more reason never to port it.
  - Our designs come from published work and from our own measurements. For the cheap pressure step that work is the Poisson filter papers listed under "Public sources".
  - Our ray-marched gas card (technical spec §7) was planned in research 12 and interview 22, before these files were read.

## 1. Overall shape of LIVE-2

- One GPU particle system holds several 2D grids and runs one compute stage per job in a fixed order:
  1. a warm start from cached textures;
  2. moving the input points into grid space;
  3. two passes that cull and list the input points;
  4. obstacles from mesh distance fields;
  5. a height field from the landscape or from a virtual texture;
  6. velocity from spline curves;
  7. painting the inputs;
  8. the solver (composite, advection, divergence, pressure);
  9. exports to render targets.
- Grids run at different resolutions. The painted input grid and the obstacle and height grid are integer fractions of the solver grid, and so is the pressure grid. The public manual advises lowering these fractions on weaker cards (research 12).
- Readers never touch the grids. They get three exported textures: velocity and density, pressure and divergence, and the painted input with the ground height in its spare channel.

## 2. The solver step

| Stage | What it does |
|---|---|
| Composite | Starts from the field the last advection wrote, read at an offset when the window moved. Subtracts the gradient of the pressure kept from the previous step. Adds every force: painted velocity, a scrolling input velocity texture, a constant drift, an optional counter-flow from the window's own motion, noise and the ground slope. Applies obstacle masks, fades density and updates a wetness memory |
| Advection | Traces each cell back along its velocity by one step scaled by cell size, samples the composite field once (bilinear) and multiplies it by a fade just below one. Velocity and density move together in one three-channel grid. Edges either clamp or wrap |
| Divergence | Central differences of the advected velocity, plus an outward-push term where inputs deposit density, so a moving source shoves fluid aside. Scaled, clamped to a small range and stored beside the pressure carried over from the previous step |
| Pressure | No iterative Poisson solve. A separable wide blur (between 5 and 15 taps, chosen by a width setting) runs over the pressure-and-divergence pair, one axis per pass. After the second axis, pressure becomes "blurred pressure minus blurred divergence". The pair is then multiplied by a leak just below one, by an optional edge mask and by two user feedback factors. A cheaper mode runs one axis per step and alternates |

**What that amounts to.**
- Pressure is a leaky running sum over steps of smoothed divergence. A wide bell-shaped kernel roughly matches how a Poisson solve spreads a point source, so each step moves pressure toward the right answer, and the result carries into the next step.
- The projection lags one step, because the composite subtracts the gradient of the previous step's pressure.
- Incompressibility is approximate and settles over several steps.
- **Cost is not settled.** The pressure stage repeats a number of times set at run time, and that count was not recovered. LIVE-1's matching solver usually runs one blur pair. So the cost per step is 1 to N blur pairs, with N unknown for LIVE-2. Each pass reads many taps, so a pass costs more than one relaxation sweep.

**Other details.**
- **Obstacles are masks, not walls.** Mesh distance fields, a height threshold on the landscape, spline crossings, a user texture and the window's edge each give a 0..1 factor. Velocity and density are multiplied by the smallest one, with a floor that can weaken collision. Fluid is damped inside an obstacle instead of being stopped at its face. A blur-based pressure step cannot respect walls anyway: the blur reaches across them.
- **Forces are weighted by density.** The force sum is scaled by local density, so forces move fluid that is there and hardly stir empty cells.
- **Painted velocity wins locally.** Where an input is strong, its velocity replaces the other forces instead of adding to them.
- **Ground slope pushes fluid downhill.** The slope of the height field is added to velocity, and fluid is pushed off crests found by a separate ridge detector.
- **Wetness memory.** A separate channel fades slowly each step and gains the current density, so a trail stays after the fluid has passed. It is exported for materials.
- **Velocity clamp** per component, after everything else.

## 3. Inputs

- **Input points are capsules.** Every source (another particle system, a shared data channel, physics bodies) gives a current position, a previous position, a velocity and a radius. Each cell measures its distance to the segment from previous to current, so fast sources leave unbroken strokes.
- **Gathered, not scattered.** One pass culls points outside the window and compacts them into a list. A second pass gives each cell its own short list by scanning the whole compacted list, so its cost is cells times points. Painting then gathers per cell from that short list, so no atomics are needed.
- **Brush shape.** A bell-shaped falloff of distance, hardened by a smoothstep, modulated by noise. The density laid down grows faster than linearly with the source's speed. A radial push away from the stroke grows with a vertical plunge, so a body dropping into the fluid makes a splash ring.
- **Persistence.** The painted grid is blended over its previous content (read at the window offset), so strokes fade at a set rate instead of vanishing.
- **Mesh obstacles** come from the engine's global distance field: depth inside the mesh (zero outside), a thin rim band near the surface, the mesh's own velocity, and an outward push from the surface normal. Fracture debris adds a simpler version onto the same grid.
- **Terrain.**
  - A height field from the landscape or a virtual texture, with an optional sea level below which everything is a flat basin.
  - A slope vector for downhill flow, and a coastline wave term.
  - A thickness accumulator: fluid deposited over time raises the surface, and a smoothing pass fills gaps, so fluid piles up and spreads.
- **Splines** add velocity along the curve and carve or raise the height field within a width.
- **Warm start.** All grids can start from three cached textures stored in 8 bits, with signed values mapped into the 0..1 range.

## 4. The moving window

- The sim window's centre is kept in double precision. Input points are moved into window space every frame, so nothing stored per point needs shifting.
- Stored grids follow the window by reading the previous step at an offset. The compute stages show no snapping to whole cells. The script that moves the window was not read, so we cannot say whether it snaps. If it does not, reading at sub-cell offsets every step blurs the stored fields as the window moves.
- An optional counter-flow, proportional to the window's motion, makes fluid trail behind a moving source.
- A camera-facing mode turns the whole window into a slab that faces the view. Input points are projected onto it, with their depth in front of or behind the slab as a third coordinate.

## 5. Outputs

- **Particles read the field at their own position.** Readers do one or two bilinear samples per frame. They never gather from neighbours or write back into the grid. The fluid is only a force provider.
- **Floating objects** are visual only:
  - **Push.** The sampled flow becomes an acceleration, with a drag that ignores mass. Each object gets its own random drag, so the group spreads out naturally.
  - **Height.** Height is set directly from local pressure: scaled, clamped and added to a base height. There is no vertical inertia and no buoyancy force.
  - **Frame-rate bug.** One variant adds the flow to velocity without scaling by the time step, so its speed changes with frame rate.
- **Splashes** spawn without looking at the field, then the field decides which survive:
  - **Push.** Each particle is pushed by the sampled flow. Its upward push grows with flow speed and turns downward in slow water.
  - **Survival.** Particles slower than a threshold die, so splashes appear only where the flow is fast.
  - **Surface rules.** Spray dies when it falls below a water plane, and bubbles die when they rise above it. These two mirror-image rules need no collision.
- **Edges and constant cost.**
  - Particles near the window's edge die by chance in a soft band, so nothing pops.
  - Large fixed systems pre-spawn a grid of particles with looping lifetimes. That keeps cost constant and avoids spawn hitches.
- **Dust and snow from the ground** are particle layers thrown up where the flow is fast. The ground mesh is not deformed.
- **Smoke volume:**
  - Density is pushed out into a thin slab over a plane or a height field and ray-marched with a fixed step count, per-pixel jitter and early exit.
  - Detail is a tiling 3D noise moved by the flow with the two-phase flow-map method.
  - Lit variants march a short fixed number of shadow steps toward one light.
  - These modules carry the share-alike header (see "Sources and method").

## 6. LIVE-1

- The solver is a chain of material passes drawn into render targets that feed back into each other: painting, composite and gradient, advection, divergence and pressure. Velocity and density share one target; pressure and divergence share another.
- **Two pressure solvers can be chosen.**
  - An iterative relaxation that costs one target write per iteration, with a modest default count.
  - The separable wide-kernel blur that LIVE-2 also uses. It runs two passes, one per axis, warm-started from the last frame, usually once.
- The author describes the blur as cheaper in target writes but sensitive to strong divergence. It uses two kernel sets: a bell curve for the carried pressure, and a sharper, fitted one for the raw divergence. This is the function that carries the share-alike header.
- Precision can be chosen per buffer (8 to 32 bits). Pressure can run at half resolution, with a documented warning that it glitches at high sim speed.
- **Distance-based level of detail** first lowers the pressure iteration count, then the update rate.
- **Particle capture.** Particles stamp discs into a small grid, which is copied to a texture. Velocity is in two colour channels, depth is in alpha, and weight fades across a band around the sim plane.

## 7. VFX Tools (offline bakes)

- **Solver and bake.** The offline solver is a textbook stable-fluids chain built from material passes. Bakes run while the editor plays, so they follow render frames.
- **Two textures per effect.** One holds density and one holds velocity, each packed as tiles in an atlas. Recording every second to fifth sim step is advised. Sparser recording looks like stop motion. Velocity can be masked by density before it is saved, so blending is not spoiled near a strong source.
- **Loops.** The tail of the recording is crossfaded into its head. The sim itself is not periodic. One-shot effects are recorded by pausing the sim at the end of a cycle.
- **Playback has three modes:** no blending, a crossfade of two frames, and a blend in which both frames are pushed along the baked velocity. A separate flow player does the classic two-phase flow map.
- **Lighting** is never baked as normals:
  - normals and roughness are rebuilt from density at run time;
  - a "shaded" variant fakes one light in the sim;
  - parallax materials march toward the light through density treated as a height field;
  - volume materials stack the tiles as slices.
- **Determinism.** The author says plainly that the sims are not deterministic: you record several takes and keep the best.

## 8. Determinism and faults

- **Not reproducible by design.** Time-varying random jitter is used in sampling the slope and the thickness accumulator, alongside noise and variable update rates. That is fine for looks, and it is why none of it can feed gameplay. Our rule stands: the field is cosmetic and "the same in kind" (AQ-06, FQ-05).
- **Small faults seen:**
  - A helper meant to wrap at the edges discards its wrapped coordinates.
  - The blur loop reads one tap past its kernel width.
  - The virtual-texture height path uses a fixed up normal, so its coastline wave term does nothing.
  - Two height paths read the previous density from different grids.
  - Obstacle and height reads in early stages are one step late and not shifted with the window.
  - Constants are not scaled to world size, so behaviour changes with scale.
- None of these matter for their look. We note them so nobody copies the assumptions.

## 9. What this means for our plan

**Keep (confirmed or bettered by the study).**

| # | Our choice | What the study shows |
|---|---|---|
| K1 | Inputs gathered per cell from line segments (TQI-009, AQI-007) | They also gather per cell from capsules. Their per-cell lists are built by scanning every point, which costs cells times points. Our binning pass above 64 segments scales better |
| K2 | Window moves in whole cells, with an integer copy and no resampling (spec §5.5) | Their compute stages read at sub-cell offsets. We keep ours, which adds no blur |
| K3 | 32-bit pressure, half floats for looks (spec §5.3) | Their warm-start caches are 8-bit and their exports are clamped. This doesn't matter for them, but we restore from snapshots and rebuild on a seek |
| K4 | Wetness memory (AQI-021, WT-063) | The same idea: a slowly fading channel that gains density. Cheap, and exported for materials |
| K5 | Flow detail mapping in the reader include (WT-037) | Their smoke and flipbooks move fine noise with the field in the same way |
| K6 | Camera-facing gas card, ray-marched, with self-shadow from one light (spec §7) | They draw smoke much the same way. Our design predates the study (research 12, interview 22) and is not taken from their share-alike modules |
| K7 | Loop bakes of density and velocity with velocity-warped playback (WT-040, WT-068, TQI-021) | Their bakes use the same two textures, but close loops with a crossfade only. Our recipe (periodic domain, one recorded period, closure along the flow) is stronger |
| K8 | Activation distance, pause when unseen, lower rate when far (AQI-004, AQI-005) | They have the same tools |
| K9 | Splashes seeded from events (WT-043) | Theirs spawn blind and survive by speed, which is wasteful and not the same in kind. We keep ours |
| K10 | Ripples as their own wave layer (spec §5.3) | They use pressure as surface height. A wave equation gives real rings and wakes |
| K11 | GPU floaters with buoyancy from water height (TQ-01, spec §5.10) | Theirs set height from pressure with no inertia. Ours behaves better at the same cost class |
| K12 | Flood patches as shallow water (spec §5.3) | Their thickness accumulator with gap filling is a cheaper fake of the same thing. We keep the real one |

**Change or add (decided in interview 23, revision R3).**

| # | Topic | Why it came up |
|---|---|---|
| C1 | Pressure method per tier | A warm-started, separable wide-filter step is a published technique (Poisson filters) and is what they ship. It may be far cheaper than 8 to 24 red-black sweeps on the Deck, but it leaks through walls and lags a step |
| C2 | Obstacles in the velocity layer | Our spec says only that obstacles "come from" the ground map. They use damping masks. Red-black relaxation can treat obstacle cells as true walls |
| C3 | Pressure at a lower resolution than velocity | They run pressure at a fraction of the solver grid, and the manual advises lower fractions on weak cards |
| C4 | Downhill flow from the ground slope in the window | Their slope term makes spilled fluid run downhill without a flood patch |
| C5 | A cheap floater mode | Height read straight from the field, with no vertical inertia, for the lowest tier |

**Small design notes (go into task notes, no decision needed).**
- Weight external forces by the local dye or foam density, so forces stir fluid that is there (WT-037).
- Spray particles die when they fall below the water plane, and bubbles when they rise above it (WT-043).
- Spray and floaters fade out by chance in a soft band at the window edge instead of popping (WT-043, floaters).
- Pre-spawned particle pools with looping lifetimes keep spray cost constant.
- Check the velocity-masked-by-density option in the loop baker (WT-040).

**Drop.** We don't take these:
- the thickness accumulator and gap filling (flood patches cover it);
- the brute-force point scan;
- random per-frame jitter;
- 8-bit warm-start caches;
- turning the whole window to face the camera (only gas containers turn, and only about the vertical axis, FQ-01);
- pressure as surface height.

## 10. What stayed unreadable

- How the material graphs and Blueprints are wired. Pass order and parameter flow were inferred from names and code shape.
- The run-time repeat count of LIVE-2's pressure stage, and whether its cheaper one-axis mode is on by default.
- The script that moves the window, so whether it snaps to whole cells.
- Spawn rates and counts of the output particle systems.
- What one channel of the exported velocity texture holds (the bubble systems use it as a mask).
- The pixel content and sizes of baked textures.

Reading these needs the Unreal editor. Which assets to open, and which can be opened on this Mac, is listed in the hand-over note to the parent session, not here, because it names their assets. None of these points blocks a decision: WT-031 measures our own pressure options and window behaviour.

## Public sources for the cheap pressure step

- A. H. Rabbani and S. Khiat, "Fast Eulerian Fluid Simulation In Games Using Poisson Filters", SCA 2020 showcase, [doi 10.2312/sca.20201221](https://diglib.eg.org:443/handle/10.2312/sca20201221). Separable filters, computed offline, that stand in for the pressure step of a grid fluid in games.
- A. H. Rabbani et al., "Compact Poisson Filters for Fast Fluid Simulation", SIGGRAPH 2022, [doi 10.1145/3528233.3530737](https://riouxld21.github.io/research/publication/2022-torch). Compact filters composed iteratively, with warm starts. Its code is published separately; we design from the paper, not the code.

# Research 10: Techniques, papers and shipped-game talks

Date: 2026-12-02. Scope: real-time water techniques, papers, conference talks and open implementations. Store products are covered in other research files.

How claims are marked:

- **(verified: link)** I fetched the page, paper or slides and read the passage.
- **(search summary: link)** I only saw a search engine's summary of that page. Treat as likely but unconfirmed.
- **(from memory)** Not checked in this session.
- **(estimate)** My own reasoning from the verified numbers.

## Summary

1. Shipped games almost never run a full fluid sim for gameplay. They layer cheap parts: analytic water for gameplay, baked flow for looks, a small local sim for interaction, and event-driven particles for splashes.
2. For a city, the height-field family covers most needs: a wave-equation ripple map for puddles and pools, and the virtual-pipes shallow-water model for water that floods over streets with a wet/dry front. A 512x512 shallow-water grid costs about 0.5 ms on a current console GPU.
3. Rain and wet streets are a shading problem, not a sim problem. The Lagarde series and the ATI ToyShop course give a complete, cheap recipe: wet level, two flood levels, a puddle mask, a shared ripple normal map and a rain occlusion depth map.
4. Particle liquids (PBF, MLS-MPM) now reach 100k particles on integrated GPUs in demos. Inside a game frame they fit only hero moments (burst hydrant close-up, blood in slow-mo). Baked vertex-animation textures are the safe alternative.
5. No GPU fluid sim is bit-exact across GPU vendors. All of it must stay cosmetic. Gameplay water must be analytic and stateless, evaluated on the CPU in the fixed tick, and must drive visuals through events. Nothing from 2024 to 2026 changes this.

## Technique matrix

| Technique | Good for | Bad at | GPU cost | Deterministic? | Fits an urban skate game? |
|---|---|---|---|---|---|
| 2D Eulerian grid (Stable Fluids) | Dye, blood clouds in water, smoke, steam, swirling surface flow | No height, no waves, no free surface | 128² to 512², 20 to 40 Jacobi passes; under 1 ms at 256² (estimate) | No. Cosmetic | Yes, as a dye/flow layer on water and for hydrant mist |
| Wave-equation ripple map | Puddle rings, pool ripples, wakes from wheels and limbs | No net flow, no flooding, all wavelengths at one speed | 2 to 4 passes on 256² to 512²; about 0.1 ms | No. Cosmetic | Yes. Core part |
| Shallow water, virtual pipes | Flooding over terrain, wet/dry fronts, gutters, hydrant runoff, dam-break | Splashes, overturning, steep slopes need clamping | 512² about 0.5 ms on PS5 | No on GPU. A tiny fixed-point CPU version could be | Yes, in small bounded patches |
| SWE plus particles (Chentanez and Müller) | Waterfalls, spray and foam added to a height field | More parts to tune; volume not conserved | 1 to 3 ms on 2010 hardware | No. Cosmetic | Yes, for the hydrant and fountain |
| Dispersion-corrected SWE, wavelets | Correct wakes on large water | Complex, research code, overkill for small water | 512² at about 100 fps on a laptop RTX 2080 | No | No. Too much for canals and pools |
| Wave particles, wave packets | Wakes and rings from objects, stateless tiled waves | No bulk flow | Low; hundreds to thousands of particles splatted | Stateless form is a pure function of time | Maybe, for canal wakes. The stateless idea is useful |
| Gerstner sums, FFT ocean | Open sea | Local interaction, small bodies | Low to medium | Gerstner needs sin/cos; not allowed in our sim layer | No, except a few Gerstner waves on the canal shader |
| Particle liquid (SPH, PBF, FLIP, MLS-MPM) | Jets, bursts, pouring, hero splashes | Thin films, large bodies, cost, surfacing | 20k to 300k particles; several ms with rendering | No | Only for hero moments on good GPUs |
| Screen-space fluid rendering | Turning particles into a liquid surface | Thin sheets, foam, temporal noise | Scales with pixels covered | n/a | Yes, with particle liquids |
| Flow maps, tiled directional flow | Rivers, gutters, canals, thin flow on walls | Not interactive unless re-rendered | Two extra texture reads | Yes, it is authored data | Yes. Core part |
| Baked sims (VAT, flipbooks) | Hero moments with full offline quality | Fixed shape, memory, no interaction | A vertex shader | Yes, it is playback | Yes, for the burst hydrant |
| Wet-surface shading and rain | Wet streets, puddles, drying | It is not a sim | About 0.2 to 2 ms in total on PS3-class hardware | The driving scalars are; the look is derived | Yes. Highest value per cost |
| Buoyancy by sample points | Floating boards and ragdolls | Not real fluid forces | CPU, microseconds | Yes if water is analytic | Yes, for canal and pool |

## 1. 2D grid Eulerian fluids

**What it is.** Stam's Stable Fluids solves incompressible flow on a fixed grid. It uses semi-Lagrangian advection (trace back along the velocity and sample) and implicit steps, so it is stable at any time step (search summary: [Stam 1999](https://pages.cs.wisc.edu/~chaol/data/cs777/stam-stable_fluids.pdf)).

**GPU form.** Harris's GPU Gems chapter is the standard recipe: advect, diffuse, add forces, project. State lives in textures with ping-pong render targets. Pressure is solved with Jacobi iterations. The chapter recommends 40 to 80 Jacobi passes for projection and warns against fewer than 20. Boundaries use a one-cell border: negated velocity for no-slip, copied pressure for Neumann. Vorticity confinement adds back the small swirls that the grid damps (verified: [GPU Gems ch. 38](https://developer.nvidia.com/gpugems/gpugems/part-vi-beyond-triangles/chapter-38-fast-fluid-dynamics-simulation-gpu)).

**Better advection.** Semi-Lagrangian advection smears detail. The MacCormack scheme does two semi-Lagrangian steps for higher accuracy. It is not unconditionally stable, so the result is clamped to the neighbouring values. Higher-order advection on a coarse grid can beat low-order advection on a finer grid (verified: [GPU Gems 3 ch. 30](https://developer.nvidia.com/gpugems/gpugems3/part-v-physics-simulation/chapter-30-real-time-simulation-and-rendering-3d-fluids)). BFECC is the related back-and-forth error correction scheme (from memory).

**Better pressure solve.** Jacobi is simple but converges slowly. Multigrid and conjugate gradient converge faster (verified: GPU Gems ch. 38). Smoke tolerates few iterations: a flame with 20 Jacobi passes looks close to one with 1,000. Liquids do not: too few passes let water sink through the floor (verified: GPU Gems 3 ch. 30). Ubisoft La Forge published "Poisson filters", a convolution-style one-shot solver aimed at game fluids (search summary: [SCA 2020](https://diglib.eg.org/items/b1d0a228-e5df-4297-b332-8c5c1e5ba24f/full), [docs](https://shahinrab.github.io/PoissonFilters_Doc/index.html)).

**What it cannot do.** It has no water height. It gives a velocity field and advected quantities (dye, foam, temperature). It is the FluidNinja core: a 2D velocity field on a render target that drives other things.

**Cost.** Roughly 30 to 50 full-screen passes on the grid per step. 256² is cheap everywhere. 512² with 40 Jacobi passes is still fine on a mid GPU (estimate).

**Determinism.** Cosmetic only. See section 9.

**Open code.** Matthias Müller's Ten Minute Physics tutorial 17 is an Eulerian fluid in 200 lines (verified: [Ten Minute Physics](https://matthias-research.github.io/pages/tenMinutePhysics/index.html)).

## 2. Height-field water

**Wave-equation ripples.** Store current and previous height per texel. Each step, pull each texel towards the mean of its neighbours, then damp. ATI's ToyShop demo did this in 2006: one 256x256 lattice for the whole scene, height in red and previous height in green, two feedback passes per frame with Euler integration, then a Sobel filter to get normals. Raindrops were drawn as points into a seeding texture. The authors note that drawing objects into the seeding texture gives wakes (verified: [Tatarchuk 2006](https://advances.realtimerendering.com/s2006/Chapter3-Artist-Directable_Real-Time_Rain_Rendering_in_City_Environments.pdf)). All waves travel at one speed, so wakes look wrong at large scale, and water never flows anywhere.

**Kass and Miller.** The 1990 paper that brought height fields to graphics. It linearises the shallow water equations into a wave equation whose speed depends on depth, and solves it implicitly with tridiagonal systems per row and column. Stable, linear cost. It cannot do breaking waves (search summary: [Kass and Miller 1990](https://history.siggraph.org/?p=122046)).

**Virtual pipes.** Each cell is a column of water. Columns exchange water with four neighbours through virtual pipes. The pipe flow is accelerated by the pressure difference between the columns (verified: [Št'ava et al. 2008](https://www.cs.purdue.edu/homes/bbenes/papers/Stava08SCA.pdf)). Mei et al. put this on the GPU as a multi-pass method (search summary: [Mei et al. 2007](https://core.ac.uk/download/52631892.pdf)). Št'ava et al. ran water plus erosion with four material layers at 2048x1024 at 20 fps on a GeForce 8800 GTX (verified: Št'ava). It handles arbitrary terrain and dry cells naturally, because outflow is scaled so a column never goes negative (from memory). It has no advection of momentum, so it does not form eddies. Sea of Thieves used a GPU surface sim based on Mei et al. for water sloshing on ship decks (verified: [Sea of Thieves talk](https://history.siggraph.org/wp-content/uploads/2022/09/2018-Talks-Ang_The-Technical-Art-of-Sea-of-Thieves.pdf)).

**Full shallow water with particles.** Chentanez and Müller's 2010 paper is the best single reference for game-style SWE. Verified details (verified: [paper](https://matthias-research.github.io/pages/publications/hfFluid.pdf)):

- Staggered grid, modified MacCormack advection, explicit integration.
- Stability tricks: clamp height to zero or more, clamp velocity to 0.5 cell per step, limit the depth used in the height update. The authors say this is not unconditionally stable.
- Wet/dry: water in a wet cell must rise above the terrain of the dry neighbour before it flows.
- Places a height field cannot represent become particles: breaking waves, waterfall faces and impacts of solids. Particles are simple non-interacting point masses in three kinds: spray, splash and foam. They exchange mass and momentum with the grid.
- Solids get buoyancy, drag and lift per triangle. The solid pushes water in the grid.
- Cost on a GTX 480: height field 0.75 to 2.2 ms for grids from 128x128 to 900x135; 2k to 250k particles; whole frame 4 to 18 ms.
- Limits: coupling and overshoot reduction lose volume.

**Recent dispersion work.** Plain SWE moves all wavelengths at the same speed, so it cannot make a correct boat wake. Jeschke and Wojtan 2023 split the flow into bulk flow (SWE) and surface waves (Airy theory), solve each, and recombine. On a laptop RTX 2080 at 512x512 with 1 m cells the sim runs at about 100 fps. The split step takes 87% of the time. It cannot do breaking waves, and full solid coupling is left to future work (verified: [Jeschke and Wojtan 2023](https://research-explorer.ista.ac.at/download/14240/14725/2023_ACMToG_Jeschke.pdf)). Water Surface Wavelets (2018) simulates wave amplitude over space, frequency and direction instead of height, which lifts the grid-resolution limit and handles moving obstacles in real time. A simplified CPU implementation is public but marked work in progress (verified: [project page](https://visualcomputing.ist.ac.at/publications/2018/WSW/)). Both target large water. Neither is needed for a canal or a pool.

**Shipped use in 2020s engines.** Lightspeed's Photon water system runs SWE on a 2D grid at runtime: 512x512 costs about 0.5 ms on PS5. A lighter "surface wave" mode that solves only the pressure part costs under 0.1 ms on PS5 and about 1 ms on a Snapdragon 865 phone. Lattice-Boltzmann was tried and kept offline only, because it needs too much memory (verified: [80.lv article](https://80.lv/articles/developing-a-next-gen-water-rendering-solution-for-games/)). Still Wakes the Deep built a 2D shallow-water sim for flooding rooms. Walls and floors were baked into a height map. Capsule "pumps" inject velocity, including pumps on the character's limbs. Gameplay reads flow and height back from the GPU (search summary: [Unreal spotlight](https://www.unrealengine.com/en-US/spotlights/making-waves-developing-realistic-water-mechanics-for-still-wakes-the-deep-in-ue5); the page returned 403 when fetched).

**Open code.** Ten Minute Physics tutorial 20 is a height-field water sim with two-way coupling to solid bodies (verified: Ten Minute Physics). Evan Wallace's WebGL Water is the classic open pool demo with a height field, caustics and a floating sphere (repository exists: [webgl-water](https://github.com/evanw/webgl-water); method details from memory).

## 3. Wave particles and wave packets

**Wave particles.** Yuksel's method moves particles on a 2D plane. Each carries a small bump. The sum of bumps is the surface. It is unconditionally stable. Floating objects create new particles and feel forces from the surface. It suits cases without large global flow. In 2007 a three-boat scene ran at 170 fps on a GeForce 7900 GTX (verified: [Yuksel wave particles](https://cemyuksel.com/research/waveparticles/)).

**Uncharted.** Uncharted 3 used wave particles for the open ocean, but without simulation. Particles get random positions and velocities in a wrapping domain. Their position is computed from start position, velocity and time. The slides state it is deterministic in time and no particles need to be moved. This made the ocean stateless, which the team needed for cutscenes and multiplayer. Several grids at different scales were layered over four Gerstner waves per vertex (verified: [GDC 2012 slides](https://www.slideshare.net/slideshow/water-technologyofunchartedgdc2012/12977478)). The SIGGRAPH 2012 abstract says none of the three Uncharted water systems used real-time physical simulation (verified: [SIGGRAPH 2012 entry](https://history.siggraph.org/?p=140173)). Uncharted 4 kept this approach and added rivers whose look and flow data came from offline fluid sims (verified: [Advances 2016](https://advances.realtimerendering.com/s2016/index.html)).

**God of War.** I could not verify that God of War uses wave particles. The only source found says its water waves and ripples are rendered with a technique like the studio's old snow system (verified: [80.lv interview](https://80.lv/articles/santa-monica-s-senior-programmer-on-how-god-of-war-ragnar-k-s-snow-system-was-made)). That points to a render-target interaction map, not to wave particles.

**Wave packets.** Jeschke and Wojtan's packets carry a group of wave trains instead of one crest. The method is unconditionally stable and runs in real time for moderate scenes (verified: [SIGGRAPH entry](https://history.siggraph.org/?p=102417)). One hobby developer tried packets, found them hard to make work, and went back to plain wave particles (verified: [80.lv river editor](https://80.lv/articles/river-editor-water-simulation-in-real-time/)).

**Fit.** The useful lesson for us is the stateless form. A function of position and time needs no stored state and replays exactly.

## 4. Spectral oceans (brief)

- **Gerstner sums.** A few sine waves that move vertices in circles. Cheap but lacks detail; a good result needs 20 or more (verified: Uncharted GDC 2012 slides). Hitman uses Gerstner waves for oceans and for boat buoyancy (verified: [Hitman VFX breakdown](https://80.lv/articles/hitman-vfx-breakdown/)).
- **Tessendorf FFT.** A statistical wave spectrum turned into a tiling displacement by an inverse FFT. Sea of Thieves uses it and builds a wave-peak mask from the choppiness offsets for foam and subsurface colour (verified: Sea of Thieves talk). Assassin's Creed III precomputed two sets of tiling FFT displacement textures and drove sea state with a 0 to 12 scale (verified: [fxguide on AC3](https://www.fxguide.com/?p=38193)).
- **Cascades.** Atlas (WaveWorks 2.0) split the spectrum into four bands by wavelength and recombined them in the shader (search summary: [Atlas GDC 2019 slides](https://gpuopen.com/gdc-presentations/2019/gdc-2019-agtd6-interactive-water-simulation-in-atlas.pdf); the PDF was too large to fetch).
- **Foam from the Jacobian.** Where the horizontal displacement folds the surface, the Jacobian drops below a threshold and foam is spawned (from memory).

Not needed here. A canal can use two to four Gerstner waves in the shader only.

## 5. Particle liquids

**SPH.** Each particle estimates density from neighbours and feels pressure forces. It needs a neighbour search and small time steps. In the open WebGPU demo, SPH reached only about 30k particles on integrated graphics, with neighbour search as the bottleneck (verified: [webgpu-ocean](https://github.com/matsuoka-601/webgpu-ocean)).

**PBF.** Macklin and Müller enforce constant density as a position constraint, so large time steps are stable. They fix the iteration count at 2 to 4 for predictable cost. 128k particles took 10 ms per frame on a GTX 680 with 2 substeps and 3 iterations. A PCISPH comparison needed 10 substeps where PBF needed one. Known issues: particle stacking at boundaries and slow convergence as particle count grows (verified: [PBF preprint](https://mmacklin.com/pbf_sig_preprint.pdf)). PBF is the base of NVIDIA Flex.

**FLIP and APIC.** Particles carry velocity. A grid does the pressure solve. Unreal's Niagara Fluids ships 2D gas, 3D gas, 2D FLIP for splashes, shallow water, and 3D FLIP for waves and rivers. Epic calls 3D FLIP computationally expensive and marks the whole system as beta (verified: [Unreal docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/fluid-simulation-in-unreal-engine---overview)).

**MPM, MLS-MPM, PB-MPM.** Particle-to-grid and grid-to-particle transfers replace the neighbour search. The WebGPU ocean demo runs MLS-MPM at about 100k particles on integrated graphics and about 300k on decent GPUs, at 2 sim steps per frame. Its particle-to-grid step uses `atomicAdd` on fixed-point integers. The author says the time step is large and the sim sometimes explodes. Foam and spray are not implemented (verified: webgpu-ocean). EA SEED's PB-MPM (SIGGRAPH 2024) reformulates MPM as compliant constraints and claims stability at any time step. EA published a WebGPU implementation (verified: [EA SEED](https://www.ea.com/seed/news/siggraph2024-pbmpm); code: [pbmpm](https://github.com/electronicarts/pbmpm), search summary, BSD 3-Clause).

**Screen-space fluid rendering.** Draw particles as spheres into a depth buffer, smooth the depth, rebuild normals, shade with a thickness buffer. The original is van der Laan, Green and Sainz at I3D 2009, using curvature flow (search summary: [paper](https://www.win.tue.nl/~wstahw/edu/2IV05/andrei/particle_rendering/provided/p91-van_der_laan.pdf)). Truong and Yuksel's narrow-range filter smooths only depths inside a narrow range and treats the rest separately, which keeps edges clean (verified at abstract level: [project page](https://ttnghia.github.io/posts/narrow-range-filter); the full PDF was too large to fetch). The WebGPU demo uses a bilateral filter and reports visible artefacts from it (verified: webgpu-ocean). PBF used ellipsoid splatting with anisotropic particles before filtering (verified: PBF preprint).

**Meshing.** Marching cubes over a density or SDF grid gives a real mesh that works with normal lighting and shadows. It costs a 3D grid and is heavier than screen space (from memory). Unreal's 3D FLIP splats particles into a grid and ray-marches the surface (verified: Unreal docs).

**Whitewater.** Ihmsen et al. add spray, foam and bubbles as a post-process. Each fluid particle gets a potential to mix with air; where it is high, diffuse particles are born and are classed by where they sit relative to the surface (search summary: [Ihmsen et al. 2012](https://cg.informatik.uni-freiburg.de/publications/2012_CGI_sprayFoamBubbles.pdf)).

**Shipped history.** NVIDIA's docs say Flex is not designed for gameplay-affecting physics: it has no trigger events, contact callbacks or ray casts (search summary: [Flex manual](https://docs.nvidia.com/gameworks/content/gameworkslibrary/physx/flex/manual.html)). Flex was later folded into PhysX 5 (search summary: [NVIDIA forum](https://forums.developer.nvidia.com/t/is-physx5-using-flex/195938)). Games with PhysX or Flex fluids (Borderlands 2, Alice: Madness Returns, Killing Floor 2 blood) used them as optional cosmetic extras on one GPU vendor (from memory; not verified here).

**Realistic particle counts at 60 fps.**

| Hardware | Whole-frame demo (verified sources above) | Inside a game frame with a 1 to 2 ms budget (estimate) |
|---|---|---|
| Mid desktop GPU | About 300k (MLS-MPM, WebGPU); 128k in 10 ms on a 2012 GTX 680 (PBF) | 30k to 80k including screen-space rendering |
| Integrated GPU | About 100k (MLS-MPM on an AMD laptop iGPU) | 10k to 25k, or switch the feature off |
| Apple GPU | No verified figure found | Assume the integrated tier for base M-series chips (estimate) |

The demo's SPH mode crashes on Mac (verified: webgpu-ocean). Test atomics and compute paths on Metal early.

## 6. Flow maps and baked simulations

**Flow maps.** A low-resolution texture stores a 2D flow vector per point. The shader offsets a tiling normal map along it. Because long distortion looks bad, two layers run half a phase apart and cross-fade. A noise texture offsets the phase per pixel to hide pulsing. Normal strength scales with flow speed. Valve authored the maps in Houdini by combing a vector field around level geometry, at about 4 texels per metre. Cost over two scrolling normal maps: 2 extra texture reads and 21 shader instructions. Playtests showed 17% fewer wrong turns when the water flowed along the correct path. Portal 2 flowed a colour map for debris with a distortion range centred on zero. Listed future work: render dynamic flow vectors per frame so moving objects change the flow, and use the same map to push physics objects (verified: [Vlachos 2010](https://www.advances.realtimerendering.com/s2010/Vlachos-Waterflow(SIGGRAPH%202010%20Advanced%20RealTime%20Rendering%20Course).pdf)).

**Uncharted flow.** Uncharted's flow shader also advects UVs with two fetches half a cycle apart. Artists drew flow with splines in Maya. Flow also drove vertex displacement and foam movement (verified: Uncharted GDC 2012 slides).

**Tiled directional flow.** Van Hoesel's method was built for a harbour visualisation where waves needed to differ in direction and size across the surface (verified: [SIGGRAPH 2011 entry](https://history.siggraph.org/?p=129661); the abstract gives no method details). The method splits the surface into tiles, rotates a directional wave texture per tile to match the flow, and blends neighbouring tiles. Waves keep their shape instead of stretching (from memory).

**Baking flow from a sim.** Uncharted 4 used offline fluid sims for the river surface and flow data (verified: Advances 2016). Photon water precomputes height and flow with an LBM shallow-water solver and stores them as tiled virtual textures. Runtime sim results are written into the same texture pool, and gameplay can query height and flow (verified: 80.lv Photon article). Unreal 5.6 added a Shallow Water River actor that runs a 2D Niagara sim along a river spline and can bake the result. It is experimental, and users report problems (search summary: [Epic forum tutorial](https://forums.unrealengine.com/t/tutorial-baked-river-simulations-overview-and-quick-start/2512102)). A hobby river editor ran LBM on the GPU at 512x1024 to make the flow field and noted it often settles to a steady state, which suits baking (verified: 80.lv river editor).

**Baked hero sims.** Houdini's Labs Vertex Animation Textures tool has a fluid mode for meshes whose topology changes every frame (search summary: [SideFX docs](https://www.sidefx.com/docs/houdini/nodes/out/labs--vertex_animation_textures-3.0.html)). JangaFX LiquiGen 1.0 (July 2025) is a near-real-time FLIP tool that exports Alembic, flipbooks and VAT (search summary: [CG Channel](https://www.cgchannel.com/2025/07/jangafx-releases-liquigen-1-0/)). Horizon Forbidden West processed Houdini sims into local surface deformations and assembled them into breaking wavefronts (verified: [Advances 2022](https://advances.realtimerendering.com/s2022/index.html)). Unreal recommends baking 3D gas sims to flipbooks for runtime (verified: Unreal docs).

**Fit.** A burst hydrant is the textbook case for a baked sim: the shape is known, the moment is short, and the quality bar is high.

## 7. Wet surfaces and rain

**Lagarde's series** is the reference for a rainy city. It was written for an urban game.

- **Observation.** Water gathers first in holes and cracks. Wet surfaces get darker in diffuse and brighter in specular. Ripples show only where enough water stands. Drying is uneven, and puddles outlast everything else (verified: [Water drop 1](https://seblagarde.wordpress.com/2012/12/10/observe-rainy-world/)).
- **Rain streaks.** Four camera-centred half-cylinder layers scroll one pre-blurred drop texture at different speeds and scales. Cost is constant with rain strength: about 1.7 ms on PS3 (verified: [Water drop 2a](https://seblagarde.wordpress.com/2012/12/27/water-drop-2a-dynamic-rain-and-its-effects/)).
- **Rain occlusion.** Render a depth map from the rain direction, about 256x256, like a shadow map. Anything visible in it gets wet. About 0.3 ms on PS3. Dynamic objects keep their own wet level, tested on the CPU against the map (verified: [Water drop 2b](https://seblagarde.wordpress.com/2013/01/03/water-drop-2b-dynamic-rain-and-its-effects/)).
- **Splashes.** Splash particles are placed by sampling the same depth map around the camera. Counts are 20, 40 or 60 by rain strength. A footstep in water triggers a splash when the flood level is high enough (verified: Water drop 2a and 2b).
- **Ripple normals.** One tiling texture holds non-overlapping circles: distance from centre, direction, and a per-circle time offset. A short shader animates rings from it. Four layers switch on with rain strength. One ripple map is made per frame and sampled by world position everywhere. About 0.15 ms (verified: Water drop 2b).
- **Puddles.** Four states: dry, wet, drenched, puddle. A height map marks holes. Vertex colour marks puddles. Two CPU-driven flood levels fill holes and puddles at different rates. As water accumulates, gloss goes to 1, specular to 0.02 and the normal to flat (verified: Water drop 2b).
- **Wet shading.** Darken diffuse by a factor that depends on porosity, down to 20% for very porous surfaces. Raise gloss towards water gloss. Skip darkening on metals. Drying follows a sigmoid; a lerp over about a minute is enough, with puddles slower (verified: [Water drop 3b](https://seblagarde.wordpress.com/2013/04/14/water-drop-3b-physically-based-wet-surfaces/)).
- **Walls.** Lagarde keeps vertical surfaces dry and adds only authored glide textures: one channel for the water path, one for the crack shape (verified: Water drop 2a and 2b).

**ATI ToyShop** (Tatarchuk, 2006) covers the same city-in-rain problem with more simulation: the 256x256 ripple sim from section 2, a puddle depth mask per object, swirling drain puddles from authored wake normal maps, view-dependent streaky reflections, splash sprites driven by one filmed milk-drop sequence, and a GPU droplet sim for water trickling down glass (verified: Tatarchuk 2006).

**Interactive puddles in shipped games.**

- Hitman: puddles are decals baked from a sculpted ground pit, with per-instance sliders for fill level and muddiness. Ripples come from a render target captured in world space around the camera, into which sprites with vector data are drawn. Foliage uses the same target. Small water bodies have no simulation other than these ripples (verified: Hitman VFX breakdown).
- Assetto Corsa's community RainFX tags materials as puddle, soaking, smooth or rough, uses the track height map so low areas collect more puddles, and darkens wet surfaces by 35% (verified: [RainFX docs](https://cup.acstuff.club/docs/csp/tracks/rainfx)).
- Forza Motorsport 6 marketed "physically based 3D puddles" placed where water collects on the real tracks, with hydroplaning (search summary: [Xbox Wire](https://news.xbox.com/en-us/?p=10141)). No technical talk found.
- Gran Turismo 7: puddles form in fixed prone areas, and a dry line forms after rain while puddle areas stay wet longer (search summary: [GTPlanet thread](https://www.gtplanet.net/forum/threads/gran-turismo-7-track-conditions.394429/)). No official technical source found.
- Driveclub: puddles grow and dry by terrain shape and temperature according to the studio (search summary: [PlayStation Blog](https://blog.playstation.com/?p=135255)). No technical talk found.
- Project CARS 2: shaded track sections take longer to form a dry line, and the racing line dries faster (search summary: [Xbox Wire](https://news.xbox.com/2017/09/22/project-cars-2-available-now-xbox-one/)).
- Marvel's Spider-Man: puddle size and placement were generated by the game; the E3 demo puddles were hand-made (search summary: [80.lv postmortem note](https://80.lv/articles/marvels-spider-man-a-technical-postmortem)). No puddle rendering detail found.

**Finding.** I found no GDC or SIGGRAPH talk dedicated to puddles that tyres or feet splash through. The pattern across the sources above is always the same: authored or height-derived puddle mask, scalar flood level, shared ripple map, event-driven splash particles.

## 8. Shipped-game water talks

| Game | What it did | Source |
|---|---|---|
| Uncharted 1 to 3 | Three procedural systems, none simulated. Flow shader, stateless wave particles plus Gerstner for the ocean, clipmap mesh | verified: GDC 2012 slides, SIGGRAPH 2012 entry |
| Uncharted 4 | Rivers from offline fluid sims; geometry built from cheap procedural parts | verified: Advances 2016 |
| The Last of Us | Blood and water as shaded particles with surface tension, reflection and refraction in the particle shader | verified: [GDC 2014](https://gdcvault.com/play/1020145/Surface-Tension-Liquid-Effects-in) |
| The Last of Us Part II | GPU particles that simulate on static and moving surfaces using screen-space data; world-to-UV mapping to write blood, drips and snow into character render targets | verified: [GDC 2021](https://gdcvault.com/play/1027356/Enhancement-of-Particle-Simulation-Using), [SIGGRAPH 2020](https://history.siggraph.org/?p=76957) |
| Sea of Thieves | FFT ocean; foam from peaks and depth-buffer intersection, blurred with feedback; Mei-style GPU shallow water on decks; depth projected into sim space so characters block waterfalls | verified: Sea of Thieves talk |
| Assassin's Creed III and IV | Precomputed FFT tiles; "buoyancy spheres" along each side of the hull; drag from hull sample points; particle wakes | verified: fxguide on AC3 |
| Assassin's Creed Origins rivers | No source found | unverified |
| Horizon Forbidden West | Breaking waves from processed Houdini sims assembled into wavefronts | verified: Advances 2022 |
| God of War 2018 and Ragnarök | Water waves and ripples use a technique like the old snow system | verified: 80.lv interview |
| Half-Life: Alyx | Bottle liquid is a pixel shader on the bottle surface, not a simulation | search summary: [UploadVR](https://uploadvr.com/alyx-liquid-shaders/) |
| Hitman 2 and 3 | Decal puddles, world-space ripple render target, Gerstner ocean | verified: Hitman VFX breakdown |
| Hydrophobia | "HydroEngine": marketed as flowing, physically based water. No algorithm published | search summary: [Game Developer](https://www.gamedeveloper.com/game-platforms/product-blade-announces-next-gen-fluid-dynamics-hydroengine) |
| From Dust | A layered real-time sim of water, lava, erosion and sediment as the core gameplay | search summary: [GDC Vault](https://gdcvault.com/play/1013667/Creating-a-High-Performance-Simulation) |
| Far Cry 5 | New water system for rivers, lakes and waterfalls; half-precision maths | verified but thin: [80.lv recap](https://80.lv/articles/the-gdc-talk-water-rendering-in-far-cry-5) |
| Just Cause 3 | Boat model on hull triangles: buoyancy, viscous resistance, pressure drag, slamming; under 1 ms per boat | search summary: [Kerner](https://www.gamedeveloper.com/programming/water-interaction-model-for-boats-in-video-games) |
| Rage 2 | No source found | unverified |
| Atlas | WaveWorks 2.0: four-band FFT, interactive wakes and explosions, server and client sync | search summary: [GDC Vault](https://gdcvault.com/play/1025819/Advanced-Graphics-Techniques-Tutorial-Wakes) |
| Witcher 4 Unreal demo | Coverage of the demo names animation, foliage and crowds, not water. The Unreal 5.6 baked shallow-water river tool shipped with the same engine version | search summary: [Epic forum](https://forums.unrealengine.com/t/tutorial-baked-river-simulations-overview-and-quick-start/2512102). The link between the demo and the river sim is unverified |
| Still Wakes the Deep | 2D shallow water in Niagara for flooding rooms, with GPU readback | search summary: Unreal spotlight |
| Photon water (Lightspeed) | Baked LBM flow, runtime SWE, surface-wave mode, quadtree mesh | verified: 80.lv Photon article |
| Portal 2 gels | A blob particle renderer ("Blobulator") | search summary: [Valve wiki](https://developer.valvesoftware.com/wiki/Gel_(Portal_2)) |

**Advances in Real-Time Rendering, 2024 and 2025.** I read both course pages. Neither has a water, rain or fluid talk (verified: [2024](https://advances.realtimerendering.com/s2024/index.html), [2025](https://advances.realtimerendering.com/s2025/index.html)). The last water talk in the course is Horizon Forbidden West in 2022. I did not check the 2026 course page.

## 9. Coupling with rigid bodies and ragdolls

**Buoyancy.**

- Sample spheres: Assassin's Creed III placed groups of spheres along each side of the hull. Each sphere reads the water height. Separate sides give roll (verified: fxguide on AC3).
- Hull triangles: Just Cause 3 cut the hull at the waterline and summed pressure forces over submerged triangles, plus drag and slamming terms (search summary: Kerner).
- Per-triangle against a height field: Chentanez and Müller compute buoyancy, drag and lift per triangle and push the displaced water back into the grid (verified: Chentanez and Müller).
- For a ragdoll, a few sample points per bone capsule are enough (estimate).

**Two-way coupling with a height field.** The solid lowers the water column under it and the removed water is added around it, which creates the wake. Ten Minute Physics tutorial 20 shows this in a small open example (verified: Ten Minute Physics). Still Wakes the Deep used capsule pumps on limbs to inject velocity instead (search summary: Unreal spotlight).

**Splash events.** Chentanez and Müller spawn splash particles when a solid hits the surface, and note the missing secondary jet when a dense object submerges fully (verified). Lagarde triggers a footstep splash from a flood-level test (verified: Water drop 2b). Assassin's Creed III used depth probes along the hull to trigger bow spray (verified: fxguide).

**GPU readback is a trap for gameplay.** Still Wakes the Deep read sim data back for gameplay and then removed the reaction of physics objects to the surface (search summary: Unreal spotlight). Readback is late by at least a frame and differs across machines.

**How deterministic games keep water cosmetic.**

- Lockstep and replay systems need every machine to compute identical results. The standard advice is that floating-point physics may run for looks as long as it never feeds the simulation (search summary: [Gaffer on Games](https://gafferongames.com/post/deterministic_lockstep/)).
- GPU results are not bit-exact across vendors and drivers. Basic IEEE operations are specified, but transcendental functions differ, compilers decide where to fuse multiply-add, and the order of parallel sums changes results (search summary: [NVIDIA floating-point notes](https://docs.nvidia.com/cuda/archive/12.9.2/floating-point/index.html)). Atomic adds in particle-to-grid steps are an unordered sum by design.
- Uncharted's answer for multiplayer and cutscenes was a stateless ocean: a pure function of position and time (verified: Uncharted GDC 2012 slides).

**Consequence for us (estimate, from our own rules).**

- Gameplay water is a set of analytic volumes in the fixed-tick sim: a plane or box, a depth, a flow vector, a drag value. No waves. Our sim layer forbids `sin` and `cos`, so even Gerstner height is out.
- The sim emits events: entered water, left water, impact speed, submerged fraction, wheel in puddle.
- The plugin listens and draws. It never writes back.
- If water level must ever matter to score, use a tiny CPU pipe-model grid in the tick. The pipe model needs only add, multiply, min and max, so it can run in fixed point.

## 10. Rendering small water

- **Refraction and absorption.** Offset the screen-colour lookup by the bumped normal, scaled by depth. Tint by the distance between the surface and the background. Blend with reflection by Fresnel (verified: Uncharted GDC 2012 slides). Hitman corrects depth reads for refraction and recently added rough refraction (verified: Hitman VFX breakdown).
- **Reflections.** Puddles are flat, so they suit planar reflections or screen-space reflections. Fresnel for water is about 2% head-on and strong at grazing angles (verified: Water drop 1). ToyShop stretched its reflection buffer vertically to fake the streaks of wet asphalt (verified: Tatarchuk 2006). Photon water spends about half of its 2 ms render cost on reflections (verified: 80.lv Photon article). Spider-Man: Miles Morales moved puddles to ray-traced reflections (search summary: [TheSixthAxis](https://www.thesixthaxis.com/2020/06/14/spider-man-miles-morales-will-have-ray-traced-puddles/)).
- **Caustics.** The cheap classic is a scrolling caustic texture projected on the floor. GPU Gems chapter 2 derives the caustic from the wave normal above each floor point with Snell's law, which is the "caustics from the normal map" trick (search summary: [GPU Gems ch. 2](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-2-rendering-water-caustics)). Ray-traced caustic maps cost 0.5 to 2 ms on RTX GPUs (search summary: [NVIDIA blog](https://developer.nvidia.com/blog/generating-ray-traced-caustic-effects-in-unreal-engine-4-part-1/)).
- **Foam.** Sea of Thieves writes foam where objects cut the surface, found by depth comparison, then blurs the buffer with feedback each frame so it spreads and fades (verified: Sea of Thieves talk). Uncharted moves foam with the flow and uses one channel to blend depth colour with churn colour (verified: Uncharted GDC 2012 slides).
- **Depth-based edge blending.** Fade water alpha and add foam where water depth nears zero (from memory; standard).
- **Waterline and underwater.** Sea of Thieves applies a Snell's window when seen from below (verified: Sea of Thieves talk). Still Wakes the Deep used post-processing, fog volumes and particles underwater (search summary: Unreal spotlight). A meniscus line at the camera waterline is a screen-space strip where the near plane crosses the surface (from memory).
- **Decals for splashes, footprints and wheel tracks.** I found no talk on wet footprints or wheel tracks. The fitting pattern is the Hitman one: draw sprites into a world-space render target around the camera and let ground shaders read it as extra wetness (verified pattern: Hitman VFX breakdown; application to wet tracks is an estimate).
- **Thin film on walls.** Lagarde: authored glide textures only. ToyShop: a GPU droplet sim on glass with trails that wet the surface (verified: Water drop 2a, Tatarchuk 2006). A flow map with a fixed downward vector covers the rest (estimate).
- **Blood and viscous liquid.**
  - The Last of Us shaded blood as particles with surface tension, reflection and refraction (verified: GDC 2014).
  - Part II let blood and drips simulate on surfaces and write into character render targets (verified: GDC 2021).
  - A UE5 game fills a render target with distances to each blood pool, merges them into one mask, and blends material attributes by it (search summary: [Unreal tech blog](https://www.unrealengine.com/en-US/tech-blog/optimizing-blood-and-vfx-systems-in-ue5-for-let-them-come-onslaught); the page returned 403 when fetched).
  - A public Godot shader grows pools from zero scale, shapes them with a height map, and merges drops with a blend factor (search summary: [godotshaders](https://godotshaders.com/shader/bloody-pool-smooth-blood-trail/)).
  - One shared texture is better than many decals: it avoids z-fighting and lets the shader treat all blood as one surface (search summary: [Godot forum](https://forum.godotengine.org/t/solutions-for-projecting-a-blood-texture-on-many-surfaces/84882)).
  - No source found describes a true viscous sim for pooling in a shipped game. A height-field sim with strong friction is the natural candidate (estimate).

## 11. What 2024 to 2026 changes

- **Unconditionally stable MPM for games.** PB-MPM (EA SEED, 2024) removes the main reason MPM was unsafe in games, and its code is open (verified: EA SEED). This makes a particle liquid a realistic option for short hero moments.
- **WebGPU demos.** MLS-MPM at 100k particles on integrated graphics shows that compute shaders alone are enough; no vendor library is needed (verified: webgpu-ocean). The same approach ports to a compute pipeline in any engine.
- **Engine-level shallow water.** Unreal ships shallow water and FLIP in Niagara and added baked shallow-water rivers in 5.6, still experimental (verified: Unreal docs; search summary: Epic forum). Lightspeed shipped runtime SWE down to phones (verified: 80.lv Photon article). Height-field water is now mainstream engine technology.
- **Near-real-time authoring tools.** LiquiGen 1.0 (2025) makes baked liquid VAT and flipbooks cheap to produce without Houdini (search summary: CG Channel).
- **Lattice-Boltzmann.** Used offline for flow baking (verified: 80.lv Photon and river editor articles). A February 2026 preprint shows a faster moment-encoded GPU LBM with real-time demos (search summary: [arXiv 2602.05295](https://arxiv.org/abs/2602.05295)). I found no shipped game running LBM at runtime.
- **Sparse grids.** NVIDIA published dynamic GPU sparse grids in NanoVDB in 2026, rebuilding grids of hundreds of millions of voxels in a few milliseconds (search summary: [NVIDIA research](https://research.nvidia.com/labs/prl/publication/sifakis2026dynamic/)). Sparse GPU FLIP dates from 2018 (search summary: [GVDB FLIP](https://people.csail.mit.edu/kuiwu/gvdb_sim.html)). Relevant for large 3D water, not for puddles.
- **Neural methods.** Research exists, for example a hybrid neural and MPM interactive simulator from 2025 (search summary: [arXiv 2505.18926](https://arxiv.org/abs/2505.18926)). I found no shipped game using learned fluid upscaling. Not ready.
- **Conference silence.** No water talk in Advances in Real-Time Rendering in 2024 or 2025 (verified). The field's attention is on lighting. The water recipe has been stable since about 2022.

Net effect: the picture does not change. Particle liquids became safer and cheaper for hero moments. Everything else is the same layered recipe.

## Which technique for which urban water feature

| Feature | Looks (cosmetic, GPU) | Gameplay (deterministic, CPU) |
|---|---|---|
| Puddle | Authored or height-derived puddle mask and depth; flood level scalar; flat normal and high gloss; shared camera-centred ripple map (wave equation) fed by wheels, feet, bodies and rain; screen-space or planar reflection | Puddle volume from the same authored mask, baked to a small lookup; wheel-in-puddle event; optional grip or drag change |
| Wet street | Wet-level shading (darken by porosity, raise gloss); rain occlusion depth map; rain ripple normal texture; stretched reflections; sigmoid drying | One wet-level scalar per zone, from the weather system |
| Gutter flow | Flow map on a thin strip mesh or decal; debris colour flow; foam at drains | None |
| Fountain | Basin: ripple map or small pipe-model grid with a flow map. Jets: ballistic GPU particles or a baked mesh sequence. Jets inject impulses where they land. Caustics from the basin normal map | Basin as an analytic volume; jet as a force volume if it should push things |
| Burst hydrant | Baked VAT or flipbook column for the hero shape; ballistic spray particles; optional PB-MPM or PBF particles with screen-space rendering in close-up; a bounded pipe-model patch that floods the street with a wet/dry front; wetness written into the world wetness map | Force volume with a fixed direction and strength; "hit by jet" event |
| Canal | Flow map plus two to four Gerstner waves in the shader; depth absorption; edge foam; local interaction map for wakes and rings; optional baked SWE flow around piers | Flat analytic plane, depth, flow vector; sample-point buoyancy and drag on board and ragdoll bones; enter, exit and impact events |
| Pool | Its own bounded height-field sim (wave equation, or pipe model if it can drain); walls reflect waves; caustics; refraction | Analytic box volume; sample-point buoyancy; an empty pool is just geometry |
| Splash | Triggered by sim events only: sprite or mesh crown, ballistic droplets, impulse into the ripple map, wet decal where drops land. Seeded from event id and tick | The event itself (impact speed, mass, submerged fraction) |
| Blood pool | Shared render target with a height-threshold growth mask; for hero slow-mo, a small viscous pipe-model sim seeded at the wound, frozen into a decal when it settles; smear by wheels and limbs writing into the same target; in water, dye in a 2D Eulerian layer | Bleed event with position and amount. Nothing else |
| Rain | Camera-centred streak layers; near-camera particles; splash sprites placed from the occlusion depth map; ripple normal texture; lens droplets | Rain intensity scalar from the weather system |

## Idea seeds

1. **One interaction map.** A world-space render target that follows the camera, as in Hitman and God of War. Channels: height, previous height, flow x and y, foam or wetness. Every water surface and wet material samples it. Wheels, feet and ragdoll bones draw into it.
2. **Three scalars drive the weather look.** Wet level, crack flood level and puddle flood level, as in Lagarde. They live in the deterministic sim. All wet shading derives from them.
3. **Analytic water volumes in the sim.** Plane or box, depth, flow vector, drag. No waves. They emit events. The plugin listens and never writes back.
4. **Flood patch node.** A bounded pipe-model grid placed by a designer. Terrain height comes from a top-down depth capture. It has emitters (hydrant, broken pipe) and drains (gutter grate). It shows a real wet/dry front on the street.
5. **Bake button.** Run the flood patch to a steady state in the editor and save flow map, height and foam. Runtime cost becomes a texture read. This is what Uncharted 4, Photon and Unreal 5.6 do for rivers.
6. **One depth capture, three uses.** A single top-down depth map gives rain occlusion, splash placement and flood-patch terrain.
7. **Spray from the grid.** Spawn ballistic spray where the height field is steep, falls off an edge or is hit by a body, as in Chentanez and Müller. Landing drops add wetness to the interaction map.
8. **Dye layer.** A small Stable Fluids grid on canals and pools that carries blood, oil and dirt. Velocity comes from the flow map plus impulses from bodies.
9. **Slow-mo blood pool.** At a bone-break event in X-ray slow-mo, seed a 128² viscous height-field sim on the ground. It spreads along the ground slope and around the body. When it stops moving, freeze it into the shared blood texture.
10. **Replay-stable visuals.** Seed every splash and spray burst from the sim event id and tick. Replays and clips then show the same splash shapes even though the GPU sim is not bit-exact.
11. **Wet trails.** A wheel or shoe that leaves a puddle carries a wetness charge that decays with distance. It writes fading wet lines into the interaction map. Skate lines through puddles become visible tracks.
12. **Dry lines.** Popular skate lines dry faster, as racing lines do in car games. Shade dries slower. Cosmetic only.
13. **Hydrant as a three-layer effect.** Baked column for the far view, ballistic particles for the mid view, a particle liquid with screen-space rendering only in close-up or slow-mo and only on capable GPUs.
14. **Time dilation contract.** All cosmetic sims step on scaled render time with a fixed internal step and a step cap. X-ray slow-mo must not make ripples explode or freeze.
15. **Quality tiers that degrade to authored data.** Lowest tier: flow maps, ripple flipbooks, baked sequences, no sims. Every water feature must look right at that tier.
16. **Pool caustics for free.** Project caustics from the pool's own ripple normal map with the GPU Gems chapter 2 method.
17. **Fixed-point micro-flood (only if needed).** If water depth must ever affect score, run a 32² integer pipe model inside the tick. Keep it separate from the cosmetic grid.

## Could not verify

- God of War using wave particles. The one source found points to a snow-style render-target technique.
- Any technical detail for Forza, Gran Turismo, Driveclub or Spider-Man puddles. Only press material exists in what I found.
- Assassin's Creed Origins rivers and Rage 2 water: no source found.
- The Witcher 4 demo using the Unreal 5.6 river sim: no coverage found that says so.
- Hydrophobia's algorithm: never published, as far as I could find.
- The Atlas GDC slides, the narrow-range filter paper and one Codrops article could not be fetched (file too large or HTTP 403). Claims from them rest on search summaries or abstracts.
- The Still Wakes the Deep and the UE5 blood articles returned HTTP 403. Claims rest on search summaries.
- Apple GPU particle counts: no measured figure found.
- PhysX and Flex fluid use in specific games: from memory only.
- Advances in Real-Time Rendering 2026: page not checked.

## Sources

Papers and book chapters:

- Harris, Fast Fluid Dynamics Simulation on the GPU, GPU Gems ch. 38: https://developer.nvidia.com/gpugems/gpugems/part-vi-beyond-triangles/chapter-38-fast-fluid-dynamics-simulation-gpu
- Crane, Llamas, Tariq, Real-Time Simulation and Rendering of 3D Fluids, GPU Gems 3 ch. 30: https://developer.nvidia.com/gpugems/gpugems3/part-v-physics-simulation/chapter-30-real-time-simulation-and-rendering-3d-fluids
- Stam, Stable Fluids, SIGGRAPH 1999: https://pages.cs.wisc.edu/~chaol/data/cs777/stam-stable_fluids.pdf
- Rabbani et al., Poisson filters: https://diglib.eg.org/items/b1d0a228-e5df-4297-b332-8c5c1e5ba24f/full and https://shahinrab.github.io/PoissonFilters_Doc/index.html
- Kass and Miller, Rapid, Stable Fluid Dynamics for Computer Graphics, SIGGRAPH 1990: https://history.siggraph.org/?p=122046
- Mei, Decaudin, Hu, Fast Hydraulic Erosion Simulation and Visualization on GPU, 2007: https://core.ac.uk/download/52631892.pdf
- Št'ava et al., Interactive Terrain Modeling Using Hydraulic Erosion, SCA 2008: https://www.cs.purdue.edu/homes/bbenes/papers/Stava08SCA.pdf
- Chentanez and Müller, Real-time Simulation of Large Bodies of Water with Small Scale Details, SCA 2010: https://matthias-research.github.io/pages/publications/hfFluid.pdf
- Jeschke and Wojtan, Generalizing Shallow Water Simulations with Dispersive Surface Waves, SIGGRAPH 2023: https://research-explorer.ista.ac.at/download/14240/14725/2023_ACMToG_Jeschke.pdf and https://research.nvidia.com/labs/prl/shallow-water-simulation
- Jeschke et al., Water Surface Wavelets, SIGGRAPH 2018: https://visualcomputing.ist.ac.at/publications/2018/WSW/
- Jeschke and Wojtan, Water Wave Packets, SIGGRAPH 2017: https://history.siggraph.org/?p=102417
- Yuksel, House, Keyser, Wave Particles, SIGGRAPH 2007: https://cemyuksel.com/research/waveparticles/
- Macklin and Müller, Position Based Fluids, SIGGRAPH 2013: https://mmacklin.com/pbf_sig_preprint.pdf
- Lewin, A Position Based Material Point Method, EA SEED 2024: https://www.ea.com/seed/news/siggraph2024-pbmpm and https://github.com/electronicarts/pbmpm
- van der Laan, Green, Sainz, Screen Space Fluid Rendering with Curvature Flow, I3D 2009: https://www.win.tue.nl/~wstahw/edu/2IV05/andrei/particle_rendering/provided/p91-van_der_laan.pdf
- Truong and Yuksel, A Narrow-Range Filter for Screen-Space Fluid Rendering, I3D 2018: https://ttnghia.github.io/posts/narrow-range-filter
- Ihmsen et al., Unified Spray, Foam and Air Bubbles for Particle-Based Fluids, 2012: https://cg.informatik.uni-freiburg.de/publications/2012_CGI_sprayFoamBubbles.pdf
- Guardado and Sánchez-Crespo, Rendering Water Caustics, GPU Gems ch. 2: https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-2-rendering-water-caustics
- Van Hoesel, Tiled Directional Flow, SIGGRAPH 2011: https://history.siggraph.org/?p=129661
- Moment-encoded LBM preprint, 2026: https://arxiv.org/abs/2602.05295
- Hybrid Neural-MPM preprint, 2025: https://arxiv.org/abs/2505.18926
- Dynamic GPU sparse grids in NanoVDB, 2026: https://research.nvidia.com/labs/prl/publication/sifakis2026dynamic/
- Wu et al., Fast Fluid Simulations with Sparse Volumes on the GPU, 2018: https://people.csail.mit.edu/kuiwu/gvdb_sim.html

Talks and courses:

- Vlachos, Water Flow in Portal 2, SIGGRAPH 2010: https://www.advances.realtimerendering.com/s2010/Vlachos-Waterflow(SIGGRAPH%202010%20Advanced%20RealTime%20Rendering%20Course).pdf
- Tatarchuk, Artist-Directable Real-Time Rain Rendering in City Environments, SIGGRAPH 2006: https://advances.realtimerendering.com/s2006/Chapter3-Artist-Directable_Real-Time_Rain_Rendering_in_City_Environments.pdf
- Gonzalez-Ochoa and Holder, Water Technology of Uncharted, GDC 2012: https://www.slideshare.net/slideshow/water-technologyofunchartedgdc2012/12977478
- Gonzalez-Ochoa, Holder, Cook, From a Calm Puddle to a Stormy Ocean, SIGGRAPH 2012: https://history.siggraph.org/?p=140173
- Gonzalez-Ochoa, Rendering Rapids in Uncharted 4, SIGGRAPH 2016: https://advances.realtimerendering.com/s2016/index.html
- Malan, Rendering Water in Horizon Forbidden West, SIGGRAPH 2022: https://advances.realtimerendering.com/s2022/index.html
- Advances in Real-Time Rendering 2024 and 2025: https://advances.realtimerendering.com/s2024/index.html and https://advances.realtimerendering.com/s2025/index.html
- Ang et al., The Technical Art of Sea of Thieves, SIGGRAPH 2018: https://history.siggraph.org/wp-content/uploads/2022/09/2018-Talks-Ang_The-Technical-Art-of-Sea-of-Thieves.pdf
- Cook, Surface Tension: Liquid Effects in The Last of Us, GDC 2014: https://gdcvault.com/play/1020145/Surface-Tension-Liquid-Effects-in
- Kovalovs, GPU Driven Effects of The Last of Us Part II, SIGGRAPH 2020: https://history.siggraph.org/?p=76957
- Kovalovs, Enhancement of Particle Simulation Using Screen Space Techniques, GDC 2021: https://gdcvault.com/play/1027356/Enhancement-of-Particle-Simulation-Using
- Mihelich and Tcheblokov, Interactive Water Simulation in Atlas, GDC 2019: https://gdcvault.com/play/1025819/Advanced-Graphics-Techniques-Tutorial-Wakes and https://gpuopen.com/gdc-presentations/2019/gdc-2019-agtd6-interactive-water-simulation-in-atlas.pdf
- Bel and Chahi, Creating a High-Performance Simulation (From Dust): https://gdcvault.com/play/1013667/Creating-a-High-Performance-Simulation

Articles, blogs and documentation:

- Lagarde, Water drop series: https://seblagarde.wordpress.com/2012/12/10/observe-rainy-world/ , https://seblagarde.wordpress.com/2012/12/27/water-drop-2a-dynamic-rain-and-its-effects/ , https://seblagarde.wordpress.com/2013/01/03/water-drop-2b-dynamic-rain-and-its-effects/ , https://seblagarde.wordpress.com/2013/04/14/water-drop-3b-physically-based-wet-surfaces/
- Hitman VFX breakdown: https://80.lv/articles/hitman-vfx-breakdown/
- God of War Ragnarök snow system interview: https://80.lv/articles/santa-monica-s-senior-programmer-on-how-god-of-war-ragnar-k-s-snow-system-was-made
- Photon water system (Lightspeed): https://80.lv/articles/developing-a-next-gen-water-rendering-solution-for-games/
- River editor with LBM and wave particles: https://80.lv/articles/river-editor-water-simulation-in-real-time/
- Far Cry 5 water talk recap: https://80.lv/articles/the-gdc-talk-water-rendering-in-far-cry-5
- Assassin's Creed III tech (fxguide): https://www.fxguide.com/?p=38193
- Still Wakes the Deep water mechanics: https://www.unrealengine.com/en-US/spotlights/making-waves-developing-realistic-water-mechanics-for-still-wakes-the-deep-in-ue5
- Unreal fluid simulation overview: https://dev.epicgames.com/documentation/en-us/unreal-engine/fluid-simulation-in-unreal-engine---overview
- Unreal baked river simulations tutorial: https://forums.unrealengine.com/t/tutorial-baked-river-simulations-overview-and-quick-start/2512102
- Kerner, Water interaction model for boats in video games: https://www.gamedeveloper.com/programming/water-interaction-model-for-boats-in-video-games
- Assetto Corsa RainFX docs: https://cup.acstuff.club/docs/csp/tracks/rainfx
- Forza Motorsport 6 rain (Xbox Wire): https://news.xbox.com/en-us/?p=10141
- Driveclub dynamic weather (PlayStation Blog): https://blog.playstation.com/?p=135255
- Project CARS 2 living tracks (Xbox Wire): https://news.xbox.com/2017/09/22/project-cars-2-available-now-xbox-one/
- Gran Turismo 7 track conditions thread: https://www.gtplanet.net/forum/threads/gran-turismo-7-track-conditions.394429/
- Half-Life: Alyx liquid shader: https://uploadvr.com/alyx-liquid-shaders/
- HydroEngine announcement: https://www.gamedeveloper.com/game-platforms/product-blade-announces-next-gen-fluid-dynamics-hydroengine
- Portal 2 gel (Valve wiki): https://developer.valvesoftware.com/wiki/Gel_(Portal_2)
- NVIDIA Flex manual: https://docs.nvidia.com/gameworks/content/gameworkslibrary/physx/flex/manual.html
- NVIDIA floating-point and IEEE 754 notes: https://docs.nvidia.com/cuda/archive/12.9.2/floating-point/index.html
- Gaffer on Games, Deterministic Lockstep: https://gafferongames.com/post/deterministic_lockstep/
- NVIDIA ray-traced caustics in UE4: https://developer.nvidia.com/blog/generating-ray-traced-caustic-effects-in-unreal-engine-4-part-1/
- SideFX Labs Vertex Animation Textures: https://www.sidefx.com/docs/houdini/nodes/out/labs--vertex_animation_textures-3.0.html
- JangaFX LiquiGen 1.0: https://www.cgchannel.com/2025/07/jangafx-releases-liquigen-1-0/
- Blood VFX in a UE5 game: https://www.unrealengine.com/en-US/tech-blog/optimizing-blood-and-vfx-systems-in-ue5-for-let-them-come-onslaught
- Godot blood pool shader: https://godotshaders.com/shader/bloody-pool-smooth-blood-trail/

Open implementations:

- Ten Minute Physics (Eulerian fluid, FLIP, height-field water with two-way coupling): https://matthias-research.github.io/pages/tenMinutePhysics/index.html
- WebGPU ocean (MLS-MPM and SPH, screen-space rendering): https://github.com/matsuoka-601/webgpu-ocean
- EA PB-MPM (WebGPU): https://github.com/electronicarts/pbmpm
- WebGL Water (height field, caustics): https://github.com/evanw/webgl-water
- Narrow-range filter reference code: https://github.com/ttnghia/RealTimeFluidRendering

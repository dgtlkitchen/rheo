# 23 · Overcast: the technical foundation

Decision log for the technical side of Overcast ([plans/weather](../plans/README.md)): architecture, GPU field, simulation code, budgets, tests and platforms. `TQ-xx` IDs refer to this log. Ideas are `TQI-nnn` and live in [plans/weather/ideas/15_technical_foundation.md](../plans/ideas/15_technical_foundation.md). The analysis behind the questions is the [technical spec](../plans/technical_spec.md).

- **Status:** agreed 2026-12-03 (TQ-01 to TQ-10); revisions R1 to R5 agreed the same day (TQ-11 to TQ-25). Plan files are written (see "Applied edits").
- **Builds on:** [interview 20](20_weather_system.md) (weather), [21](21_water_system.md) (water) and [22](22_fluid_field_gas.md) (gas and fire). Their decisions stand until a round here changes them.

**The user's brief (2026-12-03), verbatim, as passed on by the session that started this one:**

> "Okay, now we need to go much deeper into the technical tasks. The technical side of this is EXTREMELY MUCH more important compared to the visual side to get right from the start. Create a nested Opus high session that will analyse the technical side further and update and create tasks for intense technical implementation."

**Checked before the questions (2026-12-03),** in the running Godot 4.7.2 editor on an Apple M1 (Metal) and with throwaway runs in a scratch project. The details are in the technical spec §1.

- Compute on the native Metal driver works: a wave-equation kernel on `rgba16f` storage images ran and read back.
- Half and full float formats can be storage images and can be filtered. Only `R32_UINT` supports image atomics, so there are no float atomics.
- Headless Godot (`--headless`) has no rendering device. GPU checks need a run with a window on a machine with a GPU.
- GDScript integer division truncates toward zero, `%` keeps the sign of the dividend, and overflow wraps without an error.

## Correction before round 1

The user pointed out a mistake in research 06, with a screenshot from the video "FluidNinja LIVE 1.7, Caustics": "the water in FluidNinja LIVE has indeed full water physics." The screenshot shows floating balls and buoys drifting with the flow. Research 06 had said "no buoyancy" without qualification.

**Checked:** the LIVE-2 manual reportedly says stock v2.0 has no buoyancy. A third-party MIT plugin adds floating bodies through a GPU depth capture and the sim's velocity buffer, with a modified core. Research 06 now has a correction section. What it means for the plan was asked in 1.1.

## Round 1: floating things, the Deck budget, fire code, test machines

_Asked 2026-12-03 with the question tool._

**Facts used.** GPU floating-point results differ between graphics cards and frame rates, so nothing read back from the field can feed replays or scores (physics §6, AQ-06, FQ-05). The Deck's GPU frame is 14 ms (render §3), and no Overcast budget is agreed. GDScript gameplay has 2 ms per frame (physics §8). Physics §6.1 rule 1 puts simulation maths in native code; integer decisions may be GDScript.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 1.1 | How should Overcast's water move things? | GPU floaters; floaters plus readback bodies; deterministic CPU water; live field drives gameplay | GPU floaters | "GPU floaters (Recommended)" |
| 1.2 | How much of the Deck's 14 ms GPU frame may Overcast take in the worst agreed scene? | 5 ms split per module; 4 ms; 6 ms; no target yet | 5 ms, split per module | "6 ms, split per module" |
| 1.3 | Where do fire spread and the burn meter run? | Native C++ in host; GDScript at a lower rate; decide by a cost probe | Native C++ in host | "Would it potentially be worth it to write this entire weather and water system in Rust? If not I would assume C++ but I do not know it that well." |
| 1.4 | Which GPU test machines can the plan count on? (multi-select) | Apple Silicon Mac; Windows PC with a GPU; Linux Deck-profile machine; a real Steam Deck | — | "Apple Silicon Mac" |

**Reading.**

- **1.1** Non-scoring things (balls, bottles, litter, leaves, debris bits) float and drift with the live field. A compute pass moves them and they are drawn instanced, with no readback. Ragdoll, board and scoring props keep the deterministic water rules (AQ-06 stands).
- **1.2** Against the recommendation, a larger budget: **Overcast may take 6 ms of the Deck's 14 ms GPU frame** in the worst agreed scene, split per module. The game keeps 8 ms. What gives way when a module is over its share is still decided after the spike (FQ-07).
- **1.3** Not decided. The user asks whether Rust is worth it for the whole system, and otherwise assumes C++. Answered with facts and asked again in round 2.
- **1.4** Only the Apple Silicon Mac is available. Vulkan, D3D12, the Deck-profile machine and a real Deck cannot be measured today. How that gap is closed is asked in round 2.

**Agreed so far (provisional until sign-off):**

- **TQ-01** The field moves GPU floaters: non-scoring things float and drift with the live field in a compute pass, drawn instanced, with no readback. Gameplay water stays deterministic (AQ-06).
- **TQ-02** Overcast's GPU budget on the Deck is 6 ms in the worst agreed scene, split per module: clouds 1.8, sky and ambient 0.5, field simulation 1.0, water surfaces 1.2, gas cards 0.9, splashes, floaters and particles 0.6. The spikes measure against it.
- **TQ-03** GPU checks run on the Apple Silicon Mac (Metal) today; no other GPU machine is available.

## Round 2: language, coverage, the cloud probe, Intel Macs

_Asked 2026-12-03 with the question tool._

**Facts used.** The GPU work is GLSL compute and Godot shaders in any host language. WX-12 and AQ-31 chose GDScript and shaders with no native code for the plugin. Physics §1 allows one native library that holds Box3D; it is C++ with godot-cpp. The Deck is the v1 target, and its budgets are unmeasured. Interview 20 round 7.4 decided against a look spike. macOS x64 renders through MoltenVK.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 2.1 | Which language split? | Plugin GDScript, rules C++; rules C++, plugin core Rust; fire in GDScript, rest C++ | Plugin GDScript, rules C++ | "I would assume we need the absolute highest performance possible since this is a rather complicated component of our code. Would writing it in full rust and using native Godot physics (Our Box3D is now a full native physics server see host-task)" |
| 2.2 | How is the gap left by having only the Mac closed? (multi-select) | Buy a Steam Deck; GitHub GPU runners; rent machines per gate; Mac only, accept risk | — | "Mac only, accept risk" |
| 2.3 | Should a cloud cost probe come before WT-005? | Probe first; keep it in WT-005 | Probe first | "Probe first (Recommended)" |
| 2.4 | What does the plan promise on Intel Macs? | Best effort, untested; test before release; no Intel Mac support | Best effort, untested | "Best effort, untested (Recommended)" |

**Reading.**

- **2.1** Not decided: the user asks about full Rust on the physics server for the highest performance. "host-task" is read as host-task: the server's port (host-task), fixed step (host-task) and scene joints (host-task) are done, and the engine switch (host-task) is still `todo`. This corrects a claim in the question: the one-library rule forbids a second copy of Box3D, not a second extension that pushes bodies through `PhysicsServer3D`. Asked again in round 3 with the performance facts.
- **2.2** No other machine. Every Vulkan, D3D12, Deck-profile and Deck figure stays unverified, and risks 1, 5, 7 and 14 stay open. Mac figures are kept as relative numbers, not as Deck numbers.
- **2.3** A cost probe for the ray-marched clouds comes first, right after WT-001. It is a measurement, not a look spike, so 7.4 stands. The stage 1 chain does not wait for it.
- **2.4** Intel Macs run the same code with a start-up format check and no performance promise. Whether Intel Macs ship stays with interview 12 R18 (host-task).

## Round 3: language again, lobby state, replay scrubbing

_Asked 2026-12-03 with the question tool._

**Facts used.** Rust and C++ give the same speed for this work. The heavy work is GPU compute in GLSL in either case. With the physics server, a Rust extension could push bodies through `PhysicsServer3D`, one call per body. `host` code acts inside the Box3D step and shares `detmath` (host-task, done). godot-rust runs on 4.7 through its 4.6 API level (its book and crate docs; a 4.7 API level was not confirmed). Multiplayer gives each player their own simulation and shares world events (O-10, V-14). Replay scrubbing uses the 30 Hz transform track without re-simulating (host-task); clip export re-simulates (host-task).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 3.1 | Which language split, given the facts? | C++ rules, GDScript plugin; C++ rules, C++ plugin core; full Rust; Rust plugin, C++ rules | C++ rules, GDScript plugin | "C++ rules, GDScript plugin (Recommended)" |
| 3.2 | In a free-roam lobby, who owns a fire, a broken hydrant or an opened valve? | Owner's world events; host simulates and streams state; local only | Owner's world events | "Owner's world events (Recommended)" |
| 3.3 | What gives the field its events while a replay is scrubbed? | Cosmetic event track; re-simulate on seek; no effects while scrubbing | Cosmetic event track | "Cosmetic event track (Recommended)" |

**Reading.**

- **3.1** The game's water, vent, spill, fire and burn rules are native components in `native/host/` (C++). Overcast stays GDScript plus GLSL (WX-12 and AQ-31 stand) and gets a CPU budget per frame that it must hold. No Rust.
- **3.2** Each fire, broken hydrant, valve or spill a player starts is that player's world event, with its tick. Peers run the same rules on their own copy. A player who joins later gets the events that are still active and fast-forwards them. This is a revision of the online spec, written with WT-072 and WT-055.
- **3.3** The replay gets a cosmetic event track next to the transform track: tick-stamped presentation events, never field data (AQ-11 stands). This is a revision of the replay format (host-task), written with the task that builds the event schema.

**Agreed so far (provisional until sign-off):**

- **TQ-04** Language split: the game's water, vent, spill, fire and burn rules are C++ components in `native/host/`. Overcast stays GDScript plus GLSL compute and Godot shaders, with no native code (WX-12, AQ-31), and holds a CPU budget per frame. No Rust.
- **TQ-05** Only the Apple Silicon Mac is available for GPU checks. Vulkan, D3D12, Deck-profile and Deck figures stay unverified and are marked so; the risks that depend on them stay open.
- **TQ-06** A cloud cost probe runs right after WT-001, before WT-005. It measures and builds no look.
- **TQ-07** Intel Macs: best effort, untested; same code, a format check at start-up, no performance promise. Shipping them stays with interview 12 R18.
- **TQ-08** Lobby state: a fire, hydrant, valve or spill that a player starts is that player's world event. Every peer runs the rules on its own copy; a late joiner gets the active events and fast-forwards them.
- **TQ-09** Replays get a cosmetic event track for the field, next to the transform track. It holds events, never field data.

## Round 4: sign-off

_Asked 2026-12-03 with the question tool, after the [technical spec](../plans/technical_spec.md) was written as a draft._

**Facts used.** Besides the answers of rounds 1 to 3, the draft fixes these points:

- a headless integer core that `game/sim/` may use;
- an `.ovcd` data container with SHA-256 hashes;
- eight native components in `host`;
- red-black pressure, a virtual-pipe flood, and 32-bit pressure and flood depth;
- view slots, so play and the clip export can draw at once;
- targets of 128 MB GPU memory and 0.5 ms of main-thread CPU;
- new tasks WT-077 to WT-083, and technical edits to the existing tasks.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 4.1 | Sign off the technical concept? | Sign off; sign off, I review the spec later; changes needed | Sign off | "Sign off (Recommended)" |

**Agreed:**

- **TQ-10** The technical concept is signed off (2026-12-03): the [technical spec](../plans/technical_spec.md) with TQ-01 to TQ-09 is binding for the Overcast tasks.

## Revision R1: environment physics in the plugin

_2026-12-03, after sign-off. The user questioned TQ-04 in three messages, then answered two questions with the question tool._

**The user's messages, verbatim:**

> "Explain why we need to edit our host physics library here? I dont think those two plugins need to touch. The plugin should work with any chosen physics server of Godot as since we added Box3D as a native physics server in host-task we should be able to write this independent from our own physics server?"

> "Could we use our small host native library for small native additions instead of just using it for box3d? I have so far not understood why we have it at all and what we need it for."

> "This sounds rather complicated. We need to be able to consume the plugin in several of our games in the future so we cant put some features into the host native plugin I assume.
>
> The physics we use in overcast need to work with any godot game plug and play. We need to design it so that host can then expand then API with its own needed features exclusively for the game."

**Answered between the messages.** Overcast itself never touched host. TQ-04 had placed the game's environment rules in `native/host/` because physics §6.1 rule 1 puts simulation maths in native code, and because host-task already plans buoyancy there. Since host-task, Box3D sits behind Godot's `PhysicsServer3D`, so these rules need nothing from Box3D itself. `native/host/` is the game's own deterministic C++, built into the Box3D library because two libraries cannot share one Box3D world.

**Checked before the questions:**

- Physics §6.1 rule 1 reads: "Maths that affects the simulation lives in native code or in Box3D. GDScript may only feed integers, quantised values and data constants". It does not say whether integer maths computed in GDScript is allowed. Round 1 assumed it is; that was our reading, not the spec's text. A revision of rule 1 is needed.
- The Box3D server supports `Area3D` and its overrides. But an `Area3D` does not detect a body whose shape is a trimesh or a height map. Forces applied outside a callback build up while a space is held, so a driver must apply them once per step (`native/box3d-godot/godot/src/server/README.md`, "Tick order", "Not supported").

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R1.1 | Overcast becomes a plug-and-play physics plugin on any Godot physics server; host adds game-only rules through an extension API. Which generic features move into the plugin? (Skip and skim, burn grades, specials, scoring, golden replays and epochs stay in the game.) | Water volumes; jets and vents; spills and valves; fire spread (several allowed) | All four | "Water volumes (Recommended),Jets and vents (Recommended),Spills and valves (Recommended),Fire spread (Recommended)" |
| R1.2 | How strict should the plugin's own physics rules be about identical results? | Integer rules; float rules, no promise; native backend now | Integer rules | "Integer rules (Recommended)" |

**Reading.**

- **R1.1** The plugin holds all four groups as generic, plug-and-play rules:
  - water volumes, with buoyancy, drag, depth, currents and surface crossings;
  - force cones for jets and vents;
  - baked spills and valves;
  - fire spread and putting fire out.
  
  It reads body states and applies forces only through `PhysicsServer3D`, so it works with any Godot physics server. Games build on it through an extension API: event batches, queries, custom rules registered by id, and an injected tick source. Game-only rules stay in the game: skip and skim, the size and score of a splash, soft landings, burn grades, specials, scoring, golden replays, epochs, the spot state and the lobby rule.
- **R1.2** The plugin's rules are integer rules in GDScript on its core (Q16). They give identical results on every platform by themselves. Body states are quantised on read, and forces become floats once, at the boundary. Whether the physics step is deterministic is the server's job; for our game that is Box3D. A backend interface lets a game swap in a native backend later, only after a cost probe asks for it.
- **What this changes:**
  - TQ-04's placement of these rules in `native/host/` is superseded.
  - AQ-17 and FQ-05 ("the plugin supplies data and pictures") no longer hold for these generic rules. The plugin still never reads the GPU field back for gameplay.
  - WX-12 and AQ-31 (no native code in Overcast) are confirmed, not changed: plug and play across games means no binaries per platform.
  - TQ-04's "no Rust" stands.
- **Game-only rules** run as integer GDScript under `game/sim/` on the extension API. Only maths that needs floats goes into `native/host/`. That needs the rule 1 revision above.

**Agreed:**

- **TQ-11** Overcast holds the generic environment physics as plug-and-play rules: water volumes (buoyancy, drag, depth, currents, surface crossings), force cones (jets and vents), baked spills and valves, and fire spread with putting it out. They use only `PhysicsServer3D` and work with any Godot physics server. Games extend them through an extension API. Game-only rules stay in the game. This supersedes TQ-04's placement and revises AQ-17 and FQ-05 for these rules.
- **TQ-12** The plugin's rules are integer rules in GDScript (Q16), identical on every platform by themselves. Body states are quantised on read; forces are converted once at the boundary. Physics-step determinism is the server's job. A swappable backend interface allows a native backend only after a cost probe.

## Revision R2: the rules become native code in Overcast

_2026-12-03, right after revision R1._

**The user's message, verbatim:**

> "Yeah no, GDScript rules WILL miss their 0.5ms per frame target. We need to think this through again."

**Measured before the questions** (the running Godot 4.7.2 editor on the Apple M1, best of 5 runs, indicative only):

- A Q16 buoyancy-and-drag loop over 2,400 points per tick (about 20 ragdolls × 15 bones × 8 points): 351 µs per tick, so 0.70 ms per frame of 2 ticks.
- Reading transform, linear and angular velocity and applying one impulse for 300 bodies through `PhysicsServer3D`: 114 µs per tick, so 0.23 ms per frame.
- Together about 0.93 ms per frame against the 0.2 ms M1 target. Rotating each body's points, finding volumes, currents, jets, spills and fire come on top. GDScript misses the target by roughly 5 to 20 times.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R2.1 | The rules must be native code. How does the plugin stay plug and play for all our Godot games? | C++ inside Overcast; Rust inside Overcast; each game brings native rules; simpler rules in GDScript | C++ inside Overcast | "C++ inside Overcast (Recommended)" |
| R2.2 | How does our game get Overcast's native library, given physics §2 (no committed binaries)? | Build from source; vendor release binaries | Build from source | "Build from source (Recommended)" |
| R2.3 | Keep a GDScript copy of the rules? | No copy; a GDScript reference for tests | No copy | "No copy (Recommended)" |

**Reading.**

- **R2.1** The rules and the physics adapter become a GDExtension in C++ (godot-cpp) inside Overcast:
  - It ships binaries for Windows x64, macOS universal and Linux x64 (which covers the Steam Deck).
  - It uses only `PhysicsServer3D`, so it still works on any physics server (TQ-11). Integer maths stay (TQ-12), built with the same strict floating-point flags as host.
  - The sky, field, water drawing, gas and shaders stay GDScript and GLSL.
  - "No native code in Overcast" (WX-12, AQ-31, WI-614, AQI-503) is lifted for this one module only.
  - The swappable backend of TQ-12 is dropped: there is one implementation.
  - The module also packs the field's disturbers, because it already reads the body states. That keeps the main-thread GDScript cost down.
- **R2.2** Our game vendors Overcast's native source with the plugin and builds it in its own native CI, like host, with the same strict-float check. No binaries are committed. Other games can use the binaries attached to Overcast's releases.
- **R2.3** There is one implementation. It is tested with native unit tests and through the GDScript API.

**Agreed:**

- **TQ-13** Overcast's environment rules and physics adapter are one C++ GDExtension inside the plugin. It uses only `PhysicsServer3D`, integer maths and strict float flags, and ships binaries for Windows, macOS and Linux. The rest of Overcast stays GDScript and GLSL. This lifts WX-12 and AQ-31 for this module only, and supersedes "in GDScript" and the swappable backend of TQ-12.
- **TQ-14** Our game builds Overcast's native library from the vendored source in its own native CI, with the strict-float check. No binaries are committed. Overcast's releases carry binaries for other games.
- **TQ-15** No GDScript copy of the rules. Native unit tests and API tests cover them.

## Revision R3: what the FluidNinja files show

_2026-12-03, after revision R2._

**The user's words, relayed by the parent session:** _"I really need the source code of FluidNinja so we can harden, expand, detail and rewrite sections of our plans."_ The user approved the study with _"Yes, send it"_.

**How the study was done.**
- The owned files of LIVE-2, LIVE-1 and VFX Tools were read as untrusted data. Nothing from them was executed, and no Unreal editor was used.
- The result is [research 13](../plans/research/13_fluidninja_source_study.md). It describes mechanisms only, in our own words, with no code, numbers, names or presets copied.
- Two parts of the products carry Creative Commons ShareAlike headers: LIVE-1's separable pressure function and LIVE-2's smoke ray-march modules. The full Fab licence was not read.

**What it found that bears on agreed decisions:**
- LIVE-2's pressure step is not an iterative solve. It is a warm-started, separable wide blur over pressure and divergence, with a leak, and the projection lags one step. The method is published as Poisson filters (Rabbani and Khiat 2020; Rabbani et al. 2022).
- Obstacles in their solver are damping masks, not walls. Our spec left open how obstacles enter the velocity layer.
- They run pressure at a fraction of the velocity grid's resolution, push spilled fluid down the ground slope, and set floater height straight from the field.
- Most of our other choices are confirmed or bettered (research 13 §9).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R3.1 | What should our pressure step be? (changes TQI-007) | Red-black SOR plus a measured filter step; red-black SOR only; the filter step everywhere | SOR plus measured filter | "SOR plus measured filter (Recommended)" |
| R3.2 | How do walls, kerbs and benches stop the flow in the velocity layer? | Walls in the solver; damping masks only | Walls in the solver | "Walls in the solver (Recommended)" |
| R3.3 | Which cheap tricks should WT-031 measure as tier options? (multiple choice) | Half-res pressure; downhill flow; cheap floater mode; none | Half-res pressure and downhill flow | "Half-res pressure (Recommended),Downhill flow (Recommended),Cheap floater mode" |

**Reading.**

- **R3.1** Red-black relaxation with a warm start stays the default on every tier. WT-031 also measures a warm-started separable filter step with filters we fit ourselves from the papers. A tier adopts it only if it saves real GPU time and its leaks through thin walls look acceptable. The filter step settles over several steps, so its test is a bound on divergence after k steps, not after one.
- **R3.2** Obstacle bits in `GRND` become wall cells in the pressure step: no flow passes through a wall face, and flow slides along it. Moving bodies stay disturbers. A tier that adopts the filter step uses damping masks for walls, and thin walls may leak there.
- **R3.3** WT-031 measures three options. A tier adopts one only where it saves cost with no visible loss:
  - pressure on a half-resolution grid on Deck and Low;
  - downhill flow from the `GRND` slope in the window;
  - a cheap floater mode on the Deck, where height comes from the field with no vertical inertia.
  The user picked the floater mode on top of the recommendation.

**Agreed:**

- **TQ-16** Pressure: red-black relaxation with a warm start stays the default. A warm-started separable filter step, fitted by us from the published Poisson filter papers, is measured in WT-031 and adopted per tier only where it saves real cost and its wall leaks look acceptable. Revises TQI-007.
- **TQ-17** Obstacles: `GRND` obstacle bits are wall cells in the pressure step (no flow through, free slip along). Moving bodies stay disturbers. A tier on the filter step uses damping masks instead.
- **TQ-18** WT-031 measures half-resolution pressure (Deck and Low), downhill flow from the `GRND` slope, and a cheap floater mode (Deck). Each is adopted per tier only where it saves cost with no visible loss.

## Revision R4: the plugin's name, its own repository, Linux

_2026-12-03, after revision R3. From here on this log lives in the plugin's repository, `godot-rheo/docs/interviews/`._

**The user's message, verbatim:**

> "Why does live-2 need windows? We need to make sure our version still works on mac and linux.
>
> I think the entire scale is getting REALLY big and deserves its own repo. so lets find a name and then create a new repo for the plugin in  and move the fluidninja references into a gitignored references/ directory in that repo. The plans need to move over as they are."

**Answered before the questions.** LIVE-2's project targets only Windows, and its manual says it is Win64 only, with no reason given. What the source study read is plain GPU compute plus Unreal features such as mesh distance fields, so this looks like a support choice, not a hard limit. Nothing in our design is tied to one platform: the field is GLSL compute on Godot's rendering device (it ran on Metal, E1), with no float atomics, and the native module builds for Windows, macOS and Linux.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R4.1 | What are the plugin and its repository called? | Keep Overcast; Eddy; Welkin | Keep Overcast | User's note: _"We need to find other names, something with fluid but since its more than just fluids... i dont know."_ |
| R4.1b | A name that says "fluid" but covers sky, weather, water, gas, fire and environment physics | Rheo; Clime; Weatherglass | Rheo | "Rheo (Recommended)" |
| R4.2 | What moves to the new repository? | Plans and interviews 20 to 23; plans only | Plans and interviews 20 to 23 | "Plans and interviews 20-23 (Recommended)" |
| R4.3 | How do we make sure Linux works? | Linux CI on software Vulkan; Linux CI for native code only; a real Linux GPU machine | Linux CI on software Vulkan | "Linux CI on software Vulkan (Recommended)" |

**Reading.**

- **R4.1** The plugin is **Rheo** (Greek for "flow"). Its repository is `godot-rheo`, installed into `game/addons/rheo/`. Class, file and shader names follow (`RheoPhysics`, `rheo_field.gdshaderinc`). No engine plugin by that name was found. Stable ids stay as they are (`WT-`, `TQ-`, `TQI-` and the others), and so do the file names of the decision logs.
- **R4.2** The repository was created on 2026-12-03 with no commit and no licence (WT-001 still decides the licence). The weather, water, gas and technical plans moved to `docs/plans/`, and interviews 20 to 23 to `docs/interviews/`. Only link paths and the plugin's name changed. The game repository keeps pointer files at the old places. The owned FluidNinja files moved to `references/fluidninja/`, which git ignores and Godot skips (`.gdignore`).
- **R4.3** A Linux CI job runs the native module's tests and the GPU kernel and image tests on Mesa's software Vulkan driver (lavapipe), under a virtual display. This checks correctness, not speed. A spike first checks that Godot's rendering device runs compute there [unverified]. The Mac stays the speed reference. The Steam Deck runs Linux, so this also covers the Deck's code path, but not its driver.

**Agreed:**

- **TQ-19** The plugin is called **Rheo** and lives in its own repository, `godot-rheo`, installed into `game/addons/rheo/`. Supersedes the name Overcast (WI-617); ids and log file names stay.
- **TQ-20** The plugin's plans and interviews 20 to 23 live in the plugin's repository; the game keeps pointers and its own pending revisions. Owned third-party references live in the plugin's git-ignored `references/` folder.
- **TQ-21** Linux CI runs the native tests and the GPU kernel and image tests on software Vulkan (lavapipe) for correctness, after a spike shows Godot's compute runs there. The Mac stays the speed reference. Revises TQ-05 for correctness on Linux.

## Revision R5: two frontiers, and examples for everything

_2026-12-03, after revision R4._

**The user's messages, verbatim:**

> "Explain the 37 tasks that are meant for our game as they should stay in the game. I think we mixed two different frontiers in one plan by accident."

> "Still not quite there. We need to have examples in Rheo that are covering the examples of FluidNinja so we need examples for water, foliage, fog, steam, fire, clouds and more."

**Checked before the questions.**
- The plan had 37 tasks in the game repository and one in both (WT-034). Some plugin tasks waited for game tasks: WT-040 and WT-087 on WT-034, and WT-071 on WT-056 and WT-070.
- The plan's examples were one water gallery (WT-048) and loose "gallery stages" for gas and fire.
- The studied products ship example scenes for: small and large water, seas in several moods, shores, rivers on terrain, swamps, boat and vehicle trails, rain on water, caustics, hoses and fountains, particles driven by and driving the fluid, foliage, fog and mist valleys, smoke chambers and pillars, fire and explosions, clouds, lava, mud, snow and sand, painting, and performance scenes ([research 13](../plans/research/13_fluidninja_source_study.md)).
- Our plan had no open water beyond pools and a harbour surface, no snow or sand tracks, no mud or lava, and no ground mist.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R5.1 | How should Rheo's examples be organised? | An examples project; one gallery scene | Examples project | "Example project (Recommended)" |
| R5.2 | Which missing families should Rheo add? (multiple choice) | Open water; snow and sand; thick liquids; ground mist | All four | "Open water (Recommended),Snow and sand (Recommended),Thick liquids (Recommended),Ground mist (Recommended)" |
| R5.3 | What happens to the game-side tasks? | Move them and mirror them as examples; move only; keep them in Rheo | Move, mirror as examples | "Move, mirror as examples (Recommended)" |
| R5.4 | When is each example built? | With its module; a late examples stage | With its module | "With its module (Recommended)" |

**Agreed:**

- **TQ-22** Rheo has an `examples/` Godot project with one numbered, copyable scene per example (`EX-nnn`) and a docs page each. Examples run on Godot's own physics and double as image tests, and some as cost scenes. The [examples catalogue](../plans/examples.md) covers every kind of example in the studied products. It replaces the single gallery of AQI-506 and WT-048.
- **TQ-23** New families: open water (lakes, sea and shore, rivers along curves, swamps), snow and sand tracks, mud and lava, and ground mist (WT-093 to WT-096).
- **TQ-24** The 37 game-side tasks move to the game's plan as `WP-` tasks, created by its orchestrator. Their `WT` ids are then retired here. Each game feature that uses a Rheo effect gets a generic mirrored example in Rheo. WT-034 becomes plugin-only. Plugin tasks no longer wait for game tasks.
- **TQ-25** Every module task builds its own examples, listed in its "Done when"; WT-092 sets up the project, numbering, docs and test hooks.

## Revision R9: lavapipe leaves push CI (WT-097, 2026-12-04)

Discussed with the user in the orchestrator session (quoted in [WT-097](../plans/tasks/WT-097-ci-overhaul.md)) and approved in the WT-097 User Briefing.

Facts used: a Linux push took about 2 minutes, set by the lavapipe job (121 s of which 43 s building its image) [M1, `gh api`, 2026-12-04]. Headless Godot has no rendering device, so lavapipe is the only place CI runs a shader.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R9.1 | Do the lavapipe kernel and image tests stay on every push? | Every push; by hand only | — | "Yes, manual only." |

**Agreed:**
- **TQ-30** The GPU kernel and image tests on lavapipe run only by hand: the `gpu` input of a manual `godot.yml` run, and the release dry run. The pinned Docker image and `docker compose … linux-gpu-test` stay. The native tests stay on every Linux push. Revises TQ-21's "Linux CI runs … the GPU kernel and image tests".

**Applied edits:** `docs/plans/technical_spec.md` (§2.5, §12); `docs/plans/README.md`; `docs/gpu_tests.md`; `.claude/skills/rheo-gpu/SKILL.md`; WT-097.

## Agreed decisions

| ID | Decision | From |
|---|---|---|
| TQ-01 | **GPU floaters:** non-scoring things float and drift with the live field in a compute pass, drawn instanced, with no readback. Gameplay water stays deterministic (AQ-06) | 1.1 |
| TQ-02 | **Deck GPU budget for Overcast: 6 ms of 14 ms** in the worst agreed scene. Clouds 1.8, sky and ambient 0.5, field simulation 1.0, water surfaces 1.2, gas cards 0.9, splashes, floaters and particles 0.6 | 1.2 |
| TQ-03 | **GPU checks run on the Apple Silicon Mac** (Metal) | 1.4 |
| TQ-04 | **Language:** the game's water, vent, spill, fire and burn rules are C++ components in `native/host/`. Overcast stays GDScript plus GLSL and Godot shaders with a CPU budget. No Rust. _The placement in `native/host/` is superseded by TQ-11; the rest stands._ | 1.3, 2.1, 3.1 |
| TQ-05 | **Mac only, risk accepted:** Vulkan, D3D12, Deck-profile and Deck figures stay unverified and marked so | 2.2 |
| TQ-06 | **A cloud cost probe** runs right after WT-001, before WT-005. It measures and builds no look | 2.3 |
| TQ-07 | **Intel Macs: best effort, untested.** Same code, a format check at start-up, no performance promise | 2.4 |
| TQ-08 | **Lobby state:** a fire, hydrant, valve or spill a player starts is that player's world event; peers run the rules on their own copy; late joiners fast-forward the active events | 3.2 |
| TQ-09 | **A cosmetic event track** in replays, next to the transform track; events only, never field data | 3.3 |
| TQ-10 | **Sign-off** of the technical spec | 4.1 |
| TQ-11 | **Environment physics in the plugin, plug and play:** water volumes, jets and vents, spills and valves, fire spread; only through `PhysicsServer3D`, on any Godot physics server; an extension API for game-only rules. Supersedes TQ-04's placement; revises AQ-17 and FQ-05 for these rules | R1.1 |
| TQ-12 | **Integer rules in GDScript (Q16)**, identical on every platform; quantise on read, convert forces once; physics-step determinism is the server's job; a native backend only after a cost probe. _"In GDScript" and the backend are superseded by TQ-13; the integer rules stand._ | R1.2 |
| TQ-13 | **The rules and the adapter are one C++ GDExtension inside Overcast**, using only `PhysicsServer3D`, integer maths and strict float flags; binaries for Windows, macOS and Linux. The rest of Overcast stays GDScript and GLSL. Lifts WX-12 and AQ-31 for this module only | R2.1 |
| TQ-14 | **Our game builds Overcast's native library from source** in its native CI with the strict-float check; no committed binaries; releases carry binaries for other games | R2.2 |
| TQ-15 | **No GDScript copy** of the rules | R2.3 |
| TQ-16 | **Pressure:** red-black relaxation with a warm start stays the default; a warm-started separable filter step (our own fit of the published Poisson filters) is measured in WT-031 and adopted per tier only where it saves real cost and its wall leaks look acceptable. Revises TQI-007 | R3.1 |
| TQ-17 | **Obstacles are walls in the solver:** `GRND` obstacle bits become wall cells in the pressure step (no flow through, free slip); moving bodies stay disturbers; a tier on the filter step uses damping masks | R3.2 |
| TQ-18 | **Measured tier options:** half-resolution pressure (Deck, Low), downhill flow from the `GRND` slope, a cheap floater mode (Deck); each adopted only where it saves cost with no visible loss | R3.3 |
| TQ-19 | **The plugin is Rheo, in its own repository** `godot-rheo`, installed into `game/addons/rheo/`; ids and log file names stay. Supersedes the name Overcast | R4.1 |
| TQ-20 | **Plans and interviews 20 to 23 live in the plugin's repository;** the game keeps pointers; owned references sit in the git-ignored `references/` | R4.2 |
| TQ-21 | **Linux CI on software Vulkan** (lavapipe) runs native, kernel and image tests for correctness, after a spike; the Mac stays the speed reference. Revises TQ-05 for Linux correctness | R4.3 |
| TQ-22 | **An examples project** with one numbered, copyable scene per example, docs pages, image and cost tests; covers every kind of example of the studied products; replaces the single gallery | R5.1 |
| TQ-23 | **New families:** open water, snow and sand, mud and lava, ground mist (WT-093 to WT-096) | R5.2 |
| TQ-24 | **Two frontiers:** the 37 game-side tasks move to the game's plan; each game feature that uses a Rheo effect is mirrored as a generic example; plugin tasks never wait for game tasks | R5.3 |
| TQ-25 | **Examples are built with their module** and listed in its Done-when; WT-092 sets up the project | R5.4 |

## Readings that were not asked

- **Rust was answered with facts, not a recommendation alone.** Rust and C++ give the same speed here. The heavy work is GPU compute. The deciding costs were a second toolchain and a second `detmath`.
- **Pending game-plan revisions** from this interview are listed in the weather README, as interview 21 asked (AQ-36). Among them: the layer and determinism lint rules for `addons/overcast/`, the native components in physics §3, the replay header and the cosmetic event track, the online spec for lobby state, and the `.ovcd` export filter.
- **The 6 ms share leaves the game 8 ms** of the Deck's GPU frame. The game's own costs are not measured (AC-RND-04).

## Applied edits

_2026-12-03, after sign-off._

- `plans/weather/technical_spec.md`: the technical spec.
- `plans/weather/research/06_fluidninja.md`: the correction on floating objects.
- `plans/weather/ideas/15_technical_foundation.md`: 24 ideas (`TQI-001` to `TQI-024`), all accepted.
- `plans/weather/ACCEPTED.md`: a section for interview 23. `plans/weather/DISCARDED.md`: the options that were turned down.
- `plans/weather/tasks/`: new tasks WT-077 to WT-083, and technical edits with a Log line in the existing tasks they touch.
- `plans/weather/README.md`: the technical foundation in short, ids, the idea and task tables, order, risks and pending revisions.
- `interviews/README.md`: row 23.
- No game-plan spec was edited (AQ-36). No repo task tooling was used.

_2026-12-03, after revision R1:_

- `plans/weather/technical_spec.md`: §2, §5.11, §8, §9, §10 and §15 rewritten for the plugin's physics.
- `plans/weather/ideas/15_technical_foundation.md`: TQI-025 to TQI-028; TQI-014 merged into TQI-025; TQI-013 and TQI-024 updated.
- `plans/weather/ACCEPTED.md` and `DISCARDED.md`: the matching rows.
- `plans/weather/tasks/`: new tasks WT-084 to WT-089; the game tasks WT-050 to WT-055, WT-070 and WT-072 to WT-074 now use the plugin's rules; WT-022, WT-034, WT-077 and WT-080 reworded.
- `plans/weather/README.md`: the summary, risks, tables, order and pending revisions.

_2026-12-03, after revision R2:_

- `plans/weather/technical_spec.md`: E22, §2, §5.11, §8, §12, §14 and §15 for the native module.
- `plans/weather/ideas/15_technical_foundation.md`: TQI-029 and TQI-030; TQI-027 merged into TQI-029.
- `plans/weather/ideas/07_plugin_tooling.md` and `ideas/13_water_plugin_and_tooling.md`: notes on WI-614 and AQI-503.
- `plans/weather/ACCEPTED.md` and `DISCARDED.md`: the matching rows.
- `plans/weather/tasks/`: new tasks WT-090 and WT-091; WT-084 to WT-089, WT-009, WT-048 and WT-050 reworded.
- `plans/weather/README.md`: the summary, risks, tables, order and pending revisions.
- `interviews/20_weather_system.md`, `21_water_system.md` and `22_fluid_field_gas.md`: a note on what interview 23 changed.

_2026-12-03, after revision R3:_

- `plans/weather/research/13_fluidninja_source_study.md`: the source study (new).
- `plans/weather/research/06_fluidninja.md` and `research/12_fluidninja_gas_and_performance.md`: the pressure guesses confirmed, and the clean-room text made truthful.
- `plans/weather/technical_spec.md`: the status, the clean-room statement, §5.3 pressure and obstacles, §5.4, §5.10, §12 and gap G21.
- `plans/weather/ideas/15_technical_foundation.md`: TQI-031 to TQI-033; TQI-007 revised.
- `plans/weather/ACCEPTED.md` and `DISCARDED.md`: the matching rows.
- `plans/weather/tasks/`: WT-031, WT-037, WT-078, WT-066, WT-082, WT-043 and WT-040 reworded.
- `plans/weather/README.md`: the interview line, the summary, the research table and the idea count.
- `interviews/README.md`: row 23.

_2026-12-03, after revision R4 (in the plugin's repository):_

- The repository `godot-rheo` was created: `.gitignore`, `README.md`, `references/` (git-ignored, with `.gdignore`). No commit.
- `docs/plans/` and `docs/interviews/20` to `23` were moved in from the game repository. Link paths were fixed, and the plugin's name was changed to Rheo in the plans. The research files on other products and the decision logs keep their wording.
- `docs/plans/technical_spec.md`: §12 and §14 for Linux CI. `tasks/WT-079` and `WT-001`, `ideas/15` (TQI-034), ACCEPTED, DISCARDED and README updated.
- In the game repository: pointer files at `docs/plans/weather/README.md` and `docs/interviews/20` to `23`, the interview index rows, and two links in `docs/plans/plugins/`.

_2026-12-03, after revision R5:_

- `docs/plans/examples.md`: the examples catalogue (new).
- `docs/plans/tasks/`: new WT-092 to WT-096; example items and a dependency on WT-092 in 33 module tasks; WT-048 reworded; WT-034 made plugin-only; WT-071 no longer waits for game tasks.
- `docs/plans/ideas/15_technical_foundation.md`: TQI-035 to TQI-040; `ideas/13` notes AQI-506.
- `docs/plans/ACCEPTED.md`, `DISCARDED.md`, `technical_spec.md` (status, §12) and `README.md` (summary, ids, task table, the handover table "Game tasks leaving this plan").


_2026-12-03, after the handover of TQ-24 (the game's orchestrator created the game tasks):_

- 26 game tasks now live in the game plan as `WP-` tasks: WT-009 → host-task, WT-033 → host-task, WT-049 → host-task, WT-050 → host-task, WT-051 → host-task, WT-052 → host-task, WT-053 → host-task, WT-054 → host-task, WT-055 → host-task, WT-056 → host-task, WT-057 → host-task, WT-058 → host-task, WT-059 → host-task, WT-060 → host-task, WT-061 → host-task, WT-062 → host-task, WT-069 → host-task, WT-070 → host-task, WT-072 → host-task, WT-073 → host-task, WT-074 → host-task, WT-075 → host-task, WT-076 → host-task, WT-080 → host-task, WT-083 → host-task, WT-091 → host-task.
- `docs/plans/tasks/`: those 26 files have `status: moved`, a note naming their `WP` task and a Log line. Their ids are retired; the files stay because each `WP` task links to its source. WT-084 no longer writes the physics §6.1 rule-1 revision; it is W2 of host-task.
- Held, not moved: WT-021 to WT-030 and WT-064 (after v1). The game plan has no checkpoint after C4 (1.0), so their ids stay live here until the user decides where game work after 1.0 is planned.
- `docs/plans/technical_spec.md`: §2.2, §8.3 and §8.4 are pointer lines to host-task, host-task and host-task to host-task, with their headings kept; mentions of pending revisions under WT-009, WT-050, WT-055 and WT-072 name the owning `WP` task.
- `docs/plans/README.md`: moved rows in the task table name their `WP`; the handover table has a "Game task" column and a status note; the pending game-plan revision tables name the owning `WP` task.

## Note from interview 24 (2026-12-03)

[Interview 24](24_stack_and_layout.md) revision R2 changed the tiers:

- **TQ-02** stands: 6 ms of 14 ms on the Steam Deck. The Deck runs the **Low** tier, so the budget is measured on Low; there is no Deck tier (RQ-39).

## Revision R6: Metal gives no GPU timing on Godot 4.7.2

_2026-12-03, found by WT-079._

**Checked before the question.**
- On the M1 with Godot 4.7.2, the Metal driver returns 0 for every `capture_timestamp` GPU time, and Godot's own `viewport_get_measured_render_time_gpu` also reads 0 [M1, WT-079].
- On the same M1, Vulkan through MoltenVK (`--rendering-driver vulkan`) returns real timestamps; the viewport timer read 0.35 to 0.54 ms [M1, WT-079].
- E11 and spec §12 assumed timestamps on the main device work on every back end.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R6.1 | How is the Metal finding recorded? | An engine fact, with Mac cost runs on MoltenVK; the fact only, revisit later | Engine fact and MoltenVK cost runs | "Engine fact + MoltenVK costs (Recommended)" |

The user gave the same answer in the WT-079 session, to "Accept MoltenVK as the M1 cost-run driver while Metal timestamps read 0?": "Yes, use MoltenVK".

The user then revised it in the WT-079 session, verbatim: "I think using vulkan on mac needs to be one benchmark and not the replacement. We need to investigate why the metal gpu reports 0 timestamps first instead of directly adding vulkan only."

WT-079 investigated, reading Godot's source: 4.7.2's Metal driver stubs out timestamps (`drivers/metal/rendering_device_driver_metal.cpp`, lines 2342 to 2355), and the fix is upstream in the 4.8 milestone (PRs #121392 and #125196) [unverified until 4.8 ships]. The user's final answer, verbatim: "MoltenVK and wait for 4.8 but keep vulkan as "-- driver vulkan" but default to it on the mac temporarily as 4.8 is releasing soon. Update AGENTS.md so agents know of that behaviour."

**Reading.** Metal stays a first-class back end. Kernel and image tests run on Metal. Until the project moves to Godot 4.8, `cargo xtask bench` defaults to `--driver vulkan` (MoltenVK) on macOS; `--driver metal` still runs and fails with the zero-timestamp message. Mac cost rows name the driver, so they read as MoltenVK figures.

**Agreed:**
- **TQ-26** Godot 4.7.2's Metal driver has no GPU timestamps (spec E23). Until Godot 4.8, `cargo xtask bench` defaults to `--driver vulkan` on macOS, and Mac cost rows are labelled as MoltenVK figures. Kernel and image tests stay on Metal. The default is removed with the 4.8 upgrade (comment in `xtask/src/bench.rs`), and Metal cost runs are then rerun.

**Applied edits:** `docs/plans/technical_spec.md` (E11, new E23, §12); `AGENTS.md` (Commands); `.claude/agents/rheo-gpu-bench.md` and `.claude/skills/rheo-verify/SKILL.md` (cost runs default to MoltenVK until 4.8).

## Revision R7: studying Unreal's cloud renderer through a clean-room split

_2026-12-03, from the research session for [research 14](../plans/research/14_unreal_volumetric_clouds.md)._

**The request, relayed by the parent session.** The user is an Unreal Engine contributor. They asked for a separate research session to study the source of Unreal's cloud renderer and to write a concept as close as possible to Unreal's, aimed at better performance than Unreal's own. It was not to be a direct port, and the implementer was never to see Unreal code.

**The user's answers in the research session, verbatim:**
- To where to read the source: "Sparse clone (Recommended)".
- To which branch: "Latest release (Recommended)".
- Later: "Mention the unreal source as an inspiration still in the research document."
- On this revision: "yes, log TQ-27 too".

**How the study was done.**
- The user has licensed access to the private `EpicGames/UnrealEngine` repository.
- A shallow, sparse clone of the `release` branch (5.8.4) sits at `UnrealEngine`, outside both repositories. It holds only:
  - the cloud shaders;
  - the cloud and volumetric render-target renderer code;
  - the cloud component;
  - the scalability profile.
- Nothing in it was compiled or run.
- The reader session read it together with Epic's docs and the public talks. With the user's approval it also downloaded and read the Nubis, Frostbite and Red Dead Redemption 2 decks.
- It wrote research 14 in its own words.

**Licence.** Unreal's source is under Epic's EULA, which limits distribution of engine code. So the study stays at the level of concepts. It holds no code, no pseudo-code taken from source, no shader text, constants or tuned defaults, no console-variable names, and no function, type or mode identifiers. A provenance section lists the file paths as pointers only. Unreal's cloud renderer is credited as the inspiration for Rheo's clouds, as the user asked.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R7.1 | Record the clean-room study of Unreal's source as a decision? | Asked as "log TQ-27 too" after the draft was shown | Log it | "yes, log TQ-27 too" |

**Reading.** This follows revision R3, the FluidNinja study. Here the split between reader and implementer is explicit, because the source is under a licence that limits distribution.

**Agreed:**
- **TQ-27** Unreal Engine source may be studied for Rheo's clouds only through a reader/implementer split:
  - The reader writes concepts into a research file (research 14). The implementer (WT-081, WT-005, WT-065) builds from that file and from public material only, never opens the Unreal checkout, and never asks the reader for code.
  - No Unreal code, shader, constant, default, identifier or asset enters Rheo, the game or `references/`. Public sources are cited where the same idea is public.
  - The checkout stays outside both repositories and is never vendored.
  - Unreal's cloud renderer is credited as the inspiration for Rheo's cloud design, in ideas, never in code.
  - Studying any other Unreal subsystem needs the user's approval again.

**Applied edits:** this revision; the [technical spec](../plans/technical_spec.md)'s clean-room paragraph; the [plan README](../plans/README.md)'s line for this interview; [research 14](../plans/research/14_unreal_volumetric_clouds.md)'s clean-room section; Log lines in WT-081 and WT-005.

## Revision R8: removed examples and the demo adapter (WT-092, 2026-12-03)

Asked in the WT-092 User Briefing and its follow-up in the WT-092 session.

Facts used: the [examples catalogue](../plans/examples.md) kept a dropped example as a row marked dropped. WT-092 and WT-036 both listed a demo adapter for Godot's physics bodies; nothing can receive disturbers before WT-036, and `RheoPhysics` packs them for registered bodies (WT-084).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R8.1 | How is a removed example recorded? | Marked dropped; deleted entirely | Marked dropped | "if an example is removed, it should just be gone and not marked removed, full on code removal." |
| R8.2 | Which task builds the demo adapter? | WT-092 now; WT-036 | WT-036 | "I approve of all defaults except GdUnit removal in a separate task. YOU should remove it before you begin 092 in one turn." |

**Agreed:**
- **TQ-28** A removed example is deleted entirely: scene, docs page, reference images and catalogue row. Its number is still never reused. Revises the catalogue's "dropped, not deleted" rule.
- **TQ-29** The demo adapter for Godot's own physics bodies (AQI-512) is built by WT-036 alone; it leaves WT-092's Work list.

Applied edits: `docs/plans/examples.md` (rules); tasks WT-092, WT-036.

## Revision R10: WT-031's results enter the spec (WT-078, 2026-12-04)

Asked in the WT-078 User Briefing, in the WT-078 session.

Facts used: [WT-031](../plans/tasks/WT-031-spike-field-metal-deck.md) measured the options of TQ-16 and TQ-18 and gave per-tier answers and ten proposals [M1, Metal and MoltenVK]. Spec §5.3 and §5.4 still called them "measured options" and named neither the staggered grid nor the folded shift. The spec wins over a task's wording, so WT-078 could not build the kernels from the task file alone.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R10.1 | Are WT-031's answers written into spec §5.3 and §5.4 (its proposals 2, 8 and 9) before WT-078 builds the kernels? | Yes, as a revision here; no, build from the task files | Yes | "Approve as recommended" |
| R10.2 | Does WT-078 take one pair of timestamps per module, with per-pass pairs only as a debug mode (WT-031's proposal 5)? Not asked as a question of its own: the briefing listed it under "Adopted, so built in" ("one timestamp pair per module, with per-pass pairs only in a debug mode") | Per module; per pass group as spec §5.2 said | Per module | "Approve as recommended", the one reply to the whole briefing |

**Reading.** Nothing new is decided about looks or budgets. The spec now says what the spike measured and the user accepted with WT-031.

**Agreed:**
- **TQ-31** WT-031's results are the spec's field design:
  - **Staggered velocity.** The two velocity components live on cell faces, so a wall face closes exactly.
  - **Folded shift on every tier.** The window's shift is folded into each layer's first read; only pressure is copied. Every texture that still holds the last step's state is read at the position plus the shift.
  - **Downhill flow on every tier.**
  - **Pressure.** Red-black relaxation on every tier, 16 iterations on Very High [target]. The filter step is built and tested but no tier uses it; it is the last fallback of the Low tier (FQ-18). Its fit caps the gain so that one step removes at most the whole residual at every wavelength, and it works on the residual (divergence minus the Laplacian of the last pressure). Half-resolution pressure is not adopted and not built. The cheap floater mode is not adopted.
  - **One edge rule.** The window's edge is open: pressure is 0 outside. The last column and row are outside cells, so every solved cell has its four faces stored. A container tile's edge is closed instead (a wall).
  - **The dye fade subtracts.** Foam, dye and blood paint in `R8G8B8A8_UNORM` fade by a fixed amount per step, never by a factor, so faint dye still reaches zero.
  - **One pair of timestamps per module** (R10.2). A pair per pass group inflates what it measures and overflows Godot's timestamp list (WT-031); per-pass pairs are a debug mode. Revises "one timestamp per pass group" in spec §5.2 and §12.
  Completes TQ-16 and TQ-18.

**Applied edits:** `docs/plans/technical_spec.md` (§5.2 rows 2 and 11, §5.3, §5.3.1, §5.4, §12); `docs/plans/README.md` (the Solver row); `docs/plans/ACCEPTED.md` (TQI-031); WT-078 (Log); WT-047 (the budget view's wording, Log).

## Revision R11: Unreal's sky, sky light and height fog join the clean-room study; WT-004 grows (WT-004, 2026-12-04)

Asked in the WT-004 session, after the first look review of the stylized sky.

**The user's request, verbatim:** "Tune as you proposed but also look at the Skylight and Heightfog and such components in the Unreal Engine source UnrealEngine because I do assume that having a much more feature rich environment setup allows us to build much more beautiful scenes."

Facts used: TQ-27 allows studying Unreal's source for the clouds only, through a reader/implementer split, and says any other subsystem needs the user's approval again. The WT-004 session is an implementer. Height and distance fog belong to WT-006 and WT-018 (WI-109); the clouds' contribution to the sky light belongs to WT-005 (WI-128).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R11.1 | How is Unreal's sky light, sky atmosphere and exponential height fog studied? | Extend TQ-27 with a reader session and research 15; public material only; the implementer reads the source directly | Extend TQ-27 | "Extend TQ-27 (Recommended)" |
| R11.2 | Where do the new environment features go? | A new task after WT-004; grow WT-004 | A new task | "Grow WT-004" |

**Reading.** The split of TQ-27 holds unchanged; only its scope grows. The user went past the recommendation on scope: WT-004 waits for research 15 and builds the atmosphere, the sky light and the height fog itself before it goes to review. WT-006 and WT-018 build on what WT-004 leaves (cloud shadows in the fog, local fog volumes, the inside look, volumetric fog on High and Ultra).

**Agreed:**
- **TQ-32** TQ-27 also covers Unreal's sky atmosphere, sky light and exponential height fog (and the volumetric fog they feed). A separate reader session studies them and writes [research 15](../plans/research/15_unreal_sky_light_fog.md) in its own words, under every rule of TQ-27. WT-004 builds from research 15 and public material only.
- **TQ-33** WT-004 grows: besides the stylized sky it builds a richer environment setup from research 15: the sky's atmosphere, a stepped sky light (ambient and reflections, E24) and height and distance fog driven by the time of day. The look stays stylized and authored (WX-19), the plugin still never sets the tonemapper or exposure (WI-122), and WT-006 and WT-018 build on it. Revises the split of WI-109 between WT-004, WT-006 and WT-018 for the base fog.

**Applied edits:** this revision; WT-004 (Work, Log); WT-006 and WT-018 (Log); [ideas 02](../plans/ideas/02_sky_atmosphere.md) (WI-109 status); `docs/plans/ACCEPTED.md` (WI-109 row); research 15 (by its reader session).

# 21 · Water system

Decision log for the water part of the [weather and water plan](../plans/README.md). `AQ-xx` IDs refer to this log. Ideas are `AQI-nnn` and live in `plans/weather/ideas/08` to `13`. The plan started in its own folder, `docs/plans/water/`, and was merged into `docs/plans/weather/` on 2026-12-03 (AQ-34, see "The merge").

- **Status:** agreed 2026-12-02 (AQ-01 – AQ-38). Plan files are written (see "Applied edits")
- **Started:** 2026-12-02
- **Feeds:** `docs/plans/weather/` only. A change to the game plan (world §4.4, render §2, WP-1016) is logged here as a revision and in the interview that owns the rule.

**The user's brief (2026-12-02), verbatim:**

> "We have to conceptualise a full water system and I really like the idea of "FluidNinja" for unreal engine however we should explore other and possibly more modern water systems on the Fab Store, Unity Store and the wider web so we can collect ideas. Our final idea should be a plugin installed into @game/addons/ but developed in a new repository in ~/Repos/ eventually."

Ideas come from research; ideas become tasks. The repo's task tooling is not used for this plan.

**Starting point in the game plan:** W-08 gives the harbour a deterministic Box3D water volume with drag, buoyancy and the splashdown end (world §4.4, WP-1016, checkpoint C3). The plaza fountain and the splashdown are scoring specials (world §5). A-04 says there is no weather in v1. The [weather plan](../plans/README.md) ([interview 20](20_weather_system.md)) started the same day and touches rain, puddles and wetness. All of this stands until a round here changes it.

## Research

Six research files were started on 2026-12-02; see the table in the [plan README](../plans/README.md#research). They were numbered 01 to 06 then and are research 06 to 11 since the merge; this log uses the new numbers. Facts that decide something are summarised in the round that uses them.

## Round 1: scope and role

_Asked and answered 2026-12-02 with the question tool, before the research landed. Answers verbatim._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 1.1 | Which standing or surface water should the system cover? (multi-select) | Harbour + fountain; puddles + wet streets; pools, canals, channels; gutters + drains flow | Harbour + fountain as the minimum | "Harbour + fountain, Puddles + wet streets, Pools, canals, channels" |
| 1.2 | Which moving or event-driven water? (multi-select) | Splashes + wakes; bursts + jets; spills + floods; blood + other liquids | Splashes + wakes | "blood smearing sounds cool with it. paint, oil and mud can follow later and spilled drinks are not needed., Splashes + wakes, Bursts + jets, Spills + floods" |
| 1.3 | How far may water reach into gameplay? | Cosmetic + simulation facts; purely cosmetic; water shapes gameplay | Cosmetic + simulation facts | "Water shapes gameplay" |
| 1.4 | Who is the plugin for? | Game first, general later; this game only; general open-source addon; commercial Godot product | Game first, general later | "Game first, general later (Recommended)" |

**Reading.**

- **1.1** Gutter and drain flow was not picked. It is not in scope as a feature of its own. Water that runs downhill can still appear as part of a spill (1.2).
- **1.2** Everything was picked. Blood is in, and the wanted part is **smearing**. Paint, oil and mud are "later". Spilled drinks are out.
- **1.3** The user chose against the recommendation: **water changes gameplay**. This needs deterministic water on the simulation side, new scoring events and a leaderboard epoch. It revises W-08 (harbour-only water) and the "wet grip would change the simulation" note in interview 08 round 2. The revisions are written when the gameplay effects are agreed (round 2).
- **1.4** The plugin holds no game types. The game talks to it through a neutral boundary.

**Agreed so far (provisional until sign-off):**

- **AQ-01** Scope of water bodies: harbour, plaza fountain, puddles and wet streets, pools, canals and channels. No gutter or drain flow feature.
- **AQ-02** Scope of water events: splashes and wakes, bursts and jets, spills and floods, and blood with smearing. Paint, oil and mud later. No spilled drinks.
- **AQ-03** Water shapes gameplay. The effects and how they stay deterministic are decided in round 2.
- **AQ-04** Game first, general later: designed for this game, with a boundary clean enough to open up later.

## Round 2: gameplay effects, determinism, FluidNinja, look

_Asked and answered 2026-12-02. Answers verbatim. Research 07, 08 and 11 had landed; 06 and 09 landed during the round._

**Facts used.** No Unity or Unreal water product that was read promises deterministic replays (research 08). Fluid Frenzy's CPU readback lags a few frames (research 08). FluidNinja states that it is not deterministic and not replicated (research 06). In Godot, a compute readback blocks or arrives frames late (research 09).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 2.1 | Which gameplay effects? (multi-select) | Float, drag, currents; jets push and launch; skim and skip; wet grip and puddle drag | The first three | "Float, drag, currents, Jets push and launch, Skim and skip, Wet grip and puddle drag" |
| 2.2 | How is gameplay water computed deterministically? | Analytic + baked set pieces; analytic only; deterministic CPU fluid sim; decide after a spike | Analytic + baked set pieces | "Analytic + baked set pieces (Recommended)" |
| 2.3 | What do you like most about FluidNinja? (multi-select) | Live swirl from bodies; one field, many outputs; field follows the actor; presets + baking workflow | — | "One field, many outputs, Field follows the actor" |
| 2.4 | What should water look like? | Stylized with real depth; fully toon; realistic showcase | Stylized with real depth | "Stylized with real depth (Recommended)" |

**Reading.**

- **2.1** All four, wet grip and puddle drag included. Wet grip touches every line on a wet street, so it needs its own tuning, its own golden replays and a rule for leaderboards (round 3).
- **2.2** Two kinds of gameplay water: **authored shapes with fixed rules**, and **spills baked offline** into data the simulation samples on the tick. No fluid solver runs in the simulation.
- **2.3** The heart of the plugin is **one shared field that many outputs read**, in **a window that follows the action**. The presets and baking workflow was not picked as a favourite; baking still exists because 2.2 needs it for spills.
- **2.4** Readable shapes with real refraction and reflection.

**Agreed so far (provisional until sign-off):**

- **AQ-05** Gameplay effects of water: floating, drag and currents; jets that push and launch; skimming and skipping; wet grip and puddle drag.
- **AQ-06** Gameplay water is analytic (authored shapes, fixed rules) plus baked set pieces (spills simulated offline, sampled on the tick). The GPU field only decorates and never feeds the simulation.
- **AQ-07** The plugin's core is one shared fluid field with many readers, in a window that follows the action.
- **AQ-08** Look: stylized with real depth.

## Round 3: weather split, leaderboards, replay look, Deck

_Asked and answered 2026-12-02. Answers verbatim. All six research files had landed by the end of the round._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 3.1 | Who owns water lying on the ground: this plan or the weather plan? | Water owns the ground; weather owns the ground; one plugin for both; a shared surface-state layer | Water owns the ground | "One plugin for both" |
| 3.2 | How do leaderboards and wet ground fit together? | Authored wet spots only; wet is a modifier; dynamic, always live; looks wet, rides dry in ranked | Authored wet spots only | "Dynamic, always live but leaderboards are only for spots and spots have defined fixed weather and time states." |
| 3.3 | How exact must water look in replays and clips? | Same events, same feel; pixel-exact; record the clip live | Same events, same feel | "Same events, same feel (Recommended)" |
| 3.4 | What does the Steam Deck get? | Live field, small and cheap; painted trails, no solver; decide by measurement | Live field, small and cheap | "Live field, small and cheap (Recommended)" |

**Reading.**

- **3.1** The user chose against the recommendation: **weather and water are one plugin**, in one repository, with one shared field. This reaches into the [weather plan](../plans/README.md), which another session is writing today. This log records the decision; the weather log ([interview 20](20_weather_system.md)) must record it too. How the two plan folders are kept (side by side or merged) is asked in round 4.
- **3.2** Two rules in one answer. **Free roam:** wetness is dynamic and always live, with its grip effect. **Leaderboards:** only spot runs are ranked, and every spot has a **fixed, defined weather state and time of day**. A spot run therefore starts from a known water and wetness state, and everything after that (a tower spill, a hydrant) follows deterministically from the run. This is a new requirement on the spot definition (world spec §3) and on the replay header.
- **3.3** Replays re-feed recorded events into the field on simulation time. No field data is stored in a replay.
- **3.4** The Deck runs the same field, smaller and slower, with fewer readers.

**Agreed so far (provisional until sign-off):**

- **AQ-09** Weather and water are one plugin with one shared field.
- **AQ-10** Wetness and its grip effect are dynamic in free roam. Only spot runs are ranked. Each spot defines a fixed weather state and time of day, and a spot run starts from that state.
- **AQ-11** Replay look: same events, same feel. The field steps on simulation time and is rebuilt from recorded events; seeking runs a short warm-up. Replays carry no field data.
- **AQ-12** Deck tier: the live field at low resolution and a lower update rate, with fewer readers. Puddles reflect through reflection probes.

## Ideas written (2026-12-02)

About 110 ideas in six files (now [plans/weather/ideas](../plans/ideas) 08 to 13), from the six research files. The weather plan already holds the ideas for wet surfaces, rain puddles, wet grip, spot conditions and the repository (`WI-2xx`, `WI-4xx`, `WI-6xx`); the water ideas reference them and do not repeat them. Rounds 1 to 3 had already decided 21 ideas; they went straight into the ledgers.

## Round 4: the field

_Asked and answered 2026-12-02. Answers verbatim. For multi-select questions the rule was stated in the question: unpicked ideas are parked as "later" unless the notes say "discard"._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 4.1 | Accept the field's engineering baseline as one block (AQI-003, 006, 007, 008, 011, 016, 017, 022)? | Accept all; accept, plus a no-solver fallback (AQI-020); accept, but spike two back ends (AQI-018); one by one | Accept all | "Accept all (Recommended)" |
| 4.2 | Which field features go into the first version? (multi-select) | Fixed containers in an atlas (AQI-004, 005); wet memory (AQI-021); the field moves the street (AQI-023); mist and steam (AQI-024) | The first two | "Fixed containers in an atlas, Wet memory, Field moves the street, Mist and steam" |
| 4.3 | Which solver layers does the first version contain (AQI-013)? | Ripples + velocity, floods next; all three at once; ripples only first | Ripples + velocity, floods next | "All three at once" |
| 4.4 | Where does the ground height and obstacle map come from (AQI-014, 015)? | Baked offline only; baked + live capture; live capture only | Baked offline only | "Baked offline only (Recommended)" |

**Reading.**

- **4.1** The eight baseline ideas are accepted. The two add-ons that were offered and not taken (the no-solver floor tier AQI-020, the second back end AQI-018) are parked. They come back only if the field spike (AQI-516) shows that compute shaders fail or are too slow somewhere.
- **4.2** All four. Mist and steam only exist on the tiers with volumetric fog (render §3).
- **4.3** The user chose against the recommendation: **flood patches are in the first version**, so the water tower and hydrants work from the start. The bake pipeline (AQI-309) therefore also belongs to the first version. AQI-012 (two modes on one solver) describes the same thing and is merged into AQI-013.
- **4.4** One baked map. Moving things reach the field as disturbers. The live capture (AQI-015) is discarded for water; the weather plan decides its own WI-203.

**Agreed so far (provisional until sign-off):**

- **AQ-13** The field's baseline: a disturber list as the only body input, line splats, stir-only sources and speed gates, a passive look outside the window, flow detail mapping, compute shaders without native code, an anchor per view, and weather writing into the same field.
- **AQ-14** In the first version: fixed containers in an atlas, wet memory, the field moving street objects, and mist and steam on the tiers with volumetric fog.
- **AQ-15** The first version has all three solver layers: ripples, velocity, and shallow-water flood patches.
- **AQ-16** The ground height and obstacle map is baked offline, one map shared with the weather cover map. No live capture.

## Round 5: gameplay rules

_Asked and answered 2026-12-02. Answers verbatim. Unpicked ideas would have been parked as "later"; every option was picked._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 5.1 | Where do the deterministic water rules live (AQI-102)? | Rules in the game, data from the plugin; the plugin ships a rule library; everything in the game | Rules in the game, data from the plugin | "Rules in the game, data from the plugin (Recommended)" |
| 5.2 | Which parts of skim and skip? (multi-select) | Ragdoll skips; skip nudge (AQI-108); board skim with rider (AQI-109); props skip too | The first two | "Ragdoll skips, Skip nudge, Board skim with rider, Props skip too" |
| 5.3 | Which new water scoring events? (multi-select) | Skip chain; big splash (AQI-116, 117); carried and swept away (AQI-104, 115); jet launch | The first two | "Skip chain, Big splash, Carried and swept away, Jet launch" |
| 5.4 | Which water states and devices? (multi-select) | Valves and drains (AQI-119); learnable jet timing (AQI-106); wet bodies (AQI-118); soft landing in deep water (AQI-126) | Learnable jet timing, wet bodies | "Valves and drains, Learnable jet timing, Wet bodies, Soft landing in deep water" |

**Reading.**

- **5.1** The force and scoring code is game code (`game/sim/`, the native library). The plugin defines the data format for volumes, jets and baked spills, bakes them and draws them.
- **5.2** Everything skips: the ragdoll, the board with its rider, and props. Three ideas were added for what the options named and no idea covered: AQI-127 (props skip), AQI-128 (jet-launch special), AQI-129 (skip-chain special).
- **5.3** Four new scoring events. Each is a new entry in the specials catalogue (world §5) with a surcharge to be set, so each is a world-spec revision and part of a leaderboard epoch.
- **5.4** All four. **Soft landing changes the injury score** (interview 03 owns those rules): a deep-water landing breaks fewer bones. That revision is written with the task, not here.

**Agreed so far (provisional until sign-off):**

- **AQ-17** The water rules are game code. The plugin supplies the data format, the bake and the picture.
- **AQ-18** Skip and skim apply to the ragdoll, to the board with its rider and to props. One steer nudge at contact stretches a skip.
- **AQ-19** New scoring events: skip chain, big splash, carried and swept away, jet launch. All come from simulation events.
- **AQ-20** Valves and drains, learnable jet timing, wet bodies, and soft landings in deep water are in.

## Round 6: leftovers, new places, set pieces, underwater

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 6.1 | Gameplay leftovers: accept AQI-112, 122, 123; park AQI-114; discard AQI-120? | Agree as recommended; agree, but spill variants now; agree, but keep the edge pull; one by one | Agree as recommended | "Agree as recommended" |
| 6.2 | Which new water places should the world get? (multi-select) | Hilltop backyard pools (Z1); flood channel to the harbour; downtown rooftop pool (Z2); flooded construction pit (Z3) | Backyard pools, flood channel | "Flood channel to the harbour" |
| 6.3 | Which set pieces in the first version? (multi-select; unpicked are parked) | Water tower spill (AQI-317); breakable hydrants (AQI-318); timed jets and sprinklers (AQI-319); more things that spill (AQI-320) | Tower spill, hydrants | "Water tower spill, Breakable hydrants" |
| 6.4 | May the camera go underwater (AQI-211)? | Yes, with a waterline; no, always above; later | Yes, with a waterline | "Yes, with a waterline (Recommended)" |

**Reading.**

- **6.2** One new place: the **flood channel**. The three other places were written down as ideas AQI-219 to AQI-221 and are parked. Question 6.2 did not state the parking rule, so this is confirmed at sign-off. With no pool in the world yet, the pool container (AQI-205) and the full-or-drained pool have no place in the first version; valves and drains (AQ-20) then apply to the fountain and to a sluice on the channel.
- **6.3** The tower spill and breakable hydrants. Timed fountain jets and sprinklers are parked, so "learnable jet timing" (AQ-20) for now covers only the rule that a hydrant jet starts when it breaks; the fixed cycle arrives with AQI-319. Also confirmed at sign-off.
- **6.4** The camera can go under. The X-ray stencil stays untouched (AQI-212).

**Agreed so far (provisional until sign-off):**

- **AQ-21** Simulation wetness is coarse integers; four depth classes (film, puddle, wade, deep); each water rule ships with golden replays. Spill variants later. No edge pull.
- **AQ-22** The world gets a flood channel down to the harbour. Backyard pools, a rooftop pool and a flooded construction pit are parked.
- **AQ-23** Set pieces in the first version: the water tower spill and breakable hydrants. Timed jets, sprinklers and other spilling props later.
- **AQ-24** The camera can go underwater, with a waterline effect.

## Round 7: drawing baseline, surface extras, hero water, blood

_Asked and answered 2026-12-02. Answers verbatim. Unpicked ideas in the multi-select questions are parked as "later", as stated in the questions._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 7.1 | Accept the drawing baseline as one block (AQI-202, 203, 204, 206, 207, 208, 209 with probes and sky, 213, 216, 301, 302, 303, 305, 313, 314, 315, 322, 323)? | Accept all; accept, and keep the pool preset (AQI-205); one by one | Accept all | "Accept, and keep the pool preset" |
| 7.2 | Which surface extras in the first version? (multi-select) | Caustics (AQI-210); one planar reflection (AQI-209); sloshing props (AQI-214); dry lines (AQI-215) | Caustics | "Caustics, Sloshing props" |
| 7.3 | How are the big close-up moments drawn? | Baked sequences + particles; add a particle liquid now; field + particles only | Baked sequences + particles | "Baked sequences + particles (Recommended)" |
| 7.4 | Which other blood behaviours? (multi-select) | Pools under a resting body (AQI-403); slow-motion pool at the X-ray (AQI-404); blood in water (AQI-405); water washes blood (AQI-411) | Blood in water | "Slow-motion pool at the X-ray, Blood in water, Water washes blood" |

**Reading.**

- **7.1** The whole baseline, and the pool container too, so the plugin is ready for a pool before the world has one (AQ-22).
- **7.2** Caustics and sloshing props now. The planar reflection and dry lines are parked; reflections come from probes and the sky.
- **7.3** Hero moments are a baked sequence with slow-motion-safe blending plus ballistic spray. The particle liquid (AQI-307) is parked, and the hydrant (AQI-306) gets two of its three layers.
- **7.4** Three of four. The plain growing pool under a resting body is parked; the pool that appears is the slow-motion one at the X-ray.

**Agreed so far (provisional until sign-off):**

- **AQ-25** The drawing baseline of round 7 is accepted, with the pool container.
- **AQ-26** Caustics and sloshing props are in the first version. A planar reflection and dry lines later.
- **AQ-27** Hero water is baked sequences plus ballistic particles. A particle liquid later.
- **AQ-28** Blood: smears, a slow-motion pool at the X-ray, dye clouds in water, and water washing stains away. A plain pool under a resting body later.

## Round 8: blood setting, extras, tooling, spikes

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 8.1 | Accept the blood plumbing (AQI-402, 406, 412); what is the blood setting (AQI-407)? | On, with off and colour swap; on, with an off switch only; off by default; always on | On, with off and colour swap | "On, with off and colour swap (Recommended)" |
| 8.2 | Which extras in the first version? (multi-select; unpicked are parked) | Slow-motion splash beat (AQI-312); splashed pedestrians (AQI-321); spray from flood patches (AQI-304); loop baker (AQI-311) | Spray from flood patches | "Slow-motion splash beat, Splashed pedestrians, Spray from flood patches, Loop baker" |
| 8.3 | Accept the tooling and engineering block (AQI-503 to 514, 025, 212, 217)? | Accept all; accept a lean set (without 506 and 508); one by one | Accept all | "Accept all (Recommended)" |
| 8.4 | Which spikes run before the build? (multi-select) | Field spike (AQI-516); look spike (AQI-515); physics spike (AQI-125); bake round-trip spike (new) | The first three | "Field spike, Look spike, Physics spike, Bake round-trip spike" |

**Reading.**

- **8.1** Blood is on by default, with an off switch and a second colour. A ratings check comes before shipping.
- **8.2** All four. **The slow-motion splash beat changes L-05**, where only a fracture triggers slow motion (core spec). **Splashed pedestrians** need a pedestrian reaction and a small score, which belong to the world and scoring specs.
- **8.3** The whole block.
- **8.4** Four spikes. The bake round-trip spike was new in the question and is now AQI-517.

**Agreed so far (provisional until sign-off):**

- **AQ-29** Blood plumbing: a bleed event from the injury system, a stain layer that lasts for the run, stains on body parts. Blood is on by default, with off and a colour swap.
- **AQ-30** In the first version: a slow-motion beat for big splashes, splashed pedestrians, spray thrown by flood patches, and a loop baker.
- **AQ-31** The tooling and engineering block of round 8 is accepted in full.
- **AQ-32** Four spikes run before the build: field, look, physics and bake round-trip.

## Round 9: staging, plan folders, confirmations, revisions

_Asked and answered 2026-12-02. Answers verbatim. After round 8 no idea was left undecided._

**Facts used.** The weather plan has `stage 1` (time, sky, atmosphere; ships in v1, WX-03), `stage 2` (weather; switched on after v1, WX-02) and `game` (game code that reads the plugin; after v1 with stage 2).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 9.1 | When does the water work land? | A v1 slice, the rest after; everything in v1; everything after v1 | A v1 slice, the rest after | "Everything in v1" |
| 9.2 | How are the two plans kept? | Two folders, cross-referenced; merge water into weather; a new shared folder | Two folders, cross-referenced | "Merge water into weather" |
| 9.3 | Confirm two readings of round 6: (a) the unpicked places are parked, not discarded; (b) only hydrant jets exist for now, the fountain has no launching jets | Both right; fountain jets now; discard the parked places; fountain jets now, places dropped | — | "Fountain jets now" |
| 9.4 | When are the game-plan specs edited? | List now, edit with the tasks; edit the specs now; only list them | List now, edit with the tasks | "List now, edit with the tasks (Recommended)" |

**Reading.**

- **9.1** The user chose against the recommendation: **the whole first version of water ships in the game's v1.** Wet ground then exists in v1 without rain, from splash zones, puddles, spills and wet bodies. That needs four pieces the weather plan has in `stage 2` or `game` (after v1): the wet-surface include and its global values (WI-206, WI-207), the slow surface state (WI-002), the wet-grip table (WI-401) and the spot condition (WI-412). Whether those move into v1 is asked at sign-off, because it changes WX-02.
- **9.2** The user chose against the recommendation: **the water plan moves into `docs/plans/weather/`** and continues there as one plan. The move is logged below under "The merge".
- **9.3** (a) stands: backyard pools, the rooftop pool and the flooded pit are parked. (b) is corrected: **the plaza fountain gets its timed, launching jets in the first version.** Lawn sprinklers stay parked. AQI-319 is split accordingly.
- **9.4** The plan keeps a list of pending game-plan revisions. Each is written into its spec and its owning interview when the task that needs it starts.

**Agreed so far (provisional until sign-off):**

- **AQ-33** The whole first version of water ships in the game's v1.
- **AQ-34** The water plan is merged into the weather plan folder.
- **AQ-35** The plaza fountain has timed, launching jets in the first version. Sprinklers, backyard pools, a rooftop pool and a flooded pit are parked.
- **AQ-36** Game-plan revisions are listed in the plan and written into the specs with the task that needs them.

## Round 10: sign-off

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 10.1 | Water is in v1, but the weather plan builds wet ground after v1 (WT-013, WT-014, WT-022, WT-023). How does water get wet ground in v1? | Pull those pieces into v1; water builds its own for v1; wet ground waits for stage 2 | Pull those pieces into v1 | "Wet ground waits for stage 2" |
| 10.2 | Sign off the water concept? | Sign off; sign off, tasks later; changes needed | Sign off | "Sign off (Recommended)" |

**Reading.** v1 water ships without wet grip, puddles, wet trails, wet bodies and splashed pedestrians. They arrive after v1 with rain, and WX-02 stays as it is. Everything else in the water plan is in v1 (AQ-33).

- **AQ-37** Wet ground waits for weather stage 2: AQI-021, 022, 110, 111, 112, 118, 207, 208, 313, 314, 321, 322 land after v1.
- **AQ-38** The water concept is signed off (2026-12-02).

## The merge (2026-12-03)

Done as decided in 9.2 (AQ-34). No idea id, decision id or task id changed.

| Was (`docs/plans/water/`) | Is (`docs/plans/weather/`) |
|---|---|
| `research/01_fluidninja.md` | `research/06_fluidninja.md` |
| `research/02_unreal_fab_water.md` | `research/07_unreal_fab_water.md` |
| `research/03_unity_water.md` | `research/08_unity_water.md` |
| `research/04_godot_ecosystem_and_engine.md` | `research/09_godot_water_and_engine.md` |
| `research/05_techniques_and_talks.md` | `research/10_water_techniques_and_talks.md` |
| `research/06_water_in_games_design.md` | `research/11_water_in_games_design.md` |
| `ideas/01_field_core.md` | `ideas/08_water_field_core.md` |
| `ideas/02_gameplay_water.md` | `ideas/09_water_gameplay.md` |
| `ideas/03_surfaces_and_bodies.md` | `ideas/10_water_surfaces_and_bodies.md` |
| `ideas/04_events_and_effects.md` | `ideas/11_water_events_and_effects.md` |
| `ideas/05_blood_and_viscous.md` | `ideas/12_blood_and_viscous.md` |
| `ideas/06_plugin_and_tooling.md` | `ideas/13_water_plugin_and_tooling.md` |
| `ACCEPTED.md`, `DISCARDED.md` | A "Water (interview 21)" section in the weather plan's `ACCEPTED.md` and `DISCARDED.md` |
| `README.md` | Water sections in the weather plan's `README.md` |

- **Research ids were renumbered**, because the weather plan already had research 01 to 05: water `R01` to `R06` became `R06` to `R11`, in the same order. The "From" column of the water idea files was updated. This is the one exception to "ids are never renumbered", and it happened before any task was started.
- **Tasks use the weather plan's ids and format.** The `AQT-` prefix that the first water README announced was never used; the water tasks are `WT-031` to `WT-064`.
- The folder `docs/plans/water/` no longer exists.

## Applied edits

_2026-12-02 and 2026-12-03._

- `plans/weather/research/`: six water research files (06 to 11).
- `plans/weather/ideas/`: six water idea files (08 to 13), 127 ideas: 110 accepted, 12 parked for later, 4 discarded, 1 merged. Every row carries its final status.
- `plans/weather/ACCEPTED.md`: two new "When" values (`water`, `water game`) and a water section with 122 rows. `plans/weather/DISCARDED.md`: a water section with 5 rows and the options that were turned down.
- `plans/weather/tasks/`: 34 tasks, `WT-031` to `WT-064`: 16 `water` (plugin, v1), 16 `water game` (this repo, v1), and WT-063 (`stage 2`) and WT-064 (`game`) for wet ground after v1. Every accepted idea names at least one task.
- `plans/weather/README.md`: the title, "Water in short", risks 6 to 12, the ids, the research, idea and task tables, the order for water, and "Pending game-plan revisions for water".
- `interviews/README.md`: row 21. [Interview 20](20_weather_system.md): a note that water is part of the same plugin.
- No repo task tooling was used. No game-plan spec was edited (AQ-36); the pending revisions are listed in the plan README.

**Not asked, for the user to confirm:**

- **Wet ground left behind by v1 water.** With AQ-37, a hydrant or the tower spill leaves no wet street in v1. It is listed as risk 11 in the plan README.
- **WT-038 and WT-012 share one baker.** The ground map (water, v1) and the cover map (weather, stage 2) are one bake with two readers; whichever task runs first builds it. WT-012 itself was not edited.
- **WT-055 holds the water state of a spot on its own** until the weather plan's spot condition (WT-022, after v1) exists and takes it in.
- **The surcharges of the five new specials** are not set. They come from the physics spike (WT-033) and are decided with the world-spec revision.

## Note from interview 23 (2026-12-03)

[Interview 23](23_overcast_technical.md) revisions R1 and R2 changed two decisions of this log:

- **AQ-17** The generic water rules are no longer game code. Water volumes, jets, spills and valves are plug-and-play rules in Overcast, for any Godot physics server; game-only rules (skip, splash scores, specials) build on the plugin's extension API (TQ-11).
- **AQ-31** "GDScript and shaders only" no longer holds for those rules: they are a C++ GDExtension inside Overcast (TQ-13). The field, the surfaces and the tools stay GDScript and compute shaders.

## Note from interview 24 (2026-12-03)

[Interview 24](24_stack_and_layout.md) revision R2 changed the tiers:

- **AQ-12** stands in substance: the Deck runs the live field at low resolution and a lower rate. That tier is now called **Low**; there is no Deck tier (RQ-39).

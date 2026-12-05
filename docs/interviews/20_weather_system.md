# 20 · Weather system

Decision log for the weather plan in [plans/weather](../plans/README.md). `WX-xx` IDs refer to this log. Ideas are `WI-nnn` and live in `plans/weather/ideas/`.

**The user's brief (2026-12-02):** conceptualise a full dynamic weather system. The user likes "Ultra Dynamic Weather" for Unreal Engine; other and more modern systems on the Fab store, the Unity Asset Store and the wider web are to be explored for ideas. The result is a plugin installed into `game/addons/`, developed in a new repository under ``. Ideas come from research; ideas become tasks. The repo's task tooling is not used for this plan.

**Starting point in the game plan:** A-04 says there is no weather in v1 (interview 08). The sky is undecided (PL-sky-weather, interview 14; PLG-16). Both stand until a round here changes them.

## Round 1: foundations

_Asked and answered 2026-12-02, while the research was still running. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 1.1 | May weather change the physics simulation? Options: opt-in per mode; look and sound only; always affects physics | Opt-in per mode | "Always affects physics" |
| 1.2 | When does weather reach the game, given A-04? Options: visual weather in v1; plugin now, game after v1; full weather in v1 | Visual weather in v1 | "Plugin now, game after v1" |
| 1.3 | What does the plugin own? Options: sky, time and weather; weather only; weather and clouds | Sky, time and weather | "Sky, time and weather (Recommended)" |
| 1.4 | Who is the plugin for? Options: our game first, reusable; public product from day one; only for this game | Our game first, reusable | "Our game first, reusable (Recommended)" |

**Reading 1.1:** the user went past the recommendation. Weather is a physics input in every mode, not a mood layer. So the weather state the simulation reads must be deterministic, recorded in replays and part of what makes a leaderboard run fair. Round 2 asks how.

**Reading 1.2 with 1.3:** weather itself waits until after v1, so A-04 stands. But the plugin also owns the sky and the time of day, and v1 needs those (host-task). Round 2 asks whether the plugin's sky and time part ships in v1.

## Round 2: what round 1 means for v1, leaderboards and physics

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 2.1 | Does the plugin's sky and time part ship in v1? Options: yes, staged plugin; no, v1 uses a stopgap sky; decide after a look spike | Yes, staged plugin | "Yes, staged plugin (Recommended)" |
| 2.2 | How does a leaderboard stay fair when weather affects physics? Options: world weather from the date; spot runs pin the weather; boards per condition; any weather, one board | World weather from the date | "leaderboards are only for "spots" and those can hard code the weather." |
| 2.3 | Which physics effects? (multi-select) Surface grip; wind forces; lightning strikes; world hazards | — | "Surface grip,Wind forces,Lightning strikes,World hazards" (all four) |
| 2.4 | How wild may the weather get? Options: grounded plus rare extremes; grounded only; slapstick disasters | Grounded plus rare extremes | "Grounded plus rare extremes (Recommended)" |

**Reading 2.1:** the plugin has two stages. Stage 1 (time of day, sun, moon, sky, clouds) ships in v1, replaces the PLG-16 comparison and unblocks host-task. Stage 2 (weather) is switched on after v1. Interview 14 and host-task need a logged revision for this; it is listed under follow-ups, not edited yet.

**Reading 2.2:** the user's own answer. Leaderboards exist only for spots, so a spot run uses weather that is fixed for that spot. Free skating can have any weather, because it is never ranked. Open details for a later round: who fixes a spot's weather and whether it ever rotates.

## Round 3: the weather in the world

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 3.1 | How is a spot's weather fixed? Options: authored per spot; rotates with the weekly board; always calm and dry | Authored per spot | "Authored per spot (Recommended)" |
| 3.2 | In free skating, who decides the weather? Options: world runs, player can override; world runs, no control; player picks, nothing runs | World runs, player can override | "World runs, no control" |
| 3.3 | Does weather differ inside the district? Options: one weather, local modifiers; one weather everywhere; moving weather cells | One weather, local modifiers | "One weather, local modifiers (Recommended)" |
| 3.4 | Seasons and a calendar? Options: design for it, build later; full seasons in stage 2; no seasons | Design for it, build later | "Design for it, build later (Recommended)" |

**Reading 3.1:** each spot has one authored condition (weather, wind, wetness, time of day). The daily challenge may override it through its modifier, on its own daily board.

**Reading 3.2:** the user went past the recommendation. In free skating the weather belongs to the world: there is no weather picker and no freeze for the player. This differs from the time of day, which has a picker and a freeze (A-04). Whether the time picker stays, and whether a developer-only weather control exists for testing and clips, is asked later.

## Round 4: plugin boundaries

_Asked and answered 2026-12-02. Answers verbatim._ Background from the specs: physics §6.1 rule 1 ("GDScript may only feed integers, quantised values and data constants into the simulation"); infra §1.1 (`sim/` references only simulation data and the authoring components; presentation never feeds the simulation); audio spec (buses, about 24 voices).

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 4.1 | Where does the authoritative weather state live? Options: plugin core with a sim adapter; the game simulation owns it; a native core in the plugin | Plugin core, sim adapter | "Plugin core, sim adapter (Recommended)" |
| 4.2 | Who owns weather sound? Options: plugin emits, game plays; plugin plays everything; game only | Plugin emits, game plays | "Plugin emits, game plays (Recommended)" |
| 4.3 | Which renderers? Options: Forward+ only; Forward+ and Mobile; all three | Forward+ only | "Forward+ only (Recommended)" |
| 4.4 | Which parts of the game react to weather? (multi-select) Pedestrians and traffic; the skater; props and set dressing; phone, clips and score | — | "Pedestrians and traffic,The skater,Props and set dressing,Phone, clips and score" (all four) |

**Reading 4.1:** the plugin has a deterministic core (seed and tick in, quantised state out, integer maths only, no engine time) and a presentation side that reads the same state. In the game, one adapter in `game/sim/weather/` is the only code that reads the core and hands values to native physics. This needs a new boundary rule for `addons/` in the layer lint (a follow-up, not edited here).

## Round 5: the world clock and replays

_Asked and answered 2026-12-02, after research 01 (Unreal) landed. Answers verbatim._ Research note given with 5.1: no store product computes weather as a pure function of seed and time.

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 5.1 | Where does the free-skating schedule come from? Options: shared by date; per save; per session | Shared by date | "Shared by date (Recommended)" |
| 5.2 | How fast does weather change? Options: brisk spells (5 to 15 real minutes); one weather per game day; real-time slow | Brisk spells | "Brisk spells (Recommended)" |
| 5.3 | How exactly must a replay or clip reproduce the look? Options: exact events, similar drops; frame-exact everything; state only | Exact events, similar drops | "State only" |
| 5.4 | What happens to the sandbox time picker and freeze (A-04)? Options: keep the time picker; world owns time too; control only in clip tools | Keep the time picker | "World owns time too" |

**Reading 5.3:** the user chose less than the recommendation. A replay restores the weather values only. What the physics reads (grip, wind, strikes) is exact, because the simulation replays it. The visuals of a lightning bolt, a gust or the rain drops may differ from the original run.

**Reading 5.4:** the user went past the recommendation. The time picker and the freeze are removed from the plan. Time of day runs by itself and comes from the same world clock as the weather, so every player sees the same sky at the same real moment. This revises A-04 (interview 08) and host-task W2 (follow-up, not edited yet). Spot runs keep their authored time of day and weather (3.1). Developer tools may still force both.

## Research and ideas (2026-12-02)

Four research files were written by research agents: [01 Unreal and Fab](../plans/research/01_unreal_fab.md), [02 Unity](../plans/research/02_unity_asset_store.md), [03 Godot](../plans/research/03_godot_ecosystem.md), [04 games and techniques](../plans/research/04_games_and_techniques.md). Nothing was installed, bought or run. From them, 139 ideas (`WI-nnn`) were written into [plans/weather/ideas/](../plans/ideas). The rounds from 6 on work through those ideas; each outcome goes to `ACCEPTED.md` or `DISCARDED.md`.

Findings that shaped the questions:

- No product on any store computes weather as a pure function of seed and time. All of them advance by frame time.
- No skate game ships dynamic weather. Games that make weather fun for physics give it an upside and a clear rule (R04 §3, §6.3).
- `StandardMaterial3D` cannot read global shader values, so wet surfaces need more than one method (R03 §3.6).
- Changing the sky every frame re-renders its ambient light every frame (R03 §3.1).
- Nobody publishes Steam Deck costs; every cost has to be measured by us.

## Round 6: the weather model

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 6.1 | How is the weather state modelled (WI-001, WI-002, WI-005 to WI-007)? Options: small state plus surface state; weight per preset; both layers | Small state plus surface state | "Both layers" |
| 6.2 | What happens to moving storm cells (WI-021)? Options: later, as a rare event; discard; build it in stage 2 | Later, as a rare event | "Later, as a rare event (Recommended)" |
| 6.3 | Which extra weather types are in the first weather version (multi-select; unpicked are parked)? Snow and frost; heat wave; hail; haze, smog and dust | — | "Snow and frost,Heat wave,Haze, smog and dust" |
| 6.4 | Which core extras (multi-select; unpicked are discarded)? Game-defined values (WI-019); ambience layer (WI-020); rain-to-snow shift (WI-014); real-world weather (WI-022) | — | "Game-defined values (WI-019),Ambience layer (WI-020),Rain-to-snow shift (WI-014)" |

**Reading 6.1:** the user went past the recommendation. Preset weights are the top layer, for art and effects. The small state (cloud, fog, wind, rain, snow, dust, thunder, plus the surface state) is derived from the weights and is the only thing physics and shaders read.

**Reading 6.3:** the base set is clear, partly cloudy, overcast, rain (drizzle to heavy), thunderstorm, fog and gale. The first weather version adds snow and frost, a heat wave, and haze, smog and dust. Hail is parked.

## Round 7: sky and atmosphere (stage 1)

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 7.1 | Which cloud technique (WI-104, WI-105, WI-108)? Options: layered 2D on every preset; 2D plus ray-marched on Ultra; decide in the look spike | Layered 2D on every preset | "Spawn a sonnet agent to figure out what cloud techniques exist. The GTA6 ones are extremely beautiful for example and I think we can learn a lot from them." |
| 7.2 | How are sun, moon and the sky's look defined (WI-101, WI-102, WI-103, WI-112, WI-116)? Options: stylized and authored; real astronomy; stylized path with gradient looks | Stylized and authored | "Stylized and authored (Recommended)" |
| 7.3 | Which sky extras (multi-select; unpicked are discarded)? Cloud shadows (WI-107); rare sky events (WI-113); local fog volumes (WI-110); inside look (WI-118) | — | "Cloud shadows (WI-107),Local fog volumes (WI-110),Inside look (WI-118)" |
| 7.4 | A look spike before stage 1 (WI-616)? Options: yes, spike first; no spike, build stage 1; keep PLG-16 as well | Yes, spike first | "No spike, build stage 1" |

**Reading 7.1:** not decided. The user asked for more research first: a sonnet agent maps the cloud techniques, with the GTA 6 clouds as a reference. It writes [research 05](../plans/research/05_cloud_techniques.md). The cloud question is asked again in a later round.

**Reading 7.4:** the user went past the recommendation. There is no look spike; stage 1 is built directly and the look is tuned inside it. PLG-16 (the comparison of existing sky addons) is replaced by stage 1 (WX-03); closing it is a follow-up.

## Round 8: rain, wet surfaces and cover (stage 2)

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 8.1 | How do surfaces get wet (WI-206 to WI-210, WI-224)? Options: three methods together; include only; spike the screen-space pass | Three methods together | "Spike the screen-space pass" |
| 8.2 | How does the plugin know what is under cover (WI-202 to WI-205)? Options: baked map plus volumes; baked map, volumes and live capture; volumes only | Baked map plus volumes | "Baked map, volumes and live capture" |
| 8.3 | How is falling rain and snow drawn (WI-201, WI-213, WI-223)? Options: stateless streaks, particles on top; stateless streaks only; engine particles everywhere | Stateless streaks, particles on top | "Stateless streaks, particles on top (Recommended)" |
| 8.4 | Which rain details (multi-select; unpicked are discarded)? Slow-motion rain (WI-217); lens drops (WI-216); drips and streaks (WI-214, WI-215); wakes and trails (WI-212, WI-222) | — | "Slow-motion rain (WI-217),Lens drops (WI-216),Drips and streaks (WI-214, WI-215),Wakes and trails (WI-212, WI-222)" (all four) |

**Reading 8.1:** the user went past the recommendation. A full-screen wetness pass that needs no material edits is spiked first. Research 03 expects it cannot change how a surface was lit under Forward+; the spike decides. The three-method path (include, decals, registry) is the fallback and is built in full only if the spike fails.

**Reading 8.2:** the user chose the larger option: the live capture is built too, for moving cover. It is visual only.

## Round 9: wind, lightning and physics

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 9.1 | How does lightning choose its target, and what does a hit do (WI-406 to WI-409)? Options: attractors, a tell, a payout; anywhere, with a tell; only at authored set pieces | Attractors, a tell, a payout | "Attractors, a tell, a payout (Recommended)" |
| 9.2 | What does the wind push (WI-404, WI-303, WI-416)? Options: ragdolls, air time, light props; everything, always; ragdolls and props only | Ragdolls, air time, light props | "Ragdolls, air time, light props (Recommended)" |
| 9.3 | Which weather toys (multi-select; unpicked are discarded)? Puddle slide (WI-402); whirlwind (WI-405); soft landings (WI-418); umbrella lift (WI-417) | — | "Puddle slide (WI-402)" |
| 9.4 | Which rule keeps bad weather welcome (WI-414, WI-415)? Options: short, rarer, with an upside; upside plus a sunny switch; fully natural mix | Short, rarer, with an upside | "Short, rarer, with an upside (Recommended)" |

**Reading 9.2:** wind pushes the ragdoll, the skater while airborne, and light props. A skater rolling on the ground only feels a small speed change. A physics spike comes first (WI-416).

## Research 5: cloud techniques (2026-12-02)

Asked for by the user in 7.1. A sonnet agent wrote [research 05](../plans/research/05_cloud_techniques.md). It could not read most slide decks, and no cost was measured on a Steam Deck; its Deck cost classes are estimates.

- **GTA 6:** Rockstar has named no technique. Through Game Informer it described the result: cloudscapes that roll across the map, local storms you can see from far away, puddles that stay, hurricanes, lightning that lights the clouds. "Evolved from Red Dead Redemption 2" is a second-hand report of an analysis.
- **The lesson that carries over** is the data design: one cloud map, a pure function of time and seed, feeds the sky, the shadows, the fog, the rain and the ambient light (WI-125).
- **Ray-marched clouds** cost about 2 ms on a PS4 in Horizon with heavy tricks. In Godot they need a compute pass with history, and a few warm-up frames after a replay seek.
- **Packages:** A, layered 2D clouds with baked lighting (cheapest, exact when seeking). B, A plus a few hero cloud meshes or lit sprites for sunsets and storm anvils. C, A plus a low-step ray-march as a desktop extra. D, baked panoramas that can be relit. The agent recommends A on every preset, B from Medium up, C only after a test.

## Round 10: clouds, player features, tools, options

_Asked and answered 2026-12-02, after research 05. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 10.1 | Which cloud package (WI-104, WI-105, WI-125 to WI-128)? Options: 2D layer plus hero clouds; also ray-marched on Ultra; ray-marched as the main look; 2D layer only | 2D layer plus hero clouds | "Ray-marched only, we can tinker with the performance eventually. No 2d fallback." |
| 10.2 | Which player-facing features (multi-select; unpicked are discarded)? Storm announcements (WI-509); weather challenges (WI-511); re-weather a clip (WI-507); guiding wind (WI-308) | — | "Storm announcements (WI-509),Guiding wind (WI-308)" |
| 10.3 | Which editor and developer tools (multi-select; unpicked are discarded)? Editor preview (WI-604); debug panel (WI-607); settings levels and configs (WI-605, WI-606); no-code mapping table (WI-608) | — | "Editor preview (WI-604),Debug panel (WI-607),Settings levels and configs (WI-605, WI-606),No-code mapping table (WI-608)" (all four) |
| 10.4 | Which accessibility and picture options (WI-115, WI-419, WI-420, WI-508)? Options: full set; limiter and soft lightning only; full set, fog may blind | Full set | "Full set (Recommended)" |

**Reading 10.1:** the user's own answer, past every option. Clouds are ray-marched volumetric clouds on every preset, the Deck included. There is no 2D layer and no fallback tier. Performance is tuned later.

- **Open risk, not resolved here:** stage 1 ships in v1, and v1 must hold 60 fps on the Deck with a GPU frame of 14 ms or less (V-05, render §3, AC-RND-04). The only published figure is about 2 ms on a PS4 after heavy optimisation (R04, R05); nothing was measured on a Deck. The cloud task measures the cost on the Deck profile early and reports it. If the budget does not hold, the question comes back to the user; no fallback is built in advance.
- Ray-marching with history needs a few warm-up frames after a replay seek. That fits 5.3 ("state only").
- In Godot it needs a compute pass (`CompositorEffect`), because a sky shader cannot read the previous frame (R05 §5).

## Round 11: name, shape, sign-off

_Asked and answered 2026-12-02. Answers verbatim._

| # | Question | Recommendation | Answer |
|---|---|---|---|
| 11.1 | What is the plugin called? Options: Almanac; Weathervane; Overcast | Almanac | "Overcast" |
| 11.2 | How does a project put the plugin into a level (WI-617)? Options: rig node, optional autoload; autoload only; both, equal | Rig node, optional autoload | "Rig node, optional autoload (Recommended)" |
| 11.3 | Sign-off for the remaining technical ideas, as listed in the question (accept the core, sky, surface, wind and plugin plumbing; park WI-220, WI-304, WI-307, WI-309; merge WI-218 into WI-503; WI-208 only if the wet-surface spike fails)? Options: sign off as recommended; accept all now, nothing later; go through them with me | Sign off as recommended | "Sign off as recommended" |
| 11.4 | What happens to the game-plan rules these decisions change? Options: list as follow-ups only; edit specs and interviews now; leave the game plan alone | List as follow-ups only | "Edit specs and interviews now" |

**Reading 11.1:** the plugin is **Overcast**: repository `godot-overcast`, folder `game/addons/overcast/`, shader prefix `overcast_`. These names are frozen.

## Agreed decisions

| ID | Decision | From |
|---|---|---|
| WX-01 | **Weather always affects physics:** surface grip, wind forces, lightning strikes and world hazards, in every mode. All of it is deterministic and exact in replays | 1.1, 2.3 |
| WX-02 | **Weather reaches the game after v1.** A-04's "no weather in v1" stands. The plugin is built alongside v1 | 1.2 |
| WX-03 | **The plugin owns the sky, the time of day and the weather, in two stages.** Stage 1 (time, sun, moon, sky, clouds, fog) ships in v1, replaces PLG-16 and unblocks host-task. Stage 2 (weather) is switched on after v1. There is no look spike; the look is tuned inside stage 1 | 1.3, 2.1, 7.4 |
| WX-04 | **Our game first, reusable:** a generic core with no game code, in its own repository; game-specific parts stay in the game. The plugin is called **Overcast** | 1.4, 11.1 |
| WX-05 | **Leaderboards exist only for spots, and each spot has one authored condition** (weather, wind, wetness, time of day). The daily challenge may replace it through its modifier, on the daily board | 2.2, 3.1 |
| WX-06 | **Tone: grounded city weather plus rare extremes.** Bad weather is short, rarer than mild weather, and always pays (view boosts, gags). No "always sunny" switch | 2.4, 9.4 |
| WX-07 | **The world owns the weather and the time of day.** No weather picker, no time picker, no freeze for the player. Developer tools may force both. This revises A-04 | 3.2, 5.4 |
| WX-08 | **One weather for the district, with authored local modifiers** (cover, wind zones, fog volumes). A storm cell that crosses the district is parked as a later rare event | 3.3, 6.2 |
| WX-09 | **Season and temperature are inputs of the model from the start;** a calendar comes later | 3.4 |
| WX-10 | **The authoritative weather state is a deterministic core in the plugin:** seed and tick in, quantised state out, integer maths only. One adapter in `game/sim/weather/` is the only game code that reads it for physics | 4.1 |
| WX-11 | **Audio:** the plugin emits values and events, the game's audio system plays them; a simple default player ships with the plugin | 4.2 |
| WX-12 | **Forward+ only,** Godot 4.7, Windows, macOS, Linux and the Steam Deck. GDScript and shaders, no native code | 4.3, 11.3 |
| WX-13 | **The game reacts:** pedestrians and traffic (deterministic), the skater, set dressing, a phone forecast with storm announcements, weather on clips with view boosts, a guiding-wind option | 4.4, 10.2 |
| WX-14 | **A shared world clock:** time of day and weather come from the UTC date and a fixed seed, the same for every player, computed offline on the player's own clock. No weather sync is needed in multiplayer | 5.1, 5.4, 11.3 |
| WX-15 | **Pacing:** spells of about 5 to 15 real minutes with transitions of a minute or two | 5.2 |
| WX-16 | **A replay restores the weather values only.** Physics inputs are exact; bolts, gusts and drops may look different | 5.3 |
| WX-17 | **The model has two layers:** preset weights on top, a small continuous state plus a slow surface state underneath. Presets carry schedule data; games can declare their own values; an ambience layer runs beside the weather | 6.1, 6.4 |
| WX-18 | **First weather version:** clear, partly cloudy, overcast, rain (drizzle to heavy), thunderstorm, fog, gale, snow and frost, heat wave, and haze, smog and dust. Hail is parked | 6.3 |
| WX-19 | **Sky look:** stylized and authored at key times with seeded variants; weather tints it; moon phases and stars from the day index; no real astronomy. Cloud shadows, local fog volumes and an inside look are in; rare sky events are out | 7.2, 7.3 |
| WX-20 | **Clouds are ray-marched volumetric clouds on every preset, with no 2D fallback.** One cloud map feeds sky, shadows, fog, rain and ambient light. Performance is tuned later; the Deck budget is an open risk (reading 10.1) | 10.1 |
| WX-21 | **Wet surfaces: a screen-space pass is spiked first.** The include, puddle decals and a material registry are the fallback | 8.1 |
| WX-22 | **Cover:** a baked top-down map of the district, hand-placed volumes, and a live capture for moving cover. Physics reads only the baked and authored data | 8.2 |
| WX-23 | **Rain and snow are stateless streaks on every preset,** with engine particles on top for High and Ultra. Slow-motion rain, lens drops, drips, streaks, wakes and trails are in | 8.3, 8.4 |
| WX-24 | **Lightning:** authored attractors on a seeded schedule, a spark tell, a launch with its own X-ray moment and a view boost, a cooldown | 9.1 |
| WX-25 | **Wind pushes ragdolls, the airborne skater and light props.** A physics spike comes first. The puddle slide is in; whirlwind, soft landings and umbrella lift are out | 9.2, 9.3 |
| WX-26 | **Tools and options:** editor preview, debug panel, settings levels, configurations, a no-code mapping table. A flash limiter, soft lightning, screen rain off, thunder volume and a visibility floor; no option changes physics | 10.3, 10.4 |
| WX-27 | **Shape:** a plain state object, wrapped by a rig node in the level; an autoload is optional | 11.2 |

## Sign-off

_2026-12-02._ The remaining ideas were shown in the question tool (11.3). Answer: **"Sign off as recommended"**. Every idea now has a final status in `plans/weather/ACCEPTED.md` or `plans/weather/DISCARDED.md`.

## Applied edits

_2026-12-02._
- `plans/weather/`: README, five research files, seven idea files (143 ideas), `ACCEPTED.md` (127 rows), `DISCARDED.md` (16 rows), 30 tasks (`WT-001` to `WT-030`). No repo task tooling was used for them.
- After 11.4 ("Edit specs and interviews now"), by hand: [interview 08]() R1, [interview 14]() R9, render spec §2 and §3, host-task (prerequisite, W1, W2; still `blocked`), PLG-16 (superseded), `plans/plugins/README.md`, `plans/plugins/sky-weather/README.md`, the interviews README row. The task-doc lint (0 errors) and the board check were run afterwards; the board was not regenerated because no status or title changed.

**Assumption, not asked:** stage 1 varies cloud cover and fog in v1 as sky moods with no rain and no physics. It is written in the weather README for the user to confirm.

**Follow-ups, not edited:** listed in the weather README under "What changed in the game plan".

## Note from interview 21 (2026-12-03)

[Interview 21](21_water_system.md) decided that **water is part of the same plugin** (AQ-09) and that the water plan lives in `plans/weather/` (AQ-34). For this log that means:

- No `WX-` decision changed. WX-02 stands: wet ground (wet grip, puddles, trails) stays after v1, also for water (AQ-37).
- The plan folder gained water research (06 to 11), water ideas (08 to 13, `AQI-` ids), a water section in each ledger and the tasks WT-031 to WT-064.
- Three weather tasks have a water neighbour to be aware of: WT-012 shares its baker with WT-038 (the ground map), WT-014's ripple and trail textures are replaced by the shared field when WT-063 lands, and WT-022's spot condition takes in the water state that WT-055 defines.

## Note from interview 22 (2026-12-03)

[Interview 22](22_fluid_field_gas.md) widened the shared field to gas and fire. For this log that means:

- WX-10, WX-14 and WX-20 stand. The cloud map's shapes now come from loops baked with our own fluid solver (FQ-04, WT-065).
- WX-23 stands: rain and snow stay stateless streaks.
- Steam no longer depends only on fog volumes: gas containers draw it on every preset (FQ-01).

## Note from interview 23 (2026-12-03)

[Interview 23](23_overcast_technical.md) revisions R1 and R2 changed one decision of this log:

- **WX-12** "no native code" no longer holds for one module. Overcast's environment physics rules are a C++ GDExtension with binaries for Windows, macOS and Linux (TQ-13). The sky, clouds and weather stay GDScript and shaders.

## Note from interview 24 (2026-12-03)

[Interview 24](24_stack_and_layout.md) revision R2 changed one decision of this log:

- **WX-27** "an autoload is optional" no longer holds. `Rheo` is an always-on engine singleton, a thin access point for game code with no state of its own; the rig node in the level stays the owner of the modules (RQ-38).

## Revision R1 from WT-002: free roam on a saved game clock (2026-12-03)

Asked in the WT-002 session; relayed verbatim.

- The user, on the briefing: "1. Free roam should have a persistent faster time and not read the players utc real clock if that is what you meant." Also: "2. A spot is perfectly fine configured." and "3. Replays are also very fine this way."
- Then asked "Keep free roam on a saved game clock, with a time sync at multiplayer join?" (options "Yes, saved clock" / "Use shared UTC"), with the trade-off explained: a saved clock needs the host to send one start time (world ms) when a player joins; UTC needed none. Answer: "Yes, saved clock".

**WX-14 is revised:** free roam runs on a persistent game clock that the game saves and that may run faster than real time, not on the player's UTC clock. Weather stays a pure function of the seed and the world time. In multiplayer, the host sends one start time (world ms) at join, and peers derive world time from the shared session tick through `ticks_to_world_ms`; there is still no weather sync after that. The core ships both `GameClock` and `UtcClock`. Spots keep their authored time, and replays are unchanged. WI-023 ("seed and date from the player's own UTC clock") is superseded.

## Revision R2: cirrus from the field, and cloud styles (2026-12-03)

Asked in the research session for [research 14](../plans/research/14_unreal_volumetric_clouds.md) (the Unreal cloud study).

**The user's words.**

> "Once our rheo clouds are properly implemented based on the same field simulation we are able to create actual cirrus clouds easily. here is a few examples from the original live-2 attached."

The user attached four screenshots of FluidNinja LIVE-2: cross-section defined dynamic clouds (a mushroom cloud and a storm wall), multi-layer clouds (volcano smoke and mountain-side mist), and a cyclone. Then:

> "log the cirrus direction as a decision. We also need to consider the flexibility of styling the clouds entirely differently for example in a studio ghibli anime style."

**Facts used.**
- WX-19: the sky look is stylized and authored. WX-20: clouds are ray-marched on every preset, with no 2D fallback. FQ-04: cloud shapes come from loops baked with our own solver (WT-065).
- Research 05's idea 11 ("high cirrus as 2D") and the 2D cirrus layers of Nubis and Red Dead Redemption 2 conflict with WX-20 (research 05 §9, research 14 §3).
- Research 14 §3.10 describes field-driven layers. Each layer is a baked 2D field, plus a vertical cross-section whose base and top heights follow from density and type, plus detail noise moved by the flow. Cirrus is a thin, high layer and costs few steps. The cross-section gives 3D column bounds for empty-space skipping.
- Unreal makes clouds flexible through a material graph that runs per sample (research 14 §1.2). Rheo's spec has one fixed density function (spec §6).
- The screenshots are the user's reference images of a third-party product. Nothing from them enters Rheo; research 12 and 13 already describe the technique in our words.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R2.1 | Cirrus and layered skies | Given by the user as a direction, not asked | (none) | "log the cirrus direction as a decision" |
| R2.2 | How flexible should Rheo's cloud styling be? | Style resource plus hooks; parameters and ramps only; full custom shader | Style resource plus hooks | "Full custom shader" |
| R2.3 | Should Rheo ship a painted anime-style cloud preset next to the physically based one? | Yes, preset plus example; later; no, game side only | Yes, preset plus example | "Yes, preset + example (Recommended)" |

**Reading.**

- **R2.1.** Cirrus is not a 2D layer. It is a thin, ray-marched layer with its own altitude band, driven by its own loops from the same solver, baked with strong shear so it streaks. The sky can hold several such layers, each with its own band, loop or map channel, and cross-section profiles. The ray marches them in order and composites them, and the cloud shadow map takes all of them into account. WX-20 stands: there is still one cloud-map source, now with a channel or loop per layer. Research 05's idea 11 is superseded.
- **R2.2.** A project can replace the cloud's density and shading code completely, as Unreal's cloud material allows. Rheo keeps everything around it:
  - the passes, the shadow map, reconstruction and history, empty-space skipping, budgets and time.
  - The code is GLSL written against a small interface that Rheo defines: density at a point, from the layer's map, profile and noise; and shading of a sample, from its light transmittance, ambient light and the view and sun angles.
  - The code is compiled into the compute passes. It runs as fast as the built-in code, unlike a graph interpreted per sample.
  - A custom shader may also give a conservative bound, a function that is zero wherever its density is surely zero. Without one, empty-space skipping is off for that style, and the budget view says so. Performance then becomes the project's responsibility, as the option said.
  - Custom code never reads `TIME` (E15); time reaches it through the same globals.
- **R2.3.** Rheo ships two styles written against that same interface: the physically based one and a painted one. The painted style has crisp, billowy shapes, two-tone light from colour ramps, coloured shadow sides and a rim light. It comes with an example scene and an image test. Writing both against one interface proves the custom path from the start. The preset has a generic name ("painted"); no studio or product name enters code, names or docs.

**Agreed:**

- **WX-28** Cirrus and layered skies come from the same field simulation as the other clouds. Each layer is ray-marched, with its own altitude band, its own loops or map channel, and cross-section profiles driven by the field. Cirrus is a thin, high, sheared layer. There are no 2D cloud layers (WX-20 stands). Supersedes research 05's idea 11.
- **WX-29** Cloud styles are full custom shaders. A project can replace the density and shading code completely, through a GLSL interface that Rheo defines and compiles into its compute passes. Rheo keeps the passes, shadow map, reconstruction, skipping, budgets and time. A style may give a conservative bound; without one, empty-space skipping is off for it and the budget view reports it.
- **WX-30** Rheo ships a physically based style and a painted, anime-style style, both written against the WX-29 interface. The painted style gets its own example scene with an image test (EX-106), built in WT-005. The style carries a generic name.

**Applied edits** (2026-12-03, by the research session):
- This revision.
- [ideas/02_sky_atmosphere.md](../plans/ideas/02_sky_atmosphere.md): WI-620, WI-621, WI-622.
- [ACCEPTED.md](../plans/ACCEPTED.md): three rows.
- [research 14](../plans/research/14_unreal_volumetric_clouds.md): §2.2, §3.10, §3.11, §4.3.
- [examples.md](../plans/examples.md): EX-106 and EX-107.
- Tasks: [WT-005](../plans/tasks/WT-005-volumetric-clouds.md) (Work, Done when, Log), [WT-065](../plans/tasks/WT-065-baked-fluid-sky.md) (Work, Done when, Log), [WT-081](../plans/tasks/WT-081-cloud-cost-probe.md) (Log).
- **Hot files, applied the same day at the user's request** ("apply the hot-file edits too"):
  - [technical spec](../plans/technical_spec.md): the status line, and §6 (layers, the style interface, own reconstruction, the bake's cross-section data, a pointer to research 14);
  - [plan README](../plans/README.md): the interview line, two rows in the concept table, open risk 1, and the research table (research 14).
  - `repository_layout.md` is unchanged. It lists only files that exist. The style shaders and the EX-106 and EX-107 scenes are added to it by WT-005 and WT-065 when they create them.

## Revision R3 from WT-010: calendar, temperature unit, forecast type, modular presets (2026-12-03)

Asked in the WT-010 session's User Briefing; the answers are verbatim.

**Facts used.**
- WX-09: season and temperature are inputs from the start; "a calendar comes later". WX-15: spells of about 5 to 15 real minutes. WX-06: bad weather is short and rarer than mild weather. WX-18: the first weather version's types are authored by WT-011.
- At the game's rate (36, a 40-minute day) a spell of 5 to 15 real minutes lasts 3 to 9 game hours, and a transition of 1 to 2 real minutes lasts 36 to 72 game minutes.
- RQ-35: no project setting changes what the simulation computes.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R3.1 | Which calendar gives the season? | 30 game days per season; a real calendar | 30 game days per season | "Lets use a real calendar and begin in the year 2027 in June 01." |
| R3.2 | Which temperature unit? | `CentiC` (hundredths of a °C) | `CentiC` | "Default is C° but we need to offer F° in the settings." |
| R3.3 | What does `forecast` return? | `Array[RheoSpell]`; `Array[Dictionary]` | `Array[RheoSpell]` | "I like the forecase return type." |
| R3.4 | Are spell lengths stored in world ms, derived from the game rate? | Yes | Yes | "Spell lengths are reasonable." |
| R3.5 | Target shares for the year test: mild at least 70 %, storm at most 3 %, all bad weather at most 20 %, with seasonal shifts? | Yes | Yes | "target shares are nice." |
| R3.6 | The schedule check as a core function plus `RheoCore.check_schedule()` now, the editor panel in WT-008? | Yes | Yes | "editor check is reasonable." |
| R3.7 | Keep the eight presets and leave the rain split to WT-011? | Yes | Yes | "For now those 8 presets are fine but we need to build the preset system modular so that adding new presets is a breeze later." |

**Reading.**

- **R3.1.** The user went past the recommendation. Day 0 of world time is 1 June 2027 in the Gregorian calendar, and one game day is one calendar day, so a year lasts 365 or 366 game days. The season follows the month (northern: March to May spring, June to August summer, September to November autumn, December to February winter); a host may flip the hemisphere, move the start date or pin the season.
- **R3.2.** The core computes in hundredths of a degree Celsius. A project setting picks the unit shown to the player; it changes no computed value (RQ-35). `RheoState` offers the temperature in both units.
- **R3.7.** Schedule code never names a preset or assumes eight of them. A preset is one table entry with its state, schedule data and tags; follow rules speak in tags. A preset set can be extended at run time with presets under new stable ids.

**Agreed:**

- **WX-31** World time has a real calendar: day 0 is 2027-06-01 (Gregorian), one game day per calendar day. Seasons follow the month. The start date and the hemisphere are configuration; a host may pin the season. Revises WX-09's "a calendar comes later".
- **WX-32** Temperature is computed in hundredths of a degree Celsius (`CentiC`). The setting `rheo/general/temperature_unit` (`celsius`, default, or `fahrenheit`) picks the displayed unit only.
- **WX-33** `RheoCore.forecast(seed, day, time_of_day_ms, count)` returns an `Array` of `RheoSpell`, a `RefCounted` snapshot class.
- **WX-34** Spell and transition lengths are stored in world milliseconds: spells of 3 to 9 game hours (bad weather 3 to 6), transitions of 36 to 72 game minutes. Target shares over a year: mild weather (clear, partly cloudy, overcast) at least 70 % of the time, storm at most 3 %, all bad weather (rain, storm, snow, dust) at most 20 %; snow only in the cold months, dust mostly in summer.
- **WX-35** The preset system is modular: one table entry per preset (state, schedule data, tags), follow rules by tag, and a preset set that takes further presets. The eight frozen presets stay; WT-011 adds the first weather version's types as entries.

**Applied edits** (2026-12-03, by the WT-010 session; the user allowed the hot files):
- This revision.
- [ACCEPTED.md](../plans/ACCEPTED.md): the WI-015 row.
- [technical spec](../plans/technical_spec.md): §2.1 (the `core` module list), §2.3 (`forecast`, `RheoSpell`, the new `RheoState` getters), §2.3.1 (the temperature unit setting), a new §2.3.2 (the weather schedule), §10 (the calendar).
- [plan README](../plans/README.md): two rows of the concept table and one row under "Pending game-plan revisions".
- `frozen_names.toml`: the setting `rheo/general/temperature_unit`; provisional `RheoSpell`, `centi_c`, and the season, rain class, signal, ambience and source ids.
- [repository_layout.md](../plans/repository_layout.md): the new `core` files and the two tests.
- [WT-010](../plans/tasks/WT-010-weather-schedule.md): Work, Done when, Log.

## Revision R4 from WT-010's review: a spell may run across midnight (2026-12-03)

Asked in the WT-010 session after its review (rheo-reviewer, finding 4).

**Facts used.**
- Every day starts with an anchor spell drawn from (seed, day) alone, and no preset may follow itself. So the preset was guaranteed to change at 00:00 game time, every 40 real minutes: a pattern a player could learn.
- Letting a spell continue across midnight means a mild stretch can last up to 18 game hours, 30 real minutes, twice the upper end of WX-15.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R4.1 | Should a mild spell be allowed to run across midnight, so the weather no longer always changes at 00:00? | Yes, allow it; keep as is | Keep as is | "Yes, allow it" |

**Reading.** The user went past the recommendation. When the next day's anchor draws the preset the day could end on, the day's last spell takes the anchor's values and the anchor continues it with no transition. Only mild presets continue, and only when the spell before was not bad, so the pause after bad weather still holds. Bad weather still never runs into midnight. The forecast shows a continued spell as one spell.

**Agreed:**

- **WX-36** A mild spell may continue across midnight: if the next day's anchor has the same preset, the day's last spell and the anchor are one spell with no transition, of up to 18 game hours (30 real minutes). This widens WX-15 and WX-34 for that case only.

**Applied edits** (2026-12-03, by the WT-010 session): this revision; [technical spec](../plans/technical_spec.md) §2.3.2; the [plan README](../plans/README.md) interview line; [WT-010](../plans/tasks/WT-010-weather-schedule.md) (Work, Notes, Log).

## Revision R5 from WT-004: a physical atmosphere under the authored look, and a richer sky (2026-12-04)

Asked in the WT-004 session after the second look review and [research 15](../plans/research/15_unreal_sky_light_fog.md) (interview 23 revision R11, TQ-32, TQ-33).

**The user's words, verbatim:** "I think this is rather basic, I think we can do much more for the default time of day. I think the unreal one is too simple from the get go"

Facts used: the sky changes only in steps of world time (WI-111), so a physical atmosphere's lookup tables need computing once per step, not per frame. Research 15 §7 recommends authored curves and Godot's built-in fog and sky light. WX-19 says the sky look is stylized and authored, with no real astronomy. The Deck's sky and ambient share is 0.5 ms (TQ-02).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R5.1 | What is the sky built on? | Physical atmosphere with an authored grade; richer authored only; physical only | Physical with an authored grade | "Physical + authored grade (Recommended)" |
| R5.2 | Which feature groups beyond the basics does WT-004 build? (multi-select) | Night sky pack; sun and horizon; light shafts; Rheo's own fog | — | "Night sky pack,Sun and horizon,Light shafts,Rheo's own fog" |
| R5.3 | How does the richer sky fit the Deck's 0.5 ms? | Tiered; same on every tier; ignore the budget for now | Tiered | "Tiered (Recommended)" |

**Reading.** The look stays Rheo's: the key-time looks and their seeded variants (WI-102) become a grade over a physically based sky instead of the whole sky. Sun and moon paths stay stylized (no real astronomy). All four feature groups are WT-004's, on top of TQ-33.

**Agreed:**

- **WX-37** The sky is a physically based atmosphere (Rayleigh and Mie scattering, an ozone layer, multiple scattering, ground albedo), evaluated once per sky step into lookup tables, under an authored grade: the key-time looks and seeded variants of WI-102 tint and shape it. Revises WX-19's "stylized and authored" to "physically based, stylized by an authored grade"; the stylized sun and moon paths and "no real astronomy" stand.
- **WX-38** WT-004 also builds (ideas WI-129 to WI-132): a night sky pack (WI-129), sun and horizon effects (WI-130), light shafts (WI-131) and Rheo's own fog (WI-132).
- **WX-39** The richer sky is tiered: the per-step atmosphere runs on every tier; per-frame extras (light shafts, a full-resolution fog pass, volumetric fog) scale down or switch off on Low to keep the Deck within its 0.5 ms (TQ-02).

**Applied edits** (2026-12-04, by the WT-004 session): this revision; [ideas 02](../plans/ideas/02_sky_atmosphere.md) (WI-129 to WI-132); [ACCEPTED.md](../plans/ACCEPTED.md); the [technical spec](../plans/technical_spec.md) §6; [WT-004](../plans/tasks/WT-004-time-of-day-and-sky.md) (Work, Log).

## Revision R6 from WT-004: a sun lens flare; volumetric rays stay with WT-006 (2026-12-05)

Asked in the WT-004 session after the light-shaft rework, when the user sent two references of a misty lake at sunrise (sunlit volumetric fog with rays through trees) and an editor capture of EX-101.

**The user's words, verbatim:** "I think the haze around the sun is too much now. Also the sun and moon are way too small. Also I still see no volumetric godrays really. It looks good already but there is no god rays at all. I also think we need some kind of fully customisable lens flare for our sun, that one needs to look VERY sleek and ideally also use a shader for the visuals and make it as realistic as possible."

Facts used: WT-004's light shafts are screen-space (WI-131), so they show only where something covers the sun's glow on screen. Fog lit by the sun and shadowed by the scene, seen from any side, is volumetric fog, which WI-109 and WT-006 hold for High and up (RQ-40). No idea or decision covers a lens flare; research 01 and 03 mention flares in other products [R01, R03].

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R6.1 | Should WT-004 build the sun part of the volumetric god rays now? | Pull into WT-004 (Godot's volumetric fog from the sky steps, High and up); Rheo's own froxel pass; leave to WT-006 | Pull into WT-004 | "Leave to WT-006 and commit your work" |
| R6.2 | Where is a fully customisable, shader-based sun lens flare built? | In WT-004 now; its own task | In WT-004 now | "In WT-004 now (Recommended)" |

**Reading.** Volumetric rays stay with WT-006 as WI-109 says; WT-004 keeps its screen-space shafts and commits its work first. The lens flare is new (WI-133) and joins WT-004. The haze and the sizes of the sun and moon are look tuning inside WT-004, not decisions.

**Agreed:**

- **WX-40** WT-004 builds a sun lens flare (WI-133): drawn by a shader after the transparent pass, faded by how much of the sun is visible on screen, and fully customisable through a resource of inspector values (glare, starburst, streak, ghosts, halo, lens dirt). Tiered like the other per-frame extras (WX-39): off on Low. Volumetric god rays stay with WT-006 (WI-109).

**Applied edits** (2026-12-05, by the WT-004 session): this revision; [ideas 02](../plans/ideas/02_sky_atmosphere.md) (WI-133); [ACCEPTED.md](../plans/ACCEPTED.md); the [technical spec](../plans/technical_spec.md) §6; the [plan README](../plans/README.md) summary line; [WT-004](../plans/tasks/WT-004-time-of-day-and-sky.md) (ideas, Work, Log).

## Revision R7 from WT-004: the sun and moon move every frame (2026-12-05)

Asked in the WT-004 session after its performance pass, when the user found EX-101 choppy while the day runs.

**The user's words, verbatim:** "I also need you to do a performance pass because actually running this scene feels choppy but I am not sure if its because how we increment the time ms or if its generally low fps but nothing when running the actual day is smooth."

Facts used: the sky steps once per game minute (`step_ms`, WI-111), 24 times a real second in EX-101's day of one minute, so the sun's light, its shadows and its disc jumped about 0.25° at each step [M1]. Turning a `DirectionalLight3D` costs nothing extra: Godot redraws directional shadows every frame. A changed sky material uniform refreshes the sky's radiance, a changed global does not (E24); the per-view state texture reserves columns 3 to 7 for sun and wind (WT-078, spec §5.9).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R7.1 | Should the sun and shadows move every frame instead of once per sky step (revising WI-111)? | Move every frame; keep stepped | Move every frame | "Yes, I do not even understand our sky step setup yet." |

**Reading.** Only where the sun and moon are moves every frame: their lights' directions, the discs the sky draws, the lens flare and the light shafts. Everything costly or signalled stays stepped: the sky's colours and lookup tables, the lights' colours and energies, the radiance refresh, the fog values and `light_changed` / `darkness_changed`.

**Agreed:**

- **WX-41** The sun and moon move every frame, from the exact world time: their `DirectionalLight3D` directions, the sky's sun and moon discs (read from the per-view state, columns 3 and 4, so the radiance does not refresh), the lens flare and the light shafts. The rest of WI-111 stands: the sky's colours, the light colours and energies, the radiance, the fog values and the light signals change once per sky step. Revises WI-111's "sun ... not every frame".

**Applied edits** (2026-12-05, by the WT-004 session): this revision; [ideas 02](../plans/ideas/02_sky_atmosphere.md) (WI-111); [ACCEPTED.md](../plans/ACCEPTED.md) (WI-111); the [technical spec](../plans/technical_spec.md) §5.9 and §6; the [plan README](../plans/README.md) summary line; [WT-004](../plans/tasks/WT-004-time-of-day-and-sky.md) (Log).


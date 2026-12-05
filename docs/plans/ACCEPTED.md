# Accepted ideas

Every idea the interview accepted, in the order it was decided. Updated after each round of [interview 20](../interviews/20_weather_system.md). Ideas are described in [ideas/](ideas).

**When** says where the idea lands:

- `stage 1`: the plugin's time, sky and atmosphere part. Ships in v1 (WX-03).
- `stage 2`: the plugin's weather part. Switched on in the game after v1 (WX-02).
- `game`: game code that reads the plugin (physics, pedestrians, phone). After v1, with stage 2.
- `later`: wanted, but not in the first weather version. It comes back in a new interview round.
- `water`: the plugin's water part (the shared field, surfaces, effects, stains). Ships in v1 (AQ-33).
- `water game`: game code and world content for water. Ships in v1 (AQ-33).

| Idea | Title | When | Decision | Round | Tasks |
|---|---|---|---|---|---|
| WI-003 | Weather is a pure function of seed and time | stage 1 | The core turns a seed and a day index into a timeline. Nothing depends on frame rate | 4.1, 5.1 | WT-002 |
| WI-012 | The world clock | stage 1 | Time of day and weather come from UTC and a fixed seed; the plugin takes time from the host | 5.1, 5.4 | WT-002 |
| WI-015 | Season and temperature as inputs | stage 2 | In the model from the start, on a real calendar from 2027-06-01 (WX-31, interview 20 R3) | 3.4, R3.1 | WT-010 |
| WI-016 | Replay weather header | game | Seed, day index and start tick, or the spot condition id. A replay restores the weather values only | 5.3 | WT-009, WT-022 |
| WI-026 | The core speaks integers | stage 1 | Quantised values, seeded PCG streams, integer maths | 4.1 | WT-002 |
| WI-306 | Audio values and events | stage 2 | The plugin emits, the game plays; a simple default player ships with the plugin | 4.2 | WT-019 |
| WI-401 | Wet grip | game | Accepted as a physics effect in every mode | 1.1, 2.3 | WT-023 |
| WI-404 | Wind forces | game | Accepted as a physics effect in every mode | 1.1, 2.3 | WT-024 |
| WI-406 | Lightning strikes | game | Accepted as a physics effect and scored event | 1.1, 2.3 | WT-025 |
| WI-411 | World hazards from weather | game | Accepted; the list is worked out in a task | 2.3 | WT-026 |
| WI-412 | Spot condition resource | game | One authored condition per spot; leaderboards exist only for spots | 2.2, 3.1 | WT-022 |
| WI-413 | Weather modifiers for the daily challenge | game | The daily modifier may replace the spot condition, on the daily board | 3.1 | WT-022 |
| WI-421 | Physics weather in free skating | game | On, and never ranked | 1.1, 2.2 | WT-022 |
| WI-501 | Pedestrians react | game | To be explored; deterministic | 4.4 | WT-027 |
| WI-502 | Traffic reacts | game | To be explored; deterministic | 4.4 | WT-027 |
| WI-503 | The skater reacts | game | To be explored; cosmetic | 4.4 | WT-028 |
| WI-504 | Set dressing reacts | game | To be explored | 4.4 | WT-028 |
| WI-505 | Forecast app in the phone | game | To be explored | 4.4 | WT-029 |
| WI-506 | Weather on the clip and in the score | game | To be explored | 4.4 | WT-029 |
| WI-512 | Developer weather controls | stage 1 | Developers can force time and weather; players cannot | 3.2, 5.4 | WT-008 |
| WI-609 | Own repository, copied into a host's `addons/` | stage 1 | Generic core, no game code inside; reusable later | 1.4 | WT-001, WT-009 |
| WI-001 | Small continuous weather state | stage 1 | The layer physics and shaders read: cloud, fog, wind, rain, snow, dust, thunder | 6.1 | WT-002 |
| WI-002 | Slow surface state | stage 2 | Wetness, puddle level, snow cover, apart from the sky state | 6.1 | WT-010 |
| WI-005 | Presets hold state values | stage 1 | Small resources with stable ids | 6.1 | WT-002 |
| WI-006 | Presets carry schedule data | stage 2 | Duration range, chance, tags | 6.1 | WT-010 |
| WI-007 | A weight per preset on top | stage 2 | "Both layers": preset weights for art and effects, the small state underneath for physics and shaders | 6.1 | WT-010 |
| WI-019 | Game-defined weather values | stage 2 | The game declares its own values per preset (pedestrian density, traffic speed, view boost) | 6.4 | WT-010, WT-027 |
| WI-020 | Ambience layer | stage 2 | A second, lighter schedule for steam, litter, pollen and the like; cosmetic | 6.4 | WT-010 |
| WI-014 | Rain turns to snow by temperature | stage 2 | Accepted together with snow | 6.4 | WT-010 |
| WI-219 | Snow | stage 2 | In the first weather version | 6.3 | WT-011, WT-014 |
| WI-410 | Frost and ice patches | game | In the first weather version | 6.3 | WT-023 |
| WI-221 | More weather types as data | stage 2 | Heat wave, and haze, smog and dust are in the first weather version. Hail and autumn leaves are `later` | 6.3 | WT-011 |
| WI-021 | Storm cell crossing the district | later | A rare extreme event; the model keeps room for weather by position | 6.2 | — |
| WI-101 | One time-of-day value drives everything | stage 1 | Accepted with the stylized sky | 7.2 | WT-004 |
| WI-102 | Sky looks authored at key times, seeded variants per day | stage 1 | Accepted | 7.2 | WT-004 |
| WI-103 | Weather tints the time-of-day look | stage 1 | Accepted | 7.2 | WT-004, WT-011 |
| WI-112 | Moon phases and stars from the day index; stylized paths | stage 1 | No real astronomy | 7.2 | WT-004 |
| WI-116 | Stylized light options | stage 1 | A lowest sun and moon angle keeps shadows readable | 7.2 | WT-004 |
| WI-107 | Cloud shadows over the district | stage 1 | Accepted | 7.3 | WT-006 |
| WI-110 | Local fog volumes | stage 2 | Accepted; cheap sprites below High | 7.3 | WT-018 |
| WI-118 | The look changes with how far inside the view is | stage 2 | Accepted | 7.3 | WT-018 |
| WI-210 | Wet surfaces as a screen-space pass | stage 2 | **Spike first.** If it looks right under Forward+, it replaces most material work | 8.1 | WT-013 |
| WI-207 | Global shader parameters as the contract | stage 1 | Accepted whatever the spike shows; a small fixed set with stable names | 8.1 | WT-014 |
| WI-209 | The wet look needs no new textures | stage 2 | Porosity guessed from roughness, in the pass or in the include | 8.1 | WT-013 |
| WI-206 | Shared shader include for wet and snowy surfaces | stage 2 | The fallback path: built in full only if the WI-210 spike fails. Wind sway and snow cover need an include either way | 8.1 | WT-014 |
| WI-224 | A plan for every material kind | stage 2 | The fallback path with WI-206: include, puddle decals, registry script | 8.1 | WT-014 |
| WI-202 | Baked cover map of the district | stage 2 | Accepted | 8.2 | WT-012 |
| WI-203 | Live top-down capture around the view | stage 2 | For moving cover (a bus, an awning). Visual only | 8.2 | WT-012 |
| WI-204 | Hand-placed cover volumes | stage 2 | For arcades, bridges and deep overhangs | 8.2 | WT-012 |
| WI-205 | Physics reads cover from baked or authored data only | game | Never from a camera texture | 8.2 | WT-022 |
| WI-223 | Rain and snow as stateless streaks | stage 2 | On every preset; exact when seeking | 8.3 | WT-015 |
| WI-201 | Rain ladder | stage 2 | Stateless streaks everywhere; engine particles on top for High and up | 8.3 | WT-015 |
| WI-213 | Splash pool through one particle system | stage 2 | High and up | 8.3 | WT-015 |
| WI-217 | Slow-motion rain | stage 2 | Beads and slow splashes in the X-ray slow motion | 8.4 | WT-015 |
| WI-216 | Lens drops | stage 2 | With an off switch | 8.4 | WT-015 |
| WI-214 | Drip lines along roof edges | stage 2 | Accepted | 8.4 | WT-014 |
| WI-215 | Wall streaks | stage 2 | Accepted | 8.4 | WT-014 |
| WI-212 | Shared ripple texture; wheels and bodies add ripples and spray | stage 2 | Accepted | 8.4 | WT-014 |
| WI-222 | Wakes and trails in a texture around the view | stage 2 | Hidden state: a replay rebuilds it from the start of the run | 8.4 | WT-015 |
| WI-407 | Lightning targets are authored attractors | game | Strikes land on attractors on a seeded schedule; touching a struck rail counts | 9.1 | WT-025 |
| WI-408 | A tell before a strike | game | Metal sparks and hums for a few seconds first | 9.1 | WT-025 |
| WI-409 | A strike launches the ragdoll and pays out | game | Its own X-ray moment and a view boost; a cooldown stops farming | 9.1 | WT-025 |
| WI-303 | Local wind zones | stage 2 | Authored; the simulation and the visuals query wind at a position | 9.2 | WT-016, WT-024 |
| WI-416 | A physics spike first | game | Finds how much wind force and how little grip still look right | 9.2 | WT-021 |
| WI-402 | Puddle slide | game | A board or body aquaplanes through an authored puddle | 9.3 | WT-023 |
| WI-414 | Bad weather is short, rarer and pays | stage 2 | Mild weather most of the time; every bad condition has an upside. No sunny switch | 9.4 | WT-010 |
| WI-127 | Ray-marched volumetric clouds | stage 1 | **The only cloud technique, on every preset.** No 2D fallback; performance is tuned later. Open risk: the Deck frame budget (14 ms), see interview 20 reading 10.1 | 10.1 | WT-005 |
| WI-125 | One cloud map feeds everything | stage 1 | Sky clouds, cloud shadows, fog, rain curtains and ambient light read the same map, a function of time and seed | 10.1 | WT-005 |
| WI-509 | Storm announcements in the phone | game | Accepted | 10.2 | WT-029 |
| WI-308 | Guiding wind | game | An option that draws a suggested line with leaves or paper | 10.2 | WT-029 |
| WI-604 | Editor preview | stage 1 | Scrub time and weather in the editor view; nothing saved into scenes | 10.3 | WT-008 |
| WI-607 | Debug panel | stage 1 | Force any weather mix; forecast strip; cost per module | 10.3 | WT-008 |
| WI-605 | Inspector with basic and advanced levels | stage 2 | Accepted | 10.3 | WT-020 |
| WI-606 | Configurations saved as resources | stage 1 | Accepted | 10.3 | WT-001 |
| WI-608 | No-code mapping table | stage 2 | Maps a weather value through a curve onto a material or node property | 10.3 | WT-020 |
| WI-115 | Flash limiter | stage 2 | At most three flashes per second of real time, a size cap, a soft lightning option | 10.4 | WT-017 |
| WI-419 | Visual options never change physics | game | Accepted | 10.4 | WT-030 |
| WI-420 | Fog and rain never hide the line | stage 2 | A visibility floor near the player | 10.4 | WT-015 |
| WI-508 | Accessibility options | game | Soft or no flashes, screen rain off, thunder volume | 10.4 | WT-030 |
| WI-617 | A plain state object, wrapped by a rig node | stage 1 | A rig node in the level; the always-on `Rheo` singleton is the access point (RQ-38, revising WX-27). The plugin is called **Overcast**, renamed **Rheo** by TQ-19 | 11.1, 11.2 | WT-001 |
| WI-004 | The surface state is part of the timeline | stage 2 | Stepped once when the day is built, stored as keyframes | 11.3 | WT-010 |
| WI-008 | Schedule rules as data | stage 2 | Weighted picks, follow rules, limiters, an editor check | 11.3 | WT-010 |
| WI-009 | Forecast call | stage 2 | The next N spells with start times | 11.3 | WT-010 |
| WI-010 | One fixed order of sources | stage 2 | Schedule, local modifiers, events, spot or challenge condition, developer override | 11.3 | WT-010 |
| WI-011 | Global state and local state; an anchor per view | stage 1 | Never "the player" | 11.3 | WT-002 |
| WI-013 | Fixed phases each tick | stage 1 | Accepted | 11.3 | WT-002 |
| WI-017 | Signals with thresholds and hysteresis | stage 2 | Past tense, fixed order | 11.3 | WT-010 |
| WI-018 | Rain strength in weather-service classes | stage 2 | Drizzle, light, moderate, heavy, storm | 11.3 | WT-010 |
| WI-023 | Seed and date from the player's own UTC clock | stage 1 | Works offline; no server needed, because free skating is never ranked. Superseded: free roam uses a saved game clock (WX-14 revised, interview 20) | 11.3 | WT-002 |
| WI-024 | No save data for weather | stage 1 | Recomputed from the clock | 11.3 | WT-002 |
| WI-025 | Every module handles a time jump | stage 1 | Replay seek and spot start land on the right values | 11.3 | WT-002 |
| WI-109 | Fog ladder | stage 1 | Height and distance fog on every preset; volumetric fog on High and up; screen-space moving fog below that in stage 2 | 11.3, TQ-33 | WT-004 (base height and distance fog), WT-006, WT-018 |
| WI-111 | Stepped sky and light updates | stage 1 | Steps come from world time; the sun's and moon's directions move every frame (WX-41, R7) | 11.3, R7 | WT-004 |
| WI-114 | Lightning visuals in two kinds | stage 2 | Bolt with light and thunder; flash inside clouds; thunder delayed by distance | 11.3 | WT-017 |
| WI-117 | Darkness signals for the city | stage 1 | Lamps and windows switch on from the light level | 11.3 | WT-004 |
| WI-119 | The plugin decides when the sky's ambient light refreshes | stage 1 | Motion through one global time value | 11.3 | WT-005 |
| WI-120 | A flash changes only a global value and the environment energy | stage 2 | No light, no shadow render | 11.3 | WT-017 |
| WI-121 | One overcast value | stage 1 | Dims the sun, greys the ambient, softens shadows, tints the fog | 11.3 | WT-005 |
| WI-122 | The plugin never sets the tonemapper or exposure | stage 1 | The game keeps AgX | 11.3 | WT-004 |
| WI-123 | A "light changed enough" signal | stage 1 | For the game's time-sliced reflection probes | 11.3 | WT-004 |
| WI-128 | Cheap clouds in the ambient-light pass | stage 1 | With a stepped refresh, so reflections do not show stale clouds | 11.3 | WT-005 |
| WI-129 | Night sky pack | stage 1 | Milky Way, coloured twinkling stars, airglow, moon halo and earthshine, skyglow | WX-38 | WT-004 |
| WI-130 | Sun and horizon effects | stage 1 | Earth shadow, blue hour, horizon sun, seeded aerosols | WX-38 | WT-004 |
| WI-131 | Light shafts | stage 1 | Tiered (WX-39) | WX-38 | WT-004 |
| WI-132 | Rheo's own fog | stage 1 | Aerial perspective and analytic height fog along the ray; tiered (WX-39) | WX-38 | WT-004 |
| WI-133 | Sun lens flare | stage 1 | Shader-drawn, faded by the sun's visibility, every part in the inspector; off on Low | WX-40 | WT-004 |
| WI-211 | Puddles are authored | stage 2 | Decals or painted masks that grow from the centre | 11.3 | WT-014 |
| WI-225 | Ripples and ground splashes in the surface shader | stage 2 | Hashed grid cells with a time phase; seekable | 11.3 | WT-014 |
| WI-226 | Puddles reflect the probe and the sky | stage 2 | No screen-space reflections needed on the Deck | 11.3 | WT-014 |
| WI-403 | Dry spots keep full grip | game | From the same cover data as the visuals | 11.3 | WT-023 |
| WI-510 | Wet streets at night | stage 2 | Probe reflections on Low (the Deck), screen-space reflections on High and up | 11.3 | WT-014 |
| WI-301 | One global wind | stage 1 | Stage 1 uses it for cloud motion; everything else reads it in stage 2 | 11.3 | WT-005, WT-016 |
| WI-302 | Gust fronts you can see | stage 2 | Sampled by world position from one scrolling pattern | 11.3 | WT-016 |
| WI-305 | Wind shows before it acts | stage 2 | Litter, leaves and rain slant | 11.3 | WT-016 |
| WI-310 | The wind is one function of place and time | stage 1 | Written for shaders and for script; a test checks both agree | 11.3 | WT-005 |
| WI-311 | Wind-sway shader function | stage 2 | For awnings, banners, cables and signs | 11.3 | WT-016 |
| WI-601 | A headless core and optional modules | stage 1 | The plugin runs with any subset of modules | 11.3 | WT-001 |
| WI-602 | A curve per module from weather state to strength | stage 2 | Clouds first, rain later, puddles last | 11.3 | WT-010 |
| WI-603 | Quality tiers per module | stage 1 | Set by the game's presets; cost measured on the Deck profile. Tiers low to ultra; the Deck runs Low (RQ-39) | 11.3 | WT-007 |
| WI-610 | Determinism test suite | stage 1 | Same seed and tick, same state hash on every platform | 11.3 | WT-003 |
| WI-611 | Stable ids | stage 1 | Preset ids, value names and shader names are never renamed | 11.3 | WT-001 |
| WI-612 | No weather sync in multiplayer | game | Every peer computes the same weather; a spot run names its condition id | 11.3 | WT-022 |
| WI-613 | A repo skill and an AGENTS.md entry | stage 1 | As for the other addons | 11.3 | WT-009 |
| WI-614 | GDScript and shaders only | stage 1 | No native code, no binaries per platform. Revised by TQ-13: the environment physics module is C++; revised again by RQ-03: all CPU-side code is Rust | 11.3, TQ-13, RQ-03 | WT-001 |
| WI-615 | The plugin registers its global shader values itself | stage 1 | Accepted | 11.3 | WT-001 |
| WI-618 | One weather per project view | stage 1 | Accepted as a limit of global shader values | 11.3 | WT-001 |
| WI-619 | The plugin is always enabled in the game | stage 1 | Its names and include path are frozen | 11.3 | WT-001 |
| WI-208 | An editor tool that adds the include to materials | stage 2 | Only if the wet-surface spike (WI-210) fails | 11.3 | WT-014 |
| WI-220 | A drying map | later | Sunlit ground dries first | 11.3 | — |
| WI-304 | Small cosmetic wind sources | later | Skater, impacts and buses kick up leaves | 11.3 | — |
| WI-307 | Sound openings per direction | later | Doors and arcade mouths | 11.3 | — |
| WI-309 | Ambience and music beds by weather | later | Belongs to the game's audio system | 11.3 | — |
| WI-620 | Cirrus and layered skies from the field | stage 1 | Ray-marched layers with their own bands, loops and cross-section profiles; cirrus is a thin sheared layer; no 2D layers (WX-28) | 20 R2.1 | WT-005, WT-065 |
| WI-621 | Cloud styles are custom shaders | stage 1 | A project replaces density and shading through Rheo's GLSL interface; Rheo keeps passes, skipping, budgets and time (WX-29) | 20 R2.2 | WT-005 |
| WI-622 | A painted, anime-style cloud style | stage 1 | Ships beside the physically based style, with EX-106 and an image test; generic name (WX-30) | 20 R2.3 | WT-005 |

## Water (interview 21)

Every water idea that [interview 21](../interviews/21_water_system.md) accepted, by idea id. "Decided as" names the decision (`AQ-nn`) in that log. Water ideas are described in ideas 08 to 13. Wet ground (wet grip, puddles, trails) lands after v1 with weather stage 2 (AQ-37); those rows say `stage 2` or `game`.

| Idea | Title | When | Decision | Decided as | Tasks |
|---|---|---|---|---|---|
| AQI-001 | One shared field, many readers | water | The core of the plugin | AQ-07 | WT-031, WT-035 |
| AQI-002 | A follow window with world-pinned content | water | The core of the plugin | AQ-07 | WT-031, WT-035 |
| AQI-003 | The anchor belongs to a view, never to "the player" | water | Part of the field's baseline | AQ-13 | WT-035 |
| AQI-004 | Fixed containers beside the follow window | water | A field feature of the first version | AQ-14 | WT-035 |
| AQI-005 | A container atlas | water | A field feature of the first version | AQ-14 | WT-035 |
| AQI-006 | A disturber list as the only body input | water | Part of the field's baseline | AQ-13 | WT-036 |
| AQI-007 | Line splats between ticks | water | Part of the field's baseline | AQ-13 | WT-036 |
| AQI-008 | Stir-only sources and speed gates | water | Part of the field's baseline | AQ-13 | WT-036 |
| AQI-009 | The determinism firewall | water | Gameplay water is analytic plus baked; the field only decorates | AQ-06, AQ-11 | WT-036 |
| AQI-010 | The time contract | water | Same events, same feel | AQ-11 | WT-035 |
| AQI-011 | Passive first, field on top | water | Part of the field's baseline | AQ-13 | WT-035 |
| AQI-013 | Three solver layers, added in order | water | All three solver layers are in the first version | AQ-15 | WT-031, WT-037, WT-039 |
| AQI-014 | One baked top-down map of the district, many uses | water | Baked offline only, shared with the cover map | AQ-16 | WT-038 |
| AQI-016 | Flow detail mapping instead of resolution | water | Part of the field's baseline | AQ-13 | WT-037 |
| AQI-017 | Compute shaders on the main rendering device | water | Part of the field's baseline | AQ-13 | WT-031, WT-035 |
| AQI-019 | Quality tiers | water | The Deck runs the live field, smaller and slower | AQ-12 | WT-031, WT-035, WT-049 |
| AQI-021 | Wet memory | stage 2 | A field feature of the first version. Waits for wet ground, after v1 | AQ-14, AQ-37 | WT-063 |
| AQI-022 | Weather writes into the same field | stage 2 | Part of the field's baseline. Waits for wet ground, after v1 | AQ-13, AQ-37 | WT-063 |
| AQI-023 | The field moves the street | water | A field feature of the first version | AQ-14 | WT-044 |
| AQI-024 | Mist and steam read the field | water | A field feature of the first version | AQ-14 | WT-044 |
| AQI-025 | A debug-only readback of the field for tools and tests, marked as late and never exact | water | Part of the tooling and engineering block | AQ-31 | WT-047 |
| AQI-101 | Analytic water volumes everywhere | water game | A gameplay effect of water | AQ-05, AQ-06 | WT-050 |
| AQI-102 | The rules live in the simulation, the shapes come from the plugin's data | water game | Rules in the game, data from the plugin | AQ-17 | WT-050 |
| AQI-103 | Currents carry bodies | water game | A gameplay effect of water | AQ-05 | WT-050 |
| AQI-104 | A "carried" score | water game | A new scoring event | AQ-19 | WT-054 |
| AQI-105 | Jets are force volumes | water game | A gameplay effect of water | AQ-05 | WT-051 |
| AQI-106 | Jet timing the player can learn | water game | Accepted as a water state or device | AQ-20 | WT-051 |
| AQI-107 | Skim and skip | water game | A gameplay effect of water | AQ-05 | WT-052 |
| AQI-108 | A skip nudge | water game | Everything skips: the ragdoll, the board with its rider, props | AQ-18 | WT-052 |
| AQI-109 | Board skim | water game | Everything skips: the ragdoll, the board with its rider, props | AQ-18 | WT-052 |
| AQI-110 | Wet grip, from more than rain | game | A gameplay effect of water. Waits for wet ground, after v1 | AQ-05, WX-01, AQ-37 | WT-064 |
| AQI-111 | Puddle drag and aquaplaning | game | A gameplay effect of water. Waits for wet ground, after v1 | AQ-05, AQ-37 | WT-064 |
| AQI-112 | Simulation wetness is coarse integers | game | Accepted with the gameplay leftovers. Waits for wet ground, after v1 | AQ-21, AQ-37 | WT-064 |
| AQI-113 | Baked spill set pieces | water game | Gameplay water is analytic plus baked; the field only decorates | AQ-06 | WT-034, WT-054 |
| AQI-115 | A spill pushes bodies and props, leaves wet ground behind, and can fire a "swept away" event | water game | A new scoring event | AQ-19 | WT-054 |
| AQI-116 | The splash event | water game | A new scoring event | AQ-19 | WT-053 |
| AQI-117 | Splash scoring beyond `splashdown`: a belly-flop or biggest-splash special, sized from the splash event | water game | A new scoring event | AQ-19 | WT-053 |
| AQI-118 | Body wetness | game | Accepted as a water state or device. Waits for wet ground, after v1 | AQ-20, AQ-37 | WT-064 |
| AQI-119 | Valves and drains | water game | Accepted as a water state or device | AQ-20 | WT-055 |
| AQI-121 | The spot condition names the water state | water game | Ranked spot runs start from a fixed state | AQ-10 | WT-055 |
| AQI-122 | Each water rule ships with golden replays | water game | Accepted with the gameplay leftovers | AQ-21 | WT-056 |
| AQI-123 | Four depth classes with fixed rules | water game | Accepted with the gameplay leftovers | AQ-21 | WT-050 |
| AQI-125 | A physics spike first | water game | A spike before the build | AQ-32 | WT-033 |
| AQI-126 | Water as a soft landing | water game | Accepted as a water state or device | AQ-20 | WT-053 |
| AQI-127 | Props skip too | water game | Everything skips: the ragdoll, the board with its rider, props | AQ-18 | WT-052 |
| AQI-128 | A jet-launch special | water game | A new scoring event | AQ-19 | WT-051 |
| AQI-129 | A skip-chain special | water game | A new scoring event | AQ-19 | WT-052 |
| AQI-201 | One water surface shader, stylized with real depth | water | Stylized with real depth | AQ-08 | WT-032, WT-041 |
| AQI-202 | Design around Godot's transparent pass | water | Part of the drawing baseline | AQ-25 | WT-032, WT-041 |
| AQI-203 | Harbour: waves as a pure function of time | water | Part of the drawing baseline | AQ-25 | WT-041 |
| AQI-204 | Canal and channel: a flow map | water | Part of the drawing baseline | AQ-25 | WT-041, WT-057 |
| AQI-205 | Pool: a fixed container | water | Part of the drawing baseline | AQ-25 | WT-041 |
| AQI-206 | Fountain basin: a fixed container | water | Part of the drawing baseline | AQ-25 | WT-041, WT-058 |
| AQI-207 | Puddles gain depth and life | stage 2 | Part of the drawing baseline. Waits for wet ground, after v1 | AQ-25, AQ-37 | WT-063 |
| AQI-208 | The wet-surface include reads the field | stage 2 | Part of the drawing baseline. Waits for wet ground, after v1 | AQ-25, AQ-37 | WT-063 |
| AQI-209 | Reflections without screen-space reflections | water | Part of the drawing baseline. Probes and sky. The planar reflection is later (AQ-26) | AQ-25, AQ-26 | WT-041 |
| AQI-210 | Caustics | water | A surface extra of the first version | AQ-26 | WT-041 |
| AQI-211 | Waterline and underwater | water | The camera can go under | AQ-24 | WT-042 |
| AQI-212 | A stencil plan | water | Part of the tooling and engineering block | AQ-31 | WT-042 |
| AQI-213 | Edges | water | Part of the drawing baseline | AQ-25 | WT-041 |
| AQI-214 | Liquid in props | water | A surface extra of the first version | AQ-26 | WT-041 |
| AQI-216 | An advected foam layer | water | Part of the drawing baseline | AQ-25 | WT-037 |
| AQI-217 | The X-ray grade and water | water | Part of the tooling and engineering block | AQ-31 | WT-042 |
| AQI-218 | A flood channel down to the harbour | water game | The one new water place | AQ-22 | WT-057 |
| AQI-301 | A splash kit driven by the splash event | water | Part of the drawing baseline | AQ-25 | WT-043 |
| AQI-302 | Replay-stable splash shapes | water | Part of the drawing baseline | AQ-25 | WT-043 |
| AQI-303 | Particles read the field and never write it | water | Part of the drawing baseline | AQ-25 | WT-043 |
| AQI-304 | Spray from the grid | water | An extra of the first version | AQ-30 | WT-039 |
| AQI-305 | Jets drawn as analytic arcs | water | Part of the drawing baseline | AQ-25 | WT-043 |
| AQI-306 | The hydrant in three layers by distance | water | Baked sequences plus ballistic particles. Baked column and ballistic particles. The particle-liquid layer is later | AQ-27 | WT-043, WT-059 |
| AQI-308 | The flood patch | water | All three solver layers are in the first version | AQ-15 | WT-039 |
| AQI-309 | The bake button | water | All three solver layers are in the first version | AQ-15 | WT-034, WT-040 |
| AQI-310 | A baked-sequence player | water | Baked sequences plus ballistic particles | AQ-27 | WT-040 |
| AQI-311 | A bake tool for water that repeats in dozens (jets, drain swirls, steam) | water | An extra of the first version | AQ-30 | WT-040 |
| AQI-312 | A slow-motion splash beat | water game | An extra of the first version | AQ-30 | WT-061 |
| AQI-313 | Wet trails | stage 2 | Part of the drawing baseline. Waits for wet ground, after v1 | AQ-25, AQ-37 | WT-063 |
| AQI-314 | Instance wetness | stage 2 | Part of the drawing baseline. Waits for wet ground, after v1 | AQ-25, AQ-37 | WT-063 |
| AQI-315 | Listeners for sound and camera | water | Part of the drawing baseline | AQ-25 | WT-043, WT-061 |
| AQI-316 | Wakes | water | In the scope of water events | AQ-02 | WT-043 |
| AQI-317 | The water tower spill | water game | A set piece of the first version | AQ-23 | WT-060 |
| AQI-318 | The breakable hydrant | water game | A set piece of the first version | AQ-23 | WT-059 |
| AQI-319 | Timed fountain jets and lawn sprinklers as obstacles and launches with a pattern to learn (AQI-106) | water game | The plaza fountain gets timed, launching jets. The fountain jets. Lawn sprinklers are later | AQ-35 | WT-058 |
| AQI-321 | Pedestrians get splashed by puddle spray and react, a small gag with a small score | game | An extra of the first version. Waits for wet ground, after v1 | AQ-30, AQ-37 | WT-064 |
| AQI-322 | Rain on every water surface | stage 2 | Part of the drawing baseline. Waits for wet ground, after v1 | AQ-25, AQ-37 | WT-063 |
| AQI-323 | Splash audio in classes (plop, slap, crash) chosen from the splash event's size and angle | water | Part of the drawing baseline | AQ-25 | WT-043, WT-061 |
| AQI-401 | Blood smears through the paint channel | water | In the scope of water events | AQ-02 | WT-045 |
| AQI-402 | The bleed event | water game | Blood plumbing; on by default, with off and a colour swap | AQ-29 | WT-062 |
| AQI-404 | A slow-motion blood pool | water | A blood behaviour of the first version | AQ-28 | WT-045 |
| AQI-405 | Blood in water | water | A blood behaviour of the first version | AQ-28 | WT-045 |
| AQI-406 | A stain layer for the run | water | Blood plumbing; on by default, with off and a colour swap | AQ-29 | WT-045 |
| AQI-407 | Blood settings | water | Blood plumbing; on by default, with off and a colour swap | AQ-29 | WT-045, WT-062 |
| AQI-411 | Water washes blood | water | A blood behaviour of the first version. Spills and bodies of water wash stains in v1; rain joins after v1 | AQ-28 | WT-045, WT-063 |
| AQI-412 | Blood on bodies | water | Blood plumbing; on by default, with off and a colour swap | AQ-29 | WT-045, WT-062 |
| AQI-501 | Water is a set of modules in the weather plugin | water game | Water and weather are one plugin | AQ-09 | WT-049 |
| AQI-502 | One repository and one install path | water game | Water and weather are one plugin | AQ-09, WX-04 | WT-049 |
| AQI-503 | GDScript and shaders only | water | Part of the tooling and engineering block. Revised by TQ-13: the environment physics module is C++; revised again by RQ-03: all CPU-side code is Rust | AQ-31, TQ-13, RQ-03 | WT-048 |
| AQI-504 | Presets as resources and one spawn call | water | Part of the tooling and engineering block | AQ-31 | WT-046 |
| AQI-505 | Explicit authoring nodes | water | Part of the tooling and engineering block | AQ-31 | WT-046 |
| AQI-506 | A gallery scene with numbered stages | water | Part of the tooling and engineering block | AQ-31 | WT-048 |
| AQI-507 | Debug views | water | Part of the tooling and engineering block | AQ-31 | WT-047 |
| AQI-508 | A budget view and a benchmark scene | water | Part of the tooling and engineering block | AQ-31 | WT-047 |
| AQI-509 | A Metal-first format test | water | Part of the tooling and engineering block | AQ-31 | WT-047 |
| AQI-510 | The field runs in the editor view, | water | Part of the tooling and engineering block | AQ-31 | WT-046 |
| AQI-511 | Simulation data files with a version and a hash | water | Part of the tooling and engineering block | AQ-31 | WT-034, WT-040 |
| AQI-512 | Adapters outside the core | water | Part of the tooling and engineering block | AQ-31 | WT-036, WT-049 |
| AQI-513 | A repo skill and an AGENTS.md entry for water work, as for the other addons (WI-613) | water | Part of the tooling and engineering block | AQ-31 | WT-048 |
| AQI-514 | Stable ids and names | water | Part of the tooling and engineering block | AQ-31 | WT-048 |
| AQI-515 | A look spike before the build | water | A spike before the build | AQ-32 | WT-032 |
| AQI-516 | A field spike before the build | water | A spike before the build | AQ-32 | WT-031 |
| AQI-517 | A bake round-trip spike before the build | water game | A spike before the build | AQ-32 | WT-034 |
| AQI-018 | A second back end to compare in a spike | later | Comes back if the field spike (WT-031) shows compute is fragile | AQ-13 | — |
| AQI-020 | A floor tier with no solver | later | Comes back if the field spike (WT-031) shows compute is missing or too slow somewhere | AQ-13 | — |
| AQI-114 | Spill variants | later | One bake first; variants after the tower spill works | AQ-21 | — |
| AQI-215 | Dry lines | later | Looks only; after wet ground exists | AQ-26 | — |
| AQI-219 | Hilltop backyard pools in Z1: one full (splash target, soft landing), one drained (a bowl) | later | Not picked as a place yet; the pool preset is ready for it | AQ-22 | — |
| AQI-220 | A downtown rooftop pool in Z2, reached by a roof gap | later | Not picked as a place yet | AQ-22 | — |
| AQI-221 | A flooded construction pit in Z3 under the crane and scaffolding | later | Not picked as a place yet | AQ-22 | — |
| AQI-307 | A particle-liquid module | later | Comes back if baked sequences are not enough for the hero moments | AQ-27 | — |
| AQI-320 | More things that spill when they break | later | After the hydrants and the tower | AQ-23 | — |
| AQI-403 | A blood pool that grows under a resting body through a growth mask, then stays | later | The slow-motion pool comes first | AQ-28 | — |
| AQI-408 | Mud, oil and paint as presets of the same solver by numbers alone (slow, sticky, opaque) | later | "paint, oil and mud can follow later" | AQ-02 | — |
| AQI-410 | Paint and oil with gameplay | later | "paint, oil and mud can follow later" | AQ-02 | — |

## Gas, fire and the fluid sky (interview 22)

Ideas described in [ideas/14](ideas/14_gas_fire_fluid_sky.md). `gas` and `fire` are plugin work, `gas game` and `fire game` are game code and content; all ship in v1, with fire built last (FQ-16).

| Idea | Title | When | Decision | Decided as | Tasks |
|---|---|---|---|---|---|
| FQI-001 | Gas containers | gas | Gas is part of the one field | FQ-01 | WT-066 |
| FQI-002 | A smoke renderer without volumetric fog | gas | The gas has to be drawn on every preset | FQ-01 | WT-067 |
| FQI-003 | Baked gas loops | gas | The cheap form for repeated and far plumes | FQ-01 | WT-068 |
| FQI-004 | Steam | gas | A gas effect of v1 | FQ-01 | WT-068, WT-069, WT-074 |
| FQI-005 | Crash dust | gas | A gas effect of v1 | FQ-01 | WT-068, WT-069 |
| FQI-006 | Smoke | gas | A gas effect of v1 | FQ-01 | WT-068, WT-069 |
| FQI-007 | Flames and sparks | fire | Fire is a gas effect of v1 | FQ-01 | WT-071 |
| FQI-008 | Gas in the field spike | water | The spike is widened | FQ-03 | WT-031 |
| FQI-009 | A baked fluid sky | stage 1 | The sky is fluid-simulated and stays the same for everyone | FQ-04 | WT-065 |
| FQI-010 | Fire and steam rules are game code | gas game | Fire and steam change gameplay | FQ-05 | WT-070, WT-072 |
| FQI-011 | Timed steam vents | gas game | Learnable timing | FQ-09 | WT-070 |
| FQI-012 | Fire set pieces | fire game | A fire place of v1 | FQ-06 | WT-075 |
| FQI-013 | Crash fires | fire game | A fire place of v1 | FQ-06 | WT-072, WT-075 |
| FQI-014 | The burning ragdoll | fire game | A fire place of v1 | FQ-06 | WT-075 |
| FQI-015 | Deterministic fire spread | fire game | Fire spreads over objects and ground | FQ-12 | WT-072 |
| FQI-016 | Fire limits | fire game | Capped and burns out | FQ-13 | WT-072 |
| FQI-017 | The burn meter | fire game | A new injury | FQ-14 | WT-073 |
| FQI-018 | Water against fire | fire game | Water puts it out | FQ-15 | WT-074 |
| FQI-019 | A setting for burning bodies | fire game | On, with an off switch | FQ-11 | WT-075 |
| FQI-020 | Golden replays and an epoch for fire and steam | fire game | Needed because the rules score | FQ-05 | WT-070, WT-076 |
| FQI-021 | Pipe flame jets | later | Not picked as a fire place | FQ-06 | — |
| FQI-022 | A fixed wind per spot | fire game | Steers fire spread; part of the spot state | FQ-17 | WT-071, WT-072 |

## The technical foundation (interview 23)

Ideas described in [ideas/15](ideas/15_technical_foundation.md); the details are in the [technical spec](technical_spec.md). They use the existing "When" values: where the idea lands first.

| Idea | Title | When | Decision | Decided as | Tasks |
|---|---|---|---|---|---|
| TQI-001 | A headless integer core with a dependency rule | stage 1 | The simulation may use the core, so the core must be checkable like a host's simulation code | TQ-10 | WT-001, WT-002, WT-009 |
| TQI-002 | Integer rules | stage 1 | GDScript truncates and wraps; grid maths needs floor division | TQ-10 | WT-002, WT-003 |
| TQI-003 | One data container, `.ovcd` | water | Baked simulation data needs one hashed, versioned format | TQ-10 | WT-077, WT-009 |
| TQI-004 | Versioning | stage 1 | A vendored plugin must be provably unedited | TQ-10 | WT-001, WT-009 |
| TQI-005 | One GPU frame driver | water | Main-device work belongs on the render thread, once per frame | TQ-10 | WT-078 |
| TQI-006 | A shared kernel library with a format probe | water | The spikes' code is thrown away; field, gas, bakes and clouds share kernels | TQ-10 | WT-078, WT-031 |
| TQI-007 | Solver choices | water | Stable, portable algorithms with stated limits; the pressure options revised after the source study | TQ-10, TQ-16 | WT-037, WT-039, WT-045, WT-066 |
| TQI-008 | Field time | water | Same feel at every frame rate and in slow motion | TQ-10 | WT-035 |
| TQI-009 | Gathered inputs | water | No float atomics on Metal | TQ-10 | WT-036 |
| TQI-010 | View slots | water | Global parameters are process-wide; play and clip export draw at once | TQ-10 | WT-078, WT-035 |
| TQI-011 | GPU floaters | water | Things drift with the water, with no readback | TQ-01 | WT-082 |
| TQI-012 | The Deck GPU budget split | stage 1 | 6 ms of 14 ms for Rheo | TQ-02 | WT-007, WT-031, WT-081 |
| TQI-013 | Memory and CPU budgets | stage 1 | Every module reports against a target; the simulation line now covers the plugin's rules | TQ-10, TQ-11 | WT-007, WT-047, WT-089 |
| TQI-015 | One spot environment state | water game | Three tasks defined parts of it | TQ-10 | WT-080 |
| TQI-016 | A cosmetic event track | water game | Scrubbing does not re-simulate | TQ-09 | WT-083, WT-036 |
| TQI-017 | Environment state as the owner's world events | fire game | Fits O-10: each player owns their simulation | TQ-08 | WT-055, WT-072 |
| TQI-018 | A GPU test bench and an evidence protocol | stage 1 | Headless Godot has no GPU; only the Mac exists | TQ-03, TQ-05 | WT-079, WT-003, WT-047 |
| TQI-019 | A cloud cost probe first | stage 1 | The biggest risk is measured first | TQ-06 | WT-081 |
| TQI-020 | Intel Macs best effort | stage 1 | No machine to test MoltenVK | TQ-07 | WT-079 |
| TQI-021 | A loop-baking recipe | stage 1 | Clouds, gas and water loops need seamless loops | TQ-10 | WT-065, WT-040, WT-068 |
| TQI-022 | The epoch rule | water game | An epoch matters only once public boards exist | TQ-10 | WT-056, WT-076 |
| TQI-023 | Bake provenance and staleness | water | A bake must say where it came from and when it is stale | TQ-10 | WT-040, WT-038 |
| TQI-024 | Fire as a double-buffered integer step | fire | Order-independent, cheap and exact | TQ-04, TQ-11 | WT-088 |
| TQI-025 | Plug-and-play environment physics in the plugin | water | One plugin for several games, on any Godot physics server | TQ-11 | WT-084, WT-085, WT-086, WT-087, WT-088, WT-050, WT-051, WT-054, WT-055, WT-070, WT-072, WT-074 |
| TQI-026 | An extension API for games | water | Game-only rules build on the plugin instead of living in it | TQ-11 | WT-084, WT-052, WT-053, WT-073 |
| TQI-028 | Plug-and-play evidence | water | Proves the rules do not depend on Box3D | TQ-11 | WT-084, WT-050 |
| TQI-029 | The environment physics as a C++ module inside Rheo (Rust since RQ-03) | water | GDScript misses the CPU target several times over (E22); native code stays plug and play. Interview 24 made it Rust on gdext and moved all CPU-side code there | TQ-13, TQ-15, RQ-03 | WT-090, WT-084, WT-085, WT-086, WT-087, WT-088, WT-089 |
| TQI-030 | Our game builds the module from source | water game | Keeps the rule of no committed binaries in the host | TQ-14 | WT-091 |
| TQI-031 | A measured filter step for pressure | water | The shipped product uses it; it may be far cheaper on the Deck, but it leaks through walls. Measured by WT-031: built, but no tier uses it; the last fallback of Low | TQ-16, TQ-31, FQ-18 | WT-031, WT-078, WT-037, WT-066 |
| TQI-032 | Obstacles are walls in the solver | water | The spec left obstacles open (G21); walls stop flow at kerbs and benches | TQ-17 | WT-037, WT-078, WT-066 |
| TQI-033 | Cheap options measured per tier | water | Half-res pressure, downhill flow and a cheap floater mode may save Deck time | TQ-18 | WT-031, WT-037, WT-082 |
| TQI-034 | Linux correctness on software Vulkan | stage 1 | The Deck and desktop Linux run the Linux build; no Linux GPU machine exists | TQ-21 | WT-079 |
| TQI-035 | An examples project | stage 1 | A plugin for many games needs copyable examples for every effect, as the studied product has | TQ-22, TQ-25 | WT-092 |
| TQI-036 | Open water | water | The studied product covers lakes, seas, shores and rivers; we had only basins and pools | TQ-23 | WT-093 |
| TQI-037 | Snow and sand | stage 2 | Tracks in snow were wanted (WI-222); sand comes with it | TQ-23 | WT-094 |
| TQI-038 | Thick liquids | water | Presets of existing solvers, cheap to add | TQ-23 | WT-095 |
| TQI-039 | Ground mist | gas | Gas was only upright cards; mist lies on the ground | TQ-23 | WT-096 |
| TQI-040 | Two frontiers | water game | The plan mixed plugin work and game work by accident | TQ-24 | — (game tasks left this plan) |

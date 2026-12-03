# Ideas 07 · The plugin, its tools and its quality tiers

How the plugin is built, shipped and used. Sources and status values as in [ideas 01](01_core_clock_schedule.md).

| ID | Idea | From | Status |
|---|---|---|---|
| WI-601 | **A headless core and optional modules.** The core (clock in, state out) has no rendering code. Sky, clouds, fog, rain, surfaces, wind, lightning and audio are separate modules that only read the core. The plugin runs with any subset | R02#1, R02#2, R02 §8.3 | accepted → WT-001 |
| WI-602 | Each module maps the weather state to its own strength through a curve, so clouds come first, rain later and puddles last | R02#8 | accepted → WT-010 |
| WI-603 | **Quality tiers per module,** set by the game's presets (Deck, Low, Medium, High, Ultra), with a measured cost per tier on the Deck profile | R01 §2, R02#42, render §3 | accepted → WT-007 |
| WI-604 | **Full preview in the editor:** scrub the time of day and the weather in the editor view, with cover and wetness shown | R01#39 | accepted → WT-008 |
| WI-605 | An inspector with basic and advanced levels that hides settings which do not apply | R01#37 | accepted → WT-020 |
| WI-606 | Whole configurations saved as resources (a quality tier, a look per level) | R01#38 | accepted → WT-001 |
| WI-607 | **A debug panel:** force any mix of weather, show the forecast strip and the cost per module | R04#49, R02#42 | accepted → WT-008 |
| WI-608 | A no-code table that maps a weather value through a curve onto any material or node property | R02#20 | accepted → WT-020 |
| WI-609 | **Its own repository under `~/Repos/`,** with a demo project and tests. The game gets an exact copy of `addons/<name>/` at a pinned commit, like `godot_mcp/`, recorded in `game/addons/README.md` | game/addons/README.md, WX-04 | accepted → WT-001, WT-009 |
| WI-610 | **A determinism test suite:** the same seed and tick give the same state hash on every platform, checked in the plugin's CI and again in the game's golden tests | physics §6.3, WX-10 | accepted → WT-003 |
| WI-611 | **Stable ids:** preset ids, state value names and shader parameter names are `snake_case` and never renamed | AGENTS.md, R02#19 | accepted → WT-001 |
| WI-612 | No weather sync in multiplayer: every peer computes the same weather from the shared clock; a spot run names its condition id | WX-14, R02 §8.4 | accepted → WT-022 |
| WI-613 | A repo skill and an AGENTS.md entry for the plugin, as for the other addons | interview 14 | accepted → WT-009 |
| WI-614 | **GDScript and shaders only, no native code,** so the plugin has no binaries per platform | WX-04, WX-10 | accepted → WT-001 (revised by TQ-13: the environment physics module is C++) |
| WI-615 | The plugin registers its global shader parameters and project settings by itself when it is enabled | R01#14 | accepted → WT-001 |
| WI-616 | A look spike before stage 1 is built: the sky, clouds and fog in our art style, on the Deck profile, for the user's OK | plugins/sky-weather, PLG-16 | discarded |
| WI-617 | **A plain state object at the centre,** with no node: create it, seek it, compare it in tests. An optional autoload or a rig node wraps it; the game picks the wrapper | R03 §4 | accepted → WT-001; the optional autoload became the always-on `Rheo` singleton (RQ-38) |
| WI-618 | Global shader values are one set per project, so two views cannot show two weathers at once. Accepted as a limit: a clip or replay view shows one weather | R03 §3.5 | accepted → WT-001 |
| WI-619 | Game shaders that use the plugin's global values fail to compile when the plugin is off. The plugin is always enabled in the game, and its names and include path are frozen | R03 §3.5 | accepted → WT-001 |

# Ideas 13 · Water: plugin modules, tools and workflow

Water and weather are one plugin (AQ-09). The weather plan's [ideas 07](07_plugin_tooling.md) already cover the repository, tiers, ids and the editor preview; this file names what water adds.

Sources and status values as in [ideas 08](08_water_field_core.md).

| ID | Idea | From | Status |
|---|---|---|---|
| AQI-501 | **Water is a set of modules in the weather plugin.** The plugin has a headless core and optional modules (WI-601). Water adds: the field, water bodies, effects, and stains. Each can be left out | AQ-09, WI-601 | accepted (AQ-09) |
| AQI-502 | **One repository and one install path** for both, as the weather plan decided (WI-609, WX-04): its own repository under `~/Repos/`, an exact copy in `game/addons/` at a pinned commit | WI-609 | accepted (AQ-09, WX-04) |
| AQI-503 | **GDScript and shaders only.** The field runs in compute shaders, which need no native code, so the weather plan's "no binaries" idea (WI-614) holds for water too. The deterministic water rules are game code, outside the plugin (AQI-102) | WI-614, R09 §B | accepted (AQ-31; revised by TQ-13: the environment physics module is C++) |
| AQI-504 | **Presets as resources and one spawn call.** A preset holds every setting of a container or an effect. Designers pick "puddle", "canal", "hydrant" or "blood" and tune from there | R06#16 | accepted (AQ-31) |
| AQI-505 | **Explicit authoring nodes:** water volume, source, obstacle, drain, jet and flood patch. The plugin never scans the scene's colliders | R08#5 | accepted (AQ-31) |
| AQI-506 | **A gallery scene with numbered stages** in the plugin's demo project: every supported water case exists once and can be copied. The docs follow the same numbers | R06#17 | accepted (AQ-31) _Widened by TQ-22: an examples project with one scene per example ([examples](../examples.md))._ |
| AQI-507 | **Debug views:** wire boxes for the window, containers and activation ranges, a viewer for each field texture, and a warning when a budget overflows. In the game they go through the debug-draw wrapper | R06#18 | accepted (AQ-31) |
| AQI-508 | **A budget view and a benchmark scene:** field cost and material cost shown apart, measured per tier on the Deck profile (WI-603) | R06#19, WI-603 | accepted (AQ-31) |
| AQI-509 | **A Metal-first format test:** a small scene that runs every kernel and checks texture formats at start-up on Metal, Vulkan and D3D12. The Godot compute water addons that exist say they were tested on Windows only | R09#18, R09 §A | accepted (AQ-31) |
| AQI-510 | **The field runs in the editor view,** with a test disturber under the mouse, so water can be tuned without starting the game (WI-604) | WI-604 | accepted (AQ-31) |
| AQI-511 | **Simulation data files with a version and a hash.** The bake tool writes the integer data for volumes, jets and spills. The game loads it as simulation data and counts it in the content hash (as WI-412 does for spot conditions) | AQ-06, WI-412 | accepted (AQ-31) |
| AQI-512 | **Adapters outside the core.** The game writes a small adapter from its own bodies to the disturber list. The demo project ships one for Godot's physics bodies, which keeps the plugin usable by others later (AQ-04) | AQ-04, R09 §A | accepted (AQ-31) |
| AQI-513 | A repo skill and an AGENTS.md entry for water work, as for the other addons (WI-613) | WI-613 | accepted (AQ-31) |
| AQI-514 | **Stable ids and names:** preset ids, event names, texture and shader parameter names are `snake_case` and never renamed (WI-611) | WI-611, AGENTS.md | accepted (AQ-31) |
| AQI-515 | **A look spike before the build:** one puddle, one pool and one splash in our art style on the Deck profile, for the user's OK (as WI-616 does for the sky) | WI-616 | accepted (AQ-32) |
| AQI-516 | **A field spike before the build:** the follow window, the ripple and velocity layers and three readers, on Metal and on the Deck profile, to prove the core and measure it | AQI-017, AQI-018 | accepted (AQ-32) |
| AQI-517 | **A bake round-trip spike before the build:** bake one small spill, load its integer data in the simulation, and check tick for tick that what pushes a body matches what the picture shows | round 8, AQI-309, AQI-113 | accepted (AQ-32) |

## Questions raised when the ideas were written

Most were answered in interview 21. The rest are settled by the spikes (WT-031 to WT-034) or by the task that builds the idea.

- **Plan folders.** Water and weather are one plugin but two plan folders today. Keep both with cross-references, or merge them?
- **Build order.** The weather plan has stages (WX-02). Where does water sit in them?
- **The plugin's name.**

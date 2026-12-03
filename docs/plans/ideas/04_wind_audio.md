# Ideas 04 · Wind and audio

Sources and status values as in [ideas 01](01_core_clock_schedule.md).

| ID | Idea | From | Status |
|---|---|---|---|
| WI-301 | **One global wind:** a direction, a base strength and gusts from seeded noise over time. Everything reads it: rain slant, clouds, trees, flags, signs, litter, cloth, hair, ripples, sound. No effect invents its own wind | R01#20, R02#28, R04#16 | accepted → WT-005, WT-016 |
| WI-302 | **Gust fronts you can see:** gust strength is sampled by world position from one scrolling pattern, so a gust visibly crosses a plaza | R04 §4.7 | accepted → WT-016 |
| WI-303 | **Local wind zones,** authored: stronger wind on rooftops and in street canyons, sheltered courtyards, a draught through an underpass. The simulation and the visuals query the wind at a position | R02#29, WX-08 | accepted → WT-016, WT-024 |
| WI-304 | Small cosmetic wind sources: a passing skater, a ragdoll impact or a bus kicks up leaves and paper | R04#17 | accepted-later |
| WI-305 | **Wind shows before it acts:** litter, leaves and rain slant show the direction and the next gust | R04#14 | accepted → WT-016 |
| WI-306 | **Audio values and events for the game's audio system** (WX-11): rain strength, wind strength, a "how far inside" value, thunder with a delay from the strike distance, and the surface the rain falls on. The plugin ships a simple default player | R01#34, R04#31, WX-11 | accepted → WT-019 |
| WI-307 | Sound openings: doors and arcade mouths let outdoor sound back in, per direction | R01 §2 | accepted-later |
| WI-308 | A "guiding wind" option that draws a suggested line with leaves or paper | R04#15 | accepted → WT-029 |
| WI-309 | Ambience and music beds chosen by weather, zone and time | R02#43 | accepted-later |
| WI-310 | **The wind is one function of place and time,** written once for shaders and once for script, and a test checks that both agree | R03#25 | accepted → WT-005 |
| WI-311 | A wind-sway shader function for awnings, banners, cables and signs, with a stiffness value per object | R03#27 | accepted → WT-016 |

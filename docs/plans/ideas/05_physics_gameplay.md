# Ideas 05 · Physics and gameplay

Weather always affects physics (WX-01). Every idea here changes the simulation, so it must be deterministic, come from the core's quantised state through the adapter in `game/sim/weather/` (WX-10), and be exact in replays. The physics itself is game code, not plugin code. Sources and status values as in [ideas 01](01_core_clock_schedule.md).

| ID | Idea | From | Status |
|---|---|---|---|
| WI-401 | **Wet grip:** friction for wheels, shoes and sliding bodies falls with wetness, more on smooth materials (tile, metal, paint) than on rough ones (asphalt, brick). A table per surface class, as data constants | R04#7, WX-01 | accepted → WT-023 |
| WI-402 | **Puddle slide:** a board or a body that enters an authored puddle aquaplanes much further, with spray | R04#8 | accepted → WT-023 |
| WI-403 | **Dry spots:** ground under cover stays dry and keeps full grip, from the same cover data as the visuals (WI-205) | R04#23 | accepted → WT-023 |
| WI-404 | **Wind forces:** wind and gusts push the airborne skater, the ragdoll and light props. Drag only, from the global wind plus the local wind zones (WI-303) | R04#12, WX-01 | accepted → WT-024 |
| WI-405 | A small whirlwind that roams a plaza and spins a ragdoll into the air | R04#13 | discarded |
| WI-406 | **Lightning strikes on a seeded schedule.** The target is chosen by a simulation rule, a strike is a scored event with its own X-ray moment | R04#9, R02#26, WX-01 | accepted → WT-025 |
| WI-407 | **Lightning targets are authored attractors** (antennas, lamp posts, rails, cranes) plus the highest metal thing near them. A ragdoll or board touching a struck rail is hit too | R02#26, R04 §4.6 | accepted → WT-025 |
| WI-408 | **A tell before a strike:** metal sparks and hums for a few seconds, so the player can bail toward it or away from it | R04#10 | accepted → WT-025 |
| WI-409 | **A strike launches the ragdoll and pays out,** it is never a plain penalty; a cooldown stops farming | R04#11 | accepted → WT-025 |
| WI-410 | Frost: thin ice patches in the shade with almost no friction, visible as a sheen | R04#41 | accepted → WT-023 |
| WI-411 | **World hazards from weather:** flooded underpasses, bins and signs blown over, things falling in a storm, hail, slippery manhole covers and painted lines | WX-01 (2.3) | accepted → WT-026 |
| WI-412 | **Spot condition resource:** each spot has one authored condition (weather values, wind, wetness, time of day). It is simulation data, part of the content hash, and named in the replay header | WX-05 | accepted → WT-022 |
| WI-413 | **Weather modifiers for the daily challenge:** a `ModifierDef` that replaces the spot condition for the day ("gale day", "flood day"), on the daily board | R04#36, WX-05, online §2.2 | accepted → WT-022 |
| WI-414 | **Bad weather is short, fairly rare and comes with an upside** (a view boost, a special gag), so nobody quits on a rainy day | R04#37 | accepted → WT-010 |
| WI-415 | An "always sunny" switch for free skating | R04#38 | discarded |
| WI-416 | **A physics spike first:** how much wind force and how little friction the ragdoll and the skate controller take before they look broken or stop being fun | R04 §9 q9 | accepted → WT-021 |
| WI-417 | An umbrella a ragdoll can catch for wind lift | R04#30 | discarded |
| WI-418 | Soft landings: leaf piles and snow banks cushion a fall | R04#40, R04#42 | discarded |
| WI-419 | **Visual options never change physics:** hiding screen rain, capping fog or softening flashes changes only the picture | R04#48 | accepted → WT-030 |
| WI-420 | Fog and heavy rain never hide the line: a visibility floor near the player | render §1, R04 §6.3 | accepted → WT-015 |
| WI-421 | In free skating, physics weather is on: grip, wind and strikes follow the world weather, with no ranking | WX-01, WX-07 | accepted → WT-022 |

# Ideas 06 · The living world and the player

How the rest of the game reacts (WX-13) and what the player sees and controls. These are game features that read the plugin; they are not plugin code. Sources and status values as in [ideas 01](01_core_clock_schedule.md).

| ID | Idea | From | Status |
|---|---|---|---|
| WI-501 | **Pedestrians react:** umbrellas, running for cover, fewer people in a storm, more in the sun. They are physics obstacles, so the reaction is deterministic and reads the simulation-side state | R04#29, WX-13 | accepted → WT-027 |
| WI-502 | **Traffic reacts:** wipers and lights, slower driving and longer braking on wet roads. Deterministic | WX-13 | accepted → WT-027 |
| WI-503 | **The skater reacts:** wet clothes and hair, dripping, breath in the cold, a soaked board. Cosmetic only | R01#27, R04#46, WX-13 | accepted → WT-028 |
| WI-504 | **Set dressing reacts:** awnings and flags flap, hanging signs and lamps swing, litter and leaves blow, shop lights mirror on wet streets. Cosmetic unless a prop is a physics body | R04 §4.7, WX-13 | accepted → WT-028 |
| WI-505 | **A forecast app in the phone:** the exact weather for the next hours, from the forecast call (WI-009) | R04#5, WX-13 | accepted → WT-029 |
| WI-506 | **Weather on the clip:** the clip shows the conditions (a tag, the wet lens) and bad-weather crashes earn a view boost. A lightning strike is its own boost | WX-13, R04#37 | accepted → WT-029 |
| WI-507 | Change the weather of a finished clip for looks (add rain or night to a dry run) | R04#28 | discarded |
| WI-508 | **Accessibility options:** soft or no lightning flashes, screen rain off, thunder volume. They never change physics (WI-419) | R04 §7 | accepted → WT-030 |
| WI-509 | Storm nights as shared events: because everyone has the same weather (WX-14), the phone can announce "storm at 21:00" | WX-14, R04 §2.2 | accepted → WT-029 |
| WI-510 | Wet streets at night: reflections of lamps and signs, through reflection probes on the Deck and screen-space reflections on High and Ultra | R04 §4.1, render §2 | accepted → WT-014 |
| WI-511 | Weather challenges: "break a bone in a thunderstorm", "ride a gust across the gap" | meta spec, R04#35 | discarded |
| WI-512 | Developer weather controls: force any time and weather, scrub the day, show the forecast. Never a player feature | WX-07 | accepted → WT-008 |

# Ideas 01 · Core, clock and schedule

How the weather is modelled, where it comes from and how the game reads it. Sources: `R01#4` means idea candidate 4 in [research 01](../research/01_unreal_fab.md); `R02` is [Unity](../research/02_unity_asset_store.md), `R03` [Godot](../research/03_godot_ecosystem.md), `R04` [games and techniques](../research/04_games_and_techniques.md). `WX-nn` is a decision in [interview 20](../../interviews/20_weather_system.md).

Status: `new` · `accepted` · `accepted-later` · `discarded` · `merged`.

| ID | Idea | From | Status |
|---|---|---|---|
| WI-001 | **Small continuous weather state.** A handful of values from 0 to 1: cloud cover, fog, wind, rain, snow, dust, thunder. Presets, local modifiers and overrides all blend these same values. Everything visible derives from them | R01#1, R02 §8.1 | accepted → WT-002 |
| WI-002 | **A slow surface state apart from the sky state:** surface wetness, puddle level, snow cover. Each rises and falls at its own rate, so streets stay wet after the rain and puddles dry last | R01#2, R02#18, R04#18 | accepted → WT-010 |
| WI-003 | **Weather is a pure function of seed and time.** A generator turns a seed and a day index into a timeline of keyframes. Nothing depends on frame rate or stored state. A seek to any time is free | R01#4, R04#1 | accepted → WT-002 |
| WI-004 | **The surface state is part of the timeline.** The generator steps wetness, puddles and snow once, in integer maths, when it builds the day, and stores them as keyframes. Nothing integrates per frame, so a replay seek needs no stepping | R01 §6, R02 §10, R04 §9 q5 | accepted → WT-010 |
| WI-005 | **Presets are resources that hold only state values,** with a button that saves the current state as a preset. Stable `snake_case` ids | R01#3 | accepted → WT-002 |
| WI-006 | **A preset also carries its schedule data:** duration range, base chance and tags (rainy, stormy, foggy, windy) | R02#6, R02#39 | accepted → WT-010 |
| WI-007 | The true state is a weight per preset; "current weather" is the preset with the highest weight | R02#5 | accepted → WT-010 |
| WI-008 | **Schedule rules as data:** weighted pick per season, rules for what may follow what (by preset or tag), no repeats, no big jumps in cloud cover, shorter storms. An editor check flags dead ends and unreachable presets | R01#6, R02#13, R02#14, R02#16 | accepted → WT-010 |
| WI-009 | **Forecast call:** the next N spells with their start times and strengths. It falls out of WI-003 | R01#5, R02#12, R04#5 | accepted → WT-010 |
| WI-010 | **One fixed order of sources:** world schedule, then local modifiers, then events, then a spot or challenge condition, then a developer override. A source may pin a single value | R01#7 | accepted → WT-010 |
| WI-011 | **Global state and local state.** The simulation reads the global state plus authored local modifiers by position. Each view (camera, clip camera, split screen) has an anchor that visuals and audio follow, never "the player" | R01#8, R02#25 | accepted → WT-002 |
| WI-012 | **The world clock.** UTC time gives a day index and a time of day; a 40-minute day means 36 game days per real day. The plugin takes time from the host through one interface and never owns a clock | R01#9, R02#3, WX-14 | accepted → WT-002 |
| WI-013 | Fixed phases each tick: read time, evaluate timeline, apply local modifiers, publish values, emit signals | R02#4 | accepted → WT-002 |
| WI-014 | Rain turns to snow when the temperature input falls below a threshold, without a new schedule roll | R02#17 | accepted → WT-010 |
| WI-015 | **Season and temperature are inputs of the model from the start** (WX-09). Temperature is a slow output of season, time of day and weather; nothing simulates it | R01 §2, R02 §2.9 | accepted → WT-010 |
| WI-016 | **Replay weather header:** core version, seed, day index and start tick for free skating, or the spot condition id for spot runs. Small and stable | R04#4 | accepted → WT-009, WT-022 |
| WI-017 | **Signals with thresholds and hysteresis,** past tense: `rain_started`, `rain_stopped`, `storm_started`, `fog_formed`, `lightning_struck`. Emitted in a fixed order | R01#26, R02#38 | accepted → WT-010 |
| WI-018 | Rain strength is named in weather-service classes: drizzle, light, moderate, heavy, storm | R04#50 | accepted → WT-010 |
| WI-019 | Game-defined weather values: a game declares its own value (for example pedestrian density), sets it per preset, and gets it blended like the built-in ones | R02#21 | accepted → WT-010, WT-027 |
| WI-020 | A second, lighter "ambience" layer with its own schedule: steam, blowing litter, pollen, fireflies | R02#11 | accepted → WT-010 |
| WI-021 | A storm cell as an object that crosses the district on a seeded path, so it rains on one block and not the next | R01#36, R04#6 | accepted-later |
| WI-022 | Real-world weather from a web service | R02 §5, R04 §5 model I | discarded |
| WI-023 | **The seed and the date come from the player's own UTC clock** and a seed in the build, so it works offline. A server "weather of the day" is not needed, because free skating is never ranked | R04#2, R04 §9 q3 | accepted → WT-002 |
| WI-024 | No save data for weather: it is recomputed from the clock | R02#40 | accepted → WT-002 |
| WI-025 | Every module must handle a time jump (replay seek, spot start) and land on the right values | R02#41 | accepted → WT-002 |
| WI-026 | **The core speaks integers.** State values are quantised (for example 0 to 255, wind as a small integer vector) and the generator uses seeded PCG streams and integer maths only, so the result is the same on every platform (physics §6) | WX-10, physics §6 | accepted → WT-002 |

# Research 04 · Shipped games, techniques and weather as gameplay

- Researched: 2026-12-02.
- How it was checked: Web searches and page fetches. The search tool returns short summaries of the result pages, and the fetch tool returns a summary of one page. So most "checked" claims rest on a summary of a page, not on a full read. I could read these pages in some depth: Sébastien Lagarde's "Water drop" posts 2a, 2b and 3b, the Game Developer articles on Ghost of Tsushima wind and Just Cause 4 aerodynamics, Ubisoft's Far Cry 6 weather article, the Thunderstore page of a skate rain mod, and the ZeldaMods WorldMgr page. I could NOT read any slide deck (PDF files did not parse). Several sites refused or failed: the EA forums (403), Zelda Dungeon (403), the Eurographics library (403), PC Gamer's rain article (cut off), an EA Battlefield page (404). I did not retry them.
- Labels used in this file:
  - **[S]** = seen in a source this session (page summary or search summary). URL given nearby.
  - **[M]** = from memory, not re-checked.
  - **[NV]** = not verified. Treat as a lead, not as a fact.
  - **[G]** in the idea table = the idea changes physics or score. It needs determinism, replay data and a fairness rule.

## 1. Summary (10 lines at most)

1. No skate game ships real dynamic weather. The 2025 `skate.` kept one fixed time of day for three seasons; the studio named a consistent look and technical limits as causes [S]. Real skaters avoid rain because water ruins deck, bearings and grip tape [S].
2. Games that make weather fun for physics treat it as a **local toy with an upside**: Fortnite tornadoes and lightning, Just Cause 4 wind volumes, Zelda lightning on metal [S]. Global "everything is worse" weather loses players: PUBG removed rain and fog because players quit those rounds [S].
3. The best fit for replays and leaderboards is weather as a **pure function of a seed and a time value**. Far Cry 6 uses an authored hourly forecast file [S]. Animal Crossing fixes all weather from one island seed [S]. Sea of Thieves moves one storm on a path that is the same on all servers [S]. iRacing gives every split at the same time slot the same weather [S].
4. Competitive modes usually switch gameplay weather off or fix it: Fortnite competitive playlists, Pokémon GO ranked battles [S].
5. Wet surfaces are cheap. Lagarde's method only changes albedo, roughness and normal from two or three scalars (wet level, puddle level) [S]. The whole rain package cost about 3 ms on a PS3 [S].
6. Rain itself is best done as camera-attached layers plus a small top-down depth map for "is this spot under a roof" [S].
7. Ray-marched clouds cost about 2 ms on a PS4 after heavy optimisation [S]. That is too much for a 14 ms Steam Deck frame at street level. Layered 2D clouds are the safe choice.
8. Wind works well as one global vector plus noise, with small invisible local wind sources. That is what Ghost of Tsushima shipped [S].
9. A forecast the player can see is a loved feature in many games (Zelda, Stardew Valley, Death Stranding, iRacing) [S].
10. Lightning needs a flash limiter: at most three flashes per second, and a user option [S].

## 2. Shipped games

### 2.1 Table

| Game | Weather model | Standout idea | Source |
|---|---|---|---|
| Horizon Zero Dawn / Forbidden West (Nubis clouds) | Ray-marched volumetric clouds. Cloud shapes come from noise plus 2D "instructions", not stored 3D data [S]. A 2D weather map drives coverage and type [M]. | The 2015 prototype ran in under 2 ms on PS4 [S]. Nubis Evolved quotes about 2 ms and adds temporal upscaling, superstorms and lightning inside clouds [S]. Burning Shores uses voxel clouds and is PS5 only [S]. | [s2015 slides](https://www.advances.realtimerendering.com/s2015/The%20Real-time%20Volumetric%20Cloudscapes%20of%20Horizon%20-%20Zero%20Dawn%20-%20ARTR.pdf), [Nubis 2017](https://www.guerrilla-games.com/read/nubis-authoring-real-time-volumetric-cloudscapes-with-the-decima-engine), [Nubis Evolved](https://advances.realtimerendering.com/s2022/SIGGRAPH2022-Advances-NubisEvolved-NoVideos.pdf), [Superstorms talk](https://gdcvault.com/play/1027688/The-Real-Time-Volumetric-Superstorms) |
| Red Dead Redemption 2 | One integrated volumetric system for clouds, fog and sky. Weather follows a time and location cycle. Some types only occur in some regions [S, fan sources]. | Rain clouds, lightning and rainbows in one system. The rainbow is an art effect, not physically based [S, attendee notes]. | [SIGGRAPH 2019 course](https://advances.realtimerendering.com/s2019/index.htm), [attendee notes](https://carlos-lopez-garces.github.io/blog/misc/2019-08-02-siggraph-2019), [graphics study](https://imgeself.github.io/posts/2020-06-19-graphics-study-rdr2) |
| Ghost of Tsushima | One global wind vector. Its strength varies over the map with time-varying Perlin noise. No fluid simulation [S]. | Wind is the navigation UI ("Guiding Wind"). Invisible "vorticles" add local swirls. Photo mode exposes wind, weather and particle type [S]. | [Game Developer write-up](https://gamedeveloper.com/design/using-vorticles-to-simulate-wind-in-i-ghost-of-tsushima-i-), [GDC Vault](https://gdcvault.com/play/1027350/Blowing-from-the-West-Simulating) |
| God of War (2018) | A 3D GPU fluid simulation of wind around the player. "Wind motors" push it, "wind receivers" read it [S, session texts]. | One wind field for plants, cloth, hair and particles. A third-party study reports a 32×32×16 velocity volume [S, secondary]. | [GDC Vault: Wind Simulation](https://gdcvault.com/play/1025972/Wind-Simulation-in-God-of), [GDC Vault: Interactive Wind](https://gdcvault.com/play/1026036/Interactive-Wind-and-Vegetation-in), [frame study](https://www.mamoniem.com/behind-the-pretty-frames-god-of-war/) |
| Forza Horizon 3 / 4 / 5 | Skies captured on location as time-lapse. The capture also gave cloud shadow, fog, rainfall and temperature data [S, FH4]. FH4: four seasons, one per real week, the same for every player [S]. FH5: regional weather and season-bound storms [S]. | The whole player base shares the season. In FH5 you can see a storm and drive to it [S]. | [GTPlanet interview](https://gtplanet.net/forza-horizon-4-dev-interview-recreating-uk-weather-the-arcade-sim-spectrum), [Xbox Wire](https://news.xbox.com/en-us/2018/08/10/fh4_seasons_change_everything/), [GamesRadar FH5 storms](https://www.gamesradar.com/forza-horizon-5-will-add-two-new-weather-effects-tropical-storms-and-dust-storms) |
| DriveClub | Dynamic weather added after launch. Press reports say rain and snow particles are physically simulated and wind-driven [S, press only]. | Windscreen drops move with air pressure. Surfaces dry in tunnels. Drying speed depends on time of day and elevation [S, press only]. No technical talk found [NV]. | [PlayStation Blog](https://blog.playstation.com/?p=135255), [GamingBolt](https://gamingbolt.com/driveclub-uses-real-world-weather-physics-weather-effects-compared-with-forza-horizon-2) |
| GTA V / GTA Online | A fixed list of about 14 named weather types (ExtraSunny, Clear, Clouds, Smog, Foggy, Overcast, Rain, Thunder, Clearing, Neutral, Snow, Blizzard, Snowlight, Xmas) [S, mod pages]. A data file (`weather.xml`) holds the cycle and weights [S, mod pages; exact rules NV]. GTA Online shares one clock across players [S, weak source]. | Named presets and a data-driven cycle that modders can edit. GTA III's cycle repeated every 64 in-game hours according to a former developer [S, secondary]. | [mod page listing names](https://www.gta5-mods.com/scripts/custom-weather-cycle), [mod page with weights](https://ru.gta5-mods.com/misc/balanced-weather-mod), [GTA III article](https://www.sportskeeda.com/gta/gta-3-s-dynamic-weather-effects-explained-ex-rockstar-dev) |
| GTA 6 (announced details) | Rockstar says the system is now "much more localized and persistent" (Owen Shepherd, via Game Informer) [S, reported]. | Storm systems move over the map. Hurricanes, rainbows, puddles that stay after rain, people seeking shelter [S, reported]. | [GamesRadar](https://www.gamesradar.com/games/grand-theft-auto/gta-6s-weather-is-completely-re-engineered-from-red-dead-redemption-2-and-it-has-hurricanes-rainbows-proper-cloud-formations-and-more/), [GamingBolt](https://gamingbolt.com/gta-6s-weather-system-includes-moving-storm-systems-dense-atmospherics-and-hurricanes) |
| Zelda: Breath of the Wild / Tears of the Kingdom | Nine weather types in the code (Bluesky, Cloudy, Rain, HeavyRain, Snow, HeavySnow, ThunderStorm, ThunderRain, BlueskyRain) [S]. Weather is per climate region and changes about every four in-game hours [S, fan wiki]. | Weather is a mechanic: wet rock makes climbing slip, rain puts out fire, puddles form and dry, lightning hits metal gear after a spark warning [S]. A forecast sits on the HUD [S]. | [ZeldaMods WorldMgr](https://zeldamods.org/wiki/WorldMgr), [Zelda Wiki: Weather](https://zeldawiki.wiki/wiki/Weather), [Zelda Wiki: Lightning](https://zeldawiki.wiki/wiki/Lightning) |
| Sea of Thieves | The storm is one entity. A wiki says it follows a set loop and is synchronised across all servers; another wiki page describes the path differently [S]. It is light at the edge and heavy at the centre [S]. | Weather as a place you can see from far away and choose to enter. Clouds are rendered without ray-marching, inspired by "mega-particles" [S]. | [wiki: Storms](https://seaofthieves.wiki.gg/wiki/Storms), [SIGGRAPH 2018 talk](https://history.siggraph.org/?p=84316) (DOI 10.1145/3214745.3214820) |
| Microsoft Flight Simulator (2020) | Real-world model data from Meteoblue feeds the atmosphere. Clouds are a volumetric rendering layer on top [S]. | "Live weather" as a selling point. It does not match airport reports exactly [S, forums]. | [Meteoblue blog](https://www.meteoblue.com/en/blog/article/show/40088_meteoblue+live+weather+data+in+Microsoft+Flight+Simulator), [PC Gamer](https://www.pcgamer.com/heres-how-microsoft-flight-simulator-creates-its-realistic-weather) |
| Assassin's Creed IV: Black Flag | Wetness is stored in the G-buffer and changes gloss and albedo at lighting time [S]. GPU-simulated rain, procedural ripples, screen-space reflections [S]. | Froxel volumetric fog at about 1.1 ms [S]. | [Wronski GDC 2014 slides](https://bartwronski.com/wp-content/uploads/2014/03/ac4_gdc.pdf), [Digital Dragons slides page](https://bartwronski.com/2014/05/09/digital-dragons-2014-slides/), [fog talk](https://www.advances.realtimerendering.com/s2014/wronski/bwronski_volumetric_fog_siggraph2014.pdf) |
| Assassin's Creed Shadows ("Atmos") | Simulated wind, rain, cloud cover and seasons that influence each other [S]. | The art director said the team did not want seasons to feel like a punishment [S]. | [Ubisoft: Inside Anvil](https://news.ubisoft.com/en-us/article/6u0kflsdY20YlnZks7rUeG/inside-anvil-the-technology-powering-assassins-creed-shadows), [GamesRadar](https://gamesradar.com/games/assassin-s-creed/each-of-assassins-creed-shadows-four-seasons-features-different-kinds-of-weather-but-that-wont-affect-gameplay-because-ubisoft-doesnt-want-it-to-have-a-negative-impact) |
| Assassin's Creed Unity / Origins / Valhalla | Nothing found this session [NV]. Origins has sandstorms and heat mirages [M]. | — | — |
| Far Cry 6 | Presets in a weather database. A text "forecast" file gives one preset per hour, up to five day cycles per region. Regions have min and max curves. Missions can override [S]. | Wetness shadow map for static objects, ray casts for dynamic ones. Puddles are decals that grow from the centre. Weather is replicated in co-op [S]. | [Ubisoft article](https://www.ubisoft.com/en-us/company/how-we-make-games/technology/articles/simulating-tropical-weather-in-far-cry-6) |
| Death Stranding | "Timefall" rain ages cargo containers. Shelters stop and repair the damage [S]. | A story mission unlocks a forecast on the map for the next 30 minutes [S, guides]. | [GameSpot guide](https://www.gamespot.com/articles/death-stranding-timefall-guide-how-weather-works-a/1100-6471005), [forecast guide](https://gameplay.tips/guides/5734-death-stranding.html) |
| The Witcher 3 | Weather is generated from probabilities [S, artist interview]. | Audio follows weather parameters (wind strength, rain, storm) through blend containers [S]. | [DualShockers interview](https://www.dualshockers.com/the-witcher-3-wild-hunt-artist-talks-about-weather-lighting-consoles-graphics-and-much-more/), [Audiokinetic blog](https://www.audiokinetic.com/en/blog/the-witcher-3-wild-hunt-game-audio-wwise-tour) |
| Cyberpunk 2077 | About eight states (Sunny, Rain, Fog, Pollution, Toxic Rain, Sandstorm, Light Clouds, Cloudy). A modder counted 18 state-to-state transitions in two "paths" [S, mod pages]. | Patch 1.61 gave pedestrians umbrellas [S]. | [mod: weather rebalance](https://www.nexusmods.com/cyberpunk2077/mods/3196), [GameSpot on 1.61](https://gamespot.com/articles/new-cyberpunk-2077-patch-gives-everyone-in-night-city-an-umbrella/1100-6508989/) |
| Marvel's Spider-Man 1 / 2 | Weather and time of day are fixed per mission [S]. | The first game let players pick weather and time after the story [S, headline]. The second added time of day later, but not weather [S]. | [ComicBook](https://comicbook.com/gaming/news/spider-man-ps4-time-of-day-weather/), [Push Square](https://www.pushsquare.com/news/2024/03/spider-man-2s-massive-new-gameplus-update-is-finally-here-mission-replay-and-more-included) |
| Watch Dogs: Legion | Rainy London [S]. Weather model not found [NV]. | Ray-traced reflections on wet streets. Screen-space reflections lose objects that leave the view [S]. | [NVIDIA](https://www.nvidia.com/en-us/geforce/news/watch-dogs-legion-pc-rtx-dlss-out-now/) |
| Fortnite | Tornadoes and lightning clouds spawn at random times and places in a match [S]. | Lightning: small damage, sets ground on fire, gives a speed boost, then a cooldown. Standing in water or on the highest point raises the chance. Tornadoes lift players with no fall damage. Both are off in competitive playlists [S]. | [Epic patch notes](https://www.fortnite.com/news/fortnite-battle-royale-v19-01-jan-11-hotfix-tornadoes-and-lightning-crop-up?lang=en-US), [GamesRadar](https://gamesradar.com/fortnite-tornadoes-lightning-weather) |
| Minecraft | Two independent countdown timers, rain and thunder. A storm needs both active [S]. | Simple and readable. A game rule switches the cycle off; a command sets the weather [S]. Lightning rods attract strikes [M]. | [Minecraft wiki: Weather](https://minecraft.fandom.com/wiki/Weather), [minecraft.wiki: Lightning bolt](https://minecraft.wiki/w/Lightning_bolt), [tick docs](https://techmcdocs.github.io/pages/GameTick/Weather) |
| Stardew Valley | Tomorrow's weather is decided at the start of each day, from season probabilities and some fixed dates [S]. | The TV forecast is a daily ritual. A Rain Totem item forces rain and updates the forecast [S]. | [wiki: Weather](https://stardewvalleywiki.com/Weather), [wiki: Modding weather data](https://stardewvalleywiki.com/Modding:Weather_data) |
| Animal Crossing: New Horizons | Each island has one weather seed. It fixes the weather for years [S]. | A fan tool forecasts to the hour, including meteor showers, rainbows and aurora [S]. | [MeteoNook project](https://wuffs.org/projects/acnh), [Nintendo Life](https://www.nintendolife.com/news/2020/06/fan-made_animal_crossing_tool_predicts_your_islands_weather_meteor_showers_and_rainbows) |
| Gran Turismo 7 | Air temperature, humidity and road temperature change with weather [S]. Not every track has rain [S]. | Puddles form in fixed low spots and dry last. A dry line appears. It can rain on one part of a long track only [S]. A forum claim says the dry line is pre-set, not driven by cars [NV]. | [Traxion](https://traxion.gg/gran-turismo-7-features-detailed-dynamic-weather-but-not-at-every-track/), [GTPlanet thread](https://www.gtplanet.net/forum/threads/gran-turismo-7-track-conditions.394429/) |
| Project CARS 2 (LiveTrack 3.0) | Water soaks into surfaces and pools through a fluid model. Heat dries the track faster, shade slower. Cars lay rubber [S]. | The grip map of the track is alive and local. | [Xbox Wire](https://news.xbox.com/en-us/2017/09/22/project-cars-2-available-now-xbox-one/), [GTPlanet](https://gtplanet.net/project-cars-2s-livetrack-3-0-system-models-track-temps-based-angle-sun) |
| Assetto Corsa Competizione | A stochastic weather model. Wetness depends on rain, sun and temperature. The racing line dries faster because cars pass over it [S]. | — | [Unreal Engine interview](https://www.unrealengine.com/en-US/developer-interviews/assetto-corsa-competizione-leans-into-realism-to-create-the-ultimate-racing-sim) |
| iRacing | Three modes: static, forecast (generated, can be re-rolled), and a hand-made minute-by-minute timeline [S]. | For official series, every split in the same time slot got the same weather progression [S]. In 2026 iRacing tests re-rolling weather per race or per day [S, blog]. | [iRacing weather page](https://www.iracing.com/weather/), [patch notes mirror](https://www.onlineracedriver.com/2024/03/15/iracing-2024-season-2-patch-1-released/), [BoxThisLap](https://boxthislap.org/iracing-weather-rerolls-season-4/) |
| F1 (EA / Codemasters) | Weather per weekend: fixed type or dynamic [S, F1 22]. | A "forecast accuracy" option. The default is a perfect forecast [S]. | [EA accessibility page](https://www.ea.com/able/resources/f1-22/pc/weather-time) |
| The Division | Dynamic weather. A full storm cuts visibility for players and NPCs alike, and changes aim assist and detection range [S]. | Weather is symmetrical: it hinders both sides. | [Ubisoft news](https://news.ubisoft.com/en-us/article/5lyrAYaViaypOrsIj8DX9Z/the-division-how-weather-and-lighting-affect-your-experience) |
| PUBG | Rain and fog rounds were removed in 2018. The stated reason: too many players quit those rounds. They came back in 2019 as dynamic weather inside one map setting [S]. | A retention lesson. | [Wccftech](https://wccftech.com/pubg-corp-dau-revenue-increased-launch/), [Thumbsticks](https://www.thumbsticks.com/pubg-lost-rain-fog-conditions-01032018/), [Kotaku](https://kotaku.com/pubg-is-bringing-back-dynamic-weather-1837437070) |
| Just Cause 4 | No global wind. Strong wind lives only in volumes: storm cylinders, a tornado built from stacked cylinders on a spline, and "wind tunnels" along curves [S]. | Drag forces per object are pre-computed in a "virtual wind tunnel" and looked up at run time. Budget about 1 ms for hundreds of objects. Lightning hits the highest object [S]. | [Game Developer: Aerodynamics of JC4](https://www.gamedeveloper.com/programming/aerodynamics-of-just-cause-4), [PCGamesN](https://pcgamesn.com/just-cause-4/just-cause-4-weather-biome-constrained) |
| Slime Rancher 2 | Six weather types from calm rain to heavy storm. Patterns can be layered. Per-zone placement of puddles, pollen and so on [S]. | A custom tool turns on many weather effects at once to test combinations [S]. | [Game Developer deep dive](https://www.gamedeveloper.com/programming/the-art-and-science-of-creating-weather-in-slime-rancher-2) |
| Mario Kart World | Rain and snow change kart handling [S]. | A developer noted that fixed time and weather make the best path clear [S]. Whether time trials fix the weather: [NV]. | [Nintendo "Ask the Developer"](https://www.nintendo.com/en-gb/News/2025/May/Ask-the-Developer-Vol-18-Mario-Kart-World-Chapter-2-2832717.html) |
| Pokémon GO | Real-world hourly forecast per map cell sets the in-game weather [S]. | Weather boosts spawns and attacks, but boosts are off in ranked player battles [S]. | [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Weather_(GO)), [Niantic help](https://niantic.helpshift.com/hc/en/6-pokemon-go/faq/53-weather-boosts/) |

### 2.2 Notes on the most instructive games

**Far Cry 6: weather as a looped, authored forecast.** Artists write a text file with one preset per hour. A region can hold up to five day cycles. Presets live in a database. Each region has minimum and maximum curves, so the same preset looks different in different places. Missions and cutscenes override the forecast [S]. This is the closest shipped model to what a replay-safe system needs: weather is data on a timeline, not a random roll at run time. The same article shows the cheap wetness split: one "wetness shadow map" masks static objects under cover, and dynamic objects test their own exposure with ray casts [S].

**Animal Crossing: New Horizons: everything from one seed.** A single number decides the weather for decades, down to the hour, including rare events. Players reverse-engineered it and built forecast tools [S]. Lesson: a seed plus a date is enough for a rich weather calendar. Second lesson: if weather can be predicted, players will predict it, so make the forecast a feature.

**Sea of Thieves: the storm is a thing, not a state.** One storm travels the map. A wiki states the path loops and is the same on every server; fans built a map that forecasts where it will be [S]. For us this suggests a storm cell that crosses the district on a seeded path. Players can skate into it or away from it.

**Ghost of Tsushima: cheap wind that looks rich.** One vector for the whole world. Strength comes from scrolling noise, which gives visible gusts in grass. Local detail comes from "vorticles": invisible particles with position, radius and direction that other particles sample. A brute-force loop over a few hundred vorticles was fast enough [S]. The art director counted over 60,000 leaf particles in some scenes [S, PlayStation Blog]. The wind is also the waypoint system.

**Just Cause 4: wind that moves rigid bodies.** The team cut global wind and kept only wind volumes. Drag is the only force (no lift). It is pre-computed per object and stored in about 7 kB. The wind design pushes objects up and apart on purpose, which lowers ground-contact cost [S]. The article says nothing on determinism or ragdolls. Lesson: wind forces on bodies are affordable when wind exists only in a few shaped volumes.

**Zelda BotW / TotK: weather with clear rules and a warning.** Metal gear sparks before a strike, so the player can react [S]. Rain on climbing was the most criticised rule. TotK answered with slip-resistance armour and elixirs [S]. The director said the team tried player-controlled weather and dropped it; uncontrolled weather felt more natural and fun [S, reported from Game Informer]. Lesson: every weather penalty needs a counter-play or an upside.

**Fortnite: slapstick weather.** Lightning hurts a little, sets fire, and then makes you fast. A tornado throws you into the air and you land safely. Both are random per match, so Epic keeps them out of competitive playlists [S]. This is the nearest tone match for a crash-comedy game.

**Racing sims: fairness by shared conditions.** iRacing generated one forecast per race week and gave all splits of a time slot the same progression [S]. Track wetness is a local field: puddles in low spots, a dry line where cars drive, shade dries slowly (GT7, Project CARS 2, ACC) [S].

**PUBG: weather can cost players.** Rain and fog rounds were removed because players left them at once [S]. Weather came back only as a milder, mixed form.

## 3. Skate, extreme-sports and crash-comedy games

| Game | What it does with weather | Evidence |
|---|---|---|
| Tony Hawk series | No dynamic weather that I could confirm. Levels have a fixed look (some snowy or night levels) [M]. A search found no weather mechanic [NV]. | — |
| Skate 1–3 | No weather, no day/night cycle [M]. | — |
| `skate.` (2025, free-to-play, early access) [M for the launch facts] | No weather. The city kept one fixed time of day through seasons 1–3. The studio named visual consistency and technical reasons. Season 4 (June 2026) switched to a different fixed look (high sun). A side map went from sunset to night [S]. Players keep asking for rain and a day/night cycle; forum titles show many such threads [S]. One player argued that nobody can skate in rain; another reported an NPC line saying it never rains there [S, user reports, NV]. | [EA news: Behind S3, building S4](https://www.ea.com/en-gb/ea-studios/full-circle/news/behind-s3-building-s4), forum thread titles on forums.ea.com (pages refused) |
| A community "Rain" mod (Thunderstore, "ReSkate" community; which game this targets is [NV]) | Rain with gusting wind, none under roofs or bridges. Ground darkens, puddles grow on flat ground, reflect, and ripple. Wheels, feet and bodies make ripples and drops. Thunder and lightning at a set frequency (from about every 90 s to every 8 s). Ground dries only after the rain stops. **No grip change is mentioned** [S]. | [Thunderstore page](https://thunderstore.io/c/reskate/p/strumzino/Rain/) |
| Session: Skate Sim, Skater XL | Nothing found [NV]. From memory: Session has a time-of-day setting and no rain; Skater XL has neither in the base game [M]. | — |
| Riders Republic | Time of day can be changed from the map [S]. Weather: [NV]. | [Twinfinite](https://twinfinite.net/guides/riders-republic-change-time-of-day-how/) |
| Steep | A forum user says each player can choose day or night even online [S, weak]. Weather-bound challenges: [NV]. | EA forum thread title |
| SSX (2012) | "Deadly Descents": each mountain has one hazard (ice, cold, darkness, whiteout, avalanche, thin air, and others). Each hazard has matching gear (headlamp, goggles, thermal pack, armour, oxygen) [S]. | [GamesRadar preview](https://www.gamesradar.com/ssx-preview-details-all-deadly-descents), [Giant Bomb](https://giantbomb.com/wiki/Games/SSX_2012) |
| Descenders | Later nodes of a run are at dusk and night, with a headlight that runs out of battery. A fan wiki mentions "storm" nodes and weather modifiers, with conflicting detail [S, fan wiki]. | [fan wiki](https://descenders.fandom.com/wiki/How_to_play_guide_for_Descenders) |
| Trials, Lonely Mountains | Nothing found [NV]. | — |
| Wreckfest | Weather comes from a per-event list. A developer said in 2021 that rain on some tracks is only a visual effect [S, dated]. | [Steam discussion](https://steamcommunity.com/app/228380/discussions/0/3043858879877688081) |
| Turbo Dismount, Goat Simulator | Nothing found [NV]. No weather system that I remember [M]. | — |
| Human Fall Flat | An ice level with slippery ground as a level theme, not a weather system [M]. | — |
| Mario Kart World | Rain and snow change handling [S]. | see table 2.1 |

**Why skate games skip weather. My reading of the evidence:**

1. **Real skating stops when it rains.** Water soaks the wooden deck, washes the grease out of bearings and makes them rust, weakens grip tape, and makes the ground slick [S, skate blogs]. Skaters go to covered spots such as car parks [S]. So a "realistic" skate game has a real reason to stay dry.
2. **Tricks need the same physics every time.** A flip trick that works on Monday must work on Tuesday. Mario Kart's developer made the same point about racing lines [S].
3. **Cost.** Dynamic weather and time of day touch lighting, materials and reflections everywhere. `skate.` named technical reasons [S].
4. **Players still want it.** The forum threads and the rain mod show demand, mostly for mood. The mod is cosmetic, and that seems to be enough for its users [S].

**What this means for a crash game.** Our game is not a skate sim. Slipping, sliding and being blown away are failures in a sim but punchlines in slapstick. The games that do this well (Fortnite, Just Cause 4, SSX) put the weather in a **place** or an **event** with a clear rule set, and leave the base game dry.

Sources for real skating: [SkateboardersHQ](https://skateboardershq.com/can-you-skateboard-in-the-rain/), [Two Bare Feet](https://www.twobarefeet.co.uk/blog/is-it-ok-to-ride-a-skateboard-in-the-rain.html).

## 4. Rendering techniques

### 4.1 Wet surfaces

Main source: Sébastien Lagarde, "Water drop" series (posts 1, 2a, 2b, 3a, 3b, 4a, 4b) [S].

- **Idea:** do not change the lighting model. Change the inputs. Wet = darker albedo, smoother surface. Reuse one factor for both [S].
- **Simple shipped version (post 2b):** one global `wet level` from 0 to 1. Albedo is multiplied by a value between 1 and 0.3. Gloss is multiplied by a value between 1 and 2.5 and clamped. The normal stays [S].
- **Better version (post 3b):** darkening depends on **porosity**. Porous materials (concrete, wood, cloth) darken a lot. Smooth ones (glass, plastic) do not. Metals do not darken. Porosity can be a texture channel, or it can be derived from roughness with a linear remap, which costs no texture but is wrong for rough non-porous things such as leather [S].
- **Water layer on top:** where water stands, set gloss to maximum, specular reflectance to that of water (0.02), and flatten the normal towards "up" [S].
- **Where wetness applies:** render a small depth map from the rain direction, like a shadow map. Only what the rain "sees" gets wet. A painted vertex colour can force "always dry". Dynamic objects test their position against the same map and keep their own wet level, rising in rain and falling under cover [S].
- **AC4 Black Flag** stores wetness in the G-buffer and applies it at lighting time, so materials need no special code [S].
- **Far Cry 6** uses a "wetness shadow map" for static objects and ray casts per dynamic object [S].
- **Reflections matter most at night.** Wet streets look wet because they mirror lights. Screen-space reflections lose anything off screen; ray tracing fixes that at a high price (Watch Dogs: Legion) [S].

Read: [3b: physically based wet surfaces](https://seblagarde.wordpress.com/2013/04/14/water-drop-3b-physically-based-wet-surfaces/), [2b](https://seblagarde.wordpress.com/2013/01/03/water-drop-2b-dynamic-rain-and-its-effects/).

**Cheap version for low-end GPUs:** two global shader values (`wet_level`, `puddle_level`). In the shared material: darken albedo by porosity guessed from roughness, lower roughness, skip metals. Mask by "surface faces up" and by one top-down depth texture around the camera. No extra textures per material. Use reflection probes, not screen-space reflections, on the Steam Deck preset.

### 4.2 Puddles, ripples, accumulation and drying

- **Puddle masks (Lagarde 2b):** two sources, combined with a maximum. (1) Painted vertex colour for large puddles with soft edges, so they can grow and shrink. (2) The material's height map: low areas fill first. Small cracks look "drenched" before they look flooded [S].
- **Far Cry 6:** puddles are terrain decals. The alpha is a gradient that acts like a distance field, so raising one threshold makes the puddle grow from its centre. The decals are scattered by the road and terrain tools [S].
- **Racing games:** puddles sit in fixed, authored low spots and dry last (GT7, Forza Motorsport 6, ACC) [S].
- **Ripples (Lagarde 2b):** one small texture (256×256) is generated each frame and tiled over the world. It holds rings with a time offset each, animated by a damped sine. Four layers fade in as rain gets stronger. Cost about 0.15 ms on the old consoles [S]. Tatarchuk's ToyShop demo used a GPU water simulation for puddle ripples [S].
- **Accumulation and drying model (Lagarde 2b):** three values with their own rates. In heavy rain the wet level rises at 1.0 per second and falls at 0.2 per second. Crack water rises at 0.85 and falls at 0.1. Puddles rise at 0.7 and fall at 0.05. So surfaces dry first, cracks next, puddles last. Drizzle = wet level only, no flooding [S].
- **Drying is not even in reality.** It follows an S-curve and edges dry first. For games, a simple fade with a noise mask is enough [S].
- **Streaks on walls and drips under ledges:** Lagarde uses sprite or mesh "water glides" with a scrolling texture on walls, and drip emitters placed along roof edges, which can reuse the rain depth map and keep dripping after the rain [S].

**Cheap version for low-end GPUs:** puddles only where an artist painted a mask or placed a decal. One shared ripple normal texture. Three global numbers with rise and fall rates, computed from the weather timeline (so they are a pure function of time, see section 5). Wall streaks as one tiling detail texture blended in by wet level.

### 4.3 Rain: streaks, occlusion, splashes, lens drops, slow motion

- **Three ways to draw falling rain (Lagarde 2a)** [S]:
  1. Particles. Look right, follow wind, but cost grows with rain strength.
  2. A full-screen scrolling texture. Constant cost, but wrong when the camera looks down.
  3. Layers on a mesh around the camera (cylinder or cone). Constant cost, gives depth by scaling layers.
- **Lagarde's shipped version:** four layers on a half-cylinder around the camera, all using one pre-blurred streak texture. Each layer has its own speed and scale and a "virtual depth". Near layers test against the rain depth map (is this drop under a roof?). Far layers are masked by scene depth. Occlusion is computed at quarter resolution, then the rain is merged into the post-process pass. Cost about 1.7 ms on PS3, constant for any rain strength [S].
- **Tatarchuk and Isidoro, "Artist-Directable Real-Time Rain Rendering in City Environments" (ATI ToyShop demo, 2006):** rain as a composited image-space layer with several depths, plus droplets on glass, splashes, misty halos around lights, lightning, and warped reflections on wet streets using "reflection impostors" [S for reflections and ripples; the rest M]. A later Microsoft Research report called the look stunning but repetitive, because it relies on a hand-made rain mask [S].
- **Rain occlusion by a top-down depth map:** render depth from above (or along the rain direction) in a small orthographic view that follows the camera. Lagarde used 256×256 over 20 m × 20 m. Cost about 0.2 to 0.3 ms then [S]. The same idea is standard in Unreal and Unity rain assets. Its limit: one height per cell, so deep overhangs and slanted rain are wrong [S].
- **Splashes:** spawn positions in a ring in front of the camera, read the height from the depth map, place a small crown mesh plus sprite droplets. No lighting. 20, 40 or 60 splashes for light, medium, heavy rain [S].
- **Drops on the camera lens:** particles on a plane glued to the camera, with a distortion effect. More drops when the camera looks up. None when the camera is under cover [S]. DriveClub made windscreen drops react to air flow [S, press].
- **Rain in slow motion:** a streak is a round drop blurred by the camera shutter. The drop itself stays roughly round [S]. So when game time slows down, streaks should get shorter and turn into beads, and splashes should play slowly. This is my inference; I found no game write-up on it [NV].
- **Mist:** above about 90 % rain strength the skate rain mod adds a haze in the air [S]. Heavy rain should also raise fog density and cut far visibility [M].
- **Naming:** Lagarde named rain strength after weather-service categories (light, moderate, heavy), so designers and testers use the same words [S].

Read: [2a: dynamic rain and its effects](https://seblagarde.wordpress.com/2012/12/27/water-drop-2a-dynamic-rain-and-its-effects/), [Tatarchuk slides](https://advances.realtimerendering.com/s2006/Tatarchuk-Rain.pdf), [course chapter](https://advances.realtimerendering.com/s2006/Chapter3-Artist-Directable_Real-Time_Rain_Rendering_in_City_Environments.pdf), [MSR report](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/RealTimeRain_MSTR.pdf), [Unreal forum thread on top-down masks](https://forums.unrealengine.com/t/updated-for-4-20-1-let-it-rain-but-not-indoors/31124).

**Cheap version for low-end GPUs:** two or three scrolling layers on a camera-centred cylinder, tilted by wind. One 256×256 top-down depth texture updated only when the camera moves a few metres. A fixed pool of a few dozen splash sprites. Lens drops as one optional overlay. All layer offsets computed from the time value, never from frame count, so a replay seek shows the same rain.

### 4.4 Clouds

- **Nubis (Guerrilla):** ray-march through a cloud layer. Density comes from tiling 3D noise shaped by 2D data. The 2015 prototype took under 2 ms on PS4 [S]. Later versions quote about 2 ms and add temporal upscaling for fast clouds [S]. From memory: the 2015 talk updated a fraction of the pixels per frame at reduced resolution and reprojected the rest [M].
- **Other ray-marched systems:** Final Fantasy XV spread the cost over several frames [S]. Unreal renders clouds at low resolution and upsamples (Fortnite Chapter 4) [S]. Frostbite and Unreal have published sky and cloud models by Sébastien Hillaire [S].
- **Sea of Thieves:** art-directed 3D-looking clouds from cloud geometry, without ray-marching, inspired by the "mega-particles" method [S]. Details of the passes: [NV].
- **Sky: Children of the Light:** I found no talk [NV].
- **2D layered clouds:** scroll one or two noise textures in the sky shader. Distort with a flow map for shape change [M]. Light them with a cheap fake (sample the noise again, offset towards the sun) [M].
- **Godot note:** the sky shader has a half-resolution and quarter-resolution pass meant for clouds, and the sky can be told how often to update its reflection cubemap [S]. See [Godot sky shader docs (4.2 page)](https://docs.godotengine.org/en/4.2/tutorials/shaders/shader_reference/sky_shader.html).
- **Cloud shadows on the city:** project the same 2D cloud coverage map along the sun direction and darken direct sunlight with it [M]. Forza Horizon 4's sky capture included cloud shadow data [S]. How to do this best in Godot is for the Godot researcher [NV].

Read: [2015 slides](https://www.advances.realtimerendering.com/s2015/The%20Real-time%20Volumetric%20Cloudscapes%20of%20Horizon%20-%20Zero%20Dawn%20-%20ARTR.pdf), [Nubis 2017](https://advances.realtimerendering.com/s2017/Nubis%20-%20Authoring%20Realtime%20Volumetric%20Cloudscapes%20with%20the%20Decima%20Engine%20-%20Final%20.pdf), [Nubis Cubed 2023](https://advances.realtimerendering.com/s2023/Nubis%20Cubed%20(Advances%202023).pdf), [Frostbite sky and clouds](https://www.ea.com/frostbite/news/physically-based-sky-atmosphere-and-cloud-rendering), [Epic on Fortnite Chapter 4](https://www.unrealengine.com/en-US/blog/battle-testing-unreal-engine-5-1-s-new-features-on-fortnite-battle-royale-chapter-4).

**Cheap version for low-end GPUs:** two 2D noise layers in the sky shader at half resolution, coverage and darkness as global values from the weather state. The same coverage texture drives cloud shadows on the ground. In a street-level city the sky is a narrow strip between buildings, so 2D clouds are enough. Ray-marched clouds only as a desktop "ultra" option, if at all.

### 4.5 Fog and atmosphere

- **Height and distance fog:** a formula per pixel. Nearly free [M].
- **Volumetric fog (Wronski, AC4):** fill a low-resolution 3D grid aligned to the camera ("froxels") with fog density and light, then integrate along depth. About 1.1 ms in AC4 [S]. It gives light shafts and glowing lamps in fog for free.
- **Godot:** volumetric fog exists only in the Forward+ renderer. Cost is set by the froxel grid size and depth. Lights can be excluded. FogVolume nodes add local fog [S]. See [Godot volumetric fog docs](https://docs.godotengine.org/en/stable/tutorials/3d/volumetric_fog.html).
- **Far Cry 6:** fog is faded by cloud cover so overcast scenes do not look washed out [S].
- **Light shafts without volumetrics:** a screen-space radial blur from the sun position [M].
- **Heat shimmer:** distort the image with a scrolling noise, masked by distance and height above hot ground [M].
- **Haze, smog:** GTA V has a "Smog" state and Cyberpunk a "Pollution" state [S]. Usually just fog colour and density plus a sky tint [M].

Read: [Wronski, Volumetric Fog, SIGGRAPH 2014](https://www.advances.realtimerendering.com/s2014/wronski/bwronski_volumetric_fog_siggraph2014.pdf).

**Cheap version for low-end GPUs:** height fog and distance fog only, with colour and density from the weather state. A few fog sprites or FogVolumes at street ends for depth. Volumetric fog as a desktop preset, with a small froxel grid.

### 4.6 Lightning and thunder

- **Bolt shape:** start with a straight line from cloud to target. Split each segment at the middle and push the midpoint sideways by a random amount. Halve the amount each round. Add branches at random points with less brightness. Stop when segments are short [S]. L-system and random-walk versions exist; I found no better source than tutorials [S, tutorials].
- **Life time:** 0.3 to 0.4 seconds per bolt is a common value [S, tutorial]. Real bolts flicker with several return strokes [M].
- **Flash:** raise sun or sky light for a few frames and light the clouds from inside. Lagarde lets designers change rain layer brightness during lightning [S]. Nubis lights storm clouds from inside [S, talk title].
- **Thunder delay:** sound travels about 343 m/s, so roughly 3 seconds per kilometre [M, physics].
- **Distance fade:** the skate rain mod fades the flash with distance [S].
- **Who gets hit:** highest object (Just Cause 4), metal carried by the player after a spark warning (Zelda), players in water or on the highest ground with a cooldown (Fortnite), lightning rods (Minecraft [M]) [S].
- **Photosensitivity:** see section 7.

Read: [gamedev.net "Simulating Lightning"](https://gamedev.net/tutorials/programming/graphics/simulating-lightning-r1512), [tutsplus 2D lightning](https://code.tutsplus.com/so-erzeugen-sie-schockierend-gute-2d-blitzeffekte--gamedev-2681t).

**Cheap version for low-end GPUs:** bolts as two or three pre-made textures or a small generated line mesh from a seeded random number generator (never the engine's global one). One light pulse with a soft curve. Sheet lightning (sky glow only) for far storms.

### 4.7 Wind

- **Ghost of Tsushima:** one global vector, strength from scrolling Perlin noise, local "vorticles", extra curl noise in particle systems, particles that sample terrain height ahead of them to float over hills. Cloth and ropes use the same wind inputs as plants and particles [S].
- **God of War (2018):** a small 3D fluid simulation on the GPU that follows the player. Characters and attacks stir it. Plants, hair and cloth read it [S, session texts].
- **Horizon Zero Dawn plants:** motion at three scales: the whole plant bends, branches move, leaves flutter [S, talk summary].
- **Just Cause 4:** wind as volumes with authored speed curves; drag only [S].
- **AC Shadows:** one simulated wind drives rain direction, clouds and more [S].
- **Audio:** The Witcher 3 drives ambience layers from wind strength and rain values [S].
- **What wind should touch in a city:** trees, flags, awnings, hanging signs and lamps, cables, laundry, litter, newspapers, leaves, rain slant, puddle ripples, steam, smoke, hair, loose clothes, pigeons, audio [M, list is mine].

Read: [Game Developer on vorticles](https://gamedeveloper.com/design/using-vorticles-to-simulate-wind-in-i-ghost-of-tsushima-i-), [GDC Vault: Wind Simulation in God of War](https://gdcvault.com/play/1025972/Wind-Simulation-in-God-of), [GDC Vault: Vegetation of Horizon Zero Dawn](https://www.gdcvault.com/play/1025530), [Aerodynamics of Just Cause 4](https://www.gamedeveloper.com/programming/aerodynamics-of-just-cause-4).

**Cheap version for low-end GPUs:** global shader values for wind direction, base strength and a gust phase. Gusts come from one scrolling noise texture sampled by world position, so a gust front visibly crosses a plaza. Vertex-shader sway on plants, flags and signs. A short list of local wind sources (passing skater, ragdoll impact, vent, bus) that particles and a few props read. No fluid simulation.

### 4.8 Snow

- **Accumulation:** blend a snow material where the surface normal points up, with a noise edge. Raise a threshold to add snow, lower it to melt [M].
- **Deformation, Batman: Arkham Origins (GDC 2014):** render the things that touch the snow from below into a height texture. Two material states: fresh and flattened. Tessellation on PC, cheaper relief on consoles. Low memory, made for an open world [S for goals and states; pass details M].
- **Deformation, Rise of the Tomb Raider (GPU Pro 7, "Deferred Snow Deformation"):** the cost moves from drawing a deformation height map to rebuilding the dent and the raised rim during the snow pass [S].
- **God of War Ragnarök** has a newer snow system write-up on 80.lv [S, title only].

Read: [Barré-Brisebois slides](https://www.slideshare.net/colinbb/gdc2014-deformable-snow-rendering-in-batman-arkham-origins), [GDC Vault](https://www.gdcvault.com/play/1020177/Deformable-Snow-Rendering-in-Batman), [Tomb Raider SIGGRAPH 2015 talk](https://history.siggraph.org/learning/labs-rd-rendering-techniques-in-rise-of-the-tomb-raider).

**Cheap version for low-end GPUs:** snow by world normal in the shared material, no deformation. Trails as decals from wheels and from the ragdoll (a "snow angel" stamp). Snow piles as placed meshes that scale with a snow level.

### 4.9 Other weather

| Effect | Seen in | Method in short | Checked |
|---|---|---|---|
| Sandstorm, dust storm | Forza Horizon 5, Cyberpunk 2077, The Division 2 event, Just Cause 4 | Fog colour and density, big scrolling particle sheets, low visibility | [S] for the games, [M] for the method |
| Autumn leaves | Ghost of Tsushima (tens of thousands of leaf particles) | GPU particles that read wind and ground height | [S] |
| Pollen | Slime Rancher 2 (pollen clouds tied to day and night) | Particles and zone effects | [S] |
| Smog | GTA V, Cyberpunk 2077 | A named state with its own fog and sky | [S] |
| Rainbow | Red Dead Redemption 2 (art effect), Animal Crossing, GTA 6 (reported) | A sprite or sky-shader arc opposite the sun, after rain | [S] / method [M] |
| Aurora, meteor shower | Animal Crossing (seeded, forecast by fans) | Sky shader layers, rare calendar events | [S] |
| Eclipse | Sea of Thieves (a community event around a solar eclipse; headline only) | — | [S, headline] |
| Hail | Nothing found | Bouncing particles, cosmetic | [NV] |
| Heat wave | GT7 and Project CARS 2 model temperature and its effect on grip | Heat shimmer, bleached light, temperature value | [S] / visuals [M] |
| Acid or "special" rain | Cyberpunk 2077 "Toxic Rain", Death Stranding timefall | Rain with a gameplay rule and a colour shift | [S] |

**Cheap version for low-end GPUs:** each of these is a preset: fog values, a sky tint, one particle layer, one sound bed. Build them as data on top of the same few systems, not as new systems.

## 5. Weather simulation models

| Model | Seen in | How it works | Determinism | Replay | Leaderboard fit |
|---|---|---|---|---|---|
| A. Fixed per level or mission | Spider-Man, Wreckfest, `skate.`, most skate games | The designer picks the weather. | Perfect. | Trivial: store the preset id. | Best. Everyone gets the same. No variety. |
| B. Authored forecast on a loop | Far Cry 6 (hourly text file, up to five days per region), GTA cycle data | A hand-made timeline of presets, looped. | Perfect if indexed by game time. | Store the start time. | Good. Players can learn the loop. |
| C. Preset list with transition table (Markov chain) | Cyberpunk 2077 (18 transitions, per a modder), The Witcher 3 (probabilities), GTA weights | Each state has allowed next states with weights. | Only if the random numbers come from a seed and a step counter. | Store seed and start step, or the whole rolled sequence. | Fair only if the sequence is shared by all players. |
| D. Independent timers | Minecraft (rain timer, thunder timer) | Counters tick down and re-roll. | Same as C. | Same as C. | Same as C. |
| E. Day-ahead roll with forecast | Stardew Valley | Tomorrow is rolled today from seasonal odds; the player sees it. | Same as C. | One value per day. | Good for planning. Needs a shared roll for fairness. |
| F. Pure function of seed and date | Animal Crossing (island seed), Forza Horizon 4 (season from the real week) | Weather(t) = f(seed, t). No stored state. | Perfect, and seekable to any time. | Store the seed and the time. Nothing else. | Very good. Same date seed = same weather for every player. Players will predict it. |
| G. Moving regional entity or front | Sea of Thieves storm, Forza Horizon 5 storms, GTA 6 (reported), Just Cause 4 | A storm object with position, radius and strength moves on a path. | Perfect if the path is a function of time. | Store seed and time. | Good. Weather becomes a choice of route. Two players at different spots get different conditions, which is fair if both can see it. |
| H. Continuous parameters from noise | Ghost of Tsushima wind strength, AC Shadows simulation, Nubis weather map | Cloud cover, humidity, wind and so on are smooth noise over time and space. Presets are regions in that parameter space. | Good if the noise is integer-seeded and sampled by time, not advanced frame by frame. Simulations with feedback (AC Shadows style) are hard to seek. | Store the seed and time for pure noise. A real simulation must store snapshots. | Hard to label ("was that run wet?"). Needs thresholds to sort runs into classes. |
| I. Real-world feed | Microsoft Flight Simulator, Pokémon GO | A weather service provides data. | None. It depends on a server and the day. | The replay must store the full weather track. | Poor for score fairness. Pokémon GO turns weather boosts off in ranked battles. |
| J. Keyframed timeline per session | iRacing "timeline weather", F1 forecast | A list of keyframes for one session, made by hand or generated once and then frozen. | Perfect once frozen. | Store the keyframes (small). | Very good. iRacing gave all splits of a slot the same timeline. |
| K. Event-driven live weather | Fortnite "Tornado Week", The Division 2 dust storm event, `skate.` seasonal lighting | The server or a date switches a special weather on for a period. | Perfect if it is just a date rule on top of F or J. | Store the event id. | Good for separate event leaderboards. |

**Reading of the table for a replay-and-leaderboard game:**

- Models F, G and J combine well: a **date seed** generates a **keyframed timeline** for the day (J), including the **path of a storm cell** (G). Every player with the same date gets the same timeline (F). A replay stores the seed and the start time, or just the few keyframes it used.
- Anything the physics reads (grip, wind force, strike times) must come from that timeline in fixed-tick steps and in the simulation's own number format. The visuals read the same timeline with smooth interpolation.
- Models C, D and E are fine as **generators** that run once to produce the timeline. They are risky as live state machines, because a replay seek would have to re-run them from the start.
- Model H is right for visuals (cloud shapes, gust patterns), because noise sampled by time is seekable.
- Model I is out for score runs.

Sources: Far Cry 6 [article](https://www.ubisoft.com/en-us/company/how-we-make-games/technology/articles/simulating-tropical-weather-in-far-cry-6); iRacing [weather page](https://www.iracing.com/weather/); [Markov chains for the game designer](https://gametek.substack.com/p/markov-chains-for-the-game-designer); [GBGames on Markov weather](https://www.gbgames.com/2015/11/18/visualize-markov-chains-in-action/); a 2026 student paper on a hybrid Markov and noise weather system, [CESCG](https://cescg.org/wp-content/uploads/2026/04/Aszyk-Hybrid-Weather-Simulation-System-for-Real-Time-Rendering-1.pdf) [S, abstract only].

## 6. Weather and gameplay

### 6.1 What weather changes in shipped games

| Effect | Games | Checked |
|---|---|---|
| Grip, friction | GT7, Project CARS 2, ACC, iRacing, Forza (wet roads, puddles, aquaplaning in Forza Motorsport 6), Mario Kart World, Zelda (wet climbing, ice) | [S] |
| Local grip field (dry line, puddles in low spots, shade dries slowly) | GT7, Project CARS 2, ACC | [S] |
| Visibility | The Division (both sides), SSX whiteout and darkness, Descenders night, PUBG fog | [S] |
| Wind force on bodies | Just Cause 4 (volumes, tornado), Fortnite tornado | [S] |
| Wind as guidance | Ghost of Tsushima | [S] |
| Hazards with rules | Zelda lightning on metal, Fortnite lightning (damage, fire, speed boost), Just Cause 4 lightning on the highest object, Minecraft lightning [M] | [S] |
| Wear and decay | Death Stranding timefall on cargo | [S] |
| Temperature and survival | Red Dead Redemption 2 (clothing and health core drain, fan sources), Zelda (cold and heat) [M], SSX cold | [S] / [M] |
| NPC behaviour | Cyberpunk 2077 (scatter, umbrellas from patch 1.61), The Division (which NPCs and animals appear), GTA 6 (people seek shelter, reported) | [S] |
| World state | Zelda (rain puts out fire, puddles form), AC Shadows (ponds freeze in winter, so a hiding spot is gone) | [S] |
| Audio | The Witcher 3 (ambience from wind and rain values) | [S] |
| Engine and aero | GT7 (temperature changes power and slipstream) | [S] |

### 6.2 How competitive games keep it fair

| Approach | Example | Checked |
|---|---|---|
| Weather effects off in ranked modes | Fortnite competitive playlists, Pokémon GO Battle League | [S] |
| Same weather for everyone in the same slot | iRacing official series (same progression for all splits of a time slot) | [S] |
| Same world state for everyone by calendar | Forza Horizon 4 weekly seasons, Sea of Thieves storm path | [S] |
| Symmetry: it hinders both sides equally | The Division | [S] |
| Perfect forecast by default | F1 22 option | [S] |
| Fixed conditions per event | Wreckfest event weather lists, Spider-Man missions | [S] |
| Separate leaderboards per condition | I found no clear example [NV]. Racing time-trial modes usually fix one condition per board [M]. | — |
| Re-roll for variety, accept unfairness between sessions | iRacing 2026 "weather reroll" test | [S, blog] |

### 6.3 Designer commentary: mood or mechanic?

- **Do not punish.** AC Shadows' art director did not want seasons to be seen as negative [S]. PUBG removed rain and fog rounds because players quit them [S].
- **Uncontrolled weather can be more fun.** Zelda's director said the team tested player-controlled weather and found natural weather more fun, and that control would have added too many variables [S, reported].
- **Give a counter or an upside.** Zelda TotK added slip-resistance gear after BotW's rain complaints [S]. Fortnite's lightning makes you fast [S]. SSX gives a tool for every hazard [S].
- **Fixed conditions make mastery readable.** Mario Kart World's developer on fixed time and weather and the clearest path [S].
- **Weather as a place.** Sea of Thieves, Forza Horizon 5 and GTA 6 put the storm somewhere on the map, so entering it is a choice [S].
- **Test combinations.** Slime Rancher 2 built a tool to switch on several weather effects together, to catch overload in visuals and performance [S].
- **Balance on screen.** The same team tuned drop density and cloud position so weather never hides gameplay [S].

## 7. Player-facing features and accessibility

**Weather pickers**

- Ghost of Tsushima photo mode: time of day, about eight weather presets, wind speed and direction, cloud cover, more than a dozen particle types with a strength slider, and a switch to freeze the scene [S]. [PlayStation Blog guide](https://blog.playstation.com/?p=333345).
- Spider-Man (2018): pick weather and time of day after finishing the story [S, headline]. Starting a mission resets to the mission's own setting (Spider-Man 2) [S].
- Riders Republic: change the time of day from the map screen [S].
- The Division (pre-release statement): choose time and weather before a mission; it then changes on its own [S].
- iRacing: full session weather editor with a "regenerate" button and a keyframe timeline [S].
- Minecraft: a command and a game rule [S].
- The skate rain mod: sliders for minimum and maximum rain, puddle size and lightning frequency [S].

**Forecasts**

- Zelda BotW: a small forecast strip on the HUD [S].
- Stardew Valley: tomorrow's weather on the TV [S].
- Death Stranding: a map overlay for the next 30 minutes, unlocked by a mission [S].
- iRacing: radar and a multi-hour forecast in the session screen [S].
- Sea of Thieves: fans built a two-hour storm forecast on a community map [S].
- Animal Crossing: fans built a full forecast tool from the seed [S].
- F1: a setting controls how accurate the forecast is; the default in F1 22 is fully accurate [S].
- GTA 6: an in-game weather channel was shown in screenshots [S, headline only].

**Accessibility**

- **Flashes.** Xbox Accessibility Guideline 118 flags flashing faster than about three times per second and flashes that cover about 20 % or more of the screen [S]. WCAG 2.3.1 has the same three-per-second limit, and uses a lightning scene edited to stay within it as its own example [S]. Game Accessibility Guidelines: if flashing cannot be avoided, warn clearly and offer an option to turn it off [S]. [XAG 118](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/118), [WCAG 2.3.1](https://www.w3.org/WAI/WCAG21/Understanding/three-flashes-or-below-threshold).
- **Rain on the screen.** Players ask for an off switch in many games. Forza Motorsport is said to have one; Forza Horizon and F1 players complain that they do not, or that it is tied to a general particle setting [S, forum posts].
- **Hide the picture, keep the rule.** A Minecraft feedback post asks for invisible rain with its effects still active [S]. This is the right split for us: the visual option must never change physics.
- **Fog limits.** No published example found [NV]. If fog hides the line, it becomes a gameplay effect and needs the same fairness rule as grip.
- **Sound.** Thunder volume and a "sudden loud sounds" option: no source found [NV].

## 8. Idea candidates

**[G]** = changes physics or score. It must be deterministic, stored in the replay, and covered by a leaderboard rule.

| # | Idea | Seen in | Why it might fit us | Risk or cost |
|---|---|---|---|---|
| 1 | The plugin's weather is a pure function `state(seed, time)` that returns a keyframed timeline; nothing depends on frame count. | Animal Crossing seed, Far Cry 6 forecast file, iRacing timeline | Seekable replays and identical clips for free. | All effects must take time as input. Simulations with feedback are not allowed. |
| 2 | "Today's weather" for the district comes from a date seed, the same for every player. | Forza Horizon 4 seasons, Sea of Thieves storm, iRacing slots | Shared talk ("did you skate the storm today?"). Fair daily boards. | Time zones and clock cheating. The server should hand out the seed. |
| 3 | Ranked score runs use a fixed "standard dry" physics state; weather physics count only on tagged boards. | Fortnite competitive, Pokémon GO Battle League | Keeps the main leaderboard clean. | Two rule sets to explain. |
| 4 | Every replay stores a small weather header (seed, start time, preset ids, physics class). | iRacing, racing replays in general [M] | Proof for the leaderboard, and the clip always looks the same. | Format must be stable forever (stable IDs). |
| 5 | A phone forecast app in the game shows the exact weather for the next hours. | Zelda HUD, Stardew TV, Death Stranding map, iRacing radar | Turns predictability into a feature. Lets players plan a storm session. | UI work. Must match the simulation exactly. |
| 6 | A storm cell is an object that crosses the district on a seeded path; rain strength falls off from its centre. | Sea of Thieves, Forza Horizon 5, GTA 6 | Weather becomes a place and a choice. Dry and wet zones at the same moment. | Needs per-position weather queries, not one global state. |
| 7 | [G] Wet grip: friction drops on wet ground, more on smooth materials, less on rough ones. | Racing sims, Lagarde's porosity idea | Longer slides and wilder bails. | Core skating feel changes. Needs a wet board class or opt-in. |
| 8 | [G] Puddle slide: a ragdoll that lands in a puddle aquaplanes much further, with a spray trail. | Forza Motorsport 6 puddles; the skate rain mod's ripples from bodies | A clear, funny, readable rule. Puddles are authored, so level design controls it. | Puddle positions and sizes must be exact functions of the timeline. |
| 9 | [G] Lightning strikes on a seeded schedule; the target is chosen by a simulation rule (highest metal thing in the strike cell). | Just Cause 4, Zelda, Minecraft rods [M] | The classic cartoon gag: X-ray skeleton flash on a struck ragdoll fits our X-ray feature exactly. | Must be fair: warn, never hit during normal skating without a tell. |
| 10 | Lightning tell: rails, trucks and metal props spark a few seconds before a strike. | Zelda | Gives time to bail towards or away from it. Good clip build-up. | Extra effects on many props. |
| 11 | [G] A lightning hit launches the ragdoll and gives a bonus, never a plain penalty. | Fortnite (speed boost and cooldown) | Players chase the storm. | Exploits: standing under a cloud to farm. Use a cooldown. |
| 12 | [G] Gust zones: wind volumes in street canyons and on rooftops push airborne ragdolls on a seeded schedule. | Just Cause 4 wind tunnels | "The wind took me" clips. Rooftop gaps become weather-dependent. | Force on many bodies costs physics time. Keep to ragdolls and a few props. |
| 13 | [G] A small whirlwind ("dust devil") roams a plaza and lifts a ragdoll into a spin. | Fortnite tornado, Just Cause 4 tornado | Bold, toy-like, easy to see. | Tuning. It must not grab skaters who are not bailing, or it must be a zone you enter on purpose. |
| 14 | Wind is visible before it acts: litter, leaves and rain slant show direction and gust fronts. | Ghost of Tsushima | Readability of a physics effect. Free mood when wind physics are off. | Particle budget on the Steam Deck. |
| 15 | A "guiding wind" option draws a suggested line with leaves or paper. | Ghost of Tsushima | A diegetic hint for line choice. | Needs line data. May not fit a sandbox. |
| 16 | One global wind (direction, strength, gust noise) as shader globals; everything reads it. | Ghost of Tsushima, AC Shadows | Cheap and coherent: flags, signs, lamps, trees, cloth, hair, rain, ripples, audio agree. | Discipline: no effect may invent its own wind. |
| 17 | Local wind sources ("vorticles") from a passing skater, a ragdoll impact or a bus kick up leaves and paper. | Ghost of Tsushima | Makes crashes feel heavy. | A cap of a few dozen sources. Cosmetic only. |
| 18 | Wetness from three timeline values with different rise and fall rates: surface, cracks, puddles. | Lagarde | Proven look for about no cost. Pure function of the timeline. | Drying after rain needs the past rain amount; compute it from keyframes, not by integration per frame. |
| 19 | Wet look in the shared material from roughness-based porosity; no new textures. | Lagarde, AC4 | Works on all existing assets. | Wrong on a few materials; allow a per-material override. |
| 20 | One top-down depth texture around the camera answers "is this under cover" for rain, splashes, wetness and lens drops. | Lagarde, Far Cry 6 wetness shadow map | One cheap pass feeds four effects. | One height per cell: arcades and slanted rain are imperfect. |
| 21 | Rain as camera-attached scrolling layers with constant cost. | Lagarde, ToyShop | Fits a 14 ms frame. | Looks repetitive without masks; the clip camera may look down a lot. |
| 22 | Puddles as decals with a distance-field alpha that grow from the centre with the puddle level. | Far Cry 6 | Artists place them; one global number animates them. | Authoring time per district. |
| 23 | [G] Dry spots: covered places (arcades, car parks, under bridges) stay dry and keep full grip. | Real skaters, Far Cry 6 masks | Level knowledge matters in rain. True to skate culture. | Physics needs the same cover data as the visuals: an authored volume, not the camera's depth texture. |
| 24 | [G] Drying map: sunlit open ground dries first, shade and low spots last. | GT7, Project CARS 2 | The district changes for an hour after rain. | Must be authored or baked, then driven by the timeline. |
| 25 | Slow-motion rain: in the X-ray slow motion, streaks shrink into hanging beads and splashes bloom slowly. | Inference from how streaks form | A signature clip look. | Needs a rain system that takes time scale as input. |
| 26 | Drops on the lens of the clip camera, off under cover, with an off switch. | Lagarde, DriveClub | "Filmed in the rain" feel for vertical clips. | Some players dislike it; must be optional. |
| 27 | Weather picker in free skate, photo mode and the replay editor: time, preset, wind, particles. | Ghost of Tsushima photo mode, Spider-Man | Creators want control. Low risk outside ranked play. | In the replay editor only cosmetic weather may change; physics weather is locked to the recording. |
| 28 | Cosmetic "re-weather" of a dry replay (add rain, snow or night to a clip). | Photo modes | More clip variety from one run. | The picture then shows wet ground with dry physics. Label it, or allow only light effects. |
| 29 | Pedestrians react: umbrellas, running for cover, fewer people in rain, more in sun. | Cyberpunk 2077, GTA 6, The Division | The city feels alive; crowd density changes the crash playground. | [G] if pedestrians are physics obstacles: then their reaction must be deterministic. |
| 30 | [G] Umbrella gag: a ragdoll that grabs or hits an umbrella gets wind lift. | Our own idea, in the spirit of Fortnite | Pure slapstick. | Niche. Only worth it if props can be held. |
| 31 | Audio follows weather values: rain on metal, glass and awnings, wind in cables, thunder delayed by distance. | The Witcher 3 | Half of the weather feeling is sound. | Thunder delay must be computed from strike time, so a seek lands right. |
| 32 | Cloud shadows drift over the district from the same 2D cloud map as the sky. | Forza Horizon 4 capture data, Nubis | Big mood gain at street level; ties the sky to the ground. | Engine-side method to be decided. |
| 33 | Layered 2D clouds in the sky shader at half resolution; no ray-marching on the Steam Deck. | Sea of Thieves (no ray-marching), Godot docs | Safe budget. Stylised look fits. | Less depth from rooftops. |
| 34 | Weather presets as resources plus per-district value ranges. | Far Cry 6 | The plugin stays reusable; each district has its own character. | Tooling. |
| 35 | Challenge overrides: a challenge fixes its own weather and has its own board. | Far Cry 6 overrides, Spider-Man missions, SSX | "Storm run" challenges with wild physics, fully fair. | Content work per challenge. |
| 36 | [G] Daily or weekly weather modifier with a separate board ("Gale Tuesday"). | Fortnite Tornado Week, The Division 2 dust storm event | Live-game beat without new levels. | Needs server dates. Balance per modifier. |
| 37 | Bad weather is short and rare, and always comes with an upside (multiplier, special gag). | PUBG lesson, AC Shadows, Fortnite | Avoids players quitting on rainy days. | Tuning data needed after launch. |
| 38 | An "always sunny" switch for free skate. | `skate.`, PUBG | Respects players who want pure skating. | None. |
| 39 | Heat wave preset: heat shimmer, hard light, open hydrants that make local wet zones. | GT7 temperature model (loosely) | A summer mood, and [G] water zones without rain. | Shimmer is a full-screen effect; keep it cheap. |
| 40 | Autumn preset: leaves fall, collect in corners with the wind, and burst when hit. | Ghost of Tsushima | Strong look. [G] option: a leaf pile softens a landing. | Particle count. Piles must be authored if they affect physics. |
| 41 | [G] Frost mornings: thin ice patches in shade with almost no friction. | Zelda icy walls, SSX ice | A second slide rule, visible as a sheen. | Same fairness rules as wet grip. |
| 42 | Snow day: snow by surface normal, trails as decals, a "snow angel" stamp where a ragdoll lands. | Batman: Arkham Origins, Rise of the Tomb Raider | Rare event with high clip value. [G] option: snow banks as soft landings. | Full deformation is too costly; decals only. |
| 43 | Smog or haze preset as a city identity. | GTA V "Smog", Cyberpunk "Pollution" | Cheap: fog and tint only. | Can look dull if overused. |
| 44 | Rare sky events from the seed calendar: rainbow after rain, meteor shower, aurora, eclipse. | Animal Crossing, Red Dead Redemption 2, Sea of Thieves | Clip tags and reasons to log in. | Art cost per event. |
| 45 | Wheel spray and ripples: wheels, feet and bodies splash in puddles. | The skate rain mod, DriveClub | Contact feedback for cheap. | Particle pools. |
| 46 | Per-object wetness: skater and board get wet in rain and dry under cover. | Lagarde, Far Cry 6, The Last of Us Part II | Sells the rain on the hero. | A value per character; cosmetic only. |
| 47 | Flash limiter built into the plugin: at most three flashes per second, a size cap, and a "soft lightning" mode. | XAG 118, WCAG 2.3.1 | Needed for certification and decency. | Must also hold in slow motion and in the replay editor at fast playback. |
| 48 | Visual options never change physics: screen rain off, fog cap, flash off only change the picture. | Minecraft feedback | Keeps leaderboards fair across settings. | Fog cap must not reveal more than others see if visibility ever matters. |
| 49 | A debug tool that switches on any mix of weather effects at once, with a cost read-out. | Slime Rancher 2 | Catches overload early; useful for every game using the plugin. | Small tool work. |
| 50 | Rain strength named after weather-service classes (drizzle, light, moderate, heavy, storm). | Lagarde | Shared words for design, art and QA. | None. |

## 9. Not verified / open questions

**Not verified**

- Slide decks were not read. All details of Nubis (weather map channels, reprojection scheme), the Red Dead Redemption 2 talk, the God of War wind talks, the Sea of Thieves cloud passes, the Batman and Tomb Raider snow passes, and the ToyShop rain system beyond what search summaries showed are from memory or secondary pages.
- GTA V: how `weather.xml` rules work exactly, whether GTA Online weather is a fixed shared cycle, and how puddles are rendered.
- Zelda: the real scheduling rules (time blocks, tables, how far ahead). The ZeldaMods page marks its weather section as incomplete. The "every four in-game hours" figure is from a fan wiki.
- Sea of Thieves: the two wiki pages disagree on the storm path. "Synchronised across all servers" is a wiki claim.
- DriveClub: no technical source, only press articles.
- GT7: whether the dry line follows real car traffic.
- Assassin's Creed Unity, Origins, Valhalla: nothing found.
- Tony Hawk games, Skate 1–3, Session, Skater XL, Steep, Trials, Lonely Mountains, Turbo Dismount, Goat Simulator, Human Fall Flat: nothing reliable found. Statements about them are from memory.
- `skate.`: the launch date and free-to-play model were not re-checked. The NPC line about rain is a forum user's report.
- Which game the "ReSkate" Thunderstore community belongs to.
- Sky: Children of the Light cloud method: no talk found.
- Any game with separate leaderboards per weather condition.
- Any published write-up on rain in slow motion.
- Examples of fog-density accessibility options, and of loud-thunder options.
- Battlefield 1 dynamic weather (page gone), Mario Kart World time-trial weather, DiRT Rally daily challenge conditions.

**Open questions for the team**

1. Is weather physics part of the main score board, a tagged board, or event-only? (Ideas 3, 35, 36.)
2. One global weather state, or weather by position (storm cell)? The second needs position queries in both the simulation and the shaders. (Idea 6.)
3. Who owns the seed: the client clock, or a server "weather of the day"? (Idea 2.)
4. Does the 40-minute day share the weather timeline's clock, or do they run apart? A shared clock makes the replay header smaller.
5. Wetness after rain depends on past rain. Can we define it as a closed formula over the keyframes so that a seek needs no stepping? (Idea 18.)
6. Physics cover data ("is this ground dry") must not come from a camera-bound texture. Do we author cover volumes, or bake a district-wide height map once? (Ideas 20, 23.)
7. Lightning in slow motion and in fast replay scrubbing: how does the flash limiter measure "per second", in real time or game time? Real time is the safe reading of the guidelines. (Idea 47.)
8. Are pedestrians physics obstacles? If yes, their weather reactions are gameplay and need determinism. (Idea 29.)
9. How much wind force can the ragdoll solver take before it looks broken? Just Cause 4 used drag only and shaped volumes; a spike should test this early. (Ideas 12, 13.)

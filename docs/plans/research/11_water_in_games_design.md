# Research 11: Water as gameplay and spectacle

Summary:
- Most skate games treat water as scenery or a hard reset. Water that changes the level (drained pools, valves) is rare and well liked.
- The funniest water moments are ragdoll plus a big, readable splash plus a skip or a float. Long swim-outs and forced resets kill flow.
- Wet-surface handling is praised in racing games when the cue is visible (puddles on the inside of corners), and disliked when it is invisible or too punishing.
- Hydrant geysers are a very strong trope but I found no verified base-game example that launches cars. It is mostly film trope and mods.
- Cosmetic water is safe for a deterministic sim only if the surface function and any force on bodies come from the fixed tick, not from render time.

Evidence note: the search tool returned thin results and many sites (EA forums, TV Tropes) returned HTTP 403 on fetch. Most claims below are from search snippets (marked "snippet") or from memory (marked "unverified"). Nothing here is a deep read of a primary source.

## 1. Skateboarding and extreme-sports games

- **Tony Hawk series (recent remake, Waterpark level).** Water is scenery and a level state. Pools are drained and used as launch points, a fountain is a gap to clear, water-slide rails are grind lines, and a "drain" goal opens new areas when valves are hit. No water-specific bail rule is described. (snippet: https://www.ofzenandcomputing.com/thps-34-waterpark-guide-goals-collectibles/)
- **Tony Hawk, older games.** From memory: falling into water is mostly a bail and respawn at a restart point. (unverified)
- **Skate series.** Players on the official forum ask for rain and weather. Opinions split: some say it would be too slippery, some want puddles that slow you or cause bails, one wants weather to stay cosmetic so nobody is forced to skate wet. (snippet: https://forums.ea.com/discussions/skate-en/rain-in-skate/13517278, https://forums.ea.com/discussions/skate-en/weather-andor-daynight-cycle/13756965; page fetch returned 403). A thread titled about water being a "killer" exists (https://forums.ea.com/discussions/skate-en/water-is-a-killer/13382623) but I could not read it.
- **2025 free-to-play skate release.** A world with a beach promenade and water taxi is announced. I found no verified rule for water bails, swimming or weather. (snippet: https://www.ea.com/en/games/skate/skate/news/welcome-to-san-vansterdam)
- **Skate-like modding.** A community mod for a skate-like game adds rain, thunderstorms and wet ground with puddles that dry over time. This shows demand for wet and drying surfaces. (snippet: https://thunderstore.io/c/reskate/p/strumzino/Rain/)
- **Session, Skater XL, Skate Story, OlliOlli World, Riders Republic, Steep, Descenders, Lonely Mountains, BMX and scooter games.** I found nothing verified on water or wet grip. From memory: Skater XL relies on mods for maps; OlliOlli World has a rain-and-weather look in some worlds; Steep and Riders Republic have weather and snow conditions; Descenders has a fail-and-reset loop. All unverified.
- **Real-world note.** Wet concrete and wet grip tape cut grip; hard turns wash out. (snippet: https://theshredtactic.com/?p=142)

What players seem to want: wet surfaces as a visible, optional risk, plus fun urban props. What they fear: grinds already too slippery, and weather forced on everyone.

## 2. Ragdoll and crash-spectacle games

- **Stone-skipping stunt.** A car-crash game has a mini event where the driver is the stone, launched out of the windscreen and nudged each time they touch the water to skip further. Aerobatics add drag, a nudge gives a small upward boost and less drag. This is the clearest verified "skip across water" design. (snippet: https://www.gamesradar.com/flatout-2-review/2/ and https://gamespot.com/articles/e3-06-flatout-2-preshow-hands-on/1100-6146147/)
- **Bail challenge mode.** Skate 3's Hall of Meat has set-piece targets (for example landing the ragdoll in a distant net). I found no water challenge there. (snippet: https://www.ludo.guide/guide/skate-3/side-quests-activities/hall-of-meat)
- **Physics-puzzle games.** One physics-comedy game has a "nobody can die" rule: drowning just respawns you at a checkpoint. Reviewers note drowning often comes from physics flukes, and the water level with wonky boats is called a low point. (snippet: https://tvtropes.org/pmwiki/pmwiki.php/VideoGame/HumanFallFlat)
- **Party brawlers.** A fan guide claims staying under water drains stamina until drowning on some maps (low reliability). (snippet: https://shapes.inc/fandom/gang-beasts/maps)
- **Vehicle sandbox.** Players and a developer say hitting water at speed is hard: drag jumps by orders of magnitude between air and water, which causes solver instability. Later versions added buoyancy areas that fill when the body is damaged (fan account). Players still say water feels incomplete. (snippet: https://beamng.com/posts/1967896/, https://www.beamng.com/posts/527946)
- **Voxel destruction game.** I could not verify how its water works. From memory it has simple flood volumes and floating bodies, not a full fluid. (unverified)
- **Happy Wheels, Turbo Dismount, Goat Simulator, Just Cause, Garry's Mod.** Nothing verified. From memory: clips are driven by the fall and the comedy of the body, and water mostly ends the run or is a cheap splash.

Why it is funny or clip-worthy (design reading, partly unverified): a big readable event at impact, an unpredictable body outcome (skip, bounce, float face-down), and a quick return to control. The skip stunt shows that a small player input at the moment of contact makes water feel like a skill moment.

## 3. Urban water set-pieces and props

- **Hydrant geysers.** A film and TV staple, listed on TV Tropes (fetch 403, snippet only: https://www.tvtropes.org/pmwiki/pmwiki.php/Main/HydrantGeyser). A GTA mod adds hydrant water that lifts cars and people, so the base game likely does not (snippet: https://gta5mod.net/?p=83140). A report says water passes straight through a car in one open-world game, which looks wrong (snippet: https://gamingbolt.com/crazy-glitches-and-awesome-details-in-watch-dogs-that-you-may-have-missed/47).
- **Fountains and drained pools.** Verified as gaps and skate spots in the Tony Hawk level above.
- **Canals, harbours, rooftop pools, water towers, car washes, sprinklers, street-cleaning trucks, storm drains, flood channels, construction pits, aquariums.** I found no verified interactive example. From memory most are visual, with a water volume that kills or resets. (unverified)
- **Modded water force.** A mod that adds tsunami and currents exists, and a patch broke base water currents in an enhanced version, showing currents are a rarely used system. (snippet: https://www.gta5-mods.com/ca/misc/tsunami-mod, https://gameranx.com/updates/id/562068/article/fans-noticed-gta-v-enhanced-water-systems-broke-after-the-last-patch/)

## 4. Water as scoring or objective

- Verified: skip-distance with a nudge (stone-skipping stunt, above); water as a level state toggled by valves (drain goal).
- From memory, not verified: belly-flop or splash-size challenges in diving and ragdoll mini games; "distance carried by current" is rare; wetness as a state is mostly cosmetic.
- Design reading: a score input must come from simulation events (contact speed, contact angle, skip count), which fits a deterministic sim.

## 5. Wetness and weather as mood and readability

- Racing games show the pattern. Fully simulated puddles and hydroplaning were praised as a selling point. Puddles on the inside of corners make you pick a line. Some players said grip loss was overdone. (snippet: https://www.gamerevolution.com/?p=11872, https://forums.forza.net/t/hydroplaning/26008, https://www.gamespot.com/articles/forza-motorsport-6-makes-splashes-at-e3-2015/1100-6428261/)
- Dirt 2 praised puddles that gave drag, placed on the inside of cambered corners (snippet: https://gamesradar.com/dirt-2-13/2).
- Skate-like players are split on grip loss (see section 1).
- Look: wet night streets and reflections are widely used as a mood tool. (unverified, from memory)
- Suggestion that holds across these: telegraph the effect before it hits (visible puddle, sheen, drying) and keep the penalty modest.

## 6. Blood and other liquids

- A fighting franchise removed the blood toggle in its latest entry; earlier entries had Gore settings (On, Reduced, Minimal, Off). Sources conflict on one entry. (snippet: https://www.gfinityesports.com/guides/mortal-kombat-1-turn-off-blood-gore)
- I found nothing on blood pooling in water, tinted water, or ratings behaviour. From memory: games with a gore toggle usually swap blood for dust or sparks, and keep hit timing. (unverified)
- Design note: a fluid tint is a cheap, readable damage signal, and a toggle can swap its colour.

## 7. Slow-motion and replay presentation of water

- Splash photography principles: a plain backdrop keeps the eye on the splash, strong controlled light, object mass sets splash scale, and the crown exists for a very short moment so timing matters. (snippet: https://www.adorama.com/alc/how-to-photograph-water-splashes, https://www.miops.com/blogs/news/how-to-create-fabulous-crowns-with-water-drops)
- For a vertical clip (unverified design reading): keep the splash large in frame, back-light it so droplets glow, slow down at contact and speed up on exit, and use a dark background with bright spray.

## 8. Failure modes

- Drag discontinuity at the surface causes solver blow-ups (BeamNG source above).
- Waves and buoyancy drifting out of sync between machines left a boat hanging in the air; fix is one shared time value for visuals and physics, with forces owned by one authority. (snippet: https://forums.unrealengine.com/t/4-26-new-water-system-and-replication/158657/3)
- Water that is a flat plane with a shader is common and cheap; mismatch with what the player sees can hide depth. (low-authority snippet)
- Forced resets and long swim-outs: reviewers call out the water level in one physics game. (snippet: TV Tropes link above)
- A sticky-underwater-car script exists in GTA modding, a hint that vehicles get stuck under water. (snippet: https://cs.gta5-mods.com/scripts/sticky-underwater-cars)
- Replay desync stories specific to cosmetic fluids: I found none verified.

## Urban water feature catalogue

| Feature | Example games | Interaction | Spectacle value | Gameplay risk |
|---|---|---|---|---|
| Hydrant geyser | Film trope; mods in open-world games | Upward water column; could lift ragdoll or board | Very high | Pushes you off line; cheap to abuse |
| Fountain | Skate level gap (verified) | Gap, splash, bail target | High | Dead-stop in basin |
| Drained pool | Skate level (verified) | Transition, launch | Medium | None |
| Valve-drained area | Skate level (verified) | Level state change | Medium | Needs state in replay |
| Water slide rail | Skate level (verified) | Grind line | Medium | Visual-only water |
| Canal or harbour edge | Open-world games (unverified) | Fall in, reset | High | Reset kills flow |
| Rooftop pool | Unverified | Big drop target | High | Hard to read depth |
| Sprinkler | Unverified | Wet patch, spray | Medium | Unfair grip loss |
| Street-cleaning truck | Unverified | Moving wet strip | Medium | Moving hazard |
| Storm drain channel | Unverified | Fast flow, carry | High | Long carry out |
| Burst pipe | Unverified | Timed jet | High | Unfair timing |
| Flooded underpass | Unverified | Slow zone, splash | Medium | Slows flow |
| Construction pit | Unverified | Pit full of water | Medium | Out of bounds feel |
| Aquarium or tank | Unverified | Shatter, release water | Very high | Cleanup, load |
| Puddles | Racing games (verified) | Spray, drag | Medium | Needs clear cue |

## Idea seeds

1. A fixed-tick "splash event": when a body part crosses a surface, record speed, angle and mass, and score the splash size from those numbers only.
2. A skip window: if a ragdoll hits water shallow and fast, allow one small steer nudge at contact to extend the skip, and score skip count.
3. Valve-drained spots: valves on the map change a pool or fountain state, saved in the replay as a level event.
4. Burst pipe jets on a fixed tick cycle, so players learn the timing and use them as a launch.
5. Puddle patches that telegraph a grip drop with a visible sheen, drying on a timer, with a small grip change and a spray on entry.
6. Short swim-out: water volumes pull the body to the nearest edge and respawn after a few seconds, so the clip ends fast.
7. Water tint: bone-break events release a coloured cloud in water, with a setting that swaps the colour.
8. A slow-motion hook: at contact with water the camera drops to a very low time scale for a fraction of a second, shows the splash crown, then ramps up.
9. Wetness state: a body that leaves water drips and leaves wet marks for a few seconds, and a wet board slides a bit more on grinds.
10. Flood channel carry: a strong flow zone carries the ragdoll a set distance, scored by distance along the channel.

## Sources

- https://www.ofzenandcomputing.com/thps-34-waterpark-guide-goals-collectibles/ (fetched)
- https://www.gamesradar.com/flatout-2-review/2/ (search snippet)
- https://gamespot.com/articles/e3-06-flatout-2-preshow-hands-on/1100-6146147/ (search snippet)
- https://forums.ea.com/discussions/skate-en/rain-in-skate/13517278 (snippet; fetch 403)
- https://forums.ea.com/discussions/skate-en/weather-andor-daynight-cycle/13756965 (snippet)
- https://forums.ea.com/discussions/skate-en/water-is-a-killer/13382623 (not read; 403)
- https://www.ea.com/en/games/skate/skate/news/welcome-to-san-vansterdam (snippet)
- https://thunderstore.io/c/reskate/p/strumzino/Rain/ (snippet)
- https://theshredtactic.com/?p=142 (snippet)
- https://www.ludo.guide/guide/skate-3/side-quests-activities/hall-of-meat (snippet)
- https://tvtropes.org/pmwiki/pmwiki.php/VideoGame/HumanFallFlat (snippet)
- https://shapes.inc/fandom/gang-beasts/maps (snippet, low reliability)
- https://beamng.com/posts/1967896/ and https://www.beamng.com/posts/527946 (snippet)
- https://www.tvtropes.org/pmwiki/pmwiki.php/Main/HydrantGeyser (snippet; fetch 403)
- https://gta5mod.net/?p=83140 (snippet)
- https://gamingbolt.com/crazy-glitches-and-awesome-details-in-watch-dogs-that-you-may-have-missed/47 (snippet)
- https://www.gta5-mods.com/ca/misc/tsunami-mod (snippet)
- https://gameranx.com/updates/id/562068/article/fans-noticed-gta-v-enhanced-water-systems-broke-after-the-last-patch/ (snippet)
- https://cs.gta5-mods.com/scripts/sticky-underwater-cars (snippet)
- https://www.gamerevolution.com/?p=11872 , https://forums.forza.net/t/hydroplaning/26008 , https://www.gamespot.com/articles/forza-motorsport-6-makes-splashes-at-e3-2015/1100-6428261/ , https://gamesradar.com/dirt-2-13/2 (snippets)
- https://www.gfinityesports.com/guides/mortal-kombat-1-turn-off-blood-gore (snippet)
- https://www.adorama.com/alc/how-to-photograph-water-splashes , https://www.miops.com/blogs/news/how-to-create-fabulous-crowns-with-water-drops (snippets)
- https://forums.unrealengine.com/t/4-26-new-water-system-and-replication/158657/3 (snippet)

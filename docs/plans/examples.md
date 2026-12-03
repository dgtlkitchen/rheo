# Rheo examples

The catalogue of Rheo's example scenes (TQ-22 to TQ-25, interview 23 revision R5). Every effect family Rheo offers has examples here, and together they cover every kind of example the studied FluidNinja products ship ([research 13](research/13_fluidninja_source_study.md)). Ours are our own scenes, built on our own modules.

## Rules

- **One project, one scene per example.** The examples live in an `examples/` Godot project in this repository, which uses the plugin from `addons/rheo/`. Every example is a scene of its own, numbered by family, with a docs page under the same number.
- **Self-contained and copyable.** An example runs on Godot's own physics (`GodotPhysics3D`, also tried on `Jolt Physics`; examples with bodies use the demo adapter of WT-036, AQI-512, TQ-29). It uses only the plugin and plain placeholder art, and needs nothing from any game. To copy one, copy its family folder plus `examples/_template/` and `examples/shared/` to the same `res://` paths.
- **Found by the menu.** `examples/main.tscn` lists the example scenes that exist and reads each scene's own id and title; there is no list file to maintain (RQ-63).
- **When required.** An example must exist, with its docs page, once every task in its "Built in" cell is `done`. An earlier stub is allowed. `cargo xtask check examples` checks this.
- **Built with its module (TQ-25).** The task that builds a module also builds its examples. Its "Done when" lists them by id. WT-092 sets up the project, the numbering, the docs and the test hooks.
- **Examples are tests.** Every example has a fixed camera path and a fixed time, so the bench of WT-079 runs it as an image test. Examples marked **cost** are also cost scenes with a budget per tier.
- **Stable ids.** `EX-nnn` ids are never renamed or reused. A removed example is deleted entirely: scene, docs page, reference images and catalogue row. Its number stays unused (TQ-28).
- **No third-party material.** No scene, texture, preset or name is taken from FluidNinja or any other product.

## Catalogue

"Built in" names the task whose "Done when" requires the example. "Shows" is what the scene must make visible. A † marks an example that mirrors a game feature that moved to the game's plan (TQ-24). The example shows the plugin side in generic form. The game builds its own version on top.

### 100 · Sky and time

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-101 | A day in one minute | Sun, sky and ambient light through a full day, with a scrubbable time slider | WT-004 |
| EX-102 | Night sky | Moon, stars and the night look; a seek lands on the same sky | WT-004 |
| EX-103 | Clear to overcast | Volumetric clouds from clear to overcast, from street level and from a roof | WT-005 |
| EX-104 | Cloud shadows | Cloud shadows crossing a street and a plaza | WT-006 |
| EX-105 | The baked fluid sky | Cloud loops moving and turning with no visible repeat over ten minutes (**cost**) | WT-065 |
| EX-106 | Painted clouds | The painted, anime-style cloud style through a day, beside the physically based one; also shows a project's own style shader (WX-29, WX-30) | WT-005 |
| EX-107 | High clouds and layers | A thin sheared cirrus layer above cumulus, both from field loops, from the street and from a roof (WX-28) (**cost**) | WT-065 |

### 200 · Weather

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-201 | Every weather type | A scripted run through every weather preset, at noon and at night | WT-011 |
| EX-202 | Rain and cover | Rain stopping under a roof, a bridge and a moving bus | WT-012, WT-015 |
| EX-203 | Snowfall and frost | Falling snow, a frost look, and snow building up on surfaces | WT-014, WT-015 |
| EX-204 | Gusts | A gust front crossing a plaza, moving flags, litter and light props | WT-016 |
| EX-205 | Thunderstorm | Lightning flashes, their light and the sky reacting | WT-017 |
| EX-206 | A street goes wet | Dry, wet, puddled, flooded and dry again on a timeline; seeking shows the same state | WT-014 |
| EX-207 | Weather you can hear | Rain, wind and thunder through the default audio player | WT-019 |

### 300 · Fog and mist

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-301 | Weather fog and the inside look | Distance fog and mist, and the smooth change when walking into an arcade | WT-018 |
| EX-302 | Ground mist parted by a walker | A flat mist layer on the ground that a walking body and a rolling ball stir and part; the gap closes behind them | WT-096 |
| EX-303 | A misty valley at dawn | A large ground mist in low sun, lit from one light, on Low and Ultra (**cost**) | WT-096 |
| EX-304 | Steam from a manhole † | A steam plume that a passer-by cuts and swirls, with no visible jump when the view circles it | WT-066, WT-067 |

### 400 · Water

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-401 | A basin | Ripples, a wake and foam from a dragged body and the mouse (**cost**) | WT-037, WT-046 |
| EX-402 | A pool | A pool with walls that reflect ripples, caustics on its floor, and a drain | WT-041 |
| EX-403 | Puddles and rain on water | Puddles, rain rings on every water surface, a wet line behind a board | WT-063 |
| EX-404 | Splash kit | Objects of different sizes dropped at different speeds and angles: crowns, droplets and rings | WT-043 |
| EX-405 | A fountain with timed jets † | Jets as arcs on a timer; their landing points stir the basin | WT-043, WT-086 |
| EX-406 | A breakable hydrant † | A hydrant broken by a body: a column that is baked far away and live near, mist and a puddle | WT-043, WT-039 |
| EX-407 | A flood over a kerb † | A tank emptied at the top of a sloped street runs down, around obstacles, over a kerb and into a drain | WT-039 |
| EX-408 | A baked spill † | A water tower spill baked once, played back with velocity blending, scrubbed at 0.25× and backwards, pushing bodies through the spill rules | WT-040, WT-087 |
| EX-409 | Floaters | Balls, bottles and litter bobbing and drifting along a wake, piling up at a kerb (**cost**) | WT-082 |
| EX-410 | Under water | The camera going under: waterline, underwater look and back up | WT-042 |
| EX-411 | Bodies in water † | A crate floating, a ball skipping, a body carried by a current, depth classes marked | WT-085 |
| EX-412 | A lake | A still lake ruffled by wind, with a boat-like disturber leaving a long wake | WT-093 |
| EX-413 | Sea and shore | Open sea in calm, windy and stormy presets, with waves running up a shore (**cost**) | WT-093 |
| EX-414 | A river along a curve | Water flowing along an authored curve, with floaters carried downstream and an eddy behind a rock | WT-093 |
| EX-415 | A swamp | Still, murky water with floating debris and slow drift | WT-093 |
| EX-416 | Water puts out fire † | A jet aimed at a fire puts it out, with steam | WT-088 |

### 500 · Thick liquids

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-501 | Blood | A bleed source dragged across a floor: smear, pool and stain, with the setting off showing nothing | WT-045 |
| EX-502 | Mud | A mud puddle that a wheel and a foot push aside, slow to close | WT-095 |
| EX-503 | Lava | A glowing lava flow down a slope, with a crust that cracks where something moves through it | WT-095 |

### 600 · Foliage and street

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-601 | Grass and plants | Grass and plants bending in a wake, a gust and the downdraft of a passing body | WT-044 |
| EX-602 | Litter, leaves and banners | Litter and leaves pushed by wind and wakes, and banners waving | WT-044 |
| EX-603 | Debris stirs the field | Crash debris as disturbers: dust and water stirred by flying bits | WT-036 |

### 700 · Snow and sand

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-701 | Tracks in snow | Footprints, wheel ruts and a body-shaped dent that stay, with powder kicked up at speed | WT-094 |
| EX-702 | Tracks in sand | Sand trails and dents, with a dust cloud thrown up where the flow is fast | WT-094 |

### 800 · Steam, smoke and dust

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-801 | Timed steam vents † | A row of vents on a timer that push bodies through the force cone rules | WT-068, WT-086 |
| EX-802 | Chimney and exhaust | Chimney smoke and car exhaust bent by wind | WT-068 |
| EX-803 | Crash dust | Dust thrown up by a body sliding across a floor | WT-068 |
| EX-804 | A tall smoke column | A large rising column, cut by a body falling through it (**cost**) | WT-068 |
| EX-805 | A street of vents | Near plumes live, far plumes as loops, with no visible switch (**cost**) | WT-068 |

### 900 · Fire

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-901 | A campfire | Flames, sparks and smoke rising from a fire | WT-071 |
| EX-902 | Fire spreading † | Fire spreading across a patch with and against the wind and burning out, through the fire rules | WT-088 |
| EX-903 | A burning body † | A ragdoll that catches fire, burns and is put out, with the look switch | WT-071 |
| EX-904 | A burning ground patch | A spill or ground patch on fire | WT-071 |

### 1000 · Tools and scale

| Id | Example | Shows | Built in |
|---|---|---|---|
| EX-1001 | Draw with the mouse | Painting into a basin in the editor and in play, with no script | WT-046 |
| EX-1002 | Debug views | Every field texture, the window, tiles and the budget view | WT-047 |
| EX-1003 | Stress | Many containers, many disturbers and many floaters at once, per tier (**cost**) | WT-047 |
| EX-1004 | Bake a loop | Recording a live field to a loop and placing it | WT-040 |
| EX-1005 | Your own rule | A custom rule added through the extension API, with Godot physics | WT-084 |

## Coverage of the studied products

Every kind of example in the studied products, matched to ours:

| Their kind of example | Ours |
|---|---|
| Small water bodies, pools, tanks | EX-401, EX-402 |
| Lakes, seas in several moods, shores, swamps | EX-412, EX-413, EX-415 |
| Rivers and creeks on terrain | EX-414 |
| Boat and vehicle trails | EX-412, EX-401, EX-701 |
| Rain on water | EX-403 |
| Caustics | EX-402 |
| Hoses, turrets, fountains, liquid drops, acid | EX-404, EX-405, EX-406 |
| Particles driven by the fluid; floating balls | EX-409 |
| Particles driving the fluid; destructibles as inputs | EX-603, EX-404 |
| Foliage | EX-601 |
| Fog and mist, mist valleys | EX-301, EX-302, EX-303 |
| Smoke chambers, smoke pillars, fire and smoke, explosions | EX-804, EX-803, EX-901 |
| Clouds and volume clouds | EX-103, EX-105, EX-106, EX-107 |
| Lava, mud, viscous blood | EX-501, EX-502, EX-503 |
| Snow and sand | EX-701, EX-702 |
| Painting, tutorials, key settings | EX-1001, docs pages |
| Performance and stress scenes | EX-1003 and every **cost** example |
| Baked flipbooks, flow maps, loops | EX-1004, EX-805, EX-105 |

**Not covered, on purpose:**
- Clouds stirred by impacts and cyclones. Our sky is deterministic from seed and time (WX-10).
- Tiling planet skins.
- Vector-field export for another engine's particles.
- Mobile touch demos.

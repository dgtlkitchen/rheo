# Ideas 03 · Rain, snow, wet surfaces and cover

Plugin stage 2 (after v1, WX-02). Sources and status values as in [ideas 01](01_core_clock_schedule.md).

| ID | Idea | From | Status |
|---|---|---|---|
| WI-201 | **Rain ladder.** Deck and Low: two or three scrolling layers on a shape around the camera, tilted by wind, at a constant cost. Higher presets add GPU particles in a box around the anchor, shifted forward at skate speed | R04#21, R01#15 | accepted → WT-015 |
| WI-202 | **A baked cover map of the district.** A top-down height map of the static city, made offline, answers "is this point under a roof" for rain, splashes, wetness and fog. No capture at run time | R01#10 | accepted → WT-012 |
| WI-203 | A live top-down depth capture around the anchor, for projects with no baked map and for things that move (a bus, an awning) | R02#24, R04#20 | accepted → WT-012 |
| WI-204 | **Hand-placed cover volumes** for what one height per cell cannot do: arcades, bridges with a street on top, deep overhangs | R01#11, R02#23 | accepted → WT-012 |
| WI-205 | **Physics reads cover from authored or baked data only,** never from a camera texture: the same cover map and volumes, loaded as simulation data | R04#23, R04 §9 q6 | accepted → WT-022 |
| WI-206 | **One shared shader include for wet and snowy surfaces,** in small pieces a material class can pick from (darken and gloss, puddle fill, ripples, wall streaks, top drops), with settings per surface type (ground, building, prop, character, plant) | R01#12, R02#36 | accepted → WT-014 |
| WI-207 | **Global shader parameters are the contract with materials:** wetness, puddle level, snow cover, rain strength, wind vector, gust. A small fixed set with stable names | R01#14, R02#19 | accepted → WT-014 |
| WI-208 | An editor tool that adds the include to selected materials | R01#13 | accepted → WT-014 |
| WI-209 | **The wet look needs no new textures:** darken by a porosity guessed from roughness, lower the roughness, leave metals alone; a per-material override where the guess is wrong | R04#19, R04 §4.1 | accepted → WT-013 |
| WI-210 | Wet surfaces as a screen-space pass, so no material is edited at all | R02#35 | accepted → WT-013 |
| WI-211 | **Puddles are authored:** decals or painted masks in chosen dips, with an alpha that makes them grow from the centre as the puddle level rises | R01#29, R04#22, R02#37 | accepted → WT-014 |
| WI-212 | **One shared ripple texture** for rain on puddles; wheels, feet and bodies add ripples and spray | R04#45, R01#28, R04 §4.2 | accepted → WT-014 |
| WI-213 | A fixed pool of splash sprites placed by the cover map; all splashes and spray go through one particle system | R04 §4.3, R01#40 | accepted → WT-015 |
| WI-214 | Drip lines along roof edges and awnings that keep dripping after the rain | R01#30, R04 §4.2 | accepted → WT-014 |
| WI-215 | Wall streaks: one tiling detail texture blended in by wetness | R04 §4.2 | accepted → WT-014 |
| WI-216 | Drops on the camera lens when the view is out in the rain, with an off switch | R01#31, R04#26 | accepted → WT-015 |
| WI-217 | **Slow-motion rain:** in the X-ray slow motion, streaks shorten into hanging beads and splashes bloom slowly. The rain takes the time scale as an input | R04#25 | accepted → WT-015 |
| WI-218 | Per-object wetness: the skater and the board get wet in rain and dry under cover | R01#27, R04#46 | merged into WI-503 |
| WI-219 | Snow: cover by surface direction, trails as decals, a "snow angel" stamp where a ragdoll lands, snow piles that scale with the snow level | R04#42, R04 §4.8 | accepted → WT-011, WT-014 |
| WI-220 | A drying map: open sunlit ground dries first, shade and dips last | R04#24 | accepted-later |
| WI-221 | **More weather types as data on the same systems:** heat wave (shimmer, hard light), smog or haze, dust, autumn leaves, hail, frost | R04#39 to #43, R04 §4.9 | accepted → WT-011 |
| WI-222 | Trails and ripples drawn into a camera-centred texture (snow tracks, wheel wakes) | R01#28 | accepted → WT-015 |
| WI-223 | **Rain streaks without particle state:** quads placed by a hash of position and weather time, wrapped around the camera. Exact when seeking, no engine particles needed, runs on every tier | R03#5, R03#29 | accepted → WT-015 |
| WI-224 | **A plan for every material kind.** Big surfaces (road, pavement, walls) become `ShaderMaterial` with the include. Hand-placed puddle decals work on any material. A registry script fades roughness and albedo on listed standard materials (props, vehicles). `StandardMaterial3D` cannot read global values, so no single method covers all | R03 §3.6, R03#13, R03#14 | accepted → WT-014 |
| WI-225 | Ripples and ground splashes inside the wet-surface function, from hashed grid cells with a time phase: thousands for a few shader lines, and seekable | R03#10 | accepted → WT-014 |
| WI-226 | **Puddles reflect the block's reflection probe and the sky,** so they work without screen-space reflections on the Deck | R03#11 | accepted → WT-014 |

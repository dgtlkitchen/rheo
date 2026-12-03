# Ideas 14 · Gas, fire and the fluid sky

The shared field carries gas as well as water, and the sky's clouds are baked from our own fluid solver ([interview 22](../../interviews/22_fluid_field_gas.md)). These ideas were written from the signed-off decisions.

**Sources.** `R06` and `R12` are research [06](../research/06_fluidninja.md) and [12](../research/12_fluidninja_gas_and_performance.md). `AQI-` ids are water ideas. `FQ-nn` is a decision in interview 22.

**Status values:** `accepted (FQ-nn)` · `accepted-later (FQ-nn)`.

| ID | Idea | From | Status |
|---|---|---|---|
| FQI-001 | **Gas containers.** An upright grid that turns toward the view, with density, temperature and velocity, buoyancy, and the shared disturber list projected onto its plane | R12, R06 | accepted (FQ-01) |
| FQI-002 | **A smoke renderer without volumetric fog.** A camera-facing spatial shader that ray-marches the 2D density with self-shadow from one light and an unlit tier, so gas also shows on the Deck | R12 | accepted (FQ-01) |
| FQI-003 | **Baked gas loops.** Repeated plumes are recorded as density and velocity flipbooks and played with velocity blending (extends AQI-311) | R06, R12 | accepted (FQ-01) |
| FQI-004 | **Steam.** Manholes, vents, hydrant mist and the burst when water hits fire | own | accepted (FQ-01) |
| FQI-005 | **Crash dust.** Dust and grit puffs from bails, slides and landings, stirred by the ragdoll and the board | own | accepted (FQ-01) |
| FQI-006 | **Smoke.** Exhaust, chimneys and smoke columns that bodies cut through | own | accepted (FQ-01) |
| FQI-007 | **Flames and sparks.** Glowing colour from gas temperature, sparks as particles and a flickering light | R12 | accepted (FQ-01) |
| FQI-008 | **Gas in the field spike.** WT-031 also measures one gas container beside the water field on the Deck profile | own | accepted (FQ-03) |
| FQI-009 | **A baked fluid sky.** Our solver runs offline and records looping cloud maps with their flow. At run time they are picked and blended by seed and time and drawn by the ray-march | R12 | accepted (FQ-04) |
| FQI-010 | **Fire and steam rules are game code.** Authored zones and fixed rules in the simulation. The plugin only draws them, and the field is never read back | AQI-009 | accepted (FQ-05) |
| FQI-011 | **Timed steam vents.** Force volumes with a timeline in ticks that push and launch bodies, built on the jets | AQI-105 | accepted (FQ-09) |
| FQI-012 | **Fire set pieces.** Authored fires such as burn barrels or a grill that a body can crash through | own | accepted (FQ-06) |
| FQI-013 | **Crash fires.** Vehicles and props catch fire after a hard enough hit | own | accepted (FQ-06) |
| FQI-014 | **The burning ragdoll.** A body that passes through flames burns and trails smoke | own | accepted (FQ-06) |
| FQI-015 | **Deterministic fire spread.** Integer heat between tagged flammable objects, vehicles and bodies, and a coarse fire grid on the ground for fuel and dry grass | own | accepted (FQ-12) |
| FQI-016 | **Fire limits.** A fixed maximum of burning things and cells, burn-out, a full reset on retry, and a fixed fire state per spot | own | accepted (FQ-13) |
| FQI-017 | **The burn meter.** One whole-body burn value with a few grades that adds score and leaves bones unchanged | own | accepted (FQ-14) |
| FQI-018 | **Water against fire.** Jets, water bodies and spills put out fires and burning bodies and raise steam | own | accepted (FQ-15) |
| FQI-019 | **A setting for burning bodies.** Body burning visuals are on by default and can be switched off; scores do not change | AQI-407 | accepted (FQ-11) |
| FQI-020 | **Golden replays and an epoch for fire and steam.** Every new rule has golden replays; the leaderboard epoch moves with them | AQ-21 | accepted (FQ-05) |
| FQI-021 | **Pipe flame jets.** A broken gas pipe shoots a flame, like the hydrant does with water | own | accepted-later (FQ-06) |
| FQI-022 | **A fixed wind per spot.** A direction in eight steps and an integer strength steer the fire spread; flames and smoke lean the same way | own | accepted (FQ-17) |

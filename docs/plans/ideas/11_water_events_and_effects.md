# Ideas 11 · Water events and effects

Splashes, jets, spills and the things that follow them (AQ-02). Everything here is presentation: it is triggered by simulation events and never feeds back (AQI-009).

Sources and status values as in [ideas 08](08_water_field_core.md).

| ID | Idea | From | Status |
|---|---|---|---|
| AQI-301 | **A splash kit driven by the splash event** (AQI-116): a crown, ballistic droplets, an impulse into the field and wet marks where the drops land. Its size comes from the event's size class | R10 map, R07#7 | accepted (AQ-25) |
| AQI-302 | **Replay-stable splash shapes.** Every splash and spray burst is seeded from the event id and its tick, so a replay and a clip show the same shapes | R10#10 | accepted (AQ-25) |
| AQI-303 | **Particles read the field and never write it.** Spray samples flow and height for its motion. To wet the ground, the same emit events are drawn into the source texture; the particles are not read back | R09#10 | accepted (AQ-25) |
| AQI-304 | Spray from the grid: where a flood patch is steep, runs off an edge or is hit by a body, it throws spray | R10#7 | accepted (AQ-30) |
| AQI-305 | **Jets drawn as analytic arcs.** A ribbon mesh and particles along a ballistic curve. Where the curve lands it stirs the field and makes mist | R09#11 | accepted (AQ-25) |
| AQI-306 | **The hydrant in three layers by distance:** a baked column far away, ballistic particles at mid range, a particle liquid only in close-up or slow motion on capable GPUs | R10#13 | accepted (AQ-27): baked column and ballistic particles. The particle-liquid layer is later |
| AQI-307 | A particle-liquid module: a capped GPU particle fluid with a screen-space surface, for hero close-ups only | R08#8, R09#19, R10 §5 | accepted-later (AQ-27) |
| AQI-308 | **The flood patch.** A bounded shallow-water grid over the baked ground height, with emitters (a hydrant, a burst tank) and drains (a grate). It shows a real wet front running down the street. It is the picture of a spill and also the offline solver for its bake | R10#4, R09#7 | accepted (AQ-15) |
| AQI-309 | **The bake button.** Run a flood patch in the editor and save keyframed height, velocity and foam. At run time it is a texture read. The same bake writes the integer data the simulation samples (AQI-113), so picture and push match | R10#5 | accepted (AQ-15) |
| AQI-310 | **A baked-sequence player** with frame blending warped by velocity and a time input from outside, so slow motion and scrubbing stay smooth with few frames | R06#13 | accepted (AQ-27) |
| AQI-311 | A bake tool for water that repeats in dozens (jets, drain swirls, steam): our own field recorded to a density atlas and a velocity atlas, with a generated material | R06#12 | accepted (AQ-30) |
| AQI-312 | **A slow-motion splash beat.** A big water impact dips time for a moment to show the crown, then ramps back, on the same time system as the X-ray | R11#8, WI-217 | accepted (AQ-30) |
| AQI-313 | **Wet trails.** A wheel or a shoe that leaves water carries a charge that fades with distance and writes wet lines into the field. Footprints and drips come from the same charge | R10#11, R06#4, WI-222 | accepted (AQ-25, AQ-37) |
| AQI-314 | Instance wetness: the board, the wheels and the character get a per-instance value that darkens and glosses them and makes them drip (WI-218) | R09#20, WI-218 | accepted (AQ-25, AQ-37) |
| AQI-315 | **Listeners for sound and camera** on the water events: position, speed, body part and size class | R07#7 | accepted (AQ-25) |
| AQI-316 | **Wakes.** A body moving in deep water leaves a V-shaped wake and a foam trail, drawn from its line splats | R06#8 | accepted (AQ-02) |
| AQI-317 | **The water tower spill** as the signature set piece: the tank bursts and a sheet of water runs down the hill street (a baked flood patch, AQI-309) | world §2 (S02), AQ-02 | accepted (AQ-23) |
| AQI-318 | **The breakable hydrant:** knocked off, it gives a jet (AQI-105), a flood patch and a wet zone | AQ-02, R11 §3 | accepted (AQ-23) |
| AQI-319 | Timed fountain jets and lawn sprinklers as obstacles and launches with a pattern to learn (AQI-106) | R11 §3 | accepted (AQ-35): the fountain jets. Lawn sprinklers are later |
| AQI-320 | More things that spill when they break: a fish tank in a shop window, a water-filled barrier, a rooftop tank | R11 §3 | accepted-later (AQ-23) |
| AQI-321 | Pedestrians get splashed by puddle spray and react, a small gag with a small score | R11 §4 | accepted (AQ-30, AQ-37) |
| AQI-322 | Rain on every water surface: rings from the rain value, as field sources or as hashed rings in the shader (WI-225) | WI-212, WI-225 | accepted (AQ-25, AQ-37) |
| AQI-323 | Splash audio in classes (plop, slap, crash) chosen from the splash event's size and angle | R11 §2 | accepted (AQ-25) |

## Questions raised when the ideas were written

Most were answered in interview 21. The rest are settled by the spikes (WT-031 to WT-034) or by the task that builds the idea.

- **AQI-307:** is a particle liquid worth its cost and risk at all, or do baked sequences cover the hero moments?
- **AQI-308 and AQI-309:** how long is a spill (seconds of baked data), and does the water drain away or stay as wet ground?
- **AQI-312:** may water trigger its own slow-motion beat, or does only a fracture do that (L-05)?
- **AQI-318:** how many hydrants, and are they all breakable?

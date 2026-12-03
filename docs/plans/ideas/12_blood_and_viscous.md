# Ideas 12 · Blood and other thick liquids

Blood is in scope, and the wanted part is smearing (AQ-02). Paint, oil and mud come later. Spilled drinks are out.

Sources and status values as in [ideas 08](08_water_field_core.md).

| ID | Idea | From | Status |
|---|---|---|---|
| AQI-401 | **Blood smears through the paint channel.** A sliding ragdoll with an open injury paints a trail into the field; wheels and limbs that cross it smear it further | R06#4, R10 map | accepted (AQ-02) |
| AQI-402 | **The bleed event.** The injury system emits position, amount and body part. That is all the simulation says about blood | R10 map | accepted (AQ-29) |
| AQI-403 | A blood pool that grows under a resting body through a growth mask, then stays | R07#10, R10 map | accepted-later (AQ-28) |
| AQI-404 | **A slow-motion blood pool.** At a fracture in the X-ray moment, a tiny thick-liquid grid is seeded at the wound. It spreads along the ground slope and around the body, then freezes into the stain layer | R10#9 | accepted (AQ-28) |
| AQI-405 | **Blood in water.** A fracture or an injured body in a pool, canal or basin releases a dye cloud that the velocity layer carries | R10#8, R11#7 | accepted (AQ-28) |
| AQI-406 | **A stain layer for the run.** Smears and pools stay where they are until the retry clears them (damage resets on every retry, L-07). They are kept in a coarse texture, so they survive the window moving on | core L-07 | accepted (AQ-29) |
| AQI-407 | **Blood settings:** on, off, or another colour. A check against store ratings before it ships | R11 §6 | accepted (AQ-29) |
| AQI-408 | Mud, oil and paint as presets of the same solver by numbers alone (slow, sticky, opaque) | R06#20 | accepted-later (AQ-02) |
| AQI-409 | Spilled drinks | AQ-02 | discarded (AQ-02) |
| AQI-410 | Paint and oil with gameplay: coloured wheel tracks from a burst paint can, an oil patch with almost no grip | own, R11 | accepted-later (AQ-02) |
| AQI-411 | Water washes blood: rain, a puddle or a spill thins a stain and carries it off | own | accepted (AQ-28) |
| AQI-412 | Blood on bodies: an injured body part gets a per-instance stain value, like instance wetness (AQI-314) | own, WI-218 | accepted (AQ-29) |

## Questions raised when the ideas were written

Most were answered in interview 21. The rest are settled by the spikes (WT-031 to WT-034) or by the task that builds the idea.

- **AQI-401:** how much blood? A cartoon smear under a sliding body, or a pool as well (AQI-403)?
- **AQI-407:** is the default on? Which colour is the alternative?
- **AQI-406:** do stains show in replays and clips exactly where they were? They follow from events, so the "same events, same feel" rule (AQ-11) applies.

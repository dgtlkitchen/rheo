# Ideas 10 · Water surfaces and bodies of water

How standing water is drawn (AQ-01, AQ-08). Wet streets and rain puddles are written in the weather plan's [ideas 03](03_rain_snow_surfaces.md); this file names only what water adds to them.

Sources and status values as in [ideas 08](08_water_field_core.md).

| ID | Idea | From | Status |
|---|---|---|---|
| AQI-201 | **One water surface shader, stylized with real depth.** Refraction, a colour ramp by depth, bold foam lines at edges and around bodies, small waves and a clean highlight. Each kind of water is a preset of it | AQ-08 | accepted (AQ-08) |
| AQI-202 | **Design around Godot's transparent pass.** Transparent water is missing from the screen, depth and normal buffers and gets no screen-space reflections. So water refracts through the screen texture, reflects probes and sky, and sorts per object. Two overlapping water surfaces are avoided by level design | R09 §B | accepted (AQ-25) |
| AQI-203 | **Harbour: waves as a pure function of time.** A few shader waves, no stored state, so a seek is free. Gameplay sees a flat plane; the visible waves stay small near quays so the difference never shows | R10 §4 | accepted (AQ-25) |
| AQI-204 | **Canal and channel: a flow map** with depth colour and edge foam. The flow around piers is baked once | R10 map, R07#9 | accepted (AQ-25) |
| AQI-205 | **Pool: a fixed container** whose walls reflect the ripples, with caustics from its own normals. It can be drained (AQI-119) | R10#16, R10 map | accepted (AQ-25) |
| AQI-206 | **Fountain basin: a fixed container** that the landing jets keep in motion | R10 map | accepted (AQ-25) |
| AQI-207 | **Puddles gain depth and life.** The weather plan authors puddles as decals or masks that grow with the puddle level (WI-211). Water adds a real depth for the simulation (AQI-111), wakes and rings from the field, and a tool that proposes puddle places from the low spots of the baked ground height | WI-211, R09#6 | accepted (AQ-25, AQ-37) |
| AQI-208 | **The wet-surface include reads the field.** The include and its global values are the weather plan's (WI-206, WI-207). Water adds field inputs to it: local wetness, ripple normals and trails | WI-206, WI-207, R09#4 | accepted (AQ-25, AQ-37) |
| AQI-209 | **Reflections without screen-space reflections:** the block's reflection probe and the sky (WI-226). One hero surface (the fountain plaza or a big puddle) may get a planar reflection on High and Ultra | WI-226, R10 §10 | accepted (AQ-25): probes and sky. The planar reflection is later (AQ-26) |
| AQI-210 | Caustics: from the container's normals on a pool floor; a cheap moving texture under the harbour and canal | R10#16 | accepted (AQ-26) |
| AQI-211 | **Waterline and underwater.** The camera can dip under in the harbour or a pool. A compositor effect draws the waterline from the list of analytic planes and the depth buffer, with a tint, fog and a soft distortion below | R09#14 | accepted (AQ-24) |
| AQI-212 | **A stencil plan.** The X-ray owns `ref = 1` (render §4.2). Water gets its own bits, and uses them only to hide water inside closed things such as a hull or a barrel | R09 §B, render §4.2 | accepted (AQ-31) |
| AQI-213 | Edges: foam by depth where water meets a wall, and a dark wet band above the waterline on quays and pool walls | R10 §10 | accepted (AQ-25) |
| AQI-214 | Liquid in props: a cheap wobble for water-filled barriers and tanks, so they slosh when hit and spill when they break | R07 small liquids, world §4 | accepted (AQ-26) |
| AQI-215 | Dry lines: ground that is skated often dries first, shade dries last. Looks only | R10#12, WI-220 | accepted-later (AQ-26) |
| AQI-216 | **An advected foam layer** in the field: made where the flow is fast or a body hits, carried by the velocity, fading at a set rate | R08#9, R07#4 | accepted (AQ-25) |
| AQI-217 | The X-ray grade and water: during the desaturated X-ray moment water keeps its shape cues (foam, highlight) and loses colour with the world | render §4 | accepted (AQ-31) |
| AQI-218 | **A flood channel down to the harbour.** A concrete channel through the district: dry banks to skate and a stream in the middle that carries a ragdoll downhill (AQI-103, AQI-104). A new world feature | round 6, AQ-01 | accepted (AQ-22) |
| AQI-219 | Hilltop backyard pools in Z1: one full (splash target, soft landing), one drained (a bowl) | round 6 | accepted-later (AQ-22) |
| AQI-220 | A downtown rooftop pool in Z2, reached by a roof gap | round 6 | accepted-later (AQ-22) |
| AQI-221 | A flooded construction pit in Z3 under the crane and scaffolding | round 6 | accepted-later (AQ-22) |

## Questions raised when the ideas were written

Most were answered in interview 21. The rest are settled by the spikes (WT-031 to WT-034) or by the task that builds the idea.

- **AQI-203:** how rough may the harbour look, given that gameplay treats it as flat?
- **AQI-209:** is a planar reflection worth a second render of the scene on High and Ultra?
- **AQI-211:** does the camera ever go underwater, or does it always stay above and look down?
- **Where are the new water places?** AQ-01 adds pools, canals and channels. Which zones and spots get them is a world-spec revision.

# Ideas 09 · Water: gameplay (the deterministic side)

Water that changes what bodies do and what scores (AQ-03, AQ-05). All of it is analytic or baked (AQ-06) and runs on the fixed tick. None of it reads the GPU field.

Sources and status values as in [ideas 08](08_water_field_core.md).

| ID | Idea | From | Status |
|---|---|---|---|
| AQI-101 | **Analytic water volumes everywhere.** A plane or a box with a level, a depth, a current vector and drag values. This widens W-08 (host-task) from the harbour to pools, canals, channels and the fountain basin | R08#3, R09#13, R10#3 | accepted (AQ-05, AQ-06) |
| AQI-102 | **The rules live in the simulation, the shapes come from the plugin's data.** The force and scoring code stays in `game/sim/` and the native library. The plugin defines the data format for volumes, jets and baked spills and draws them. The plugin never contains gameplay rules | AQ-04, infra §1.1 | accepted (AQ-17) |
| AQI-103 | **Currents carry bodies.** A volume's current is one vector, or a small baked integer flow grid for a channel with bends | AQ-05 | accepted (AQ-05) |
| AQI-104 | A "carried" score: distance travelled along a channel while in its current | R11#10 | accepted (AQ-19) |
| AQI-105 | **Jets are force volumes.** A cone with a direction, a strength that falls off with distance, and an on/off timeline in ticks. A body inside gets a push; a "hit by jet" event fires | R09#11, R10 map, R11#4 | accepted (AQ-05) |
| AQI-106 | **Jet timing the player can learn.** Fountain jets run a fixed cycle from the start of the run. A hydrant jet starts when the hydrant breaks and runs to the end of the run | R11#4 | accepted (AQ-20) |
| AQI-107 | **Skim and skip.** A body that meets a surface fast and flat enough bounces with a loss per skip. Each skip is an event and scores. Below the thresholds it sinks | R11#2 | accepted (AQ-05) |
| AQI-108 | A skip nudge: one steer input at the moment of contact stretches the next skip, in line with steering the ragdoll | R11#2 | accepted (AQ-18) |
| AQI-109 | Board skim: the skater can ride across shallow water (a fountain basin, a deep puddle) at speed and keep the board, losing speed on the way | own | accepted (AQ-18) |
| AQI-110 | **Wet grip, from more than rain.** The friction table per surface class is the weather plan's (WI-401, accepted in WX-01). This plan adds wetness sources: splash zones around water, spills, and bodies that carry water out | WI-401 | accepted (AQ-05, WX-01, AQ-37) |
| AQI-111 | **Puddle drag and aquaplaning.** An authored puddle has a depth. Shallow and fast: the board aquaplanes and slides on (WI-402). Deep: it drags and slows. Both fire a spray event | WI-402, R11#5 | accepted (AQ-05, AQ-37) |
| AQI-112 | **Simulation wetness is coarse integers.** Wetness per authored patch or zone, from the spot condition, the weather timeline and event stamps. It is not the GPU wet map, which is only its picture | R10#2, WI-004, WI-026 | accepted (AQ-21, AQ-37) |
| AQI-113 | **Baked spill set pieces.** A spill is solved offline once and saved as keyframed integer height and velocity on a small grid. From its trigger tick on, the simulation samples it like any other volume | AQ-06 | accepted (AQ-06) |
| AQI-114 | Spill variants: two or three baked versions of one spill, chosen by a simulation rule (which way the tower fell) | own | accepted-later (AQ-21) |
| AQI-115 | A spill pushes bodies and props, leaves wet ground behind, and can fire a "swept away" event | own, R11 §3 | accepted (AQ-19) |
| AQI-116 | **The splash event.** When a body part crosses a surface, the simulation records speed, angle, mass and how much went under, and emits one event with a size class. Score, sound, particles and camera all hang on it | R11#1, R07#7, R10 map | accepted (AQ-19) |
| AQI-117 | Splash scoring beyond `splashdown`: a belly-flop or biggest-splash special, sized from the splash event | R11#1 | accepted (AQ-19) |
| AQI-118 | **Body wetness.** A body that leaves water stays wet for some seconds: a wet board slides further on grinds and wet wheels grip less. It decays on the tick | R11#9, WI-218 | accepted (AQ-20, AQ-37) |
| AQI-119 | **Valves and drains.** A level device fills or drains a pool or a fountain. A drained pool is a skate bowl. The state is part of the spot condition and a replay event in free roam | R11#3 | accepted (AQ-20) |
| AQI-120 | An edge pull: deep water drifts a body toward the nearest edge, so free roam needs no swim | R11#6 | discarded (AQ-21) |
| AQI-121 | **The spot condition names the water state** next to weather and time (WI-412): levels, valves, which jets run, puddle level, wet patches | WI-412 | accepted (AQ-10) |
| AQI-122 | **Each water rule ships with golden replays** and a leaderboard epoch note | physics §6 | accepted (AQ-21) |
| AQI-123 | **Four depth classes with fixed rules:** film (wet ground, grip only), puddle (a few centimetres: spray, aquaplane or drag), wade (a basin: strong drag, skim possible, no floating), deep (pool, canal, harbour: buoyancy, splashdown) | own | accepted (AQ-21) |
| AQI-124 | A fixed-point shallow-water grid inside the tick, so spills react to the run | R07#1, R10#17 | discarded (AQ-06) |
| AQI-125 | **A physics spike first:** how much jet force, skip bounce, current and drag the ragdoll and the board take before they look broken or stop being fun (as WI-416 does for wind and grip) | WI-416 | accepted (AQ-32) |
| AQI-126 | Water as a soft landing: a deep enough pool lowers impact damage, a shallow one does not. Damage rules stay with the injury system | own | accepted (AQ-20) |
| AQI-127 | **Props skip too.** The loose board, barrels, cones and other props follow the same skip rule as the ragdoll | round 5 | accepted (AQ-18) |
| AQI-128 | **A jet-launch special:** being launched or knocked off the board by a jet scores, like `awning_bounce` | round 5, AQI-105 | accepted (AQ-19) |
| AQI-129 | **A skip-chain special:** each skip in a row raises it | round 5, AQI-107 | accepted (AQ-19) |

## Questions raised when the ideas were written

Most were answered in interview 21. The rest are settled by the spikes (WT-031 to WT-034) or by the task that builds the idea.

- **AQI-102:** is "rules in the game, data format in the plugin" the right cut, or should the plugin ship an engine-free reference of the rules for other games?
- **AQI-107:** does only the ragdoll skip, or the board and props too? Is a skip chain a new special or part of the trick score?
- **AQI-113:** which spills exist in the first version (the water tower only, or hydrants too)?
- **AQI-119:** do valves exist in ranked spot runs, or only in free roam?
- **AQI-126:** does water change the injury score at all? Today `splashdown` and `fountain` add a percentage.

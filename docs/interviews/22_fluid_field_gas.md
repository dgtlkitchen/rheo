# 22 · One fluid field for weather, water and gas

Decision log for widening the Overcast fluid field ([plans/weather](../plans/README.md)). `FQ-xx` IDs refer to this log.

- **Status:** agreed 2026-12-03
- **Builds on:** [interview 20](20_weather_system.md) (weather) and [interview 21](21_water_system.md) (water). Their decisions stand until a round here changes them.
- **Research:** [06](../plans/research/06_fluidninja.md) and [12](../plans/research/12_fluidninja_gas_and_performance.md).

**The user's brief (2026-12-03), verbatim:**

> "Analyse how FluidNinja LIVE v2 works as it seems perfectly reasonable for performance as their developer shows very good performance in graphically intensive scenes on cards like a 3050ti and a 1070. I would think that it fits perfectly into our [water system] and [dynamic weather system] which essentially will end up as a combined weather system.
>
> If we based our weather effects like steam, smoke, clouds, rain, water and everything with our own godot version of fluid ninja, we would be in an extremely good spot. Let's plan this out together because this is a rather extensive task."

**Starting point.** Weather and water are already one plugin with one shared field (AQ-09). New in this brief: gas effects, clouds and rain on the same technique.

## Round 1: gas, clouds, proof

_Asked 2026-12-03 with the question tool._

**Facts used** (research 12). The field's sim is cheap; drawing it costs more. Gas needs an upright camera-facing container, which no accepted idea covers. A live sim cannot give every player the same sky (WX-10, WX-14). Volumetric fog is off on the Deck, so the current plan has no steam there. 32 water tasks and volumetric clouds are already in v1.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 1.1 | When should gas effects be built? | Design now, build later; gas in v1; small v1 slice | Design now, build later | "Gas in v1" |
| 1.2 | Which gas effects from the field? (multi-select; unpicked are parked) | Steam; crash dust; smoke; fire | — | "Steam,Crash dust,Smoke,Fire" |
| 1.3 | How should clouds use the fluid technique? | Borrow tricks only; add live low fog; fluid-simulated sky | Borrow tricks only | "Fluid-simulated sky" |
| 1.4 | How should gas be proven? | Widen the field spike (WT-031); separate gas spike; prototype gas now | Widen the field spike | "Widen the field spike (Recommended)" |

**Reading.**

- **1.1, 1.2** All four gas effects ship in v1. Fire is new scope. This adds to a v1 that already holds all of water (AQ-33).
- **1.3** The user chose against the recommendation: **the sky's clouds are fluid-simulated.** This touches WX-10 and WX-14 (the sky is a pure function of seed and UTC, the same for every player) and WX-20 (one cloud map feeds sky, shadows, fog, rain and ambient light). How the simulation keeps or gives up those rules is asked in round 2. Ray-marching can stay as the way the clouds are drawn.
- **1.4** WT-031 also measures one camera-facing gas container beside the water field. The task is edited after sign-off.

**Agreed so far (provisional until sign-off):**

- **FQ-01** The fluid field carries gas as well as water: steam, crash dust, smoke and fire, all in v1.
- **FQ-02** The sky's clouds come from a fluid simulation (method open, round 2).
- **FQ-03** The field spike measures a gas container next to the water field on the Deck profile.

## Round 2: the simulated sky, gas gameplay, fire, the Deck

_Asked 2026-12-03 with the question tool._

**Facts used.** The agreed sky is the same for every player at the same moment (WX-14) and can be sought in a replay. A live GPU simulation depends on its history and differs between graphics cards. A baked or integer simulation does not. Water already shapes gameplay through game code, never through the GPU field (AQ-06).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 2.1 | How is the fluid-simulated sky computed? | Baked fluid sky; live sim on shared weather; deterministic live sim on the CPU | Baked fluid sky | "Baked fluid sky (Recommended)" |
| 2.2 | Does gas change gameplay? | Looks only; fire and steam count; all gas counts | Looks only | "Fire and steam count" |
| 2.3 | Where does fire appear in v1? (multi-select; unpicked are parked) | Set pieces; crash fires; burning ragdoll; pipe flame jets | — | "Set pieces,Crash fires,Burning ragdoll" |
| 2.4 | If the Deck frame does not fit, what gives way first? | Cheaper gas on the Deck; move effects after v1; decide after the spike | Cheaper gas on the Deck | "Decide after the spike" |

**Reading.**

- **2.1** Our fluid solver runs offline and records looping cloud maps with their flow. At run time they are picked and blended as a function of seed and time, then ray-marched. WX-10, WX-14 and WX-20 stay true. Wind and bodies do not reshape the sky live.
- **2.2** Against the recommendation: **fire and steam change gameplay**, as authored zones in game code. As with water (AQ-06, AQ-17), the simulation never reads the GPU field. Smoke and dust stay visual.
- **2.3** Fire set pieces, crash fires and a burning ragdoll. Pipe flame jets are parked.
- **2.4** No fallback rule in advance. The WT-031 numbers come back as a new round.

**Agreed so far (provisional until sign-off):**

- **FQ-04** The sky is a baked fluid sky: offline simulated, looping cloud maps, chosen by seed and time, drawn by the ray-march.
- **FQ-05** Fire and steam affect gameplay through authored zones in game code. Smoke and crash dust are looks only. The GPU field is never read back.
- **FQ-06** v1 fire: set pieces, crash fires and a burning ragdoll. Pipe flame jets later.
- **FQ-07** What gives way on the Deck is decided after the field spike.

## Round 3: what fire and steam do

_Asked 2026-12-03 with the question tool._

**Facts used.** Water jets are force volumes with a timeline in ticks (AQI-105). Scores come from simulation events only (physics §6). Blood has an off switch (AQ-29). Every new gameplay rule needs golden replays and a leaderboard epoch.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 3.1 | What does passing through fire do? | Score only; burns as injury; score plus panic | Score only | "Burns as injury" |
| 3.2 | How do steam vents push? | Timed vents; only broken pipes; constant updraft | Timed vents | "Timed vents (Recommended)" |
| 3.3 | Does fire spread during a run? | No spread; fixed chains; free spread | No spread | "Free spread" |
| 3.4 | How does the burning-body setting work? | On, with off switch; always on; off by default | On, with off switch | "On, with off switch (Recommended)" |

**Reading.**

- **3.1** Against the recommendation: **burns are a new injury** with their own severity and score. This reopens the injury model (interview 03).
- **3.2** Steam vents burst on a fixed timeline in ticks and push bodies, like the fountain jets.
- **3.3** Against the recommendation: **fire spreads freely** to nearby flammable things. Because fire changes gameplay and burns score, the spread must be deterministic simulation code. The rules are asked in round 4.
- **3.4** Body burning visuals are on by default and can be switched off. Scores do not change with the option.

**Agreed so far (provisional until sign-off):**

- **FQ-08** Burns are a new injury type with severity and score.
- **FQ-09** Steam vents are timed, learnable force volumes.
- **FQ-10** Fire spreads freely between flammable things, computed in the simulation.
- **FQ-11** Burning-body visuals are on by default with an off switch; scoring is unaffected.

## Round 4: spread rules, burns, water against fire

_Asked 2026-12-03 with the question tool._

**Facts used.** The simulation runs on a fixed tick with no random calls (physics §6), so spread must be integer rules. Spot runs are ranked and start from a fixed spot state (AQ-10).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 4.1 | What can fire spread across? | Flammable objects; objects and ground; everything by material | Flammable objects | "Objects and ground" |
| 4.2 | How is spreading fire kept under control? | Capped, burns out; until reset; persists in free roam | Capped, burns out | "Capped, burns out (Recommended)" |
| 4.3 | How detailed are burns? | Per body part; burns weaken bones; one burn meter | Per body part | "One burn meter" |
| 4.4 | Do water and fire interact? | Water puts it out; only deep water; no interaction | Water puts it out | "Water puts it out (Recommended)" |

**Reading.**

- **4.1** Fire spreads across tagged flammable objects, vehicles, bodies **and a coarse fire grid on the ground** (spilled fuel, dry grass). Both are integer rules in the simulation.
- **4.2** A fixed maximum of burning things and cells; each burns out; a spot retry resets everything.
- **4.3** One whole-body burn value with a few grades. Bones behave as before.
- **4.4** Hydrant jets, water bodies and spills put out fires and burning bodies, with a burst of steam.

**Agreed so far (provisional until sign-off):**

- **FQ-12** Fire spreads over flammable objects, vehicles, bodies and a coarse ground fire grid, by deterministic rules in game code.
- **FQ-13** Spread is capped, fires burn out, and a spot retry resets all fire.
- **FQ-14** Burns are one whole-body value with a few grades; they add score and do not change bones.
- **FQ-15** Water puts out fire and burning bodies and raises steam.

## Round 5: sign-off

_Asked 2026-12-03 with the question tool._

**Facts used.** v1 already holds weather stage 1 and 32 water tasks (AQ-33). This interview adds the gas containers, four gas effects, a baked fluid sky, timed steam vents, a deterministic fire spread, a burn injury and their tests. No cost is measured yet. Rain and snow in the air stay stateless streaks (WX-23); wet ground still waits for stage 2 (AQ-37).

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| 5.1 | Sign off the concept? | Sign off, fire built last; sign off as is; sign off, fire after v1; changes needed | Sign off, fire built last | "Sign off, fire built last (Recommended)" |

**Agreed:**

- **FQ-16** The concept is signed off (2026-12-03). Everything stays in v1. Fire tasks are ordered after water and the other gas, so fire can slip without blocking them.

## Readings that were not asked

- Rain and snow in the air stay stateless streaks (WX-23). They are not simulated as a fluid.
- Wet ground, and so steam from wet streets, still waits for weather stage 2 (AQ-37).
- Wind and fire: first read as "no wind in v1", then decided in revision R1 below.
- Burn grades, score values, fire caps and burn-out times are set in WT-072 and WT-073 and brought to the user.

## Files written after sign-off

Research 12, ideas 14 (`FQI-001` to `FQI-021`), ledger sections, tasks `WT-065` to `WT-076`, a widened WT-031, a log line in WT-005, the weather README and a note in interview 20.

## Revision R1: wind and fire (2026-12-03)

_Asked in chat after the sign-off: should fire in v1 ignore wind, or should each spot get a fixed wind that steers it? Answer verbatim: "Fixed wind per spot"._

- **FQ-17** Every spot defines a fixed wind that steers the spread of fire. It is part of the spot's fixed state, so a ranked run always spreads the same way. It does not wait for weather wind (stage 2) and does not push bodies.

**Readings, not asked:** the wind is a direction in eight steps and an integer strength, so the spread needs no trigonometry. Fire outside a spot spreads without wind in v1. Flames and smoke at a spot lean the same way.

## Note from interview 23 (2026-12-03)

[Interview 23](23_overcast_technical.md) revisions R1 and R2 changed one decision of this log:

- **FQ-05** Fire spread, burn-out, exposure and putting fire out are plug-and-play rules in Overcast's C++ module (TQ-11, TQ-13), no longer game code. Steam vents are its force cones. Burn grades, scores and the burning-body setting stay game code. The GPU field is still never read back.

## Revision R2: what gives way on Low (2026-12-04)

_Asked through the question tool when the field spike WT-031 reported, as FQ-07 requires._

**Facts used** (WT-031, all [M1] through MoltenVK, relative figures; no Deck-class machine exists, TQ-05):
- On the Low tier the field (window, one gas tile, one flood patch, floaters) costs 1.21 ms in a frame that steps and 0.60 ms per frame on average; 0.52 and 0.26 ms with the filter pressure step and the folded shift. Its share is 1.0 ms (TQ-02).
- A water surface with refraction through the screen texture costs 1.78 to 2.46 ms at 1280×800; without refraction 0.78 to 1.29 ms. Its share is 1.2 ms.
- A gas card costs 0.05 ms when small. Filling the screen it costs 1.15 ms at 16 march steps with 2 light steps and 0.55 ms at 8 steps unlit. Its share is 0.9 ms.
- The three together cost 2.4 ms in the best view and 4.8 ms in the worst, against 3.1 ms.
- The filter pressure step saves 0.3 to 0.6 ms per field step, but stirs the water behind kerbs and benches at 5 to 14 % of the speed in front.

| # | Question | Options | Recommendation | Answer |
|---|---|---|---|---|
| R2.1 | If Low does not fit on a Deck-class machine, what gives way, in which order? | Refraction, card, filter / Card, refraction, filter / Filter step first / Decide with a Deck | Refraction, card, filter | "Card, refraction, filter" |

**Reading.** The order is fixed now, so the tasks can build the fallbacks; whether any of them is switched on is decided only when a Deck-class machine has measured the Low tier. Nothing gives way on the figures of the M1 alone. Each step is a property of the Low tier's preset, never an automatic change at run time (spec §13).

### Agreed

- **FQ-18** If the Low tier does not fit its water and gas shares on a Deck-class machine, these give way in this order. Revises FQ-07, which left the order open.
  1. **Gas cards on Low are capped:** 8 march steps, and unlit when a card fills the screen.
  2. **Water surfaces on Low lose refraction** through the screen texture.
  3. **The Low field uses the filter pressure step** (TQ-16) for the window. Its leak behind kerbs and benches is accepted only at this last step.

### Applied edits

- This revision.
- [technical spec](../plans/technical_spec.md) §13: the over-budget row names FQ-18.
- [plan README](../plans/README.md): the decision row "Proof and order" and risk 14 name FQ-18; the index line counts two revisions and 18 decisions.
- [DISCARDED](../plans/DISCARDED.md): one row for the orders not chosen.
- Tasks, one Log line each: WT-031 (the Done-when item), WT-041 (a Low variant without refraction), WT-067 (the Low cap), WT-078 (the filter step stays buildable as the Low fallback).

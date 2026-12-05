# Discarded ideas

Every idea the interview turned down or folded into another one, in the order it was decided. Updated after each round of [interview 20](../interviews/20_weather_system.md). An idea listed here is not built. To bring one back, log a revision in the interview first.

| Idea | Title | Outcome | Why | Round |
|---|---|---|---|---|
| WI-022 | Real-world weather from a web service | discarded | Not picked in 6.4. It is not deterministic, so our game could never use it | 6.4 |
| WI-113 | Rare sky events (rainbow, meteor shower, aurora, eclipse) | discarded | Not picked in 7.3 | 7.3 |
| WI-616 | A look spike before stage 1 | discarded | The user chose to build stage 1 directly and tune the look inside it | 7.4 |
| WI-405 | A whirlwind that spins a ragdoll into the air | discarded | Not picked in 9.3 | 9.3 |
| WI-418 | Soft landings in snow banks and leaf piles | discarded | Not picked in 9.3 | 9.3 |
| WI-417 | An umbrella a ragdoll can catch for lift | discarded | Not picked in 9.3 | 9.3 |
| WI-415 | An "always sunny" switch for free skating | discarded | The weather belongs to the world (3.2); the user chose the rule without the switch | 9.4 |
| WI-104 | Layered 2D clouds in the sky shader | discarded | The user chose ray-marched clouds only: "No 2d fallback" | 10.1 |
| WI-105 | A cloud technique per quality preset | discarded | One technique on every preset (10.1) | 10.1 |
| WI-108 | Bake cheap cloud textures from a high-end render | discarded | A fallback; none is wanted (10.1) | 10.1 |
| WI-124 | Baked sky panoramas as a very cheap tier | discarded | A fallback; none is wanted (10.1) | 10.1 |
| WI-126 | Hero cloud meshes or sprites on a 2D layer | discarded | Belongs to the 2D package; volumetric clouds make the hero shapes themselves | 10.1 |
| WI-106 | A cloud map texture with channels | merged into WI-125 | The same idea; WI-125 states what the map feeds | 10.1 |
| WI-511 | Weather challenges | discarded | Not picked in 10.2 | 10.2 |
| WI-507 | Change the weather of a finished clip | discarded | Not picked in 10.2; the picture would no longer match the run | 10.2 |
| WI-218 | Per-object wetness | merged into WI-503 | The skater getting wet is part of "the skater reacts" | 11.3 |

## Water (interview 21)

| Idea | Title | Outcome | Why | Decided as |
|---|---|---|---|---|
| AQI-012 | Two modes on one solver | merged into AQI-013 | Flood patches are the dense mode of the same solver | AQ-15 |
| AQI-015 | A live top-down capture around the anchor for things that move (a bus, a fallen wall) and for projects with no bake (WI-203) | discarded | Baked offline only (4.4). Moving things reach the field as disturbers | AQ-16 |
| AQI-120 | An edge pull | discarded | Splashdown already ends a wipeout after 1.5 s | AQ-21 |
| AQI-124 | A fixed-point shallow-water grid inside the tick, so spills react to the run | discarded | Gameplay water is analytic plus baked set pieces; no fluid solver runs in the simulation | AQ-06 |
| AQI-409 | Spilled drinks | discarded | "spilled drinks are not needed" | AQ-02 |

### Water options that were turned down

Not ideas, but choices in [interview 21](../interviews/21_water_system.md) that went another way.

| Option | Why | Decided as |
|---|---|---|
| Gutter and drain flow as a feature of its own | Not picked in the scope question. Running water appears only as part of a spill | AQ-01 |
| Purely cosmetic water | The user chose that water shapes gameplay | AQ-03 |
| A general open-source or commercial product from day one | Game first, general later | AQ-04 |
| Fully toon water; realistic showcase water | Stylized with real depth | AQ-08 |
| Separate water and weather plugins; a shared third layer | One plugin for both | AQ-09 |
| Wet ground only where authored; wet as a ranked modifier; looks wet but rides dry | Dynamic and always live; only spot runs are ranked, under a fixed condition | AQ-10 |
| Pixel-exact water in replays; clips captured live | Same events, same feel | AQ-11 |
| A Deck tier with painted trails and no solver | The Deck runs the live field | AQ-12 |
| Ripples and velocity first, flood patches in a second step | All three solver layers at once | AQ-15 |
| A rule library inside the plugin; everything in the game | Rules in the game, data from the plugin | AQ-17 |
| A camera that always stays above the water | The camera can go under, with a waterline | AQ-24 |
| A particle liquid in the first version; no baked sequences at all | Baked sequences plus ballistic particles | AQ-27 |
| Blood off by default; blood with no setting | On by default, with off and a colour swap | AQ-29 |
| A v1 slice of water with the rest after v1; all of water after v1 | Everything in v1 | AQ-33 |
| Two plan folders; a new shared folder | The water plan is merged into the weather plan folder | AQ-34 |
| Editing the host-game specs right after sign-off | Listed now, edited with the task that needs them | AQ-36 |
| Pulling wet ground into v1; a wetness of its own for water in v1 | Wet ground waits for weather stage 2 | AQ-37 |

## Gas, fire and the sky (interview 22)

No `FQI-` idea was discarded.

### Options that were turned down

Choices in [interview 22](../interviews/22_fluid_field_gas.md) that went another way.

| Option | Why | Decided as |
|---|---|---|
| Gas designed now and built after v1; one small gas effect in v1 | All gas ships in v1 | FQ-01 |
| Keeping the agreed cloud map and only borrowing flow tricks; live low fog only | The sky is fluid-simulated | FQ-02 |
| A live GPU sky on shared weather; a deterministic live sky on the CPU | The sky is baked: the same for everyone, cheap and replay-safe | FQ-04 |
| Gas as looks only; every gas changing gameplay | Fire and steam count; smoke and dust do not | FQ-05 |
| Steam that only pushes from broken pipes; a constant updraft | Timed vents | FQ-09 |
| No spread; fixed ignition chains; every surface burning by material | Free spread over objects and a ground grid | FQ-10, FQ-12 |
| Fire that burns until reset; fire that persists in free roam | Capped, burns out, reset on retry | FQ-13 |
| Score only; score plus a panicking ragdoll | Burns are an injury | FQ-08 |
| Burn levels per body part; burns that weaken bones | One burn meter | FQ-14 |
| Only deep water putting fire out; no interaction | Jets, water bodies and spills put it out | FQ-15 |
| Burning bodies with no setting; off by default | On by default with an off switch | FQ-11 |
| A separate gas spike; a throwaway gas prototype before planning | The field spike is widened | FQ-03 |
| Fire after v1; no build-order rule for fire | Fire stays in v1 and is built last | FQ-16 |
| Fire that ignores wind in v1 | Each spot has a fixed wind | FQ-17 |
| On Low, water losing refraction before the gas cards are capped; the filter pressure step as the first thing to give way; no order until a Deck is measured | Gas cards are capped first, then water loses refraction, then the filter step | FQ-18 |

## The technical foundation (interview 23)

No `TQI-` idea was discarded. Two were merged:

| Idea | Title | Merged into | Decided as |
|---|---|---|---|
| TQI-014 | Native environment components in a host's native library | TQI-025: the generic rules moved into the plugin, plug and play on any physics server; game-only rules use the extension API | TQ-11 (revision R1) |
| TQI-027 | Integer rules in GDScript with a swappable backend | TQI-029: GDScript missed the CPU target (E22); the rules are one C++ module inside Rheo | TQ-13 (revision R2) |

### Options that were turned down

Choices in [interview 23](../interviews/23_overcast_technical.md) that went another way.

| Option | Why | Decided as |
|---|---|---|
| Cosmetic physics bodies fed by a GPU readback; a deterministic CPU water grid for gameplay; the live field pushing gameplay bodies | GPU floaters with no readback; gameplay water stays analytic and baked | TQ-01 |
| A 4 ms or 5 ms Rheo share on the Deck; no budget until the spikes | 6 ms, split per module | TQ-02 |
| Rust for the plugin, the rules or both; a C++ plugin core; fire as GDScript | C++ rules in a host library, GDScript plugin | TQ-04 |
| Buying a Steam Deck; GitHub GPU runners; renting machines per gate | Mac only, risk accepted | TQ-05 |
| Measuring the cloud cost only in WT-005 | A cost probe first | TQ-06 |
| Testing Intel Macs before release; no Intel Mac support | Best effort, untested | TQ-07 |
| The host simulating environment state; nothing shared in lobbies | The owner's world events | TQ-08 |
| Re-simulating on every seek; no field effects while scrubbing | A cosmetic event track | TQ-09 |
| Keeping the environment rules in a host's native library; a separate native module that uses only `PhysicsServer3D` | Plug-and-play rules in the plugin, so several games can use them | TQ-11 (revision R1) |
| Float rules with no promise of identical results; a native backend from the start | Integer rules in GDScript, a native backend only after a cost probe | TQ-12 (revision R1) |
| Rust inside Rheo; each game bringing its own native rules; simpler rules in GDScript | C++ inside Rheo | TQ-13 (revision R2) |
| Vendoring Rheo's release binaries into our game | Build from source in our native CI | TQ-14 (revision R2) |
| A GDScript reference copy of the rules for tests | One implementation | TQ-15 (revision R2) |
| Red-black relaxation only, with no filter option; the filter step on every tier | Relaxation by default, the filter step measured per tier | TQ-16 (revision R3) |
| Damping masks only for obstacles, as in the studied product | Walls in the solver; masks only on a filter-step tier | TQ-17 (revision R3) |
| Taking the studied product's thickness accumulator, brute-force point scan, per-frame random jitter, 8-bit warm-start caches, whole-window camera facing, and pressure as surface height | Not asked; our plan already has better or deterministic answers (research 13 §9) | revision R3 |
| Keeping the name Overcast; the names Eddy, Welkin, Clime and Weatherglass | Rheo | TQ-19 (revision R4) |
| Moving the plans only, with the interviews left in the host game | Plans and interviews 20 to 23 move | TQ-20 (revision R4) |
| Linux CI for native code only; a rented Linux GPU machine | Software Vulkan in CI for correctness | TQ-21 (revision R4) |
| One gallery scene with numbered stages | An examples project with one scene per example | TQ-22 (revision R5) |
| Moving the game tasks without mirrored examples; keeping them in the plugin's plan | Move them, and mirror each feature as a plugin example | TQ-24 (revision R5) |
| A late examples stage after the modules | Each module builds its own examples | TQ-25 (revision R5) |

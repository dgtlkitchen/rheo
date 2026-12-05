# Ideas 02 · Sky, light and atmosphere

Mostly plugin stage 1 (ships in v1, WX-03): time of day, sun, moon, sky, clouds, fog. Sources and status values as in [ideas 01](01_core_clock_schedule.md).

| ID | Idea | From | Status |
|---|---|---|---|
| WI-101 | **One time-of-day value drives everything:** sun, moon, stars, sky colour, fog, light colour and energy. It comes from the world clock (WI-012) | R01 §2 | accepted → WT-004 |
| WI-102 | **Sky looks are authored at key times** (dawn, day, dusk, night) and blended, instead of long gradients. Several variants per key time, picked by the day's seed, so sunsets differ from day to day | R02#30 | accepted → WT-004 |
| WI-103 | **Weather tints the time-of-day look, it does not replace it:** saturation, value and colour multipliers per preset. This avoids one look per weather and time pair | R02#9, R01#33 | accepted → WT-004, WT-011 |
| WI-104 | **Layered 2D clouds in the sky shader,** at half resolution, with cover and darkness from the weather state. No ray-marched clouds on the Deck | R04#33, R01#21, plugins/sky-weather | discarded |
| WI-105 | A cloud technique per quality preset: static texture, layered 2D, ray-marched | R01#21, R02#33 | discarded |
| WI-106 | A cloud map texture (cover, rain, cloud type in separate channels) that pans with the wind as a function of time | R02#32 | merged into WI-125 |
| WI-107 | **Cloud shadows drift over the district,** projected from the same cloud map as the sky | R01#23, R02#34, R04#32 | accepted → WT-006 |
| WI-108 | Bake cheap cloud textures from a high-end cloud render, with several light angles | R01#22 | discarded |
| WI-109 | **Fog ladder.** Every preset: height and distance fog with colour and density from the state, in a stylized gradient (sun side and far side differ). High and Ultra: volumetric fog. Below that: a cheap screen-space moving fog for heavy rain and mist | R01#24, R02 §2.9, R04 §4.5 | accepted → WT-004 (base fog, TQ-33), WT-006, WT-018 |
| WI-110 | Local fog volumes placed by hand: mist in an alley, steam from a manhole, fog by the water | R01 §3.8, R02 §7, WX-08 | accepted → WT-018 |
| WI-111 | **Stepped sky and light updates.** Sun, sky and reflection data change in small steps taken from world time, not every frame, to keep the sky and probe cost low. Revised by WX-41: the sun's and moon's directions move every frame; the rest stays stepped | R01#25, plugins/sky-weather | accepted → WT-004 (revised, WX-41) |
| WI-112 | Moon phases and a star field tied to the day index. Sun and moon paths are stylized, not computed from a real place on Earth | R01 §2 | accepted → WT-004 |
| WI-113 | **Rare sky events from the seed calendar:** a rainbow after rain with low sun, a meteor shower, an aurora, an eclipse | R01#32, R04#44 | discarded |
| WI-114 | **Lightning visuals in two kinds:** a bolt with a light pulse and thunder, and a cheap flash inside the clouds. Thunder is delayed by distance | R01#18, R01#19, R04 §4.6 | accepted → WT-017 |
| WI-115 | **A flash limiter built into the plugin:** at most three flashes per second of real time, a size cap, and a "soft lightning" option | R04#47 | accepted → WT-017 |
| WI-116 | Stylized light options: a lowest sun and moon angle so shadows never get too long, and stepped light colours | R02 §2.9 | accepted → WT-004 |
| WI-117 | "Darkness" signals for the city: street lights, windows and shop fronts switch on from the light level, so a dark storm at noon lights the lamps | host rendering rules | accepted → WT-004 |
| WI-118 | The look changes with how far inside the view is: less fog and less sky light in an arcade or a car park | R01 §2 | accepted → WT-018 |
| WI-119 | **Clouds move through one global time value, and the plugin decides when the sky's ambient light is refreshed** (on a time budget, and when cloud cover or the sun moved enough). A sky that changes every frame re-renders its ambient light every frame | R03#15, R03#16 | accepted → WT-005 |
| WI-120 | **A lightning flash changes only a global shader value and the environment's energy,** not a light: no shadow render, no ambient refresh | R03#24 | accepted → WT-017 |
| WI-121 | **One "overcast" value** dims the sun, greys the ambient light, softens shadows and tints the fog together | R03#19 | accepted → WT-005 |
| WI-122 | **The plugin never sets the tonemapper or exposure.** It offers values; the game keeps AgX | R03#38 | accepted → WT-004 |
| WI-123 | A signal "the light changed enough" for the game's time-sliced reflection probe updates | R03#35 | accepted → WT-004 |
| WI-124 | Baked sky panoramas as a very cheap tier | R03#40 | discarded |
| WI-125 | **One cloud map feeds everything:** a cloud map that is a pure function of time and seed drives the sky clouds, the cloud shadows, the fog, the rain curtains under clouds and the ambient light. This is the data design behind Red Dead Redemption 2's sky, which GTA 6 is reported to build on | R05 §2 | accepted → WT-005 |
| WI-126 | **Hero clouds on top of the 2D layer:** a few cloud meshes or lit sprites for sunsets and storm anvils, placed from the seed | R05 §6 package B | discarded |
| WI-127 | A low-step ray-marched cloud pass in a compute pass with accumulation over frames, as a desktop extra. It needs a few warm-up frames after a replay seek | R05 §6 package C | accepted → WT-005 |
| WI-128 | A cheap version of the clouds in the sky's ambient-light pass with a stepped refresh, so reflections and ambient light do not show stale clouds | R05 §5 | accepted → WT-005 |
| WI-129 | **Night sky pack:** a Milky Way band, coloured stars with a seeded twinkle from world time, airglow, a textured moon with a halo and earthshine, and city skyglow at the horizon | User (interview 20 R5) | accepted (WX-38) → WT-004 |
| WI-130 | **Sun and horizon:** the earth's shadow and the Belt of Venus, an ozone blue hour, the sun flattened and reddened at the horizon, limb darkening, and seeded per-day aerosols so some sunsets are dusty red and others crisp | User (interview 20 R5), R15 | accepted (WX-38) → WT-004 |
| WI-131 | **Light shafts:** crepuscular and anticrepuscular rays, screen-space first, from the cloud shadow map once WT-005 and WT-006 exist | User (interview 20 R5) | accepted (WX-38) → WT-004 |
| WI-132 | **Rheo's own fog:** an aerial-perspective volume and an analytic two-layer height fog with a sun lobe and ground mist, integrated along the ray | User (interview 20 R5), R15 §3 | accepted (WX-38) → WT-004 |
| WI-133 | **Sun lens flare:** a shader-drawn flare (glare, starburst, streak, ghosts, halo, lens dirt) faded by how much of the sun is visible, every part set in the inspector | User (interview 20 R6) | accepted (WX-40) → WT-004 |
| WI-620 | **Cirrus and layered skies from the field:** each cloud layer is ray-marched, with its own altitude band, loops or map channel, and cross-section profiles driven by the field. Cirrus is a thin, high, sheared layer | User, R14 §3.10 | accepted (WX-28) → WT-005, WT-065 |
| WI-621 | **Cloud styles are custom shaders:** density and shading code against a GLSL interface Rheo defines, compiled into its passes. An optional conservative bound keeps skipping on | User, R14 §3.11 | accepted (WX-29) → WT-005 |
| WI-622 | **A painted, anime-style cloud style** ships beside the physically based one, with an example and an image test | User, R14 §3.11 | accepted (WX-30) → WT-005 |

# Research 05 · Cloud techniques

- Researched: 2026-12-02.
- How it was checked: Web searches and page fetches. Most "seen" claims rest on a search summary or a fetch summary of a page, not on a full read by me. I could NOT read any slide deck or paper PDF: Sea of Thieves (SIGGRAPH 2018), Frostbite 2016 clouds, Nubis Evolved, Nubis Cubed, the Rockstar SIGGRAPH 2019 deck (232 MB), the SIGGRAPH 2026 "Smolder" deck and the HPG 2026 neural cloud slides all failed (too large, or binary that did not parse). The Nubis 2015 numbers come from a SlideShare page summary. Pages that refused (403) or timed out: Notebookcheck, TweakTown, the GDC schedule page for the Borderlands 4 cloud talk, the Guerrilla "Nubis Evolved" page. I did not retry them. Digital Foundry itself was never read; I saw it only through other outlets. I did not open `rockstar-files.pages.dev` (the name suggests leaked or unofficial material; treated as low trust).
- Labels: **[S]** seen this session (URL given), **[M]** from memory, **[NV]** not verified. For GTA 6 I add **[Conf]** = Rockstar said it (via press), **[Exp]** = expert or outlet analysis, **[Spec]** = guess.
- Nothing was run in Godot. No Steam Deck numbers exist in this file. Every ms figure below is from another game on other hardware.

## 1. Summary (10 lines at most)

1. Rockstar has said nothing technical about GTA 6 clouds. What is confirmed is the look and the behaviour: clouds that roll across the map, local storms, hurricanes, wet ground after rain [S].
2. The only technical statement about the cloud tech is secondhand: Digital Foundry (via a news site) says the sky is an evolution of the Red Dead Redemption 2 model [S].
3. The best public source for the RDR2 lineage is a summary of Fabian Bauer's SIGGRAPH 2019 talk: ONE world-sized cloud map (two layers, changes with weather and time) drives clouds, rain fog and shadows [S, via a Russian write-up].
4. The lesson that carries over to us is the data design, not the ray-marcher: one cloud map, a pure function of time and a seed, feeding sky, shadows, fog and rain.
5. Real ray-marched clouds cost about 2 ms on a PS4 in Horizon (2015) with heavy tricks (half res, 1/16 pixels per frame, 64 to 128 steps) [S]. A Steam Deck is in the same rough class [M], but our 14 ms budget is shared with a whole city.
6. A Godot sky shader cannot read the previous frame. So "ray-march plus temporal accumulation" needs a CompositorEffect or compute pass, not a sky shader alone.
7. In a dense street-level city the sky is a narrow strip. Layered 2D clouds with baked lighting (Package A) will do most of the work. Hero clouds (Package B) add sunsets and storm anvils.
8. Stylized games mostly use meshes, sprites or flat layers with hand-set lighting ramps. I found few public breakdowns of them [NV for most].
9. Recommendation: A as the backbone for all presets, B for Medium and up, C as an optional desktop extra only if tests are good.
10. First test: cost of the sky pass at half and quarter res on a real Deck, and the cost of a radiance refresh.

## 2. GTA 6 and Red Dead Redemption 2 clouds

### 2.0 Release status (as of 2026-12-02)

- GTA 6 was reported as released on 19 November 2026 on PS5 and Xbox Series X|S [S: [Game Informer coverage via GamesRadar](https://www.gamesradar.com/games/grand-theft-auto/gta-6-delayed-6-more-months-as-rockstar-commits-to-november-2026-and-says-sorry), [PCGamesN](https://www.pcgamesn.com/gta-6-release-date)]. Digital Foundry's tech review is dated 18 November 2026 [S: [VGTimes](https://vgtimes.com/gaming-news/175004-ray-tracing-realistic-physics-and-30-fps-digital-foundry-takes-a-technical-deep-dive-into-gta-6.html)].
- Conflict: VGTimes lists PC at launch, PCGamesN expected PC in 2027 [S]. I could not settle it.
- Console facts from secondhand DF coverage: about 1440p internal, 30 fps, no 60 fps mode, Series S about 720p [S: [gta-vi.io](https://gta-vi.io/news/gta6-digital-foundry-30fps-all-consoles), [TweakTown search summary](https://www.tweaktown.com/news/114763/gta-6-deemed-the-single-most-visually-striking-game-of-the-generation-by-tech-experts/index.html)]. Note what this means for us: the clouds that look so good run on hardware far above a Deck, at 30 fps, with a ray-tracing pipeline.
- Post-release cloud-specific breakdown: **none found**. Searches returned only pre-release speculation, trailer commentary and the DF review summary.

### 2.1 Confirmed (Rockstar, through Game Informer's September 2026 cover story) [Conf]

All seen in [Game Informer](https://gameinformer.com/exclusive/2026/09/28/exclusive-grand-theft-auto-vi-features-tropical-storms-and-hurricanes) and relayed by [GamingBolt](https://gamingbolt.com/?p=653810) and [Gfinity](https://www.gfinityesports.com/article/rockstar-explains-how-gta-6s-advanced-weather-systems-will-work):

- The weather system was re-engineered to feel localized and persistent.
- Dynamic cloudscapes roll across the map. You can stand in sun and see rain far away.
- After a storm, wet ground and persistent puddles remain. Rainbows can appear in the right light. Named source: Owen Shepherd (Rockstar VP of art for lighting and rendering).
- Tropical storms and hurricanes exist: heavy clouds, strong wind, dense atmosphere, thunder, lightning that lights up the clouds.
- Wind details (relayed): offshore breezes after sunset, convective updrafts, occlusion from buildings.
- No technique, engine or cost was named in any of this [S].

### 2.2 Expert analysis (outlets and commentators) [Exp]

- Digital Foundry says the game has a physically based sky and volumetric cloud model evolved from RDR2 [S, secondhand via VGTimes]. DF reportedly also says you can fly through the clouds [S, secondhand via [ben3d.ca](https://ben3d.ca/blog/gta-6-graphics-rendering-what-we-know-so-far)].
- Trailer 1 to trailer 2: observers say clouds went from dense and RDR2-like to softer and airier, with cleaner denoising [S: [GameGPU](https://en.gamegpu.com/news/igry/oblaka-v-gta-vi-ot-naslediya-rdr2-k-nekstgenu)]. The cause ("dropped placeholder assets") is a theory in that article, not a statement from Rockstar.
- A graphics-programming thread from May 2025 described the trailer clouds as volumetric but not very fine, near RDR2 level [S, search summary of a Reddit thread].
- DF's focus on trailer 2 was lighting, shadows and ray tracing, not clouds [S, search summary].

### 2.3 Speculation (do not rely on) [Spec]

- The idea that GTA 6 uses the same near-camera froxel grid (160x88x64) and half-res far ray-march as RDR2, the 512x256 water reflection target that traces the atmosphere so water shows clouds, and datamined "raymarching" setting tiers. All come from one blog that labels them as inference or unauthenticated data [S: ben3d.ca].
- "Fully simulated 3D cloud layers with true altitude, density and humidity" and "haze that thickens with humidity": marketing-style pages [S: search summary, e.g. gta6-specs.com]. Not reliable.
- "RDR2 clouds are quarter resolution with a 4x4 reprojection grid": a claim from `rockstar-files.pages.dev`, which I did not open; the search summary itself said it is the author's inference [S, summary only].
- A quote that Aaron Garbut (Rockstar North, in Edge) said clouds move independently, shaped by wind, humidity, season: seen only in a search summary; the page (Notebookcheck) refused me [NV].
- Sunset look and water reflections of clouds: no verified source. Only fan commentary [NV].

### 2.4 Red Dead Redemption 2 (what is actually known)

- The talk exists: Fabian Bauer, "Creating the Atmospheric World of Red Dead Redemption 2", SIGGRAPH 2019 Advances course. The abstract covers cloud and fog rendering, volumetric effects, an ambient lighting model for sky-based indirect light, artist direction and console optimisations [S: [course page](https://advances.realtimerendering.com/s2019/index.htm)]. The slides are a 232 MB PPTX; I could not read them.
- From a Russian summary of the talk [S: [DTF](https://dtf.ru/id17412/62607-kak-v-red-dead-redemption-2-ustroeny-vizualnye-effekty)]:
  - A cloud map is generated in real time for the whole world, from weather and time of day. It is a two-channel texture: density for two cloud layers.
  - A table of height gradients turns density into cumulus or stratus shapes.
  - Rain fog can appear under clouds, driven by a separate rain map. Fog has its own three-channel map (start height, distance, density).
  - Near the camera the view frustum is filled fully; far away only rays are used.
  - Ground shadows come from tracing rays toward sun or moon over the terrain height field, and shadow softness grows with ray length.
  - Rainbows are placed by the game from weather plus sun or moon position, as a light source scaled by droplet density.
- A graphics frame study shows lots of sky and cloud compute work and cloud textures feeding the sky environment cubemap, which is then filtered for ambient lighting [S: [imgeself](https://imgeself.github.io/posts/2020-06-19-graphics-study-rdr2)]. No cloud timings given.
- A Disney paper says its multiple-scattering cloud approximation built on Bauer 2019 by adding several octaves of direct light [S, search summary].
- RDR2's steps, resolution and ms: **not verified**.

### 2.5 What we can learn

Carries over to a stylized game on a Deck:

- One world-space **cloud map**, an input that is a pure function of (time, seed), not a simulation. It drives the sky look, cloud shadows on the ground, rain fog and rain intensity, ambient light colour and lightning. Replays restore it for free.
- **Height-gradient profiles** per cloud type turn a flat density into cumulus, stratus or anvil shapes (cheap, art-directable).
- **Shadows traced or projected from the same data**, with softness that grows with distance.
- **Rain curtains and fog tied to cloud density** so the sky and the ground agree.
- Sky colour pipeline feeds ambient light (filtered sky cubemap). Same idea as Godot's radiance map.

Does NOT carry over:

- Volumetric multiple scattering and fly-through clouds (cost, and our camera is at street level).
- Frustum froxel volumes and light shafts shaped by shadow maps (volumetric fog is off on Deck, Low, Medium).
- Ray-traced GI, ray-traced reflections of clouds in water. We have a Deck budget and a cartoon look.
- Realistic denoising and temporal reuse tuned for 30 fps at 1440p+ on consoles.

## 3. Map of cloud techniques

### 3.1 Comparison table

Cost classes: **XS** under 0.3 ms, **S** 0.3 to 1 ms, **M** 1 to 2.5 ms, **L** above 2.5 ms, all on a Deck-class GPU. These are my own estimates [NV] unless a published number is quoted. "Seekable" = motion can be a pure function of (time, seed) with no history.

| Technique | Look | Typical artifacts | Cost class (published numbers) | Seekable | Stylizes well | Day/night and storms | Close or fly through | Ground shadows |
|---|---|---|---|---|---|---|---|---|
| Skybox or panorama, blended time-lapse (Forza Horizon 3 to 5) | Photo real | Fixed shapes, cross-fade ghosting, no parallax | XS (texture reads) | Yes | Hard (it is a photo) | Day/night by capture set; storms need captured storms | No | Only if baked data is shipped with it |
| Baked panorama with relighting channels | Painterly or real, relit | Motion is limited, no weather changes | XS | Yes | Good | Good for day/night; storms are cross-fades | No | Projected from a baked mask |
| 2D layered noise in the sky shader (scroll, flow map) | Flat to fluffy, depends on noise | Looks flat from below horizon, stretch at horizon, texture-read cost | XS to S | Yes (pure function) | Excellent | Good with coverage and darkness inputs | No | Yes, same map projected |
| 2D layers with fake lighting (offset sample toward sun, normal map, 6-way lightmaps) | Soft volume, readable edges | Lighting wrong at grazing angles | S | Yes | Excellent | Good, sun direction is an input | No | Yes |
| Sprites, billboards, impostors, mega-particles | 3D shapes, art-directed | Popping, sorting, overdraw (fill-rate), repeated shapes | S to M | Yes if particles are placed from seed | Excellent | Good with 6-way or ramp lighting | Medium, can get near | Yes (blob or projected) |
| Mesh clouds with special shader | Hero shapes, rim light | Hard silhouettes, intersection lines unless depth fade | S | Yes | Excellent | Good with rim light and ramp | Yes | Yes (projected) |
| Ray-marched volumetric layer (Nubis, Frostbite, UE, HDRP) | Real volumes | Noise, ghosting, resolution loss | M to L. Nubis 2015: about 2 ms on PS4 [S]; UE and HDRP use quarter-res plus temporal [S] | Needs history reset on seek | Medium (lighting ramps possible, shapes are real) | Excellent | Yes | Yes (Beer shadow map, ray-marched) |
| Parallax slices ("stacked shells") | Soft volume from below | Visible layers at angle | S | Yes | Good | Good | No | Yes |
| Height-field ray-march (2.5D) | Cloud layer with relief | Looks sheet-like off-axis | S to M | Yes | Good | Good | No | Yes |
| SDF clouds | Smooth blobby clouds | Cost scales with step count | M | Yes | Good | Good | Some | Yes |
| Baked volumes, impostor atlases rendered offline | Hero volumes, cheap | Fixed lighting set, memory | S | Yes | Good | Depends on baked lighting set | Medium | Yes |
| Froxel clouds (volume grid in view frustum) | Soft, integrates with fog | Low resolution, needs volumetric fog | M | Needs history | Poor | Good | Yes | Yes |
| Hybrid: volumetric into cubemap/octahedral, updated in slices | Volumetric look from afar | Latency when weather jumps | S to M amortised | Yes if slices re-rendered on seek | Good | Good | No | Yes |
| Neural/splat clouds (2025-26 research) | Real | Not shipped | Unknown | Unknown | Unknown | Unknown | Unknown | Unknown |

### 3.2 Skybox, panorama, time-lapse

- How: a spherical image drawn behind everything. Forza Horizon 3 captured 24-hour HDR time-lapse skies, projected them in game and let each moment drive lighting [S: [GDC listing "Shoot for the Sky"](https://gdcvault.com/play/1024091/contactUs), [Windows Central](https://www.windowscentral.com/australian-sky-forza-horizon-3-real-one-created-12k-hrd-camera)]. FH5 used about 48,000 8K captures and over 2,000 sky presets [S: [TweakTown](https://www.tweaktown.com/news/80373/forza-horizon-5s-skies-48-000-8k-image-captures-worth-75tb-of-data/index.html), [GamingBolt](https://gamingbolt.com/forza-horizon-5-has-over-2000-sky-presets/amp)]. Photo-real, but it needs a capture rig and a lot of data: not our look.
- Baked relighting: store several light directions in image channels and blend by sun direction (same idea as 6-way lightmaps below) [M for the panorama use].
- Strength: almost free, perfectly seekable. Weakness: weather changes are cross-fades, no parallax, huge data for photo skies.

### 3.3 2D layered noise in the sky shader

- How: sample one or two noise textures by direction on a plane or dome, scroll them, optionally bend them with a flow map, threshold with a coverage value to get cloud edges [M; shaders seen: [GDQuest stylized sky](https://www.Github.com/gdquest-demos/godot-4-stylized-sky), [Godot Shaders "Stylized Cloud as texture"](https://godotshaders.com/shader/stylized-cloud-as-texture/)].
- Fake lighting: sample a second time offset toward the sun and subtract density (gives lit side and shadowed side) [M]. Normal-mapped cloud textures [M]. 6-way lightmaps: bake lighting from six directions into sprite textures and blend by light direction at runtime; documented for smoke and listed for hero clouds [S: [Unity VFX Graph docs](https://docs.unity3d.com/Packages/com.unity.visualeffectgraph@17.6/manual/six-way-lighting.html), search summary]. A 2026 paper notes six-way maps only work for one camera direction on asymmetrical shapes [S: arXiv 2604.03748 summary].
- Cost: a few texture reads per pixel. Godot docs advise caution on many texture reads per fragment on mobile [S, search summary]. A user reported a heavy hit on integrated graphics [S, same summary].
- Seeking: scroll offset = f(time, seed), exact.

### 3.4 Sprites, billboards, impostors, mega-particles

- **Sea of Thieves** (Rare): a new cloud system for 3D, art-directed cloudscapes "without expensive raymarching"; the geometry is rendered with a technique partly inspired by the ShaderX5 chapter "Volumetric Clouds and Mega-Particles" (Bahnassi 2007) [S: [SIGGRAPH 2018 abstract](https://history.siggraph.org/?p=84316), summary]. Clouds can form shapes like a ship or skull. Details of passes and cost: NV (PDF unreadable to me).
- **COZY "Plume"** (Unity): particle chunks in cells, generated, culled and pooled; normals merged so chunks look cohesive; profiles for default, tall and performance; swappable cloud texture; includes cloud shadows [S: [Plume docs](https://distant-lands.gitbook.io/cozy-stylized-weather-documentation/how-it-works/modules/plume-module), [Asset Store](https://assetstore.unity.com/packages/tools/particles-effects/plume-volumetric-clouds-for-cozy-2-243905)]. No cost data. Chunk spawning uses random state in a naive port; we would seed it.
- Strengths: real parallax and flyability, easy art direction. Risks: overdraw fill-rate on a Deck (large soft quads), sorting.

### 3.5 Mesh clouds

- How: sculpted or procedural meshes with a custom unlit shader. Seen: a Unity stylized pack with AO and thickness baked in vertex colours, "fuzzy shading", an object-space gradient and 3D noise vertex offset [S: [Unity Asset Store search summary](https://assetstore.unity.com/packages/slug/177524)]; a Shader Graph plus Shuriken tutorial [S: [Medium](https://medium.com/@mikeyoung_97230/creating-stylized-clouds-with-shader-graph-and-shuriken-in-unity3d-ec8f12fb5f0a)]; a UE4 cel-shaded cloud experiment where self-shadowing helped them blend [S: [80.lv](https://80.lv/articles/working-on-stylized-shaders-for-an-unreal-game) search summary].
- For Zelda BotW/TotK, Genshin, Sky, Wind Waker, Fortnite pre-volumetric: **no verified breakdown found.** Digital Foundry says TotK has a procedural cloud system [S, search summary]. A fan thread claims Genshin clouds are volumetric with a shifted 3D noise and a camera-facing quad compositing a cloud buffer; it is fan analysis [S, [Stylized Station thread](https://threadreaderapp.com/thread/1659208008491208704.html), unconfirmed]. Wind Waker and Sky: [NV].
- Strengths: strong silhouettes, cheap. Risks: shape repetition, hard edges where mesh meets sky or buildings (need a depth fade).

### 3.6 Ray-marched volumetric clouds

- **Nubis, Horizon Zero Dawn (2015)** [S: [SlideShare summary](https://www.slideshare.net/guerrillagames/the-realtime-volumetric-cloudscapes-of-horizon-zero-dawn)]:
  - About 2 ms on PS4 in the final version; the first full approach was about 20 ms.
  - Each frame a quarter-res buffer updates 1 of 16 pixels in each 4x4 block, with reprojection of the old frame. With half-res and upscaling this made the shader at least 10 times faster.
  - 64 samples near, about 128 at the horizon, with early exit. Lighting uses 6 samples in a cone toward the sun plus one far sample.
  - Noise: base shape 128³ 4 channels, detail 32³, turbulence 128² curl noise; about 20 MB total.
  - High alto and cirro clouds are scrolling 2D textures, not marched.
  - Lighting: Beer's law plus a "powder" term, plus a Henyey-Greenstein phase for the silver lining.
- **Nubis 2017**: authoring and animation of cloudscapes by coverage and type maps [S: Guerrilla page via search].
- **Nubis Evolved (2022)**: sky, environment and VFX clouds; about 2 ms quoted; stratus 3D, cirrus 2.5D [S: search summary]. Superstorms with internal lighting and lightning, faster clouds via temporal upscaling [S: [GDC Vault](https://gdcvault.com/play/1027688/The-Real-Time-Volumetric-Superstorms)].
- **Nubis Cubed (2023)**: voxel clouds as a volumetric skybox with a time-of-day cycle, built in under six months; compressed signed distance fields speed up marching; fluid simulation for modelling; cheaper light sampling; moved away from the 2.5D methods of 2015 and 2017 [S: [Guerrilla page](https://www.guerrilla-games.com/read/nubis-cubed), [PlayStation Blog](https://blog.playstation.com/?p=377555)]. ms figures: NV.
- **Frostbite (Hillaire 2016)**: sky and atmosphere about 0.42 ms on Xbox One at 720p [S: search summary]. Clouds ms: NV.
- **Unreal Volumetric Cloud** [S: [UE docs](https://dev.epicgames.com/documentation/unreal-engine/volumetric-cloud-component-in-unreal-engine?lang=en-US)]:
  - Render target mode 0 traces at quarter res, rebuilds at half, upsamples to full. Mode 1 traces at half res. Mode 2 looks full-res but cannot intersect opaque meshes.
  - Single scattering octave advised for games. "Conservative density" skips empty samples. Beer shadow maps are "usually enough" for clouds seen from the ground. Not supported on mobile. Clouds in reflections only via the Sky Light capture.
  - Fortnite Chapter 4 renders clouds low-res and upsamples; Epic improved cloud reconstruction in 5.1 [S: [Epic blog](https://www.unrealengine.com/blog/battle-testing-unreal-engine-5-1-s-new-features-on-fortnite-battle-royale-chapter-4)].
- **Unity HDRP**: quarter-res plus temporal reprojection and accumulation; options for half-res; ghosting vs noise trade-off; cloud shadow map 64 to 1024; clouds off in realtime reflection probes by default, low-res when on [S: [HDRP docs](https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/volumetric-clouds-volume-override-reference.html), search summary].
- **Microsoft Flight Simulator**: no official write-up found. User reports of 20 to 90 percent GPU use at high cloud settings on desktop cards [S, forum summaries]. Technique unconfirmed.
- **Cost levers (all seen above)**: lower resolution plus reprojection, step caps and early exit, cheaper lighting samples, empty-space skipping, blue-noise jitter [M], cloud map instead of 3D simulation, 2D layers for high clouds, Beer shadow maps instead of marched shadows, single scattering octave.
- **Seeking**: the density function is pure if motion is a function of time. But temporal accumulation depends on previous frames. After a seek, the first frames differ until history refills (about 16 frames for a 1/16 update scheme). A history reset on seek fixes the first frame but shows noise for a moment.

### 3.7 Cheap volumetric approximations

- Parallax slices / stacked shells: draw 4 to 8 offset cloud layers so the view parallax fakes thickness [M]. Cheap, no sorting if layers are ordered by height.
- Height-field ray-march (2.5D): march a few steps through a height map of cloud base and top, which is what Nubis 2015 and 2017 called 2.5D before Nubis Cubed [S: Guerrilla page]. Cost scales with step count.
- SDF clouds: signed-distance blobs with noise; sphere-trace a small number of steps [M].
- Baked cloud volumes and impostor atlases: render a volumetric cloud offline from several angles and light directions into an atlas and use it as sprites [M]. This is the 6-way-lighting idea extended to volumetrics.
- Froxel clouds: a view-aligned 3D grid; related to RDR2-style fog, but the claim that RDR2 clouds are froxels is not supported [S: search summary]. Needs volumetric fog, off on Deck.

### 3.8 Hybrid schemes

- Volumetric near plus panorama far: used implicitly by Nubis (2D layers for high cirrus) and in Cinevva's overview as "pre-baked skybox fills the horizon" [S: [Cinevva](https://app.cinevva.com/blog/2026-05-04-volumetric-clouds-and-weather)].
- Volumetric rendered rarely into an octahedral map and reprojected, one slice per frame [M, no published example found]. Fits Godot 4.6+, where the radiance map is an octahedral map [S: from 03_godot_ecosystem].
- Unreal's Sky Light real-time capture uses 9-frame time slicing [S: UE docs]. Same idea.
- Clouds only in the radiance map every N seconds: this is the plan we need anyway for ambient light.

### 3.9 Newer work 2023 to 2026

- Nubis Cubed voxel clouds (above).
- "Environmental Volumetric Neural Shading of Clouds for Real-Time Rendering" (Olajos, Doggett, Goswami, HPG 2026 / ACM PACMCGIT): neural relighting of cloud assets using mesh representations with triplane features, trained on path-traced images; extends Relightable Neural Assets [S: [CiteDrive summary](https://www.citedrive.com/en/discovery/environmental-volumetric-neural-shading-of-clouds-for-real-time-rendering-59/)]. I could not read the slides or numbers. It is research, not shipped.
- "Real-time Neural Six-way Lightmaps" (arXiv 2604.03748) [S: search summary]. Research.
- SIGGRAPH 2026 Advances: a deck on volumetric shadows and clouds ("Smolder", Alexander Mueller) exists; I could not read it [S: search listing; contents NV].
- GDC: "Demystifying the Clouds of Borderlands 4" (adapting volumetric cloud tech to a UE5 open-world game) exists [S: search listing]; the page refused me. Borderlands 4 is a stylized game, so this is the most relevant talk to look up by hand.
- A Cinevva blog cites a GDC 2025 talk on Cyberpunk clouds attributed to Hillaire (who works at Epic). That looks wrong. Not verified; do not use.
- Gaussian-splat clouds in shipped games: **none found** [S: search summary]. Splats were judged unsuited to real-time games for storage and I/O reasons by one outlet [S].

## 4. Stylized clouds in shipped games

What I could verify is thin. Most items are [NV] and are listed as leads.

| Game or product | What is known | Label |
|---|---|---|
| Sea of Thieves | 3D, art-directed cloud shapes, no ray-marching, mega-particle-inspired | S |
| Genshin Impact | Fan thread says volumetric clouds with shifted 3D noise, layers for stratus, cumulus, cirrus, composited by a camera-facing quad; ground shadows are a separate trick | S (fan analysis, unconfirmed) |
| Zelda TotK | DF says procedural cloud system; internals unknown | S for the claim, NV for internals |
| Zelda BotW, Wind Waker | Method not found | NV |
| Sky: Children of the Light | No talk found | NV |
| Fortnite before volumetrics | Not found; Fortnite Chapter 4 uses Unreal volumetric clouds at low res | S for Ch. 4 |
| Borderlands 4 | GDC talk exists on adapting volumetric clouds to a stylized UE5 open world | S (title only) |
| Unity stylized cloud pack | Mesh clouds with baked AO and thickness in vertex colours, fuzzy shading, noise vertex offset | S |
| COZY | Plume particles plus a "Ghibli" desktop/mobile cloud dome layer | S (docs title) |

What the stylized look tends to need (from the leads above, plus [M]):

- Few, large, readable shapes with clear light and shadow sides, not noise. Edges are sharp or softly stepped.
- Lighting as a ramp: a bright rim on the sun side, a coloured (cool or purple) shadow side, tint by time of day. [M]
- Sunset: a warm rim on the sun-facing edge, pink or orange underside, sky gradient behind. [M]
- Animation: scroll, slow morph through noise offset, or dissolve at edges. Fast changes with a dissolve hide transitions. [M]
- Weather: overcast = fill the sky with a darker, flatter layer. Storm anvils = a tall hero shape and darker underside. Rain curtain = dark streaks below the base, tied to cloud density (RDR2 does the same with a rain map [S via DTF]).

## 5. What fits Godot 4.7 Forward+ and a Steam Deck

Constraints (the first three are my inference or memory and must be tested [M]):

1. **A sky shader cannot read the previous frame.** A quarter-res ray-march with temporal accumulation does NOT fit in a sky shader alone. It needs a CompositorEffect (or compute pass) that writes a texture, which the sky shader then samples through a global texture uniform. Without accumulation, blue-noise jitter shows as noise at low step counts.
2. **After a seek or clip render**, any history-based technique differs until its history refills. Require a history reset and a warm-up of a few frames on seek.
3. **Sky clouds always draw behind all geometry.** Fine at street level. Fly-through or clouds that intersect buildings needs a separate pass or meshes.
4. **A global time uniform does not refresh the radiance map** (from 03 §3.1). So reflections and ambient light would show stale clouds. Plan a cheap cloud version in `AT_CUBEMAP_PASS` and a stepped radiance refresh.
5. **Cloud shadows.** From memory, `DirectionalLight3D` has no projector texture (omni and spot lights do) [NV, verify]. Route shadows through the material-injection approach in 03 §3.6: sample the same cloud map in city materials. Options: a shadow term in material `light()` or fragment code using world position and sun direction; or a decal-like overlay plane; or a screen-space pass in a CompositorEffect [M].
6. Volumetric fog is off on Deck, Low and Medium. So no cloud-fog integration through FogVolume there.
7. Sky half-res and quarter-res passes exist for costly sky work [S: 03].

| Technique | Sky shader alone? | Needs CompositorEffect or meshes? | Radiance map and reflection probes | Cloud shadows |
|---|---|---|---|---|
| 2D layered, fake lighting | Yes, in the half-res pass | No | Cheap version in cubemap pass; refresh stepped | Same cloud map projected in materials |
| 6-way lit sprites | Atlas read in sky shader or on quads | Quads/meshes in scene | Hero clouds are in the scene, so the radiance map does not see them unless the sky shader also draws a coarse version | Projected from the same map |
| Mesh / particle hero clouds | No | Meshes (MeshInstance3D) or particles | Not in radiance map by default | Blob or projected |
| Ray-march in sky shader (no history) | Yes, but noisy at low steps | No | Expensive in the cubemap pass; skip it there | Needs a separate map |
| Ray-march with temporal accumulation | No | CompositorEffect/compute pass writing a texture | Write result into the radiance path via a lower-res copy | Render a top-down density map from the same data |
| Baked relightable panorama | Yes | No | Natural fit: store baked ambient too | Baked mask |

## 6. Candidate packages for us

| | A. Layered 2D, baked lighting channels | B. A plus hero clouds (meshes or 6-way sprites) | C. A plus low-step ray-march (compute pass, accumulation) | D. Offline-baked volumetric panoramas, relit |
|---|---|---|---|---|
| Look | Soft stylized layers, fake volume, readable edges | A plus real silhouettes, sunset rims, storm anvils | Real volumes, towering cumulus, weather-shaped | Painterly volumes, very controlled |
| Cost class on Deck | XS to S (0.3 to 1 ms in the half-res pass; estimate, NV) | S to M (adds overdraw) | M to L (Nubis 2015: about 2 ms on PS4 [S]; Deck figure NV) | XS (texture reads) |
| Day/night | Good: sun and ambient as inputs, night sky separate | Good: ramps per time of day | Excellent, physically lit | Good if lighting channels baked per phase |
| Storms | Coverage and darkness inputs, dark layer, lightning flash as input | Anvil mesh or sprite, dark underside | Best, internal lightning feasible [S: Nubis Evolved] | Cross-fades only |
| Seeking | Exact (pure function) | Exact if placement is seeded | Needs history reset; first frames differ | Exact |
| Cloud shadows | Easy: same map projected | Easy: same map plus blob | Top-down density from same data | Baked mask only |
| Risks | Looks flat if over-reduced; texture reads at 800p | Overdraw, mesh repetition | Sky shader cannot hold history; compute work; Apple and 4.7 CompositorEffect bugs seen in other projects [S: earlier research]; cost | Limited motion, big storage, weather changes cannot be authored fast |
| Presets | Deck, Low, Medium, High, Ultra | Medium to Ultra | High, Ultra (optional) | Possible Deck fallback |

### Recommendation

- **A as the backbone for every preset.** It is the Deck baseline, it is exactly seekable, and its cloud map doubles as the shadow, fog and rain input (the RDR2 data design).
- **B on top for Medium and above**, for sunset rims and storm anvils, where the sky matters most. Check overdraw first.
- **C only as an optional desktop extra**, decided after the tests below. It will not fit in a sky shader and brings the seek problem.
- **D is a possible Deck fallback**, but I would not start there.
- This is a recommendation for the team to challenge, not a measured result.

### What to measure first (on a Steam Deck at 800p)

1. Sky-pass ms for A at half res and at quarter res, with 1, 2 and 3 noise reads.
2. Cost of one radiance refresh when the sun steps, and with `INCREMENTAL` process mode.
3. Cost per pixel of sampling a cloud shadow in city materials (street view, many pixels).
4. Readability of A at sunset, overcast and night in the actual narrow sky strip.
5. B: overdraw ms for 10, 20, 40 large quads or meshes in view.
6. C only: ms against step count, and how many frames the image needs to converge after a seek.

## 7. Idea candidates

| # | Idea | Seen in | Why it might fit us | Risk or cost |
|---|---|---|---|---|
| 1 | One world-space cloud map (2 channels, 2 layers) as a function of (time, seed) | RDR2 (via DTF summary) | Same data for sky, shadows, fog, rain, replays | Needs a defined map resolution and update rule |
| 2 | Height-gradient profile per cloud type (cumulus, stratus, anvil) | RDR2, Nubis | Art-directable shapes from one density | Needs tuning tools |
| 3 | Cloud shadows by projecting the same map in city materials | RDR2, Unreal (cloud shadow map) | Makes the city feel under the sky; Godot has no sun projector [NV] | Per-pixel cost in all materials |
| 4 | 6-way lit sprites for hero clouds | Unity VFX docs, hero clouds | Sun direction changes the look at no ray-march cost | Bake pipeline; atlas memory |
| 5 | Mesh hero clouds with rim light and depth fade | Stylized Unity packs | Strong silhouettes for sunset and anvils | Repetition, intersections |
| 6 | Sprite chunk clouds seeded from the world seed | COZY Plume | Parallax and storms | Overdraw; must not use random state |
| 7 | Half-res sky pass for cloud work | Godot sky shader | Built into the engine | Radiance map caveats |
| 8 | Cheaper cloud code in the cubemap pass | Godot `AT_CUBEMAP_PASS` | Ambient light matches the clouds | Two code paths to keep in step |
| 9 | Octahedral radiance map refresh in slices | Unreal sky light 9-frame slicing | Stable cost for stale-ambient risk | Latency when weather jumps |
| 10 | Dissolve and morph transitions between weather states | M, common stylized practice | Hides cross-fades; seekable | Needs authored transitions |
| 11 | High cirrus as 2D, low clouds as a different technique | Nubis (2D alto and cirro layers) | Spends cost only where it shows | More layers to tune |
| 12 | Rain fog under cloud density | RDR2 (DTF) | Rain curtains tied to clouds | Fog off on low presets, so fake it |
| 13 | Lightning as a cloud-internal brightness flash | Nubis Evolved superstorms | Storm drama for little cost | Flash events must be seeded |
| 14 | Quarter-res ray-march with temporal accumulation, desktop only | Nubis, Unreal, HDRP | Ultra look | CompositorEffect needed; seek warm-up |
| 15 | History reset and warm-up on replay seek | My inference from the above | Keeps replays correct | A few noisy frames |
| 16 | Beer-shadow-style top-down density for ground shadows | Unreal docs | Cheap far shadows | Needs the density source |
| 17 | Sunset ramp: warm rim, cool shadow side | M (stylized practice) | Strong mood in a narrow strip | Needs art tuning |
| 18 | Baked relightable panorama as a Deck fallback | Forza-style panoramas, 6-way | Zero risk, seekable | Weather is cross-fades |

## 8. Not verified / open questions

- How GTA 6 renders its clouds: not public. Everything beyond "evolved from RDR2" (DF, secondhand) is guess.
- RDR2's step counts, resolution and ms: the slides were not readable. The "quarter-res, 4x4" claim is unverified.
- Whether the Edge/Garbut quote exists as stated: seen only in a search summary [NV].
- GTA 6 PC release timing: sources conflict.
- Post-release technical breakdowns of GTA 6 clouds: none found; may exist after my sources.
- Published ms for Nubis Evolved, Nubis Cubed, Frostbite clouds and Sea of Thieves clouds: not read.
- Stylized games (Zelda, Genshin, Sky, Wind Waker, Fortnite pre-volumetric): methods unverified. A real breakdown would improve section 4.
- Borderlands 4 cloud talk (GDC) and the SIGGRAPH 2026 "Smolder" deck: exist, contents unread. Read these by hand.
- The Cyberpunk "mega particles" GDC 2025 talk: attribution looks wrong.
- Whether `DirectionalLight3D` has no projector texture in 4.7: from memory.
- Deck cost of any technique here: no measurement. All Deck cost classes are estimates.
- Whether a CompositorEffect cloud pass works on 4.7 on all our targets (SunshineClouds2 had open bug reports on 4.7 and Apple M3, from earlier research).
- Neural clouds (HPG 2026) and neural six-way lightmaps: abstract only; no real-time game uses them as far as I found.

## 9. Correction (2026-12-03, from research 14)

This section corrects and completes the claims above. The text above is left as it was, as research files are historical. The sources were read in full on 2026-12-03 for [research 14](14_unreal_volumetric_clouds.md), and section 6 of that file lists them:

- Bauer's Red Dead Redemption 2 deck (SIGGRAPH 2019, slides and speaker notes);
- the Nubis 2017, 2022 and 2023 decks;
- the Frostbite 2016 course notes;
- Unreal Engine's cloud renderer, studied in source, concepts only.

**Red Dead Redemption 2 (§2.3, §2.4, §8).** The deck replaces the summary-based claims.

- **Reconstruction.** The claim "quarter resolution with a 4×4 reprojection grid" (§2.3) is **wrong**.
  - RDR2 traces a half-resolution target, one ray per 2×2 block each frame, so a full image takes four frames.
  - History is clamped to the 3×3 neighbourhood, with neighbours of very different depth left out.
  - A dithered four-tap upscale and TAA finish the image.
  - Only the cloud shadow map uses a one-in-4×4 update.
- **Near-camera frustum grid.** The 160×88×64 grid reaching up to 160 m is **confirmed for RDR2**. It remains speculation for GTA 6.
- **Water reflections.** The 512×256 water reflection pass is **confirmed for RDR2**: a simplified raymarch, 0.19 ms on PS4.
- **Cloud map (§2.4).**
  - One two-channel 512×512 texture over a 32×32 km world, with two cloud layers.
  - Cloud type comes from a height lookup per weather. A small pass copies it into a one-row texture, so two weathers can blend.
  - Rain fog under clouds is derived from the map.
  - A separate 8×8 km fog map stores start height, falloff and density.
- **Shadows (§2.4).**
  - The "rays over the terrain with softness from ray length" point is the terrain shadow map. That map is a raymarch over the height map, storing the intersection height and the ray length.
  - Cloud shadows are a separate exponential shadow map with mips.
- **Multiple scattering.** RDR2 itself uses two octaves of direct light (after Wrenninge et al. 2013), a back-scatter floor and a two-lobe phase. The "Disney paper" note in §2.4 is not needed to explain this.
- **Costs** (§2.4 said "not verified"). Measured on PS4:
  - cloud and fog maps 0.04 ms;
  - cloud shadow map 0.156 ms;
  - far raymarch 1.31 ms;
  - its reconstruction 0.232 ms;
  - near fog volumes about 0.9 ms together.
  - It is a 30 fps game with async compute.
- **High clouds.** RDR2's cirrus is a single 2D texture layer at high altitude.

**Published costs** (§3.6 and §8 said "not read" or "NV"):

| Source | Figure |
|---|---|
| Nubis 2017, PS4 | 1.2 ms after a measured chain: temporal reuse, adaptive steps, light samples only in cloud, no tracing below the horizon, depth culling. This replaces the "about 2 ms" of 2015 as Horizon's final figure |
| Nubis Evolved (2022), PS4 operating point for far clouds | at most 4 ms at 960×540. Near clouds dropped the one-in-sixteen update, because it cannot resolve under fast camera motion |
| Nubis³ (2023), PS5, 960×540 | voxel clouds 2.2 ms from the ground; a far-sky method at 0.5 to 2.2 ms |
| Frostbite 2016, Xbox One, worst case | clouds 0.91 ms at 720p and 1.60 ms at 1080p, half-resolution trace |

**Unreal (§3.6).**
- Unreal's reconstruction picks the new trace, the reprojected history or the upsampled current frame for each pixel. It does not blend them, and it relies on the engine's TAA for the rest.
- The game's Deck and Low tiers have no TAA, so Rheo blends in its own reconstruction (research 14 §3.4).

**Recommendation (§1 items 7 to 9, §6).** The recommendation was overtaken by interview 20:
- clouds are ray-marched on every tier, with no 2D fallback (WX-20);
- Package A is no longer the backbone, and C is not a desktop-only extra.

**Idea 11 (§7, "high cirrus as 2D").** Superseded.
- WX-20 rules out 2D layers.
- On 2026-12-03 the user directed that cirrus come from the same field simulation as the other clouds. It is a thin, ray-marched layer with its own altitude band and loops (research 14 §3.10).

**Still open.** §8's points on GTA 6, the `DirectionalLight3D` projector and Deck costs stand.

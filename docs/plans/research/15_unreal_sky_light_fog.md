# Research 15: Unreal Engine sky atmosphere, sky light and height fog, a clean-room design study

A study of how Unreal Engine 5 renders the sky's atmosphere, captures the sky into a sky light, and draws exponential height fog and the volumetric fog those feed. It was made on 2026-12-04 for WT-004, which grew to build a richer environment setup (TQ-33), and it was asked for by the user (interview 23, revision R11). The goal is a design for Godot 4.7 that keeps Unreal's ideas where they give the most beauty per millisecond, inside Rheo's stylized, authored look. It is not a port.

**Inspiration.** Rheo's environment setup (sky atmosphere, sky light, height fog) is inspired by Unreal Engine's sky atmosphere, sky light and exponential height fog, whose source was studied for this note. Their central idea, one atmosphere that colours the sun, the sky, the ambient light, the reflections and the fog together, is the model Rheo follows. Rheo takes the ideas, never the code.

**This is the reader half of a two-person clean room.** One session read Unreal's source and the public material, then wrote this note in its own words. The WT-004 implementer builds from this note and public material alone. It never opens Unreal's code (see "Clean room" below).

## Sources and method

- **Source read.** The Unreal Engine `release` branch from the user's licensed GitHub access, version 5.8.4: the same shallow, sparse clone at `UnrealEngine` that research 14 used, outside both repositories. For this study its sparse checkout was widened to the sky-atmosphere, sky-light, reflection-environment, height-fog and volumetric-fog files only (Provenance, at the end). Nothing in it was compiled or run. No Unreal editor was opened.
- **Public material.** Quílez's fog article; Epic's documentation pages for the Sky Atmosphere, Sky Lights, Exponential Height Fog and Volumetric Fog; Bruneton's 2017 re-implementation pages of Bruneton and Neyret 2008; the text of Hillaire's 2015 Frostbite volumetrics slides; the SIGGRAPH 2014 programme entry for Wronski's volumetric fog talk; and Godot's 4.7 documentation and 4.5 source (MIT). All were read through fetch agents that summarise (section 9). Several fetches failed: Hillaire's EGSR 2020 paper (too large, then refused), Bruneton and Neyret's 2008 paper (bot check), and the text of Wronski's and Hillaire's 2020 slides (binary PDF). Where this note needed those, it relies on research 14's earlier reading of Hillaire 2020 [pub-2 there] or tags the claim **[unverified]**. Re-check a number at its source before a design depends on it.
- **What this note holds.** Ideas only: what is computed, at which resolution, in which pass, why, and roughly what it costs. It holds no code, no pseudo-code taken from the source, no shader text, no constants or tuned defaults, no console-variable names, and no function, type or file-internal names. Where Unreal offers numbered modes or switches, they are described by what they do. Resolutions are given by shape ("a small 2D table"), with numbers only where a public source states them. Where an idea is also public, the public source is cited.
- **Evidence tags.**

| Tag | Meaning |
|---|---|
| **[src]** | Seen in the Unreal 5.8.4 source on 2026-12-04 (as a concept, in our words) |
| **[pub-n]** | From public source n in section 9 |
| **[pub-2*]** | The idea is published in Hillaire 2020 [pub-2], but the paper and slides were not readable as text for this note; seen here in the source and recalled from the publication. Re-check against the paper |
| **[API]**, **[M1]**, **[R05]**, **E24**, ... | As in the technical spec (§1 tags and its facts table) |
| **[unverified]** | Our reading or from memory; a task checks it before relying on it |
| **[estimate]** | Our guess at a cost or gain; a cost run measures it |

## 1. Unreal's environment, as concepts

### 1.1 The frame, pass by pass

Per frame, in this order [src]:

1. **On the CPU, once per change.** The atmosphere's parameters (planet radius, atmosphere height, the media, ground albedo) are packed once. The colour of each atmosphere light *after* the atmosphere is computed on the CPU: the transmittance from the ground toward the sun, times the sun's illuminance outside the atmosphere. That colour is what the directional light uses to light the scene (§1.6). The height-fog terms that depend only on the camera's height are also precomputed here.
2. **Lookup tables, early in the frame.** Compute passes before the base pass (optionally on the async queue, which then gives up sampling opaque shadows in the sky). The scene-wide tables (transmittance, multiple scattering) are rebuilt only when an atmosphere parameter changes; the per-view tables (sky view, aerial-perspective volume) every frame (§1.3).
3. **Volumetric fog** (if on). Three compute passes over a camera froxel grid: density, lighting with temporal reuse, integration (§4).
4. **The sky and aerial perspective pass.** One full-screen pass after opaque geometry. Sky pixels read the small sky-view table and add the sun disc. Opaque pixels get aerial perspective from the froxel volume. A depth test skips pixels nearer than the aerial-perspective start distance; a depth-bounds test skips sky pixels when a sky-dome mesh draws the sky instead [src].
5. **The fog pass.** One full-screen pass after opaque geometry. Per pixel it evaluates the analytic height fog and composites it with aerial perspective, local fog volumes and volumetric fog in a fixed order (§3.6). A depth-bounds test skips pixels nearer than the fog's start [src].
6. **Translucent surfaces** evaluate the same fog and aerial perspective themselves, per vertex or per pixel [src].
7. **The real-time sky-light capture**, time-sliced over many frames (§2).

### 1.2 The atmosphere's medium

- **A spherical shell around a planet** given by a ground radius and an atmosphere height. The camera is kept on or above the ground of this virtual planet, so the sky always shows even when the camera is underground [src], [pub-2*].
- **Three media, each with a density profile over altitude** [src], [pub-2*], [pub-3]:
  - *Rayleigh* (molecules): scattering only, coloured (more blue), density falling exponentially with altitude.
  - *Mie* (aerosols, haze): scattering plus absorption, nearly grey, its own exponential falloff, and a forward-peaked phase with an anisotropy control. This makes the halo around the sun.
  - *An absorption layer* (ozone): absorption only, coloured, with a tent-shaped profile: density rises linearly to a peak altitude and falls linearly above it. It barely shows at noon but keeps the zenith blue at twilight. The tent is built from two linear pieces with clamps, so an artist can also make plateaus. Bruneton's 2017 re-implementation added ozone and custom density profiles in the same way [pub-6].
- **Ground albedo.** Light reflected by the ground (treated as Lambertian) is added into multiple scattering, so a bright ground lifts the sky near the horizon [src], [pub-2*].
- **Multiple scattering factor.** An artist scale on the multiply scattered part only. Unreal's own comment is that the cheap approximation loses energy, so a factor above one better matches the reference [src].
- **Units.** Kilometres for everything in the atmosphere, converted at the boundary to the engine's units [src].

### 1.3 The lookup tables

Hillaire's 2020 method, which Unreal ships, replaces Bruneton's large 4D scattering table with small tables that are cheap enough to rebuild every frame [pub-2*], [pub-6]:

| Table | Shape and content | Rebuilt | Used by |
|---|---|---|---|
| **Transmittance** | A small 2D table over (altitude, cosine of the view zenith angle), using Bruneton's parameterisation. Bruneton's own table is 256 × 64 [pub-6]; Unreal's default is of the same order [src]. It stores only directions above the horizon; the planet's shadow is computed analytically instead, because a coarse table would smear it | When an atmosphere parameter changes | Everything: sun colour, sun disc, every ray-march sample |
| **Multiple scattering** | A tiny 2D table over (altitude, cosine of the sun zenith angle) holding the light scattered twice or more, for a white unit sun | When an atmosphere parameter changes | Every ray-march sample adds it, scaled by the sun's light |
| **Sky view** | A small latitude–longitude image of the sky around the camera, a few hundred texels wide at most. Its frame has "up" along the planet normal under the camera, and longitude measured from the main sun's direction. Latitude is mapped non-linearly so texels crowd near the horizon, where sunsets change fastest | Every frame, per view | Sky pixels; sky-dome materials; captures |
| **Aerial perspective** | A coarse camera-aligned froxel volume: a few tens of texels across and a few tens of depth slices, spaced with the square of the slice index (dense near, sparse far), out to a fixed distance in kilometres. It stores in-scattered light and a grey transmittance | Every frame, per view | Opaque pixels, translucent surfaces, height fog, clouds |
| **Distant sky light** | One value: the sky's irradiance at a fixed altitude above the ground, from a few dozen directions summed in one thread group | Every frame | Height fog's sky-coloured ambient (§3.4), cloud and sky-dome materials |

How the tables are built [src], [pub-2*]:

- **Multiple scattering, the key trick.** For each table entry, rays are cast in a handful of directions over the whole sphere. Each ray integrates single scattering, and also how much light an isotropic medium would send on if it were lit uniformly. Assuming every further order is isotropic and has the same transfer ratio, all higher orders sum as a geometric series, one over (one minus the ratio). This gives "infinite" orders for the cost of second order. Unreal notes the series diverges under extreme coefficients; a cheaper and a higher-quality sampling variant exist [src]. Hillaire presents the same derivation publicly [pub-2*].
- **Ray marching with few samples.** The sample count grows with the traced length, between a minimum and a maximum, and samples are spaced non-linearly (denser near the start). An optional per-pixel jitter trades banding for noise. Each sample adds single scattering from up to two lights (sun and moon) times their transmittance and phase, plus the multiple-scattering table times the light [src].
- **The second light skips multiple scattering**, to save time [src], [pub-1].
- **Formats.** The tables use a compact half-precision RGB format, or RGBA where a platform cannot store three channels; the aerial-perspective volume uses half-float RGBA, with a full-float option. The transmittance table can also be stored in 8 bits per channel with a square-root encoding, which keeps precision where transmittance is small: near the horizon, on the setting sun [src].

### 1.4 Update cadence and cost

- **Two tables are effectively static.** Transmittance and multiple scattering change only when an artist changes the atmosphere, through a version counter [src]. A time-of-day change does *not* rebuild them, because neither depends on the sun's direction in a way that needs it: transmittance does not involve the sun at all, and the multiple-scattering table is indexed by the sun's angle.
- **Two tables are per view and per frame**: sky view and aerial perspective. Both are small, so their cost is in the order of a few hundredths to a few tenths of a millisecond on console-class hardware [unverified; Hillaire 2020 publishes per-table costs, which this session could not read again].
- **The sky pixels themselves are cheap**: one read of the sky-view table plus the sun disc, instead of a ray march per pixel. A "cinematic" switch turns the fast tables off and ray-marches every pixel, at a much higher cost [src], [pub-1].
- **Aerial perspective can start at a distance.** Pixels nearer than a start distance skip the pass through the depth test. That saves time and keeps near objects free of haze [src].
- **Epic's docs give no millisecond figures** for the atmosphere [pub-1].

### 1.5 Sun disc and limb

- **The disc is drawn per pixel in the sky pass, never stored in the sky-view table** [src], [pub-2*]. A pixel inside the sun's angular radius, whose ray does not hit the planet, gets the disc's luminance times the atmosphere's transmittance along that ray. So the disc reddens and dims at sunset by itself, and it sinks behind the horizon correctly.
- **Disc luminance** is the sun's illuminance outside the atmosphere divided by the disc's solid angle, times an artist colour scale. This is the same relation Hillaire's 2016 Frostbite notes give [src], [pub-3]. The angular size comes from the directional light (§1.6).
- **Soft edge.** The disc fades to zero over a narrow outer band, so bloom does not flicker on a hard edge [src]. Unreal does not model limb darkening beyond this soft edge [src].
- **A luminance clamp** keeps the disc inside the range of the half-float target and leaves headroom for bloom [src].
- **No disc in reflections and sky-light captures.** The sun's specular highlight already comes from the directional light, so a disc in the cubemap would add it twice [src].
- **Moon.** The second atmosphere light gets the same disc treatment [pub-1].

### 1.6 Ties to the directional light

- **An "atmosphere sun light" flag and an index** (first or second light) mark which directional lights the atmosphere uses. At most two [src], [pub-1].
- **The light's colour is tinted by the atmosphere.** The CPU computes the transmittance from the ground toward the light, so the sun goes orange at sunset with no authoring. An art control sets a lowest elevation for this computation, so the sun keeps lighting and shadowing meshes a little after it has set [src].
- **Per-pixel transmittance** (an option per light) computes the transmittance at each shaded point instead, for views from high altitude or space [src], [pub-1].
- **Light shafts in the atmosphere.** The sky and aerial-perspective ray marches can read the light's opaque shadow map, so mountains cast shafts into the haze; and the cloud shadow map (research 14 §1.8) darkens in-scattered light behind clouds. Each has a strength [src], [pub-1].
- **A screen-space occlusion mask** (blurred from the light's direction) can darken fog and atmosphere in-scattering as a cheap shaft effect [src].
- **Cloud lighting** reads the light's colour after transmittance, per view or per sample (research 14 §1.10).

### 1.7 Art-direction controls on the atmosphere

Unreal exposes, besides the physical coefficients [src], [pub-1]:

- a scale on the luminance of sky pixels, and a separate scale on sky plus aerial perspective (both also change what the sky light captures);
- a scale on aerial-perspective distance, which makes the haze look thicker without changing the sky;
- a scale on how much the atmosphere lights the height fog (§3.4);
- the lowest sun elevation for the light's transmittance (§1.6);
- the aerial-perspective start distance (§1.4);
- a scale on the trace sample count, as a quality dial.

These matter for Rheo: Unreal itself layers non-physical art controls over the physical model, which is the stance WX-19 takes.

## 2. The sky light

### 2.1 What it is

A sky light is a cubemap of everything distant, convolved for diffuse and specular lighting, applied to every surface as ambient light and as the fallback reflection [src], [pub-4]. Its source is either a captured scene or an authored cubemap. Captures come in two kinds:

- **A scene capture**: render the scene from the sky light's position, keeping only geometry farther than a set distance (it counts as sky). It runs on load and on request and stalls the frame; Epic's docs put a recapture at 120 ms or more [pub-4]. Not suitable for a moving sun.
- **A real-time capture**: re-render only the sky elements (atmosphere, clouds, height fog, and meshes marked as sky) every few frames, entirely on the GPU [src], [pub-4]. This is the one that matters for a day cycle.

### 2.2 The real-time capture

What goes into the cubemap [src]:

- **The atmosphere**, ray-marched per texel, because the per-view sky-view table belongs to the camera, not to the capture point. When sky-dome materials are present, a separate sky-view table is built for the capture point instead.
- **Clouds**, traced into their own texture at a reduced resolution with small sample budgets, then composited (research 14 §1.10).
- **Height fog**, at infinite distance, because the capture has no depth buffer. Volumetric fog is not captured [src], [pub-4].
- **No sun disc** (§1.5), and **its own exposure**; bright emissive values are clamped to the range of a compact float format.
- **The lower hemisphere.** An option replaces everything below the horizon with a solid colour, blended by an opacity. Unreal's reasoning: on a planet the ground blocks the sky, and since sky lighting and its occlusion are computed separately, letting sky light come from below would leak light. Turning it off approximates bounce light from the ground [src], [pub-4]. Without fog or terrain, the lower hemisphere is black [pub-1].

### 2.3 Filtering: specular mips and diffuse irradiance

- **A mip chain** of the captured cubemap is built first [src].
- **Specular prefiltering.** Each output mip stands for a roughness. It is filtered by importance-sampling a GGX lobe with a few dozen low-discrepancy samples, reading the source at a mip chosen from each sample's solid angle (filtered importance sampling). At full roughness the lobe becomes a cosine distribution. Mip 0 is a copy [src]. This is the method of Karis's 2013 split-sum note [unverified as a public citation here].
- **Diffuse irradiance as third-order spherical harmonics** (nine coefficients per colour) [src]:
  - A few dozen directions spread evenly over the sphere read a low mip of the cubemap, one thread per direction, in a single group.
  - A shared-memory reduction sums them. The diffuse convolution is baked into the coefficients, so a surface needs only a short dot product per pixel. The average sky irradiance is recovered too.
  - On mobile the coefficients are read back to the CPU.
- **Cost of the diffuse part** is negligible next to the specular convolution [src].

### 2.4 Time slicing

- **The work is cut into about a dozen steps, one per frame** [src], [pub-4]:
  1. sky faces, a few faces per frame;
  2. cloud faces, a few faces per frame;
  3. the mip chain;
  4. the specular convolution of the largest mip, split into three pairs of faces;
  5. then the smaller mips, one or a few per step;
  6. finally the spherical harmonics.
- **Double buffering.** Lighting keeps using the last completed cubemap and harmonics; the new set is swapped in only when the whole cycle ends. So the light never shows a half-updated cubemap, and the lag is one cycle [src].
- **The first frame builds everything at once**, so the scene starts correct. Without time slicing the whole capture runs every frame [src].
- **Epic's guidance**: the per-frame cost is only as high as the most expensive step [pub-4]. A published figure: about 0.6 ms for sky and clouds plus 0.8 ms for the specular convolution, when sliced over nine frames on console-class hardware [pub-1 of research 14, Epic's cloud docs].
- **Resolution** is a power of two for the top mip; Epic's docs show 64, 128 (the default) and 256, with cost rising with it [pub-4].
- **A cheap option** captures emissive materials only, which Epic recommends for capturing every frame [src].

### 2.5 How it reaches surfaces

- **Diffuse**: the spherical harmonics, evaluated along the surface normal or along a *bent normal* where an occlusion method provides one [src].
- **Specular**: the prefiltered cubemap, sampled at the mip for the surface's roughness, as the fallback behind local reflection captures and screen-space or Lumen reflections [src].
- **Occlusion** [src], [pub-4]:
  - distance-field ambient occlusion (movable lights) or Lumen's own;
  - screen-space ambient occlusion combined with it by minimum (avoids double darkening) or by multiplication (adds depth indoors);
  - art controls: a contrast curve, an exponent, a minimum (floor), an occlusion tint;
  - a top-down cloud occlusion map darkens sky light under clouds (research 14 §1.8).
- **Volumetric fog** receives the sky light too, as the harmonics convolved with the fog's phase function, times a sky visibility term (§4) [src].

## 3. Exponential height fog

### 3.1 The density model

- **Density at a point** is a global density times an exponential of the height above a reference height, with a falloff rate. Lower means denser [src], [pub-5].
- **A second layer**, with its own density, falloff and height offset, adds to the first. Typical use: a thin ground mist under a wide haze [src], [pub-5].
- **Values at the camera's height** are precomputed on the CPU. The observer's height is clamped to a maximum above the fog, for floating-point precision when the camera is high up [src].

### 3.2 The analytic integral along a ray

- **Why it matters.** Fog transmittance needs the integral of density along the view ray. For an exponential height profile this integral has a closed form, so fog is exact for any ray length at the cost of one exponential per layer [src], [pub-5].
- **The form, in words.** The integral equals the density at the ray's start, times the ray length, times a factor that depends on the height change along the ray: one minus the exponential of minus (falloff × height change), divided by (falloff × height change). For near-horizontal rays that factor tends to one, and Unreal switches to a short series expansion there to avoid dividing by zero [src]. Quílez derives the same closed form publicly, and also separates extinction from in-scattering and adds a sun-direction tint to the fog colour [pub-10].
- **Transmittance** is the exponential of minus the summed integral of both layers. Fog opacity is one minus that [src].
- **This differs from Godot's built-in height fog**, which evaluates a factor from the shaded point's height alone, not along the ray (§7.2) [pub-9].

### 3.3 Start, end, cutoff and maximum opacity

- **Start distance.** The integral starts where the ray crosses a sphere of that radius around the camera; the density at that point is recomputed. Keeps fog off nearby objects, and lets the fog pass skip near pixels by a depth-bounds test, which Epic says can halve the cost or better [src], [pub-5].
- **End distance**, measured on the horizontal plane, stops the integral so very far geometry does not go fully opaque [src], [pub-5].
- **Cutoff distance**: geometry beyond it gets no fog at all, for skyboxes that already carry fog [src], [pub-5].
- **Maximum opacity**: a floor on transmittance, so the fog never fully replaces the scene [src], [pub-5].
- **Volumetric fog ignores start, maximum opacity and cutoff**, so the two do not match exactly [pub-5], [pub-7].

### 3.4 The fog's colour: four sources

1. **A constant in-scattering colour**, an artist value [src].
2. **A cubemap**: two lookups along the view direction, a blurry mip (its average) for near fog and the sharp mip for far fog, blended by distance. This makes far fog match the sky behind it. With a cubemap set, the constant colour is ignored and the directional lobe (3.5) is off [src], [pub-5].
3. **The atmosphere's sky light**, added to the constant colour when a project-wide switch allows it: the single "distant sky light" value of §1.3, times an artist colour scale and the atmosphere's fog contribution scale. So fog turns blue at noon and deep blue at night with no authoring [src], [pub-5].
4. **The real-time sky-light capture**, optionally: the captured cubemap is sampled along the view ray at a mip chosen from a roughness, which stands in for the blur of the phase function. It is blended over the fog colour by a strength, and fades the directional lobe out to avoid counting the sun twice. It is skipped inside captures (a feedback loop would blow up exposure) and in volumetric fog (light would leak indoors) [src], [pub-5].

### 3.5 Directional in-scattering toward the sun

- **A lobe around the sun's direction** approximates light scattered by the haze: the cosine between view and light, raised to an exponent that sets the lobe's width, times the isotropic phase [src], [pub-5].
- **Its colour** is an artist colour plus, with the atmosphere, the sun's illuminance on the ground *after* atmospheric transmittance. So the glow in the fog follows the sun's colour through the day. With the atmosphere both lights (sun and moon) get a lobe [src].
- **Its own start distance**, and its own opacity from the same line integral (so it saturates like the fog). The lobe is added on top of the fog colour times fog opacity [src].
- **"Fog matches volumetric fog" project mode**: the lobe uses a Henyey–Greenstein phase with the volumetric fog's anisotropy, and the fog's albedo and emissive follow the volumetric fog's, so the far analytic fog matches the near froxel fog [src].

### 3.6 Composition with aerial perspective and other fog

Per pixel, from far to near, each layer goes over the one behind it [src]:

1. **Aerial perspective** (the atmosphere's haze) is farthest and thinnest.
2. **Height fog** goes over it: the fog's colour, plus the haze's colour times the fog's transmittance. Their transmittances multiply.
3. **Local fog volumes** go over that.
4. **Volumetric fog** (the froxel result) goes over everything, because it covers the near range.
5. The in-scattered light is multiplied by the screen-space light-shaft mask (§1.6).

The analytic fog is not evaluated inside the volumetric fog's range: it starts where the volumetric fog ends, on a plane parallel to the camera, so the two hand over without double counting [src].

**Fake multiple scattering in fog.** An optional pass blurs the scene colour behind thick fog through a mip chain and blends it in by optical depth, so lights bloom inside fog [src], [pub-5].

**Cost.** Epic's docs: about the cost of two constant-density height-fog layers; the start distance can cut it by half or more [pub-5]. The fog is one full-screen pass plus per-material evaluation on translucent surfaces [src].

## 4. Volumetric fog (concepts only)

- **A froxel grid** aligned with the camera: the screen divided into cells of a fixed pixel size, and depth divided into slices spaced logarithmically, so the near plane does not waste slices [src], [pub-7]. Epic's docs tie the cell size to shadow quality and turn volumetric fog off at low and medium shadow settings [pub-7]. Frostbite 2015 used cells of 8 × 8 or 16 × 16 pixels and 64 slices [pub-8].
- **Pass 1, density.** Each froxel gets extinction, scattering colour (albedo) and emission from the height fog's profile, local fog volumes and particle volumes [src], [pub-8].
- **Pass 2, lighting.** Each froxel, at a jittered position that changes every frame, gathers [src]:
  - the main directional light with its shadow maps, light function and cloud shadow;
  - local lights, shadowed ones in their own pass;
  - the sky light as harmonics convolved with the phase function, times a sky visibility term traced upward;
  - emission.
  - Froxels wholly behind the nearest opaque depth of their tile are skipped. Sample positions are nudged toward the depth buffer so light does not leak through walls.
- **Temporal reuse.** The new result is blended with the reprojected previous result with a fixed history weight; froxels whose history fell outside the frustum take several jittered samples instead [src], [pub-7], [pub-8]. Frostbite blended the new frame in at 5 % [pub-8]. The price is trails behind fast lights [pub-7].
- **Pass 3, integration.** Front to back along each column of slices, integrating scattering over each slice in closed form (energy-conserving, as in Frostbite 2015), and accumulating transmittance. The result is a volume of (in-scattered light, transmittance) that the fog pass and translucent surfaces sample [src], [pub-8]. A near fade-in hides the first slices.
- **Upsampling noise.** The fog pass reads the volume with a small random offset per pixel, for TAA to resolve; a higher-order filter is optional [src].
- **Published costs**: about 1 ms on PS4 at High, 3 ms on a GTX 970 at Epic with eight times the voxels [pub-7]; Frostbite 2015, PS4 at 900p, 2.95 ms with 8 × 8 tiles and 0.83 ms with 16 × 16 [pub-8].

## 5. Published costs

The Unreal source has no costs in it that this note may quote. Published figures, none on a Deck:

| What | Figure | Source |
|---|---|---|
| Real-time sky-light capture with clouds, sliced over 9 frames | about 0.6 ms per frame for sky and clouds, plus 0.8 ms for the specular convolution | Epic's cloud docs (research 14 [pub-1]) |
| A scene (not real-time) sky recapture | 120 ms or more, a stall | [pub-4] |
| Height fog | about two constant-density layers; a start distance can cut it by half or more | [pub-5] |
| Volumetric fog | about 1 ms on PS4 (High); 3 ms on a GTX 970 (Epic, 8× the voxels) | [pub-7] |
| Frostbite 2015 froxel fog, PS4, 900p | 2.95 ms (8 × 8 tiles) or 0.83 ms (16 × 16 tiles): density, lighting, integration | [pub-8] |
| Sky atmosphere tables | Hillaire 2020 publishes per-table costs; not re-read for this note | [pub-2] [unverified] |

The Deck's sky and ambient share is 0.5 ms (TQ-02). Against these figures, a real-time sky-light capture of Unreal's kind does not fit on the Deck as a per-frame cost, and Godot's volumetric fog does not either. Both must be stepped or tier-gated (section 7).

## 6. What is generic and what is tied to Unreal

### 6.1 Generic ideas that carry over

- **One atmosphere drives everything:** the sun's colour (transmittance), the sky, the sky light, the fog colour and the haze over distant objects. Changing the time of day changes all of them consistently.
- Static tables rebuilt only when the atmosphere changes; per-view tables small enough for every frame.
- The sun disc drawn per pixel with the atmosphere's transmittance and a soft edge, and kept out of reflection captures.
- A stepped, double-buffered sky light: capture, mips, specular prefilter, diffuse harmonics, swap.
- A lower-hemisphere colour to stop sky light leaking from below.
- Analytic height fog with two layers, start and end distances, and a sun lobe coloured by the atmosphere.
- Sky-coloured fog: fog lit by the sky's irradiance, or sampled from the sky cubemap by distance.
- Far-to-near composition: haze, fog, local volumes, volumetric fog.

### 6.2 Unreal-specific parts Rheo drops

| Unreal part | Why Rheo drops it |
|---|---|
| A physically based atmosphere as the source of the look | WX-19: the look is stylized and authored at key times. Physics may inform the authored palettes (7.4, item 9) but does not drive them at run time |
| Planet scale, views from space, per-pixel transmittance | The game is at street and rooftop level |
| A separate fog pass and a separate sky pass with depth-bounds tricks | Godot applies fog per material in its scene shaders and draws the sky in its own pass (7.2) |
| Distance-field and Lumen sky occlusion | Not in Godot; SSAO and Rheo's cloud sky-occlusion map (research 14) stand in |
| Sky-dome meshes with sky materials, alpha holdout, multi-GPU, mobile read-back | Not in Rheo's scope |
| Volumetric fog on every tier | Off on the Deck and Low (game render spec §3); High and Ultra only (WT-018) |

## 7. Rheo design for Godot 4.7

### 7.1 Rheo facts that bind the design

| Fact | Consequence |
|---|---|
| **E24**: a changed sky material uniform always refreshes the sky's radiance (reflections and ambient); a changed global never does. Whether a light change does is untested | Each sky step writes sky material uniforms, so **each step starts one radiance refresh**. Fast-changing values for the main view (fog, anything per frame) must go through globals or `Environment` properties, never sky uniforms |
| **WI-111**: the sky updates in steps of world time | One "environment state" per step drives the sky uniforms, the sun and moon lights, the `Environment` and the globals together (7.3) |
| **WI-122**: the plugin never sets the tonemapper or exposure; the game keeps AgX | Rheo offers luminance values that look right under AgX at the game's fixed exposure; it never adapts exposure to night or day |
| **WX-19**: stylized, authored at key times, with seeded variants | The atmosphere's *structure* (transmittance tinting, horizon band, sun halo, twilight colours, sky-coloured fog) is reproduced with authored curves, not a physical solve |
| **E15**: no `TIME` in shaders | Also keeps Godot's AUTOMATIC process mode from choosing REALTIME (7.2) |
| **TQ-02**: the Deck's sky and ambient share is 0.5 ms | Covers the sky shader on screen, the radiance refresh averaged over frames, and any fog pass Rheo adds |
| **Spec §6, WI-128**: clouds are composited by the sky shader; the radiance pass gets a cheap analytic cloud version, refreshed in steps | The sky light inherits the clouds through the cubemap pass; WT-005 owns that part |

### 7.2 What Godot 4.7 offers, concept by concept

| Unreal concept | What Godot 4.7 offers | What Rheo must add |
|---|---|---|
| Sky pixels from a small table | A sky shader runs for the background, for the radiance cubemap (`AT_CUBEMAP_PASS`) and optionally in half- and quarter-resolution passes (`render_mode use_half_res_pass`, `use_quarter_res_pass`; read back as `HALF_RES_COLOR`, `QUARTER_RES_COLOR`, filtered) [pub-9] | Put the smooth atmosphere gradient in the quarter-resolution pass and keep the sun disc, moon and stars at full resolution. This is Godot's version of the sky-view table: the gradient is computed on few pixels and upsampled |
| Sun disc with transmittance and soft edge | `LIGHT0_DIRECTION`, `LIGHT0_COLOR`, `LIGHT0_ENERGY`, `LIGHT0_SIZE` (angular diameter) in sky shaders [pub-9] | Rheo's shader already takes sun and moon directions as uniforms. Using `LIGHT0_*` instead would make the radiance refresh depend on a light change, which E24 leaves untested. **Keep uniforms.** Draw the disc's colour from the same authored sunset curve that colours the light, with a soft outer edge and a luminance cap tuned under AgX |
| No disc in captures | `AT_CUBEMAP_PASS` is true while rendering the radiance cubemap [pub-9]; Rheo's shader already branches on it | In that branch: **no sun disc** (the light's specular already shows it), **no stars**, **a ground colour below the horizon** (the lower hemisphere, 7.3), and the cheap analytic clouds (WI-128) |
| Sky light: capture, prefilter, diffuse | `Environment.ambient_light_source = SKY`, `reflected_light_source = SKY`, `ambient_light_sky_contribution`; `Sky.radiance_size` (32 to 2048, default 256) and `Sky.process_mode` (AUTOMATIC, QUALITY, INCREMENTAL, REALTIME) [pub-9]. Godot prefilters into roughness layers by GGX importance sampling (project settings: 8 layers, 32 samples by default; texture arrays instead of mips by default, slower and larger) [pub-9] | Nothing to build: Godot is the capture. Rheo chooses the mode, size and step cadence (7.3). No spherical harmonics were found in Godot's sky code; ambient appears to come from the radiance layers [pub-9; unverified] |
| Time slicing | INCREMENTAL renders the base cubemap in one frame and then one roughness layer per frame: about 8 frames for a full update with the default layers [pub-9, derived from the 4.5 source]. REALTIME uses a fast filter, is locked to a 256 radiance size, and refreshes every frame [pub-9] | **REALTIME does not fit**: it is per frame, and its size lock rules out the smaller sizes the Deck wants. Use INCREMENTAL. Godot does not double-buffer like Unreal; during the cycle the layers are a mix of old and new [unverified]. A change during a cycle waits for the cycle to finish [pub-9, 4.5 source]. Keep the step period at or above the incremental cycle (7.3) |
| Lower hemisphere colour | None as a setting | In the cubemap branch, below the horizon, output an authored ground colour (warm by day, dark at night). It feeds ambient from below as cheap bounce light |
| Exponential height fog | `fog_density` (exponential with distance, or a depth mode with begin, end and curve), `fog_height` and `fog_height_density`, `fog_light_color`, `fog_light_energy`, `fog_sky_affect` [pub-9]. Applied per pixel in Godot's scene shaders. The height part is a factor from the shaded point's height, combined with the distance part by taking the larger, **not a ray integral** [pub-9, 4.5 source]. Godot 4.6 changed fog blending (a legacy-blending setting restores 4.5's) [pub-9; the 4.7 code was not read] | Either accept Godot's model (cheap, no new pass) or add Rheo's own analytic fog (7.3, item 7) |
| Directional in-scattering | `fog_sun_scatter`: a fixed-width lobe on the view–light cosine, tinted by the directional light's colour and energy, added to the fog colour [pub-9] | Its width is fixed. Since the light's colour already follows the authored sunset curve, the lobe follows the sun through the day for free. Rheo sets its strength per step |
| Sky-coloured fog | `fog_aerial_perspective`: mixes the fog colour toward the radiance cubemap sampled along the view direction, sharper with distance [pub-9] | Free sky-coloured distance fog, as Unreal's fog cubemap. It reads the radiance map, so it updates with each sky step, one incremental cycle late |
| Aerial perspective (haze over distant geometry) | The same `fog_aerial_perspective` | Godot has no separate thin haze layer behind the fog. Use exponential distance fog at low density with aerial perspective near one as the "haze", and height fog as the "fog" |
| Fog over the sky | `fog_sky_affect`: the sky is mixed toward the fog colour by this amount, with no distance or height term [pub-9] | Set per step: high in thick fog and at night, low on clear days. Or the sky shader draws its own horizon haze and keeps `fog_sky_affect` low |
| Volumetric fog | `volumetric_fog_*` (density, albedo, emission, anisotropy, length, detail spread, GI and ambient injection, sky affect, temporal reprojection and its amount); Forward+ only; project settings for the grid (64 × 64 base, 64 slices) and a filter [pub-9] | Tier-gated: off on the Deck and Low; on High and Ultra (WT-018). Rheo drives its albedo from the fog colour, its anisotropy from the sun-lobe look and its ambient injection from the sky step |
| Cloud shadows on fog and atmosphere | None | WT-006: Rheo's cloud shadow map (research 14 §1.8) through a global, read by Rheo's fog and by `FogVolume` materials |

### 7.3 The design

**1. One environment state per sky step.** At each step of world time (WI-111), `RheoSky` evaluates its authored key-time curves once and gets a small record, all from the same palette:

- sky colours (zenith, horizon, the band near the sun, the twilight and earth-shadow colours);
- the sun's and moon's colour and energy (the "after transmittance" colour, authored: white at noon, orange at sunset, near zero below the lowest angle);
- the ambient level the sky should give (it comes out of the radiance map, so this is a check, not a setting);
- fog: the distance haze density, the height-fog density, height and falloff, the fog colour (sky-like by day, dark blue by night), the sun-lobe strength, the aerial-perspective amount, the sky affect;
- the ground colour for the lower hemisphere.

It then writes, in one go: the sky material uniforms (one radiance refresh, E24), the `DirectionalLight3D` colours and energies, the `Environment` fog properties, and the globals Rheo's own shaders read. This is Unreal's "one atmosphere drives everything", authored instead of simulated. **Cost: about zero GPU time; a few dozen property writes per step on the CPU** [estimate].

**2. The sky shader.**
- *Quarter-resolution pass*: the smooth gradient: zenith-to-horizon ramp, a brighter horizon band, a forward-scattering halo around the sun (a two-term phase-like falloff), the earth's shadow rising at the antisolar point at dusk, a slightly deeper zenith at twilight (what ozone does in Unreal's model). All from per-step uniforms; no per-pixel time.
- *Full resolution*: the sun disc with a soft edge, the moon with its phase, the stars, then the clouds' composite (spec §6).
- *Cubemap pass*: the same gradient, no disc and no stars, the ground colour below the horizon, cheap clouds (WI-128).
- **Cost on the Deck**: the quarter-resolution gradient is about 64,000 pixels at 1280 × 800; the full-resolution part is a few texture-free instructions per pixel outside the disc and moon [estimate: under 0.1 ms on screen; measure].

**3. The stepped sky light.**
- `Sky.process_mode = INCREMENTAL`; `radiance_size` 64 or 128 on the Deck and Low, 256 on High and Ultra [estimate; measure the refresh cost per size].
- `ambient_light_source = SKY`, `reflected_light_source = SKY`, `ambient_light_sky_contribution` near one; an `ambient_light_color` floor at night only if the authored night sky is too dark under AgX.
- **Step cadence on Low at or above the incremental cycle** (about 8 frames, [pub-9]). In Godot's 4.5 source a change during a cycle waits until the cycle has finished, then starts a new one [pub-9], so no step is lost. But a step faster than the cycle (EX-101's day in one minute is the worst case) keeps the refresh from ever idling, and every frame then pays a layer filter.
- **Measure on the M1 through MoltenVK** (TQ-26): the GPU time of one base-cubemap frame and one layer frame at each radiance size, and the frames to converge; then the Deck when one is available (TQ-05).
- **Cost**: the base render is 6 faces × radiance_size² sky-shader pixels plus a layer filter per frame [estimate: at size 64, 24,576 cubemap pixels plus small filters, around 0.05 to 0.15 ms in the frames it runs; measure].

**4. Sun disc and light ties.**
- The disc's colour is the light's authored colour times a disc brightness, capped so it reads as the brightest thing on screen under AgX without clipping into a flat white blob.
- A soft outer edge, as Unreal's (1.5). Optional limb darkening (darker edge) is a stylistic choice Unreal does not make.
- The sun light's energy follows the authored curve down to a lowest angle (Unreal's "lowest elevation for transmittance", 1.6), so shadows stay on a little past sunset; the moon light takes over at night with a cool colour.
- No disc in the cubemap pass.

**5. Fog, using Godot's built-ins first.**
- *Haze*: exponential distance fog at a low density with `fog_aerial_perspective` close to one, so distant buildings fade into the sky's own colour.
- *Height fog*: `fog_height` and `fog_height_density` from the step, for morning mist and evening haze.
- *Sun lobe*: `fog_sun_scatter` from the step; strongest at golden hour.
- *Sky*: `fog_sky_affect` from the step.
- **Cost: Godot's fog is evaluated per pixel in every scene shader anyway; turning these on costs a few instructions per pixel** [estimate: negligible against 0.5 ms; measure with fog on and off].
- **Known limit**: Godot's height fog is a per-point factor, not a ray integral (7.2). A long ray that skims a mist layer above the camera's height, or a camera standing inside mist looking at a far wall, does not thicken the way it would in Unreal. Whether that matters for the game's street-level views is a look question for the user.

**6. Volumetric fog on High and Ultra only** (WT-018), using Godot's own, driven by the same step: albedo from the fog colour, anisotropy matching the sun lobe, ambient injection from the sky, emission at night for the city glow. Its froxel grid follows Godot's project settings. Off on the Deck and Low.

**7. Optional: Rheo's own analytic fog** (if item 5's limit shows). Two ways:
- *A shared include* that Rheo's own materials (water, wet ground, gas, clouds) call: the two-layer exponential integral of 3.2, the sun lobe with the atmosphere's colour, and sky-coloured fog from the radiance map or a per-step colour. It costs nothing extra for those materials, but the game's own materials keep Godot's fog.
- *A full-screen pass* through a CompositorEffect (E18) after opaque geometry, as Unreal's fog pass: reads depth, evaluates the same integral and colours, composites. Its costs: transparent surfaces do not get it (they would need the include); Godot's own fog must be off or fog is applied twice; one full-screen pass on the Deck [estimate: 0.1 to 0.2 ms at 1280 × 800; measure].
- Recommend deciding after the first look review with item 5.

**8. Cloud shadows in fog and on the atmosphere** belong to WT-006 and WT-005: the cloud shadow map darkens the fog's sun lobe and, on High, the volumetric fog's directional light.

**9. Later, if wanted: a physical atmosphere as an authoring aid.** Unreal's table method (§1.3) is small enough to run in a compute pass, but it does not fit the authored look at run time. Its best use for Rheo would be an editor tool that evaluates a physical atmosphere at each key time and proposes the palette's starting colours, which the artist then edits. That keeps WX-19 and costs nothing in the game. Deferred.

### 7.4 Prioritized feature list for the WT-004 implementer

Ranked by beauty per millisecond on the Deck. Costs are on screen per frame unless said otherwise, all [estimate] until measured.

| # | Feature | What it gives | Godot side | Rheo adds | Cost [estimate] |
|---|---|---|---|---|---|
| 1 | One environment state per sky step (7.3.1) | Sun, sky, ambient and fog agree at every hour; sunsets colour everything at once | Property writes | The record and its authored curves | About 0 GPU; small CPU per step |
| 2 | Sky-coloured distance haze (aerial perspective) | Depth and scale: far buildings melt into the sky's colour | `fog_density`, `fog_aerial_perspective`, `fog_sky_affect` | Values per step | Near 0 |
| 3 | Stepped sky light from the sky shader | Ambient and reflections follow the time of day; shiny and wet surfaces show sunset skies | `Sky` INCREMENTAL, small `radiance_size`, sources = SKY | Cubemap branch: no disc, no stars, ground colour below the horizon; step cadence ≥ the cycle | 0.05 to 0.15 ms in refresh frames, at radiance size 64 |
| 4 | Sun lobe in the fog | Golden-hour glow toward the sun | `fog_sun_scatter`, light colour | Strength per step | Near 0 |
| 5 | Sun disc tinted by the authored sunset colour, soft edge, AgX cap | A sun that reads right at every hour, without bloom flicker | — | Shader | Near 0 |
| 6 | Height fog for mist and haze | Morning mist in streets, layered depth | `fog_height`, `fog_height_density` | Values per step and weather tint later (WT-018) | Near 0 |
| 7 | Richer sky gradient in the quarter-resolution pass (horizon band, sun halo, earth's shadow, twilight zenith) | The "atmosphere" look of Unreal's sky, authored | `use_quarter_res_pass`, `QUARTER_RES_COLOR` | Shader and authored curves | Under 0.1 ms with item 5 |
| 8 | Lower-hemisphere ground colour | No sky light from below; warm bounce by day | Cubemap pass | Shader branch | Inside item 3 |
| 9 | Rheo's analytic two-layer height fog (include, or a CompositorEffect pass) | Fog that thickens correctly along grazing rays | — | Include or pass | Include: 0 extra; pass: 0.1 to 0.2 ms |
| 10 | Volumetric fog | Light shafts and fog lit by lamps | `volumetric_fog_*` | Values per step; High and Ultra only | Too expensive for the Deck (Godot's grid at defaults; Unreal's PS4 figure is about 1 ms [pub-7]) |
| 11 | Physical atmosphere as an editor aid for the palettes | Plausible starting colours | — | Editor tool | 0 in game; deferred |

Items 1 to 8 together are the recommended WT-004 scope. They should stay well inside the 0.5 ms Deck share; item 3's refresh is the one cost to measure first.

### 7.5 Per tier

| Feature | Low (Deck) | Medium | High, Ultra |
|---|---|---|---|
| Radiance size | 64 | 128 | 256 |
| Process mode | INCREMENTAL | INCREMENTAL | INCREMENTAL (REALTIME only if a scene needs per-frame reflections) |
| Minimum frames between sky steps | ≥ the incremental cycle | ≥ the cycle | ≥ the cycle |
| Sky gradient pass | quarter resolution | quarter | half |
| Godot fog (haze, height, sun lobe, aerial perspective) | on | on | on |
| Rheo analytic fog (7.3.7) | include only, if adopted | include | include or pass |
| Volumetric fog | off | off | on (WT-018) |
| Cloud shadows in fog | off | off | on (WT-006) |

### 7.6 What to measure

- The radiance refresh per radiance size: GPU time of the base frame and of a layer frame, frames to converge, and what the sky light shows when a new step lands mid-cycle (M1 through MoltenVK, TQ-26).
- Whether a light change refreshes radiance (E24 leaves it untested); Rheo avoids depending on it by using uniforms.
- The sky shader on screen with and without the quarter-resolution pass.
- Godot's fog on and off, per element.
- Whether Godot 4.7's fog blending differs from 4.5's (the legacy-blending setting) before tuning fog values.
- Under AgX at the game's fixed exposure: the sun disc's cap, the night ambient level, the fog's brightness at night.

## 8. Not verified and open questions

- Hillaire 2020's published table resolutions and per-table costs were not re-read for this note (the paper and slides could not be fetched as text). The atmosphere is described by shape only.
- Godot facts come from the 4.7 docs and the **4.5** source; 4.6 changed fog blending. Recheck the fog code in 4.7.2's editor or source before tuning.
- Godot's ambient-from-sky path (radiance layers rather than harmonics) is inferred, not confirmed. That INCREMENTAL finishes its cycle before taking a mid-cycle change is read from the 4.5 source; recheck in 4.7.
- Every cost in section 7 is an estimate. No Deck measurement exists (TQ-05).
- Whether Godot's per-point height fog looks wrong enough at street level to need 7.3.7 is a look decision.
- The specular prefilter's public citation (Karis 2013) is from memory.
- The [pub-2*] claims (section 1) rest on the source and on recall of Hillaire 2020; re-read the paper before quoting it.

## 9. Public sources

Read on 2026-12-04 through fetch agents that summarise. Two PDFs (Wronski's 2014 slides and Hillaire's 2020 course slides) were saved automatically by the fetch tool in the session's own scratch area, outside both repositories; their text could not be extracted, and they were not opened or used.

1. **[pub-1]** Epic Games, Unreal Engine documentation: [Sky Atmosphere Component](https://dev.epicgames.com/documentation/en-us/unreal-engine/sky-atmosphere-component-in-unreal-engine) (5.9 page).
2. **[pub-2]** S. Hillaire, "A Scalable and Production Ready Sky and Atmosphere Rendering Technique", EGSR 2020, Computer Graphics Forum 39(4), and its companion talk, "Physically Based and Scalable Atmospheres in Unreal Engine", SIGGRAPH 2020 course *Physically Based Shading in Theory and Practice* ([course page](https://blog.selfshadow.com/publications/s2020-shading-course/)). Not readable as text this time; cited from research 14's reading of the talk, and the paper's companion project page ([GitHub](https://github.com/sebh/UnrealEngineSkyAtmosphere)).
3. **[pub-3]** S. Hillaire, "Physically Based Sky, Atmosphere and Cloud Rendering in Frostbite", SIGGRAPH 2016 ([course notes](https://media.contentapi.ea.com/content/dam/eacom/frostbite/files/s2016_pbs_frostbite_sky_clouds.pdf)), as read for research 14. The sun disc's luminance from illuminance and solid angle.
4. **[pub-4]** Epic Games: [Sky Lights](https://dev.epicgames.com/documentation/en-us/unreal-engine/sky-lights-in-unreal-engine) (5.9 page).
5. **[pub-5]** Epic Games: [Exponential Height Fog](https://dev.epicgames.com/documentation/en-us/unreal-engine/exponential-height-fog-in-unreal-engine) (5.9 page).
6. **[pub-6]** E. Bruneton and F. Neyret, "Precomputed Atmospheric Scattering", EGSR 2008 (the paper itself refused the fetch), and Bruneton's 2017 re-implementation ([pages](https://ebruneton.github.io/precomputed_atmospheric_scattering/)): transmittance 256 × 64, scattering as a 4D table stored in 3D (256 × 128 × 32), irradiance 64 × 16, orders iterated up to a chosen count; the 2017 version adds ozone and custom density profiles.
7. **[pub-7]** Epic Games: [Volumetric Fog](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-fog-in-unreal-engine) (5.9 page).
8. **[pub-8]** S. Hillaire, "Towards Unified and Physically-Based Volumetric Lighting in Frostbite", SIGGRAPH 2015 Advances ([programme](https://advances.realtimerendering.com/s2015/index.html); slide text read on SlideShare). Froxel tiles, one jittered sample per froxel with a 5 % history blend, energy-conserving integration over each froxel, PS4 costs. Also B. Wronski, "Volumetric Fog: Unified compute shader based solution to atmospheric scattering", SIGGRAPH 2014 Advances ([programme](https://advances.realtimerendering.com/s2014/index.html)); only the abstract was readable: the froxel approach for Assassin's Creed IV.
9. **[pub-9]** Godot Engine: the 4.7 documentation ([Environment and post-processing](https://docs.godotengine.org/en/stable/tutorials/3d/environment_and_post_processing.html), [Environment](https://docs.godotengine.org/en/stable/classes/class_environment.html), [Sky](https://docs.godotengine.org/en/stable/classes/class_sky.html), [sky shaders](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/sky_shader.html), [volumetric fog](https://docs.godotengine.org/en/stable/tutorials/3d/volumetric_fog.html), [ProjectSettings](https://docs.godotengine.org/en/stable/classes/class_projectsettings.html)) and the 4.5-stable source (MIT): the Forward+ scene shader's fog, the sky shader, and the sky's radiance update.

10. **[pub-10]** I. Quílez, ["Better Fog"](https://iquilezles.org/articles/fog/): the closed-form integral of an exponential height fog along a ray, separate extinction and in-scattering colours, and a sun-direction lobe on the fog colour.

## Clean room

- **Who read what.** This session read Unreal's source and wrote this note. The WT-004 implementer reads this note and public material only. It never opens `UnrealEngine`, which shares this machine, and it never asks the reader session to quote code.
- **What this note holds.** Concepts in our words. It holds no Unreal code, shader text, pseudo-code from source, constants, tuned defaults, console-variable names, or function, type or mode identifiers.
  - The numbers in it are Rheo's own targets (TQ-02), public figures from talks, docs and Bruneton's open implementation, Godot's public defaults, our arithmetic, our estimates, and dates.
  - Where an idea is public, the public source is cited.
- **Credit.** Unreal Engine's sky atmosphere, sky light and exponential height fog (Epic Games), studied in source, are the inspiration for Rheo's environment setup. Credit them as an inspiration wherever Rheo's environment design is described, for example in WT-004's notes and the plugin's sky documentation. Never present their code as part of Rheo.
- **Licence.** Unreal Engine's source is available under Epic's EULA, which limits distribution of engine code. That is why this study stays at the level of concepts and nothing from the source enters Rheo, the game or `references/`. The decisions that allow this study are TQ-27 and TQ-32 ([interview 23](../../interviews/23_overcast_technical.md), revisions R7 and R11).

## Provenance

Files read in Unreal Engine 5.8.4 (`release` branch), as pointers only:

- `Engine/Shaders/Private/SkyAtmosphere.usf`, `SkyAtmosphereCommon.ush`
- `Engine/Shaders/Private/HeightFogCommon.ush`, `HeightFogPixelShader.usf`
- `Engine/Shaders/Private/ReflectionEnvironmentShaders.usf`, `SkyLightingShared.ush`, `SkyLightingDiffuseShared.ush`
- `Engine/Shaders/Private/VolumetricFog.usf`
- `Engine/Source/Runtime/Renderer/Private/SkyAtmosphereRendering.cpp`
- `Engine/Source/Runtime/Renderer/Private/ReflectionEnvironmentRealTimeCapture.cpp`
- `Engine/Source/Runtime/Renderer/Private/FogRendering.cpp`
- `Engine/Source/Runtime/Renderer/Private/VolumetricFog.cpp`
- `Engine/Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h`, `SkyLightComponent.h`, `ExponentialHeightFogComponent.h`, `DirectionalLightComponent.h`

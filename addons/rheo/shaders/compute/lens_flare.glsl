#[versions]

visibility = "#define RHEO_FLARE_VISIBILITY";
draw = "#define RHEO_FLARE_DRAW";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo's sun lens flare (WT-004, WI-133, WX-40), run by RheoLensFlareEffect after the transparent
// pass. Two versions:
//   visibility: one work group samples the depth buffer at 256 points spread over the sun's disc
//               on screen. It keeps, per view slot, the share that is open sky and the centre of
//               the open part, both raw and eased over time. Points off screen count as hidden.
//   draw:       every pixel adds the flare in linear colour before tonemapping: a glare around
//               the sun, a starburst of spokes with fine diffraction rays, a horizontal streak,
//               ghosts (aperture-shaped images of the sun along the line through the screen
//               centre, with coloured fringes), a halo ring, and lens dirt lit by the sun.
//               Each element answers the open share through its own curve, so a sliver of sun
//               gives a faint flare, and the flare sits on the part of the disc that shows.
// Every value comes from a RheoLensFlare resource. Nothing moves except with the sun and the
// camera: no time input (spec E15); the easing step comes from the frame step. Ghost sizes,
// places and tints come from the flare's seed.

// rheo-includes: 2a5b5b46b82ff4aa
#include "include/common.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 0, std430) restrict readonly buffer Params {
	vec4 sun;       // xy: the sun's place on screen (uv); z: its disc radius in screen heights; w: 1 when ahead of the camera
	vec4 light;     // rgb: the sunlight's colour times the flare's intensity and tint; w: width / height
	vec4 glare;     // x: intensity, y: size, z: halo of the glare (wide falloff), w: off-screen fade start (ndc)
	vec4 burst;     // x: intensity, y: spokes, z: length, w: sharpness
	vec4 burst2;    // x: rotation (radians), y: length jitter, z: fine rays, w: seed
	vec4 streak;    // x: intensity, y: length, z: thickness, w: unused
	vec4 streak_tint; // rgb: tint
	vec4 ghosts;    // x: intensity, y: count, z: spacing, w: size
	vec4 ghosts2;   // x: blades (0 round), y: edge softness, z: chroma, w: rim
	vec4 halo;      // x: intensity, y: radius, z: width, w: chroma
	vec4 dirt;      // x: intensity, y: scale, z: specks, w: unused
	vec4 size;      // x: width, y: height, z: off-screen fade end (ndc), w: unused
	vec4 occl;      // x: open share where the flare starts; powers of the response: y glare, z starburst/streak/dirt, w ghosts/halo
	vec4 occl2;     // x: shrink with hiding, y: follow the open part, z: easing step (1: no easing), w: view slot
} p;

// Per view slot, two vec4s: [raw open share, eased open share, -, -] and
// [eased centre of the open part, raw centre] (xy each), in disc radii from the disc's centre.
const uint SLOTS = 8u;

#if defined(RHEO_FLARE_VISIBILITY)
layout(set = 0, binding = 1) uniform sampler2D depth_tex;
layout(set = 0, binding = 2, std430) restrict buffer Visible {
	vec4 slot[SLOTS * 2u];
} vis;

// Per thread: open samples, and the sums of their places; and the sums of all places.
shared vec4 open_sum[RHEO_GROUP_SIZE * RHEO_GROUP_SIZE];
shared vec2 all_sum[RHEO_GROUP_SIZE * RHEO_GROUP_SIZE];

const uint PER_THREAD = 4u;

void main() {
	uint i = gl_LocalInvocationIndex;
	const uint n = RHEO_GROUP_SIZE * RHEO_GROUP_SIZE;
	const uint total = n * PER_THREAD;
	vec4 acc = vec4(0.0);
	vec2 every = vec2(0.0);
	for (uint j = 0u; j < PER_THREAD; j++) {
		uint k = i + j * n;
		// A sunflower spiral spreads the samples evenly over the disc.
		float r = sqrt((float(k) + 0.5) / float(total));
		float a = float(k) * 2.39996323;
		vec2 o = vec2(cos(a), sin(a)) * r;
		vec2 at = p.sun.xy + o * p.sun.z / vec2(p.light.w, 1.0);
		float open = 0.0;
		if (p.sun.w > 0.0 && all(greaterThanEqual(at, vec2(0.0))) && all(lessThan(at, vec2(1.0)))) {
			ivec2 q = clamp(ivec2(at * p.size.xy), ivec2(0), ivec2(p.size.xy) - 1);
			open = texelFetch(depth_tex, q, 0).r <= 0.0 ? 1.0 : 0.0;
		}
		acc += vec4(open, o * open, 0.0);
		every += o;
	}
	open_sum[i] = acc;
	all_sum[i] = every;
	barrier();
	for (uint stride = n / 2u; stride > 0u; stride >>= 1u) {
		if (i < stride) {
			open_sum[i] += open_sum[i + stride];
			all_sum[i] += all_sum[i + stride];
		}
		barrier();
	}
	if (i == 0u) {
		uint s = min(uint(p.occl2.w), SLOTS - 1u) * 2u;
		vec4 sum = open_sum[0];
		float share = sum.x / float(total);
		vec4 last_a = vis.slot[s];
		vec4 last_b = vis.slot[s + 1u];
		// The open part's centre against the whole disc's, so a fully open sun sits exactly on its
		// centre. With nothing open there is no centre: keep the last one.
		vec2 centre = sum.x > 0.0 ? sum.yz / sum.x - all_sum[0] / float(total) : last_b.xy;
		float step_ = clamp(p.occl2.z, 0.0, 1.0);
		float eased = mix(last_a.y, share, step_);
		vec2 eased_centre = mix(last_b.xy, centre, step_);
		vis.slot[s] = vec4(share, eased, 0.0, 0.0);
		vis.slot[s + 1u] = vec4(eased_centre, centre);
	}
}

#else

layout(rgba16f, set = 0, binding = 1) uniform restrict image2D color_image;
layout(set = 0, binding = 2, std430) restrict readonly buffer Visible {
	vec4 slot[SLOTS * 2u];
} vis;

const float PI = 3.14159265;
const float TAU = 6.28318531;

// Rheo's lattice hash: PCG's 32-bit step (as in sky.gdshader and sky_fog.glsl).
uint rheo_pcg(uint state) {
	uint s = state * 747796405u + 2891336453u;
	uint word = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
	return (word >> 22u) ^ word;
}

float hash1(uint a, uint b) {
	return float(rheo_pcg(rheo_pcg(a) ^ b) >> 8u) / 16777216.0;
}

// Smooth noise over a circle of `cells` cells, for the fine rays of the starburst.
float ring_noise(float angle, float cells, uint seed) {
	float x = angle / TAU * cells;
	float f = fract(x);
	uint c = uint(mod(floor(x), cells));
	uint d = uint(mod(floor(x) + 1.0, cells));
	float u = f * f * (3.0 - 2.0 * f);
	return mix(hash1(c, seed), hash1(d, seed), u);
}

// Value noise on a grid, for lens dirt.
float grid_noise(vec2 x, uint seed) {
	vec2 i = floor(x);
	vec2 f = fract(x);
	vec2 u = f * f * (3.0 - 2.0 * f);
	uvec2 c = uvec2(ivec2(i) + 4096);
	float a = hash1(c.x * 7919u + c.y, seed);
	float b = hash1((c.x + 1u) * 7919u + c.y, seed);
	float d = hash1(c.x * 7919u + c.y + 1u, seed);
	float e = hash1((c.x + 1u) * 7919u + c.y + 1u, seed);
	return mix(mix(a, b, u.x), mix(d, e, u.x), u.y);
}

// How far `v` is inside an aperture of `blades` straight blades (0: round), 1 at the edge.
float aperture(vec2 v, float blades, float rotation) {
	float d = length(v);
	if (blades < 3.0) {
		return d;
	}
	float seg = TAU / blades;
	float a = mod(atan(v.y, v.x) + rotation, seg) - 0.5 * seg;
	return d * cos(a) / cos(0.5 * seg);
}

// One ghost's shape at `v` (screen heights from its centre) with radius `radius`: a soft-edged
// aperture with a brighter rim, as the light caught at a lens element's edge.
float ghost_shape(vec2 v, float radius) {
	float d = aperture(v, p.ghosts2.x, 0.3) / max(radius, 1e-4);
	float soft = max(p.ghosts2.y, 0.01);
	float body = 1.0 - smoothstep(1.0 - soft, 1.0, d);
	float rim = exp(-pow((d - 1.0 + 0.5 * soft) / (0.6 * soft), 2.0));
	return body * (1.0 - p.ghosts2.w) * mix(0.55, 1.0, d) + rim * p.ghosts2.w;
}

// A ghost's tint from the seed: a gentle spread around warm white, cyan, green and violet.
vec3 ghost_tint(uint i, uint seed) {
	float h = hash1(i, seed ^ 0x9e37u);
	vec3 a = vec3(1.0, 0.78, 0.55);
	vec3 b = vec3(0.55, 0.85, 1.0);
	vec3 c = vec3(0.6, 1.0, 0.7);
	vec3 d = vec3(0.85, 0.65, 1.0);
	return h < 0.25 ? a : h < 0.5 ? b : h < 0.75 ? c : d;
}

// The flare at `uv` around `sun` (the open part of the disc), each element scaled by its answer
// to the open share: `resp` x glare, y starburst, streak and dirt, z ghosts and halo.
vec3 flare(vec2 uv, vec2 sun, vec3 resp) {
	vec2 aspect = vec2(p.light.w, 1.0);
	vec2 rel = (uv - sun) * aspect;
	float d = length(rel);
	float ang = atan(rel.y, rel.x);
	uint seed = uint(p.burst2.w);
	vec3 col = vec3(0.0);

	// Glare: a tight core and a wide soft falloff, smaller as the sun hides.
	float shrink = clamp(p.occl2.x, 0.0, 1.0);
	float gs = max(p.glare.y * mix(1.0 - 0.5 * shrink, 1.0, resp.x), 1e-4);
	col += vec3(resp.x * p.glare.x * (exp(-d * d / (gs * gs)) + p.glare.z * exp(-d / (gs * 6.0))));

	// Starburst: spokes of seeded lengths, and fine rays between them.
	float spokes = max(p.burst.y, 1.0);
	float turn = ang + p.burst2.x;
	float k = floor(turn / TAU * spokes + 0.5);
	uint ki = uint(mod(k, spokes));
	// Spokes shorten as the sun hides: less light reaches the blades.
	float spoke_len = max(p.burst.z * (1.0 - p.burst2.y * hash1(ki, seed)) * mix(1.0 - shrink, 1.0, resp.y), 1e-4);
	// Spokes thin out with distance, so they taper to a point instead of widening into wedges.
	float reach = d / spoke_len;
	float spoke = pow(abs(cos(turn * spokes * 0.5)), p.burst.w * (1.0 + 6.0 * reach));
	float fine = pow(ring_noise(turn, 220.0, seed ^ 0x51u), 8.0) * p.burst2.z;
	float burst = spoke * exp(-3.0 * reach) + fine * exp(-5.0 * reach);
	col += vec3(resp.y * p.burst.x * burst * smoothstep(0.0, gs * 0.5, d));

	// A horizontal streak.
	float sl = max(p.streak.y, 1e-4);
	float st = max(p.streak.z, 1e-5);
	col += resp.y * p.streak_tint.rgb * p.streak.x * exp(-abs(rel.x) / sl) * exp(-abs(rel.y) / st);

	// Ghosts along the line from the sun through the screen centre, and beyond it.
	vec2 axis = vec2(0.5) - sun;
	int count = int(p.ghosts.y);
	for (int i = 0; i < count; i++) {
		uint ui = uint(i);
		// Spread along the line: 0 is the sun, 1 the screen centre, 2 the sun's mirror image.
		float slot = (float(i) + 0.5 + 0.8 * (hash1(ui, seed ^ 0x1du) - 0.5)) / float(max(count, 1));
		float t = mix(1.0 - p.ghosts.z * 2.2, 1.0 + p.ghosts.z * 3.0, slot);
		vec2 centre = sun + axis * t;
		float radius = p.ghosts.w * (0.45 + 1.4 * hash1(ui, seed ^ 0x3bu));
		vec2 v = (uv - centre) * aspect;
		float c = p.ghosts2.z;
		vec3 shape = vec3(ghost_shape(v, radius * (1.0 + c)), ghost_shape(v, radius),
				ghost_shape(v, radius * (1.0 - c)));
		float strength = p.ghosts.x * (0.35 + 0.65 * hash1(ui, seed ^ 0x47u)) / (1.0 + 4.0 * radius);
		col += resp.z * shape * ghost_tint(ui, seed) * strength;
	}

	// A halo ring around the screen centre, brightest on the sun's side.
	vec2 from_centre = (uv - vec2(0.5)) * aspect;
	float hr = length(from_centre);
	vec2 towards = normalize((sun - vec2(0.5)) * aspect + vec2(1e-5));
	float side = pow(max(dot(normalize(from_centre + vec2(1e-5)), towards), 0.0), 2.0);
	float hw = max(p.halo.z, 1e-4);
	vec3 ring = vec3(exp(-pow((hr - p.halo.y * (1.0 + p.halo.w)) / hw, 2.0)),
			exp(-pow((hr - p.halo.y) / hw, 2.0)),
			exp(-pow((hr - p.halo.y * (1.0 - p.halo.w)) / hw, 2.0)));
	col += resp.z * ring * p.halo.x * side;

	// Lens dirt: soft smudges and fine specks, lit only near the sun.
	if (p.dirt.x > 0.0) {
		vec2 q = uv * aspect * p.dirt.y;
		float smudge = smoothstep(0.55, 0.95, grid_noise(q * 3.0, seed ^ 0x77u)) * 0.7
				+ smoothstep(0.6, 1.0, grid_noise(q * 7.0, seed ^ 0x88u)) * 0.5;
		float speck = smoothstep(0.92, 1.0, grid_noise(q * 40.0, seed ^ 0x99u)) * p.dirt.z;
		col += vec3(resp.y * p.dirt.x * (smudge + speck) * exp(-d / 0.45));
	}
	return col;
}

// How strongly each element shows for an open share `v`: nothing up to the threshold, then a
// ramp to 1 raised to the element's power, so a sliver of sun gives a faint flare and a fully open
// sun the whole flare. x glare, y starburst/streak/dirt, z ghosts/halo.
vec3 response(float v) {
	float t = clamp(p.occl.x, 0.0, 0.99);
	float x = clamp((v - t) / (1.0 - t), 0.0, 1.0);
	// A fully open sun answers exactly 1, whatever rounding the easing left.
	x = x > 0.9999 ? 1.0 : x;
	return pow(vec3(x), max(p.occl.yzw, vec3(0.01)));
}

void main() {
	ivec2 pixel = ivec2(gl_GlobalInvocationID.xy);
	ivec2 size = ivec2(p.size.xy);
	if (any(greaterThanEqual(pixel, size))) {
		return;
	}
	uint s = min(uint(p.occl2.w), SLOTS - 1u) * 2u;
	vec4 a = vis.slot[s];
	vec4 b = vis.slot[s + 1u];
	vec3 resp = response(a.y);
	if (p.sun.w <= 0.0 || max(resp.x, max(resp.y, resp.z)) <= 0.0) {
		return;
	}
	// The flare fades as the sun leaves the screen.
	vec2 ndc = p.sun.xy * 2.0 - 1.0;
	float edge = max(abs(ndc.x), abs(ndc.y));
	float on_screen = 1.0 - smoothstep(p.glare.w, p.size.z, edge);
	if (on_screen <= 0.0) {
		return;
	}
	vec2 uv = (vec2(pixel) + 0.5) / vec2(size);
	vec4 color = imageLoad(color_image, pixel);
	// The flare's source is the open part of the disc.
	vec2 anchor = p.sun.xy + b.xy * clamp(p.occl2.y, 0.0, 1.0) * p.sun.z / vec2(p.light.w, 1.0);
	color.rgb += p.light.rgb * flare(uv, anchor, resp) * on_screen;
	imageStore(color_image, pixel, color);
}

#endif

#[versions]

mask = "#define RHEO_SHAFT_MASK";
blur = "#define RHEO_SHAFT_BLUR";
composite = "#define RHEO_COMPOSITE";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo's fog and light shafts (WT-004, WI-131, WI-132; research 15 §7.3.7), run after the opaque
// geometry and the sky by RheoSkyEffect (sky/effect.rs). Not a library kernel: it has no tile
// table and works on the frame's own colour and depth. Three versions, run in this order:
//   mask:      at half resolution, how much open sky each texel shows, weighted by how near it is
//              to the sun on screen: the source of the shafts (r; geometry is 0).
//   blur:      at half resolution, three times: each texel averages the mask along its line towards
//              the sun. The last pass covers the whole way in a few taps, each earlier pass the gap
//              between two taps of the one after, so together they sample the whole line finely.
//   composite: at full resolution, two exponential height layers of fog (a broad haze and a thin
//              ground mist), integrated along the view ray in closed form, in the sky's horizon
//              colour plus a forward lobe towards the sun; then the shafts, scaled by the air in front
//              of each surface. The shafts only add light; shadowed beams through fog come with
//              the volumetric fog (WT-006). The sky (depth 0, reverse Z) keeps its own colour under
//              the shafts.

// rheo-includes: 2a5b5b46b82ff4aa
#include "include/common.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

#if defined(RHEO_COMPOSITE)
layout(rgba16f, set = 0, binding = 0) uniform restrict image2D color_image;
#else
// The half-resolution shaft texture this pass writes.
layout(rgba16f, set = 0, binding = 0) uniform restrict writeonly image2D shaft_out;
#endif
#if defined(RHEO_SHAFT_BLUR)
// The half-resolution shaft texture the pass before wrote, read with linear filtering.
layout(set = 0, binding = 1) uniform sampler2D shaft_in;
#else
layout(set = 0, binding = 1) uniform sampler2D depth_tex;
#endif
layout(set = 0, binding = 2, std430) restrict readonly buffer Params {
	vec4 cam_pos;   // xyz; w: tan of half the horizontal field of view
	vec4 cam_right; // xyz; w: tan of half the vertical field of view
	vec4 cam_up;    // xyz; w: 1 + the projection's z scale (column 2, row 2)
	vec4 cam_fwd;   // xyz; w: the projection's z offset (column 3, row 2)
	vec4 sun_dir;   // xyz towards the sun; w: how far the sun is up (0 below the horizon)
	vec4 sun_color; // rgb: the sunlight after the air; w: the sun lobe's strength
	vec4 fog_color; // rgb: the fog's colour (the sky's horizon); w: haze density per metre
	vec4 layers;    // x: mist density per metre, y: mist falloff, z: haze falloff, w: base height
	vec4 shafts;    // x: added light, y: unused, z: taps per blur pass (0 off), w: reach in screen heights
	vec4 limits;    // x: the most the fog may cover, y: width, z: height, w: unused
} p;
#if defined(RHEO_COMPOSITE)
// The finished half-resolution shafts, read with linear filtering.
layout(set = 0, binding = 3) uniform sampler2D shafts_tex;
#endif
#if defined(RHEO_SHAFT_BLUR)
layout(push_constant, std430) uniform Pass {
	vec4 pass; // x: the share of the reach this pass covers
} pc;
#endif

const float PI = 3.14159265;
const float LOBE_G = 0.6;
// The radius of the bright sky around the sun that feeds the shafts, in screen heights.
const float SHAFT_SOURCE = 0.22;
// The radius of the sun's hot core, in screen heights, and how much brighter it is.
const float SHAFT_CORE = 0.05;
const float SHAFT_CORE_GAIN = 3.0;
// How far the rays run from the sun before they fade, in screen heights.
const float SHAFT_FADE = 1.4;
// The distance over which shaft light builds up in front of a surface, metres.
const float SHAFT_AIR = 25.0;

// Where the sun is on screen (uv), and how much it is on screen (0 well off it). False when the
// shafts are off or the sun is below the horizon or behind the camera.
bool sun_on_screen(out vec2 sun_uv, out float on_screen) {
	sun_uv = vec2(0.0);
	on_screen = 0.0;
	vec3 sun = p.sun_dir.xyz;
	float ahead = dot(sun, p.cam_fwd.xyz);
	if (p.shafts.z < 1.0 || p.sun_dir.w <= 0.0 || ahead <= 0.05) {
		return false;
	}
	vec2 ndc = vec2(dot(sun, p.cam_right.xyz) / (ahead * p.cam_pos.w),
			dot(sun, p.cam_up.xyz) / (ahead * p.cam_right.w));
	sun_uv = vec2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
	on_screen = 1.0 - smoothstep(0.8, 1.6, max(abs(ndc.x), abs(ndc.y)));
	return on_screen > 0.0;
}

// Screen distances are measured in screen heights, so the source is round.
vec2 aspect() {
	return vec2(p.limits.y / p.limits.z, 1.0);
}

#if defined(RHEO_SHAFT_MASK)

void main() {
	ivec2 size = imageSize(shaft_out);
	ivec2 texel = ivec2(gl_GlobalInvocationID.xy);
	if (any(greaterThanEqual(texel, size))) {
		return;
	}
	vec2 sun_uv;
	float on_screen;
	float source = 0.0;
	if (sun_on_screen(sun_uv, on_screen)) {
		// The share of open sky among the full-resolution pixels this texel covers.
		ivec2 full = ivec2(p.limits.yz);
		float open = 0.0;
		for (int i = 0; i < 4; i++) {
			ivec2 q = min(texel * 2 + ivec2(i & 1, i >> 1), full - 1);
			open += texelFetch(depth_tex, q, 0).r <= 0.0 ? 0.25 : 0.0;
		}
		vec2 uv = (vec2(texel) + 0.5) / vec2(size);
		vec2 off = (uv - sun_uv) * aspect();
		float d2 = dot(off, off);
		source = open * (exp(-d2 / (SHAFT_SOURCE * SHAFT_SOURCE))
				+ SHAFT_CORE_GAIN * exp(-d2 / (SHAFT_CORE * SHAFT_CORE)));
	}
	imageStore(shaft_out, texel, vec4(source, 0.0, 0.0, 1.0));
}

#elif defined(RHEO_SHAFT_BLUR)

void main() {
	ivec2 size = imageSize(shaft_out);
	ivec2 texel = ivec2(gl_GlobalInvocationID.xy);
	if (any(greaterThanEqual(texel, size))) {
		return;
	}
	vec2 sun_uv;
	float on_screen;
	if (!sun_on_screen(sun_uv, on_screen)) {
		imageStore(shaft_out, texel, vec4(0.0, 0.0, 0.0, 1.0));
		return;
	}
	vec2 uv = (vec2(texel) + 0.5) / vec2(size);
	vec2 to_sun = sun_uv - uv;
	float len = length(to_sun * aspect());
	// This pass's share of the way towards the sun, at most the reach.
	vec2 span = (len > p.shafts.w ? to_sun * (p.shafts.w / len) : to_sun) * pc.pass.x;
	int taps = int(p.shafts.z);
	float sum = 0.0;
	for (int i = 0; i < taps; i++) {
		sum += textureLod(shaft_in, uv + span * (float(i) / float(taps)), 0.0).r;
	}
	imageStore(shaft_out, texel, vec4(sum / float(taps), 0.0, 0.0, 1.0));
}

#else

// The optical depth of one exponential layer along a segment of `len` metres from height `y0`
// rising `dy`: density * exp(-k (y0 - base)) * len * (1 - exp(-k dy)) / (k dy).
float layer_depth(float density, float falloff, float y0, float dy, float len) {
	float start = density * exp(-clamp(falloff * (y0 - p.layers.w), -12.0, 80.0));
	float x = falloff * dy;
	float shape = abs(x) < 1e-3 ? 1.0 - 0.5 * x : (1.0 - exp(-x)) / x;
	return start * len * shape;
}

float lobe(float c) {
	float g2 = LOBE_G * LOBE_G;
	return (1.0 - g2) / (4.0 * PI * pow(max(1.0 + g2 - 2.0 * LOBE_G * c, 1e-4), 1.5));
}

// A ray through the pixel centre `uv`; its forward component is 1.
vec3 ray_through(vec2 uv) {
	vec2 ndc = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
	return p.cam_fwd.xyz + ndc.x * p.cam_pos.w * p.cam_right.xyz + ndc.y * p.cam_right.w * p.cam_up.xyz;
}

// How far along the forward axis a reverse-Z depth lies. Godot's depth is (1 - z_ndc) / 2 of the
// camera's own projection, so the distance is B / ((1 + A) - 2 depth).
float forward_distance(float depth) {
	return p.cam_fwd.w / (p.cam_up.w - 2.0 * depth);
}

// The shafts at `uv` over `color`, with `air` the share of the light the air in front adds.
vec3 light_shafts(vec2 uv, vec3 color, float air) {
	vec2 sun_uv;
	float on_screen;
	if (!sun_on_screen(sun_uv, on_screen)) {
		return color;
	}
	float blurred = textureLod(shafts_tex, uv, 0.0).r;
	vec2 from_sun = (uv - sun_uv) * aspect();
	float fade = exp(-dot(from_sun, from_sun) / (SHAFT_FADE * SHAFT_FADE)) * on_screen * p.sun_dir.w;
	return color + p.sun_color.rgb * blurred * p.shafts.x * fade * air;
}

void main() {
	ivec2 size = ivec2(p.limits.yz);
	ivec2 pixel = ivec2(gl_GlobalInvocationID.xy);
	if (any(greaterThanEqual(pixel, size))) {
		return;
	}
	float depth = texelFetch(depth_tex, pixel, 0).r;
	vec2 sun_uv;
	float on_screen;
	// The sky takes no fog; with no shafts to add it is left untouched, saving its read and write.
	if (depth <= 0.0 && !sun_on_screen(sun_uv, on_screen)) {
		return;
	}
	vec2 uv = (vec2(pixel) + 0.5) / vec2(size);
	vec4 color = imageLoad(color_image, pixel);
	vec3 ray = ray_through(uv);
	vec3 dir = normalize(ray);
	vec3 sun = p.sun_dir.xyz;

	// Shaft light is scattered by the air between the camera and the surface: little in front of
	// a near wall, all of it in front of the sky.
	float air = 1.0;
	if (depth > 0.0) {
		vec3 end = ray * forward_distance(depth);
		float len = length(end);
		air = 1.0 - exp(-len / SHAFT_AIR);
		float y0 = p.cam_pos.y;
		float od = layer_depth(p.fog_color.w, p.layers.z, y0, end.y, len)
				+ layer_depth(p.layers.x, p.layers.y, y0, end.y, len);
		float cover = min(1.0 - exp(-od), p.limits.x);
		vec3 inscatter = p.fog_color.rgb + p.sun_color.rgb * p.sun_color.w * lobe(dot(dir, sun)) * p.sun_dir.w;
		color.rgb = rheo_lerp4(vec4(color.rgb, 0.0), vec4(inscatter, 0.0), cover).rgb;
	}

	color.rgb = light_shafts(uv, color.rgb, air);
	imageStore(color_image, pixel, color);
}

#endif

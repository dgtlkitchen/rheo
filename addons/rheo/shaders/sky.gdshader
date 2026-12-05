shader_type sky;
render_mode use_debanding;

// Rheo's sky (WT-004, WX-37): a physically based atmosphere, computed once per sky step on the
// CPU into `sky_view`, graded by the authored key-time look. At twilight the look splits into a
// warm side under the sun (afterglow) and a cool side away from it (the earth's shadow and the
// Belt of Venus). On top: the sun disc with limb darkening, flattened near the horizon; and the
// night pack (Milky Way, coloured stars, airglow, city skyglow, the moon with maria, halo and
// earthshine). RheoSky sets every uniform once per step, so the radiance refreshes then (spec
// E24). No TIME (spec E15):
// the stars twinkle from the world time in rheo_view_state, and the sun and moon are drawn where
// they are this frame (WX-41), both read only on screen, never in the radiance pass. Clouds are
// composited by WT-005.

#define RHEO_VIEW_SLOT_UNIFORM_OFF
#include "res://addons/rheo/shaders/globals.gdshaderinc"
#include "res://addons/rheo/shaders/view_slot.gdshaderinc"

// The physical sky: RGB radiance over world azimuth (u) and elevation (v, horizon at 0.5), stored
// as half floats times a gain; sky_scale is the sky's brightness divided by that gain.
uniform sampler2D sky_view : filter_linear, repeat_enable, hint_default_black;
uniform float sky_scale = 0.046875;
uniform float serial = 0.0;
// The view slot whose world time the stars read, and their twinkles per game minute.
uniform int view_slot = 0;
uniform float twinkle_rate = 6.0;

// The authored grade (atmosphere.rs).
uniform vec3 zenith_color : source_color = vec3(0.09, 0.35, 0.83);
uniform vec3 horizon_color : source_color = vec3(0.49, 0.74, 0.95);
uniform vec3 ground_color : source_color = vec3(0.42, 0.43, 0.44);
uniform vec3 glow_color : source_color = vec3(1.0, 0.91, 0.75);
uniform float glow_strength = 0.45;
uniform float grade = 0.25;
uniform float floor_amount = 0.0;

uniform vec3 sun_direction = vec3(0.0, 0.8, -0.6);
uniform vec3 sun_color : source_color = vec3(1.0, 0.94, 0.86);
uniform vec3 moon_direction = vec3(0.0, -0.8, 0.6);
uniform float moon_phase = 0.5;
uniform float moon_lit = 1.0;
uniform float night = 0.0;
uniform float belt = 0.0;
uniform vec3 belt_color : source_color = vec3(1.0, 0.72, 0.74);
uniform vec3 shadow_color : source_color = vec3(0.34, 0.4, 0.55);
uniform float twilight = 0.0;
uniform float star_rotation = 0.0;
uniform float star_strength = 0.0;
uniform float airglow = 1.0;
uniform float city_glow = 0.35;
uniform vec3 city_glow_color : source_color = vec3(1.0, 0.62, 0.32);

// The discs' angular radii, radians (RheoSky's sun_size and moon_size).
uniform float sun_radius = 0.044;
uniform float moon_radius = 0.048;

uniform vec3 tint_color : source_color = vec3(1.0);
uniform float tint_saturation = 1.0;
uniform float tint_value = 1.0;

// The pole the stars turn around: tilted 40 degrees from straight up, towards north.
const vec3 STAR_POLE = vec3(0.0, 0.766, -0.643);
// The Milky Way's plane, as its normal in the star field's own frame.
const vec3 GALAXY_NORMAL = vec3(0.47, 0.32, 0.82);

// One step of PCG's 32-bit generator with its RXS-M-XS output permutation (O'Neill 2014): the
// same family as rheo_sim's PCG32 (spec §3), written from the published description.
uint rheo_pcg(uint state) {
	uint s = state * 747796405u + 2891336453u;
	uint word = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
	return (word >> 22u) ^ word;
}

// Rheo's lattice hash: the cell holding p, its three coordinates folded into one PCG state in
// turn, scaled to [0, 1).
float rheo_hash(vec3 p) {
	ivec3 c = ivec3(floor(p));
	uint h = rheo_pcg(uint(c.x));
	h = rheo_pcg(h ^ uint(c.y));
	h = rheo_pcg(h ^ uint(c.z));
	return float(h >> 8u) / 16777216.0;
}

float value_noise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	float a = mix(mix(rheo_hash(i), rheo_hash(i + vec3(1, 0, 0)), f.x), mix(rheo_hash(i + vec3(0, 1, 0)), rheo_hash(i + vec3(1, 1, 0)), f.x), f.y);
	float b = mix(mix(rheo_hash(i + vec3(0, 0, 1)), rheo_hash(i + vec3(1, 0, 1)), f.x), mix(rheo_hash(i + vec3(0, 1, 1)), rheo_hash(i + vec3(1, 1, 1)), f.x), f.y);
	return mix(a, b, f.z);
}

float fbm(vec3 p) {
	float sum = 0.0;
	float amp = 0.5;
	for (int i = 0; i < 4; i++) {
		sum += amp * value_noise(p);
		p *= 2.03;
		amp *= 0.5;
	}
	return sum;
}

vec3 rotate_about(vec3 v, vec3 axis, float angle) {
	float c = cos(angle);
	float s = sin(angle);
	return v * c + cross(axis, v) * s + axis * dot(axis, v) * (1.0 - c);
}

float luminance(vec3 c) {
	return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

vec3 physical_sky(vec3 dir) {
	float azimuth = atan(dir.x, -dir.z) / TAU;
	float e = asin(clamp(dir.y, -1.0, 1.0));
	float v = 0.5 + 0.5 * sign(e) * sqrt(abs(e) / (PI * 0.5));
	return texture(sky_view, vec2(fract(azimuth), v)).rgb * sky_scale;
}

// How far `dir` looks away from the sun, 0..1: 1 on the side opposite it. The stepped sun, like
// sky_view, so the sky's colours change per step only (WX-41).
float away_from_sun(vec3 dir) {
	vec2 d = normalize(dir.xz + vec2(1e-5, 0.0));
	vec2 s = normalize(sun_direction.xz + vec2(1e-5, 0.0));
	return smoothstep(0.25, -0.75, dot(d, s));
}

// The sine of the earth's shadow's top above the antisolar horizon: it rises as the sun sinks.
float shadow_top() {
	return 0.03 + 0.9 * max(-sun_direction.y, 0.0);
}

vec3 authored_sky(vec3 dir, float away) {
	float h = dir.y;
	if (h < 0.0) {
		return mix(horizon_color, ground_color, smoothstep(0.0, 0.12, -h));
	}
	float up = pow(h, 0.45);
	vec3 sky = mix(horizon_color, zenith_color, up);
	if (twilight > 0.0) {
		// A bright warm horizon blended straight into a deep blue zenith turns the sky between
		// them mauve; blended by square roots, closer to how the eye sees it, the blue holds.
		vec3 r = mix(sqrt(horizon_color), sqrt(zenith_color), pow(h, 0.35));
		sky = mix(sky, r * r, twilight);
	}
	if (away > 0.0) {
		// Away from the sun at twilight: the blue-grey earth's shadow on the horizon, the Belt of
		// Venus above it, then the zenith's blue.
		float top = shadow_top();
		float belt_seen = min(belt * 2.0, 1.0);
		// Soft edges: the shadow's rim is the blurred edge of the earth's own shadow in the air.
		vec3 cool = mix(shadow_color, belt_color, smoothstep(top * 0.35, top + 0.09, h) * belt_seen);
		cool = mix(cool, zenith_color, smoothstep(top + 0.05, top + 0.45, h));
		sky = mix(sky, cool, away);
	}
	return sky;
}

// Star colours from blue-white to orange, by a per-star hash.
vec3 star_colour(float t) {
	return mix(mix(vec3(0.7, 0.8, 1.0), vec3(1.0, 0.97, 0.92), smoothstep(0.0, 0.5, t)), vec3(1.0, 0.75, 0.5), smoothstep(0.6, 1.0, t));
}

// The view slot's world time: whole seconds of the day and milliseconds (both 0 while the GPU
// driver is not running).
vec2 world_time() {
	return rheo_view_texel(view_slot, 2).yz;
}

// How far through its current cycle something is that turns `per_hour` whole times per game hour.
// The whole part is worked out in integers, so it stays exact all day, and a whole number of turns
// per hour keeps the phase running on across every hour and across midnight.
float cycle_of(uint per_hour, vec2 t) {
	uint whole = (per_hour * (uint(t.x) % 3600u)) % 3600u;
	return fract((float(whole) + float(per_hour) * t.y * 0.001) / 3600.0);
}

vec3 stars(vec3 d, vec2 t) {
	vec3 p = d * 110.0;
	vec3 cell = floor(p);
	float h = rheo_hash(cell);
	if (h < 0.965) {
		return vec3(0.0);
	}
	vec3 centre = cell + 0.5 + (vec3(rheo_hash(cell + 7.0), rheo_hash(cell + 3.0), rheo_hash(cell + 1.0)) - 0.5) * 0.6;
	float dist = length(p - centre);
	float size = mix(0.05, 0.15, rheo_hash(cell + 11.0));
	float bright = mix(0.3, 2.2, pow((h - 0.965) / 0.035, 3.0));
	// A seeded twinkle per star: its own phase and speed, driven by world time.
	uint per_hour = uint(max(twinkle_rate * 60.0 * mix(0.6, 1.4, rheo_hash(cell + 23.0)), 0.0) + 0.5);
	float phase = rheo_hash(cell + 5.0);
	float wave = 0.6 * sin(TAU * (cycle_of(per_hour, t) + phase)) + 0.4 * sin(TAU * (cycle_of(per_hour * 2u, t) + 3.0 * phase));
	bright *= (0.75 + 0.5 * rheo_hash(cell + 29.0)) * (1.0 + 0.35 * wave);
	return star_colour(rheo_hash(cell + 17.0)) * smoothstep(size, 0.0, dist) * bright;
}

vec3 milky_way(vec3 d) {
	float off = dot(d, GALAXY_NORMAL);
	float band = exp(-off * off / 0.018);
	float clouds = fbm(d * 5.0 + 3.1);
	float lanes = smoothstep(0.45, 0.7, fbm(d * 11.0 + 9.7)) * exp(-off * off / 0.004);
	float core = exp(-pow(length(d - normalize(vec3(0.3, -0.5, 0.2))), 2.0) / 0.25);
	vec3 colour = mix(vec3(0.55, 0.6, 0.8), vec3(1.0, 0.85, 0.65), core);
	return colour * band * (0.35 + 0.9 * clouds) * (1.0 - 0.7 * lanes) * (0.6 + 0.8 * core);
}

// Towards a body: on screen, where it is this frame (column `column` of the view state, WX-41);
// in the radiance pass, or while the GPU driver is not running, where the step put it.
vec3 body_direction(int column, vec3 stepped, bool on_screen) {
	if (on_screen) {
		vec4 t = rheo_view_texel(view_slot, column);
		// w is 2 once written; a missing texture reads 1 (Godot's default white).
		if (abs(t.w - 2.0) < 0.5) {
			return normalize(t.xyz);
		}
	}
	return normalize(stepped);
}

// The moon's disc towards `m`: rgb is its colour, a its coverage.
vec4 moon(vec3 dir, vec3 m) {
	float c = dot(dir, m);
	if (c < cos(moon_radius) - 0.0004) {
		return vec4(0.0);
	}
	vec3 right = normalize(cross(vec3(0.0, 1.0, 0.0), m) + vec3(1e-5, 0.0, 0.0));
	vec3 up = cross(m, right);
	vec2 uv = vec2(dot(dir, right), dot(dir, up)) / sin(moon_radius);
	float r2 = dot(uv, uv);
	float cover = smoothstep(1.0, 0.9, r2);
	vec3 n = vec3(uv, sqrt(max(1.0 - r2, 0.0)));
	// Phase 0 lights the far side (new), 0.5 the near side (full).
	float a = moon_phase * TAU;
	vec3 l = vec3(sin(a), 0.0, -cos(a));
	float lit = smoothstep(-0.05, 0.08, dot(n, l));
	float maria = smoothstep(0.42, 0.62, fbm(vec3(uv * 2.2, 4.0)));
	float albedo = mix(1.0, 0.62, maria) * (0.9 + 0.1 * value_noise(vec3(uv * 18.0, 2.0)));
	vec3 earthshine = vec3(0.05, 0.06, 0.08);
	vec3 colour = vec3(1.0, 0.98, 0.94) * albedo * (lit * 1.6 + earthshine);
	return vec4(colour, cover);
}

void sky() {
	vec3 dir = normalize(EYEDIR);
	float h = dir.y;
	vec3 sun = body_direction(RHEO_COLUMN_SUN, sun_direction, !AT_CUBEMAP_PASS);
	vec3 moon_dir = body_direction(RHEO_COLUMN_MOON, moon_direction, !AT_CUBEMAP_PASS);

	// The physical sky, its colour steered by the authored look, plus the authored floor.
	vec3 up_dir = normalize(vec3(dir.x, max(h, 0.0), dir.z));
	vec3 phys = physical_sky(up_dir);
	// At twilight the sky splits into a warm side under the sun and a cool side away from it.
	float side = away_from_sun(up_dir);
	float away = side * twilight;
	vec3 authored = authored_sky(up_dir, away);
	float lum = luminance(phys);
	if (away > 0.0) {
		// The earth's shadow is only a little darker than the belt above it.
		float above = luminance(physical_sky(normalize(vec3(dir.x, shadow_top() + 0.08, dir.z))));
		lum = mix(lum, max(lum, 0.6 * above), away);
	}
	vec3 steered = authored * (lum / max(luminance(authored), 1e-4));
	// The physical twilight sky is a dim red and mauve all round; at twilight the authored look
	// leads, most of all on the cool side, and the physical sky gives the brightness.
	float g = mix(mix(grade, max(grade, 0.8), twilight), 0.9, away);
	// After sunset the physical sky darkens fast; the authored twilight keeps a floor of light
	// until the night's own floor takes over.
	float lift = 0.35 * twilight * smoothstep(0.06, -0.03, sun_direction.y);
	vec3 col = mix(phys, steered, g) + authored * max(floor_amount, lift);

	// The authored halo around the sun and the horizon band under it, on top of the physical
	// Mie halo.
	float facing = max(dot(dir, sun), 0.0);
	float halo = pow(facing, 24.0) + 0.06 * pow(facing, 6.0);
	float band = exp(-abs(h) * mix(7.0, 12.0, twilight)) * pow(dot(dir, sun) * 0.5 + 0.5, 3.0);
	col += glow_color * glow_strength * 0.5 * (halo + band) * smoothstep(-0.25, 0.05, sun.y);

	// The afterglow: a thin line of the physical sky's own sunset red on the horizon under the
	// sun, lasting until the sun is about 11 degrees down.
	float afterglow = twilight * smoothstep(-0.19, -0.03, sun_direction.y)
			* (1.0 - smoothstep(-0.03, 0.06, sun_direction.y));
	vec3 warm = phys / max(max(phys.r, max(phys.g, phys.b)), 1e-6);
	col += warm * afterglow * exp(-max(h, 0.0) * 22.0) * pow(1.0 - side, 3.0) * 0.12;

	// The Belt of Venus: a pink band just above the earth's shadow, away from the sun.
	float top = shadow_top();
	float in_belt = smoothstep(top * 0.4, top + 0.08, h) * smoothstep(top + 0.35, top + 0.08, h);
	col += belt_color * belt * in_belt * away * 0.25;

	// Night: airglow and city skyglow just above the horizon, once the twilight has gone (the
	// sun 6 to 12 degrees down): over the twilight's colours their green and orange read as brown.
	float dark_sky = night * smoothstep(-0.1, -0.2, sun_direction.y);
	float low = exp(-max(h, 0.0) * 9.0);
	col += vec3(0.015, 0.035, 0.022) * airglow * dark_sky * low;
	col += city_glow_color * city_glow * dark_sky * exp(-max(h, 0.0) * 6.0) * 0.12;

	if (h < 0.0) {
		// Below the horizon: the horizon's haze fading slowly into the authored ground, lit by the
		// sky, so a scene's far edge melts into the haze instead of a dark band.
		vec3 ground_lit = ground_color * (0.08 + 0.6 * luminance(col));
		col = mix(col, ground_lit, smoothstep(0.0, 0.4, -h));
	}

	if (!AT_CUBEMAP_PASS && h > 0.0) {
		float above = smoothstep(0.0, 0.04, h);
		float dark = night * night;
		if (star_strength > 0.0 || dark > 0.0) {
			vec3 d = rotate_about(dir, STAR_POLE, -star_rotation * TAU);
			// Stars and the galaxy fade into the horizon's haze.
			float clear = above * smoothstep(0.0, 0.25, h);
			col += stars(d, world_time()) * star_strength * clear;
			col += milky_way(d) * 0.09 * dark * clear * (1.0 - 0.6 * moon_lit);
		}
		vec4 mo = moon(dir, moon_dir);
		// The moon's halo scales with its disc.
		float moon_c = max(dot(dir, moon_dir), 0.0);
		float moon_k = 0.0012 / (moon_radius * moon_radius);
		float halo_m = pow(moon_c, 600.0 * moon_k) * 0.4 + pow(moon_c, 40.0 * moon_k) * 0.04;
		col += vec3(0.75, 0.82, 1.0) * halo_m * moon_lit * night * above;
		col = mix(col, mo.rgb, mo.a * above);

		// The sun disc: limb darkened, flattened and reddened near the horizon.
		vec3 right = normalize(cross(vec3(0.0, 1.0, 0.0), sun) + vec3(1e-5, 0.0, 0.0));
		vec3 up = cross(sun, right);
		float flatten = mix(0.78, 1.0, smoothstep(0.0, 0.06, sun.y));
		vec2 uv = vec2(dot(dir, right), dot(dir, up) / flatten) / sin(sun_radius);
		float r2 = dot(uv, uv);
		if (dot(dir, sun) > 0.0 && r2 < 1.2) {
			float mu = sqrt(max(1.0 - r2, 0.0));
			float limb = 1.0 - 0.55 * (1.0 - mu);
			float disc = smoothstep(1.0, 0.85, r2) * limb;
			col += sun_color * disc * mix(2.0, 7.0, smoothstep(0.0, 0.25, sun.y)) * above;
		}
		// A tight corona around the disc, scaled with it.
		float corona = pow(max(dot(dir, sun), 0.0), 900.0 * 0.0004 / (sun_radius * sun_radius));
		col += sun_color * corona * 0.8 * above;
	}

	float grey = luminance(col);
	col = mix(vec3(grey), col, tint_saturation) * tint_color * tint_value;
	COLOR = max(col, vec3(0.0));
}

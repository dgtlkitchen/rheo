#[compute]
#version 450

// Cloud cost probe (WT-081): the ray-march at reduced resolution. One invocation traces one pixel
// of every k×k block of the reconstruction buffer this frame (k = 1, 2 or 4).
// Our own code (research 14 §4.1; TQ-27). Not shipped.

#include "common.glslinc"
#include "style.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 4) uniform sampler2D shadow_tex; // front, mean extinction, total depth
layout(set = 0, binding = 5) uniform sampler2D mask_tex; // 1 where the reconstruction pixel sees sky
layout(set = 0, binding = 6, rgba16f) uniform restrict writeonly image2D trace_color;
layout(set = 0, binding = 7, r32f) uniform restrict writeonly image2D trace_depth;
layout(set = 0, binding = 8, std430) restrict buffer Stats {
	uint rays;
	uint samples;
	uint noise_reads;
	uint skipped_geometry;
} stats;

vec3 g_l; // in-scattered light
float g_t; // transmittance
float g_depth_w; // transmittance-weighted distance
float g_depth_sum;
uint g_samples;

// Optical depth toward the sun from the cloud shadow map.
float shadow_od(vec3 wp) {
	vec3 rel = wp - p.shadow_origin.xyz;
	float half_extent = p.shadow_origin.w;
	vec2 uv = vec2(dot(rel, p.shadow_right.xyz), dot(rel, p.shadow_up.xyz)) / half_extent * 0.5
			+ 0.5;
	vec3 s = textureLod(shadow_tex, uv, 0.0).xyz;
	float d = -dot(rel, p.sun.xyz);
	return clamp((d - s.x) * s.y, 0.0, s.z);
}

float main_density(vec3 wp) {
	float h = (altitude(wp) - L1_BASE) / (L1_TOP - L1_BASE);
	return style_density(wp, style_bound(map_coverage(wp.xz, 1.0), h));
}

// Transmittance toward the sun from a sample.
float sun_transmittance(vec3 wp) {
	int mode = p.f_march.z;
	if (mode == LIGHT_MARCH) {
		float od = 0.0;
		float t = 0.0;
		float step_len = 60.0;
		for (int i = 0; i < p.f_march.y; i++) {
			t += step_len;
			od += main_density(wp + p.sun.xyz * (t - 0.5 * step_len)) * step_len;
			step_len *= 1.8;
		}
		return exp(-od);
	}
	float od = shadow_od(wp);
	if (mode == LIGHT_SHADOW_LOCAL) {
		od += main_density(wp + p.sun.xyz * 80.0) * 80.0;
	}
	return exp(-od);
}

void integrate(float sigma, float dt, float dist, vec3 shade) {
	float step_t = exp(-sigma * dt);
	vec3 s_int = shade * (1.0 - step_t); // energy-conserving step (Hillaire 2016)
	g_l += g_t * s_int;
	g_depth_w += dist * g_t * (1.0 - step_t);
	g_depth_sum += g_t * (1.0 - step_t);
	g_t *= step_t;
}

// Primary step count and position of step i (0..n) along a segment of length seg.
int step_count(float seg) {
	int cap = p.f_march.x;
	if (p.f_march.w == RULE_LENGTH) {
		return clamp(int(ceil(float(cap) * seg / 8000.0)), 8, cap);
	}
	return cap;
}

float step_pos(float i, float n, float seg) {
	float x = i / n;
	if (p.f_march.w == RULE_GROW) {
		x = x * (0.4 + 0.6 * x); // step length grows linearly with distance
	}
	return x * seg;
}

void march_main(vec3 o, vec3 d, float t0, float t1, float jit) {
	float seg = t1 - t0;
	int n = step_count(seg);
	float fn = float(n);
	float cos_t = dot(d, p.sun.xyz);
	bool skip = p.f_skip.x == 1;
	float threshold = p.misc.x;
	int i = 0;
	while (i < n) {
		float a = step_pos(float(i), fn, seg);
		float b = step_pos(float(i + 1), fn, seg);
		float dt = b - a;
		float dist = t0 + mix(a, b, jit);
		vec3 wp = o + d * dist;
		float h = (altitude(wp) - L1_BASE) / (L1_TOP - L1_BASE);
		float bound = style_bound(map_coverage(wp.xz, 1.0), h);
		g_samples += 1u;
		if (skip && bound <= 0.0) {
			// Empty space: no noise read, and a double step.
			i += 2;
			continue;
		}
		float sigma = style_density(wp, bound);
		if (sigma > 0.0) {
			float t_sun = sun_transmittance(wp);
			vec3 shade = style_shade(t_sun, h, cos_t, sigma * dt);
			integrate(sigma, dt, dist, shade);
			if (g_t < threshold) {
				break;
			}
		}
		i += 1;
	}
}

void march_layer2(vec3 o, vec3 d, float t0, float t1, float jit) {
	float seg = t1 - t0;
	int n = max(4, p.f_march.x / 8);
	float dt = seg / float(n);
	float cos_t = dot(d, p.sun.xyz);
	for (int i = 0; i < n; i++) {
		float dist = t0 + (float(i) + jit) * dt;
		vec3 wp = o + d * dist;
		float h = (altitude(wp) - L2_BASE) / (L2_TOP - L2_BASE);
		float bound = layer2_bound(wp, h);
		g_samples += 1u;
		if (p.f_skip.x == 1 && bound <= 0.0) {
			continue;
		}
		float sigma = layer2_density(wp, bound);
		if (sigma > 0.0) {
			integrate(sigma, dt, dist, style_shade(0.9, h, cos_t, 0.0));
		}
	}
}

void write_out(ivec2 tp, vec4 color, float depth) {
	imageStore(trace_color, tp, color);
	imageStore(trace_depth, tp, vec4(depth));
}

void main() {
	ivec2 tp = ivec2(gl_GlobalInvocationID.xy);
	ivec2 tsize = ivec2(p.sizes.zw);
	if (any(greaterThanEqual(tp, tsize))) {
		return;
	}
	int k = int(p.full.z);
	ivec2 rsize = ivec2(p.sizes.xy);
	ivec2 rp = min(tp * k + ivec2(p.misc.zw), rsize - 1);
	bool count = p.f_misc.w == 1;

	if (p.f_misc.z == 1) {
		// Geometry skip: trace only if this pixel or a neighbour sees sky (dilated by one pixel).
		float sky = 0.0;
		for (int y = -1; y <= 1; y++) {
			for (int x = -1; x <= 1; x++) {
				ivec2 q = clamp(rp + ivec2(x, y), ivec2(0), rsize - 1);
				sky = max(sky, texelFetch(mask_tex, q, 0).r);
			}
		}
		if (sky < 0.5) {
			if (count) {
				atomicAdd(stats.skipped_geometry, 1u);
			}
			write_out(tp, vec4(0.0, 0.0, 0.0, 1.0), FAR_DEPTH);
			return;
		}
	}

	vec2 uv = (vec2(rp) + 0.5) / vec2(rsize);
	vec3 d = view_dir(uv);
	vec3 o = p.cam_pos.xyz;
	if (p.f_skip.z == 1 && hits_ground(o, d)) {
		write_out(tp, vec4(0.0, 0.0, 0.0, 1.0), FAR_DEPTH);
		return;
	}

	g_l = vec3(0.0);
	g_t = 1.0;
	g_depth_w = 0.0;
	g_depth_sum = 0.0;
	g_samples = 0u;
	float jit = jitter(vec2(rp), p.full.w);

	// The camera is below the main layer: enter at its base, leave at its top.
	float t0 = sphere_exit(o, d, PLANET_R + L1_BASE);
	float t1 = min(sphere_exit(o, d, PLANET_R + L1_TOP), MAX_DIST);
	if (t0 < t1) {
		march_main(o, d, t0, t1, jit);
	}
	if (p.f_skip.w == 1 && g_t >= p.misc.x) {
		float u0 = sphere_exit(o, d, PLANET_R + L2_BASE);
		float u1 = min(sphere_exit(o, d, PLANET_R + L2_TOP), MAX_DIST);
		if (u0 < u1) {
			march_layer2(o, d, u0, u1, jit);
		}
	}

	float depth = g_depth_sum > 1e-4 ? g_depth_w / g_depth_sum : FAR_DEPTH;
	write_out(tp, vec4(g_l, g_t), depth);
	if (count) {
		atomicAdd(stats.rays, 1u);
		atomicAdd(stats.samples, g_samples);
		atomicAdd(stats.noise_reads, g_noise_reads);
	}
}

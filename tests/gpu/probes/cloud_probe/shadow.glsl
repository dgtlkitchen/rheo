#[compute]
#version 450

// Cloud cost probe (WT-081): the cloud shadow map. Each texel marches the main layer along the
// sun direction from a plane above the clouds and keeps three numbers: the distance to the first
// medium, the mean extinction behind it, and the total optical depth (research 14 §1.8, §3.3).
// Our own code (TQ-27). Not shipped.

#include "common.glslinc"
#include "style.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 9, rgba16f) uniform restrict writeonly image2D shadow_img;

const int SHADOW_STEPS = 24;
const float SHADOW_MAX = 30000.0;

void main() {
	// Refreshed in slices: this frame updates one band of rows out of shadow_up.w bands.
	int size = int(p.shadow_right.w);
	int slices = max(int(p.shadow_up.w), 1);
	int band = size / slices;
	ivec2 px = ivec2(gl_GlobalInvocationID.xy) + ivec2(0, (int(p.full.w) % slices) * band);
	if (px.x >= size || px.y >= size) {
		return;
	}
	vec2 uv = (vec2(px) + 0.5) / float(size) * 2.0 - 1.0;
	float half_extent = p.shadow_origin.w;
	vec3 o = p.shadow_origin.xyz + (uv.x * p.shadow_right.xyz + uv.y * p.shadow_up.xyz)
			* half_extent;
	vec3 d = -p.sun.xyz;

	// From above the layer: enter the top shell, leave at the base shell or out the far side.
	vec2 top = sphere_hits(o, d, PLANET_R + L1_TOP);
	vec2 base = sphere_hits(o, d, PLANET_R + L1_BASE);
	float t0 = max(top.x, 0.0);
	float t1 = base.x <= base.y ? base.x : top.y;
	t1 = min(t1, t0 + SHADOW_MAX);
	float front = 1e9;
	float last = 0.0;
	float total = 0.0;
	if (top.x <= top.y && t0 < t1) {
		float dt = (t1 - t0) / float(SHADOW_STEPS);
		for (int i = 0; i < SHADOW_STEPS; i++) {
			float t = t0 + (float(i) + 0.5) * dt;
			vec3 wp = o + d * t;
			float h = (altitude(wp) - L1_BASE) / (L1_TOP - L1_BASE);
			float bound = style_bound(map_coverage(wp.xz, 1.0), h);
			if (p.f_skip.x == 1 && bound <= 0.0) {
				continue;
			}
			float sigma = style_density(wp, bound);
			if (sigma > 0.0) {
				front = min(front, t - 0.5 * dt);
				last = t + 0.5 * dt;
				total += sigma * dt;
			}
		}
	}
	float mean = total > 0.0 ? total / max(last - front, 1.0) : 0.0;
	imageStore(shadow_img, px, vec4(min(front, 65000.0), mean, total, 1.0));
}

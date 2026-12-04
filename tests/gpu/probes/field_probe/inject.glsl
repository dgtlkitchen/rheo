#[compute]
#version 450

// Field probe (WT-031): gathers the disturbers into one input texture (spec 5.8). Every cell
// loops over all segments; nothing is scattered, so no float atomics are needed (E3).
// Output, cell-centred: r = ripple impulse, g and b = velocity push in m/s, a = dye.
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

struct Disturber {
	vec4 seg; // start x, z and end x, z in world m: the path over one step
	vec4 shape; // radius in m, ripple impulse, coupling to the flow (0 to 1), dye
};

layout(set = 0, binding = 2, std430) restrict readonly buffer Disturbers {
	Disturber d[];
} dist;
layout(set = 0, binding = 3, rgba16f) uniform restrict writeonly image2D input_img;

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	vec2 pos = (vec2(p.world.xy + c) + 0.5) * p.step.y;
	vec4 acc = vec4(0.0);
	for (int i = 0; i < p.counts.x; i++) {
		vec2 a = dist.d[i].seg.xy;
		vec2 ab = dist.d[i].seg.zw - a;
		float len2 = dot(ab, ab);
		float t = len2 > 1e-8 ? clamp(dot(pos - a, ab) / len2, 0.0, 1.0) : 0.0;
		vec2 off = pos - (a + ab * t);
		float r = dist.d[i].shape.x;
		float q = 1.0 - dot(off, off) / (r * r);
		if (q <= 0.0) {
			continue;
		}
		float w = q * q;
		acc.x += dist.d[i].shape.y * w;
		acc.yz += ab / p.step.x * dist.d[i].shape.z * w;
		acc.w += dist.d[i].shape.w * w;
	}
	imageStore(input_img, c, acc);
}

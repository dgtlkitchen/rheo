#[compute]
#version 450

// Field probe (WT-031): the divergence of the staggered velocity, per pressure cell.
// push x = pressure grid scale: 1, or 2 for half-resolution pressure (TQ-18), where a coarse
// cell takes the sum of its four fine cells (the right-hand side of the coarse stencil).
// push y = 1 writes the residual instead (divergence minus the Laplacian of the last pressure),
// which is what the warm-started filter step smooths (TQ-16).
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D vel_tex;
layout(set = 0, binding = 3) uniform sampler2D pressure_tex;
layout(set = 0, binding = 4, r32f) uniform restrict writeonly image2D dst;

layout(push_constant, std430) uniform Push {
	ivec4 pc;
};

float fine_divergence(ivec2 f) {
	vec2 own = texelFetch(vel_tex, f, 0).rg;
	ivec2 last = p.grid.xy - 1;
	float right = f.x < last.x ? texelFetch(vel_tex, f + ivec2(1, 0), 0).r : own.r;
	float top = f.y < last.y ? texelFetch(vel_tex, f + ivec2(0, 1), 0).g : own.g;
	return (right - own.r) + (top - own.g);
}

float pressure(ivec2 c, ivec2 size) {
	bool ok = all(greaterThanEqual(c, ivec2(0))) && all(lessThan(c, size));
	return ok ? texelFetch(pressure_tex, c, 0).r : 0.0;
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	ivec2 size = p.grid.xy / pc.x;
	if (any(greaterThanEqual(c, size))) {
		return;
	}
	float d;
	if (pc.x == 1) {
		d = fine_divergence(c);
	} else {
		ivec2 f = c * 2;
		d = fine_divergence(f) + fine_divergence(f + ivec2(1, 0))
				+ fine_divergence(f + ivec2(0, 1)) + fine_divergence(f + ivec2(1, 1));
	}
	if (pc.y == 1) {
		d -= pressure(c + ivec2(1, 0), size) + pressure(c - ivec2(1, 0), size)
				+ pressure(c + ivec2(0, 1), size) + pressure(c - ivec2(0, 1), size)
				- 4.0 * pressure(c, size);
	}
	imageStore(dst, c, vec4(d));
}

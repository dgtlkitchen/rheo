#[compute]
#version 450

// Field probe (WT-031): the depth half of a virtual-pipe substep, in place. A cell reads only
// its own depth and the new fluxes around it, so the write has no race, and r32f is the one
// float format every back end can read and write in the same pass. Depth never goes below 0.
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D flux_tex;
layout(set = 0, binding = 3, r32f) uniform restrict image2D depth_img;

vec4 flux(ivec2 c) {
	return inside(c) ? texelFetch(flux_tex, c, 0) : vec4(0.0);
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	vec4 own = flux(c);
	float inflow = flux(c - ivec2(1, 0)).g + flux(c + ivec2(1, 0)).r
			+ flux(c - ivec2(0, 1)).a + flux(c + ivec2(0, 1)).b;
	float depth = imageLoad(depth_img, c).r;
	depth += p.flood.y * (inflow - own.r - own.g - own.b - own.a);
	vec2 off = vec2(c) + 0.5 - p.emit.xy;
	float q = max(1.0 - dot(off, off) / (p.emit.z * p.emit.z), 0.0);
	depth += p.emit.w * q * q;
	imageStore(depth_img, c, vec4(max(depth, 0.0)));
}

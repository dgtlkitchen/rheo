#[versions]

rg16f = "#define FMT rg16f";
rg32f = "#define FMT rg32f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): one damped wave step on a 5-point stencil (spec 5.3).
// next = h + kept * (h - previous) + courant2 * laplacian + impulse, stored as (next, h).
// The caller clamps courant2 to 0.25 (a Courant number of 0.5) from dt and the cell size.
// A wall neighbour reads as the cell's own height, so waves reflect. The edge band is a sponge.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D src; // r = height, g = previous height
layout(set = 0, binding = 3) uniform sampler2D input_tex;
layout(set = 0, binding = 4, FMT) uniform restrict writeonly image2D dst;

float height(ivec2 c, float own) {
	if (wall_at(c)) {
		return own;
	}
	ivec2 s = c + p.grid.zw;
	return inside(s) ? texelFetch(src, s, 0).r : 0.0;
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	ivec2 s = c + p.grid.zw;
	vec2 own = inside(s) ? texelFetch(src, s, 0).rg : vec2(0.0);
	if (wall_at(c)) {
		imageStore(dst, c, vec4(0.0));
		return;
	}
	float lap = height(c + ivec2(1, 0), own.r) + height(c - ivec2(1, 0), own.r)
			+ height(c + ivec2(0, 1), own.r) + height(c - ivec2(0, 1), own.r) - 4.0 * own.r;
	float next = own.r + p.ripple.y * (own.r - own.g) + p.ripple.x * lap;
	next += p.ripple.z * texelFetch(input_tex, c, 0).r;
	float fade = edge_fade(c);
	imageStore(dst, c, vec4(next * fade, own.r * fade, 0.0, 0.0));
}

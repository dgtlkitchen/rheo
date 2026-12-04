#[compute]
#version 450

// Field probe (WT-031): the flux half of a virtual-pipe shallow-water substep (spec 5.3; the
// method of Mei, Decaudin and Hu 2007 with the clamps of Chentanez and Mueller 2010, written
// from the papers). Each cell has four pipes to its neighbours. A pipe's outflow grows with
// the drop of the water surface along it and never turns negative. The four outflows are then
// scaled so the cell cannot give more water than it holds. A dry cell gives nothing.
// Flux: r = to the left, g = right, b = down (-y), a = up (+y), in m^3/s.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D depth_tex;
layout(set = 0, binding = 3) uniform sampler2D flux_src;
layout(set = 0, binding = 4, rgba32f) uniform restrict writeonly image2D flux_dst;

float pipe(float kept, float surface, ivec2 n) {
	if (!inside(n) || wall_at(n)) {
		return 0.0;
	}
	float other = ground_at(n, 1).r + texelFetch(depth_tex, n, 0).r;
	return max(kept * p.flood.z + p.flood.x * (surface - other), 0.0);
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	float depth = texelFetch(depth_tex, c, 0).r;
	if (depth < p.flood.w || wall_at(c)) {
		imageStore(flux_dst, c, vec4(0.0));
		return;
	}
	float surface = ground_at(c, 1).r + depth;
	vec4 old = texelFetch(flux_src, c, 0);
	vec4 flux = vec4(
			pipe(old.r, surface, c - ivec2(1, 0)),
			pipe(old.g, surface, c + ivec2(1, 0)),
			pipe(old.b, surface, c - ivec2(0, 1)),
			pipe(old.a, surface, c + ivec2(0, 1)));
	float out_volume = (flux.r + flux.g + flux.b + flux.a) * p.flood.y;
	if (out_volume > depth) {
		flux *= depth / out_volume;
	}
	imageStore(flux_dst, c, flux);
}

#[versions]

across = "#define STAGE_DOWN 0";
down = "#define STAGE_DOWN 1";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): the measured filter step for pressure (TQ-16). Instead of sweeping,
// the residual is smoothed once along x ("across") and once along y ("down") with one wide
// filter, and the result is added to the last step's pressure, which is kept times a leak
// below one. The filter is the leading separable part of the response of a few relaxation sweeps
// to a single cell of divergence; we fit it ourselves at start-up (fit_filter.gd), from the
// idea in the published Poisson filter papers. The filter reaches across walls.
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D src_tex; // across: the residual; down: the first pass

layout(push_constant, std430) uniform Push {
	ivec4 pc; // x = pressure grid scale
};

#if STAGE_DOWN
layout(set = 0, binding = 3, r32f) uniform restrict image2D dst;
const ivec2 AXIS = ivec2(0, 1);
#else
layout(set = 0, binding = 3, r32f) uniform restrict writeonly image2D dst;
const ivec2 AXIS = ivec2(1, 0);
#endif

float source(ivec2 c, ivec2 size) {
	bool ok = all(greaterThanEqual(c, ivec2(0))) && all(lessThan(c, size));
	return ok ? texelFetch(src_tex, c, 0).r : 0.0;
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	ivec2 size = p.grid.xy / pc.x;
	if (any(greaterThanEqual(c, size))) {
		return;
	}
	float sum = tap(0) * source(c, size);
	for (int i = 1; i <= p.counts.z; i++) {
		sum += tap(i) * (source(c + AXIS * i, size) + source(c - AXIS * i, size));
	}
#if STAGE_DOWN
	sum = p.press.y * imageLoad(dst, c).r + p.press.z * sum;
#endif
	imageStore(dst, c, vec4(sum));
}

#[versions]

r32f = "#define FMT r32f";
r16f = "#define FMT r16f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): one colour of a red-black over-relaxation sweep (spec 5.3), in place.
// A red cell reads only black neighbours, so writing in place has no race. Only the cells of
// one colour are dispatched: invocation (gx, gy) is cell (2 gx + ((gy + colour) & 1), gy).
// The pressure starts from the last step's (a warm start). A wall neighbour reads as the
// cell's own pressure, which closes that face (spec 5.3.1). Beyond the window pressure is 0.
// The r16f version exists only to measure what half floats cost in convergence.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D div_tex;
layout(set = 0, binding = 3, FMT) uniform restrict image2D pressure_img;

layout(push_constant, std430) uniform Push {
	ivec4 pc; // x = colour, y = pressure grid scale
};

float neighbour(ivec2 c, ivec2 size, float own) {
	if (any(lessThan(c, ivec2(0))) || any(greaterThanEqual(c, size))) {
		return 0.0;
	}
	if (flag(FLAG_HARD_WALLS) && ground_at(c, pc.y).g > 0.5) {
		return own;
	}
	return imageLoad(pressure_img, c).r;
}

void main() {
	ivec2 g = ivec2(gl_GlobalInvocationID.xy);
	ivec2 c = ivec2(2 * g.x + ((g.y + pc.x) & 1), g.y);
	ivec2 size = p.grid.xy / pc.y;
	if (any(greaterThanEqual(c, size))) {
		return;
	}
	if (flag(FLAG_HARD_WALLS) && ground_at(c, pc.y).g > 0.5) {
		return;
	}
	float own = imageLoad(pressure_img, c).r;
	float sum = neighbour(c + ivec2(1, 0), size, own) + neighbour(c - ivec2(1, 0), size, own)
			+ neighbour(c + ivec2(0, 1), size, own) + neighbour(c - ivec2(0, 1), size, own);
	float target = 0.25 * (sum - texelFetch(div_tex, c, 0).r);
	imageStore(pressure_img, c, vec4(mix(own, target, p.press.x)));
}

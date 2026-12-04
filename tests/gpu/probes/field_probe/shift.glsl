#[versions]

rg16f = "#define FMT rg16f";
r32f = "#define FMT r32f";
rgba8 = "#define FMT rgba8";
rg32f = "#define FMT rg32f";
r16f = "#define FMT r16f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): the follow window's shift (spec 5.5). Copies a layer by a whole-cell
// offset, so marks stay fixed in the world. Cells that enter the window start empty, and
// nothing is resampled, so the shift adds no blur.
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D src;
layout(set = 0, binding = 3, FMT) uniform restrict writeonly image2D dst;

layout(push_constant, std430) uniform Push {
	ivec4 pc; // x = grid scale (1, or 2 for half-resolution pressure); z, w = the shift in cells
};

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	ivec2 size = p.grid.xy / pc.x;
	if (any(greaterThanEqual(c, size))) {
		return;
	}
	ivec2 from = c + pc.zw / pc.x;
	bool ok = all(greaterThanEqual(from, ivec2(0))) && all(lessThan(from, size));
	imageStore(dst, c, ok ? texelFetch(src, from, 0) : vec4(0.0));
}

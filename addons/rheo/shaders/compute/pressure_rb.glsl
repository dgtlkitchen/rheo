#[compute]
#version 450

// Rheo kernel "pressure_rb": one half sweep of red-black over-relaxation, in place (spec §5.3).
// Red cells and black cells are separate dispatches, so no cell reads a neighbour that the same
// dispatch writes. Each dispatch visits only its own colour (a checkerboard dispatch, half as
// wide). A wall neighbour counts as this cell's own pressure (a closed face); an open outside
// neighbour is 0. The cell mask (mask.glsl) says which is which. The pressure texture is kept
// between steps: that is the warm start.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D divergence;
layout(set = 0, binding = 2) uniform usampler2D mask;
layout(set = 0, binding = 3, r32f) uniform restrict image2D pressure;

layout(push_constant, std430) uniform Params {
	// 0 updates cells with an even x + y, 1 the odd ones.
	int parity;
	// Over-relaxation factor, between 1 and 2.
	float omega;
	int reserved0;
	int reserved1;
}
params;

void main() {
	RheoTile tile = rheo_tile();
	// A checkerboard dispatch: only this sweep's cells are visited.
	ivec2 cell = rheo_checker_cell(params.parity);
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 texel = rheo_texel(tile, cell);
	uint bits = rheo_mask(mask, tile, cell);
	if ((bits & RHEO_MASK_SOLVED) == 0u) {
		imageStore(pressure, texel, vec4(0.0));
		return;
	}
	float sum = 0.0;
	const ivec2 offsets[4] = ivec2[4](ivec2(-1, 0), ivec2(1, 0), ivec2(0, -1), ivec2(0, 1));
	for (int i = 0; i < 4; i++) {
		if ((bits & (1u << (RHEO_MASK_READ_SHIFT + i))) != 0u) {
			sum += imageLoad(pressure, rheo_texel(tile, cell + offsets[i])).r;
		}
	}
	int open = bitCount((bits >> RHEO_MASK_OPEN_SHIFT) & 15u);
	float old = imageLoad(pressure, texel).r;
	float solved = open > 0 ? (sum - rheo_fetch(divergence, tile, cell).r) / float(open) : 0.0;
	imageStore(pressure, texel, vec4(old + params.omega * (solved - old), 0.0, 0.0, 0.0));
}

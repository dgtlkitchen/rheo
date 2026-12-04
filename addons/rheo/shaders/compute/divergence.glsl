#[compute]
#version 450

// Rheo kernel "divergence": the flow out of each solved cell, from its four stored faces
// (spec §5.3.1). A wall face counts as closed. Wall and outside cells get 0. The cell mask
// (mask.glsl) says which faces are closed.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D velocity;
layout(set = 0, binding = 2) uniform usampler2D mask;
layout(set = 0, binding = 3, r32f) uniform restrict writeonly image2D target;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	float divergence = 0.0;
	uint bits = rheo_mask(mask, tile, cell);
	if ((bits & RHEO_MASK_SOLVED) != 0u) {
		vec2 here = rheo_fetch(velocity, tile, cell).rg;
		float left = (bits & RHEO_MASK_CLOSED_LEFT) != 0u ? 0.0 : here.r;
		float lower = (bits & RHEO_MASK_CLOSED_LOWER) != 0u ? 0.0 : here.g;
		float right = (bits & RHEO_MASK_CLOSED_RIGHT) != 0u ? 0.0 : rheo_fetch(velocity, tile, cell + ivec2(1, 0)).r;
		float upper = (bits & RHEO_MASK_CLOSED_UPPER) != 0u ? 0.0 : rheo_fetch(velocity, tile, cell + ivec2(0, 1)).g;
		divergence = right - left + upper - lower;
	}
	imageStore(target, rheo_texel(tile, cell), vec4(divergence, 0.0, 0.0, 0.0));
}

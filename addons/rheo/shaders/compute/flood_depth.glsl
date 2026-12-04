#[compute]
#version 450

// Rheo kernel "flood_depth": the second half of a virtual-pipe step, in place (spec §5.3). A
// cell's depth changes by what its neighbours send minus what it sends. Wall and outside cells
// hold no water. With closed edges the total volume stays the same.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D flux;
layout(set = 0, binding = 2) uniform usampler2D mask;
layout(set = 0, binding = 3, r32f) uniform restrict image2D depth;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 texel = rheo_texel(tile, cell);
	if (!rheo_has(rheo_mask(mask, tile, cell), RHEO_MASK_SOLVED)) {
		imageStore(depth, texel, vec4(0.0));
		return;
	}
	vec4 out_flow = rheo_fetch(flux, tile, cell);
	float in_flow = rheo_fetch(flux, tile, cell - ivec2(1, 0)).g + rheo_fetch(flux, tile, cell + ivec2(1, 0)).r +
			rheo_fetch(flux, tile, cell - ivec2(0, 1)).a + rheo_fetch(flux, tile, cell + ivec2(0, 1)).b;
	float water = imageLoad(depth, texel).r + in_flow - (out_flow.r + out_flow.g + out_flow.b + out_flow.a);
	imageStore(depth, texel, vec4(max(water, 0.0), 0.0, 0.0, 0.0));
}

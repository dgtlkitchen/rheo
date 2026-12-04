#[versions]

r_half = "#define RHEO_FORMAT r16f";
r_full = "#define RHEO_FORMAT r32f";
rg_half = "#define RHEO_FORMAT rg16f";
rg_full = "#define RHEO_FORMAT rg32f";
rgba_half = "#define RHEO_FORMAT rgba16f";
rgba_full = "#define RHEO_FORMAT rgba32f";
rgba8 = "#define RHEO_FORMAT rgba8";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "shift": copies a layer by an integer offset (spec §5.2 pass 2, §5.5). Cells that
// enter the window start empty. With the folded shift (TQ-31) only pressure is copied this way.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D source;
layout(set = 0, binding = 2, RHEO_FORMAT) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	int shift_x;
	int shift_y;
	int reserved0;
	int reserved1;
}
params;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 from = cell + ivec2(params.shift_x, params.shift_y);
	imageStore(target, rheo_texel(tile, cell), rheo_fetch(source, tile, from));
}

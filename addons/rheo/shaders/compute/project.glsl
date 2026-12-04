#[versions]

half = "#define RHEO_FORMAT rg16f";
full = "#define RHEO_FORMAT rg32f";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "project": subtracts the pressure gradient from the staggered velocity (spec §5.2
// pass 5). A wall face ends at 0, so nothing flows through it (spec §5.3.1). Pressure is 0 outside.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D velocity;
layout(set = 0, binding = 2) uniform sampler2D pressure;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4, RHEO_FORMAT) uniform restrict writeonly image2D target;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	uint bits = rheo_mask(mask, tile, cell);
	vec2 flow = rheo_fetch(velocity, tile, cell).rg;
	// Pressure is 0 in outside cells; a neighbour's is read only if it is solved.
	float here = (bits & RHEO_MASK_OUTSIDE) != 0u ? 0.0 : rheo_fetch(pressure, tile, cell).r;
	if ((bits & RHEO_MASK_CLOSED_LEFT) != 0u) {
		flow.r = 0.0;
	} else {
		bool read = (bits & (1u << RHEO_MASK_READ_SHIFT)) != 0u;
		flow.r -= here - (read ? rheo_fetch(pressure, tile, cell - ivec2(1, 0)).r : 0.0);
	}
	if ((bits & RHEO_MASK_CLOSED_LOWER) != 0u) {
		flow.g = 0.0;
	} else {
		bool read = (bits & (1u << (RHEO_MASK_READ_SHIFT + 2))) != 0u;
		flow.g -= here - (read ? rheo_fetch(pressure, tile, cell - ivec2(0, 1)).r : 0.0);
	}
	imageStore(target, rheo_texel(tile, cell), vec4(flow, 0.0, 0.0));
}

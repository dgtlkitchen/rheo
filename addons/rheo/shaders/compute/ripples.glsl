#[versions]

half = "#define RHEO_FORMAT rg16f";
full = "#define RHEO_FORMAT rg32f";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "ripples": one damped wave step on a 5-point stencil (spec §5.3). The layer holds
// (height, previous height). Walls reflect; an open edge reads 0 outside; a band at the edge fades
// the waves out (spec §5.5). The step's disturbers are gathered in the same pass, so the layer
// needs one pass per step. The source is last step's state, read at the cell plus the shift.
// rheo-includes: dda6fd3a5d62c5fe
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

#define RHEO_SEGMENTS_BINDING 1
#include "include/segments.glslinc"

layout(set = 0, binding = 2) uniform sampler2D source;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4, RHEO_FORMAT) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	int shift_x;
	int shift_y;
	// (wave speed * time step / cell size) squared. Clamped to 0.25, a Courant number of 0.5.
	float courant2;
	float damping;
	// Width of the fading band at the edge, in cells. 0 turns it off.
	int sponge;
	int reserved0;
	int reserved1;
	int reserved2;
}
params;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 texel = rheo_texel(tile, cell);
	uint bits = rheo_mask(mask, tile, cell);
	if (rheo_has(bits, RHEO_MASK_WALL)) {
		imageStore(target, texel, vec4(0.0));
		return;
	}
	ivec2 shift = ivec2(params.shift_x, params.shift_y);
	vec2 here = rheo_fetch(source, tile, cell + shift).rg;
	float sum = 0.0;
	const ivec2 offsets[4] = ivec2[4](ivec2(-1, 0), ivec2(1, 0), ivec2(0, -1), ivec2(0, 1));
	for (int i = 0; i < 4; i++) {
		// A wall reflects: its height counts as this cell's own.
		sum += rheo_neighbour_open(bits, i) ? rheo_fetch(source, tile, cell + offsets[i] + shift).r : here.r;
	}
	float courant2 = min(params.courant2, 0.25);
	float next = params.damping * (2.0 * here.r - here.g + courant2 * (sum - 4.0 * here.r));
	// This step's disturbers (spec §5.8), gathered in the same pass.
	next += rheo_gather(vec2(cell) + vec2(0.5)).r;
	if (params.sponge > 0) {
		int to_edge = min(min(cell.x, cell.y), min(tile.size_x - 1 - cell.x, tile.size_y - 1 - cell.y));
		float inside = min(float(to_edge) / float(params.sponge), 1.0);
		next *= 1.0 - 0.5 * (1.0 - inside) * (1.0 - inside);
	}
	imageStore(target, texel, vec4(next, here.r, 0.0, 0.0));
}

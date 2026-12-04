#[versions]

half = "#define RHEO_FORMAT r16f";
full = "#define RHEO_FORMAT r32f";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "film": one explicit step of thin-film spreading for a thick liquid (spec §5.3). The
// flow through a face grows with the cube of the height of the cell that gives, along the slope
// of height plus ground. Both cells of a face compute the same flow, and no cell gives more than
// a quarter of its height through one face, so the volume is kept and no height goes below 0.
// Nothing flows through a wall or out of the tile. The source is last step's height, read at the
// cell plus the shift.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D source;
layout(set = 0, binding = 2) uniform sampler2D ground;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4, RHEO_FORMAT) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	int shift_x;
	int shift_y;
	// Time step times the mobility constant over the cell size squared.
	float rate;
	int reserved0;
}
params;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 shift = ivec2(params.shift_x, params.shift_y);
	float height = 0.0;
	uint bits = rheo_mask(mask, tile, cell);
	if (rheo_has(bits, RHEO_MASK_SOLVED)) {
		height = rheo_fetch(source, tile, cell + shift).r;
		float surface = height + rheo_fetch(ground, tile, cell).r;
		float gained = 0.0;
		const ivec2 offsets[4] = ivec2[4](ivec2(-1, 0), ivec2(1, 0), ivec2(0, -1), ivec2(0, 1));
		for (int i = 0; i < 4; i++) {
			ivec2 neighbour = cell + offsets[i];
			if (!rheo_neighbour_solved(bits, i)) {
				continue;
			}
			float other = rheo_fetch(source, tile, neighbour + shift).r;
			float other_surface = other + rheo_fetch(ground, tile, neighbour).r;
			float giver = surface > other_surface ? height : other;
			float mobility = min(params.rate * giver * giver * giver, 0.25);
			gained += clamp(mobility * (other_surface - surface), -0.25 * height, 0.25 * other);
		}
		height = max(height + gained, 0.0);
	}
	imageStore(target, rheo_texel(tile, cell), vec4(height, 0.0, 0.0, 0.0));
}

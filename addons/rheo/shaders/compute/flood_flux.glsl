#[compute]
#version 450

// Rheo kernel "flood_flux": the outflow of a virtual-pipe shallow-water step (spec §5.3). Each
// cell has a pipe to its four neighbours; a pipe's flow grows with the drop of the water surface
// (ground plus depth) along it. The four outflows are scaled so that a cell never gives more water
// than it holds, and a cell under the dry threshold gives none. A flow is the depth, in metres,
// that leaves the cell in one step. Channels: r to -x, g to +x, b to -y, a to +y.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D depth;
layout(set = 0, binding = 2) uniform sampler2D ground;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4) uniform sampler2D source;
layout(set = 0, binding = 5, rgba32f) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	// Gravity times the time step squared over the cell size: g * dt * dt / dx, a plain number.
	// It follows from a pipe as wide and as long as a cell (area dx * dx, length dx).
	float gain;
	// What is kept of the last step's flow.
	float friction;
	// Depth below which a cell counts as dry, in metres.
	float dry;
	int reserved0;
}
params;

// The flow to neighbour i (0 to 3, at `offset`).
float outflow(RheoTile tile, ivec2 cell, uint bits, int i, ivec2 offset, float surface, float water, float last) {
	if (!rheo_neighbour_open(bits, i)) {
		return 0.0;
	}
	// Past an open edge the water falls away: the surface there is this cell's ground.
	ivec2 neighbour = cell + offset;
	float other = rheo_neighbour_solved(bits, i) ? rheo_fetch(ground, tile, neighbour).r + rheo_fetch(depth, tile, neighbour).r : surface - water;
	return max(0.0, params.friction * last + params.gain * (surface - other));
}

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	vec4 flow = vec4(0.0);
	float water = rheo_fetch(depth, tile, cell).r;
	uint bits = rheo_mask(mask, tile, cell);
	if (rheo_has(bits, RHEO_MASK_SOLVED) && water >= params.dry) {
		float surface = rheo_fetch(ground, tile, cell).r + water;
		vec4 last = rheo_fetch(source, tile, cell);
		flow.r = outflow(tile, cell, bits, 0, ivec2(-1, 0), surface, water, last.r);
		flow.g = outflow(tile, cell, bits, 1, ivec2(1, 0), surface, water, last.g);
		flow.b = outflow(tile, cell, bits, 2, ivec2(0, -1), surface, water, last.b);
		flow.a = outflow(tile, cell, bits, 3, ivec2(0, 1), surface, water, last.a);
		float total = flow.r + flow.g + flow.b + flow.a;
		if (total > water) {
			flow *= water / total;
		}
	}
	imageStore(target, rheo_texel(tile, cell), flow);
}

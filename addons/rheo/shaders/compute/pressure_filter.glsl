#[versions]

residual = "#define RHEO_RESIDUAL";
filter_x = "#define RHEO_FILTER_X";
filter_y = "#define RHEO_FILTER_Y";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "pressure_filter": the warm-started separable filter step (TQ-16), three passes.
//   residual: divergence minus the Laplacian of the last pressure (first = divergence, second =
//             last pressure).
//   filter_x: the residual filtered along x (first = residual; second is bound but not read).
//   filter_y: the last pressure times the leak, minus that result filtered along y (first = the
//             x-filtered residual, second = last pressure).
// The taps are our own fit (gpu/kernels/filter_fit.rs). The filter reaches across walls, so a tier
// that uses this step turns walls into damping masks (spec §5.3.1). No tier uses it: it is the
// last fallback of the Low tier (FQ-18).
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D first;
layout(set = 0, binding = 2) uniform sampler2D second;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4, r32f) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	// Taps on each side of the centre, at most 7.
	int radius;
	// What is kept of the last pressure, just below 1.
	float leak;
	int reserved0;
	int reserved1;
	// taps[0] is the centre; the filter is symmetric.
	float taps[8];
}
params;

float filtered(RheoTile tile, ivec2 cell, ivec2 axis) {
	float sum = params.taps[0] * rheo_fetch(first, tile, cell).r;
	for (int k = 1; k <= params.radius; k++) {
		sum += params.taps[k] * (rheo_fetch(first, tile, cell + axis * k).r + rheo_fetch(first, tile, cell - axis * k).r);
	}
	return sum;
}

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	float value = 0.0;
#if defined(RHEO_RESIDUAL)
	uint bits = rheo_mask(mask, tile, cell);
	if ((bits & RHEO_MASK_SOLVED) != 0u) {
		float here = rheo_fetch(second, tile, cell).r;
		float laplacian = 0.0;
		const ivec2 offsets[4] = ivec2[4](ivec2(-1, 0), ivec2(1, 0), ivec2(0, -1), ivec2(0, 1));
		for (int i = 0; i < 4; i++) {
			if ((bits & (1u << (RHEO_MASK_OPEN_SHIFT + i))) != 0u) {
				// An open neighbour outside the solved cells has a pressure of 0.
				bool read = (bits & (1u << (RHEO_MASK_READ_SHIFT + i))) != 0u;
				laplacian += (read ? rheo_fetch(second, tile, cell + offsets[i]).r : 0.0) - here;
			}
		}
		value = rheo_fetch(first, tile, cell).r - laplacian;
	}
#elif defined(RHEO_FILTER_X)
	value = filtered(tile, cell, ivec2(1, 0));
#else
	if (!rheo_outside(tile, cell)) {
		value = params.leak * rheo_fetch(second, tile, cell).r - filtered(tile, cell, ivec2(0, 1));
	}
#endif
	imageStore(target, rheo_texel(tile, cell), vec4(value, 0.0, 0.0, 0.0));
}

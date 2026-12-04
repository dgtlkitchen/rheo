#[versions]

rgba8 = "#define RHEO_FORMAT rgba8";
rg_half = "#define RHEO_FORMAT rg16f";
rg_full = "#define RHEO_FORMAT rg32f";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "fade": scales a layer and takes a fixed amount off, never below 0. In an 8-bit layer
// a factor just below 1 rounds back to the same value, so dye fades by the amount, with the
// factor at 1 (TQ-31). The source is last step's state, read at the cell plus the shift.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D source;
layout(set = 0, binding = 2, RHEO_FORMAT) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	int shift_x;
	int shift_y;
	float factor;
	int reserved0;
	// Taken off each channel per step.
	float amount_r;
	float amount_g;
	float amount_b;
	float amount_a;
}
params;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	vec4 value = rheo_fetch(source, tile, cell + ivec2(params.shift_x, params.shift_y));
	vec4 amount = vec4(params.amount_r, params.amount_g, params.amount_b, params.amount_a);
	imageStore(target, rheo_texel(tile, cell), max(value * params.factor - amount, vec4(0.0)));
}

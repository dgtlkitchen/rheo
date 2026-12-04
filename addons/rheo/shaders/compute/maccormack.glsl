#[versions]

half = "#define RHEO_FORMAT rg16f";
full = "#define RHEO_FORMAT rg32f";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "maccormack": the MacCormack correction of the velocity's advection, on the tiers
// that have it (spec §5.3). The first pass is "advect" with no force and no damping. This pass
// carries that result forward again, takes half the difference to the old value as the error of
// the first pass, and clamps the corrected value to the range of the four old values the first
// pass read, so it cannot overshoot. Where a trace meets a wall, the first pass's value stays.
// The force, the damping and the step's disturbers are added here; the first pass runs with an
// empty segment buffer.
// rheo-includes: 2506d695fec06c2d
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;
#include "include/forces.glslinc"
#define RHEO_SEGMENTS_BINDING 1
#include "include/segments.glslinc"

layout(set = 0, binding = 2) uniform sampler2D source;
layout(set = 0, binding = 3) uniform sampler2D advected;
layout(set = 0, binding = 4) uniform usampler2D mask;
layout(set = 0, binding = 5) uniform sampler2D ground;
layout(set = 0, binding = 6) uniform sampler2D density;
layout(set = 0, binding = 7, RHEO_FORMAT) uniform restrict writeonly image2D target;

layout(push_constant, std430) uniform Params {
	int shift_x;
	int shift_y;
	// Time step over cell size, in s/m: a velocity in m/s times this is cells per step.
	float dt_over_dx;
	// What is kept of the velocity per step.
	float damping;
	// Downhill pull (TQ-18): gravity times the time step over the cell size. 0 turns it off.
	float downhill;
	// The shift of the dye the downhill pull reads. The dye is last step's state until the
	// scalar passes run, also when the velocity was already shifted by an earlier pass.
	int density_shift_x;
	int density_shift_y;
	// Scalar versions only: what is kept of the layer per step, and what is then taken off each
	// channel, never below 0 (the fade of TQ-31).
	float fade_factor;
	float fade_r;
	float fade_g;
	float fade_b;
	float fade_a;
}
params;

// The smallest and largest of the four texels around a texel-space position.
vec2 range_x(RheoTile tile, vec2 position) {
	ivec2 i = ivec2(floor(position - vec2(0.5)));
	float a = rheo_fetch(source, tile, i).r;
	float b = rheo_fetch(source, tile, i + ivec2(1, 0)).r;
	float c = rheo_fetch(source, tile, i + ivec2(0, 1)).r;
	float d = rheo_fetch(source, tile, i + ivec2(1, 1)).r;
	return vec2(min(min(a, b), min(c, d)), max(max(a, b), max(c, d)));
}

vec2 range_y(RheoTile tile, vec2 position) {
	ivec2 i = ivec2(floor(position - vec2(0.5)));
	float a = rheo_fetch(source, tile, i).g;
	float b = rheo_fetch(source, tile, i + ivec2(1, 0)).g;
	float c = rheo_fetch(source, tile, i + ivec2(0, 1)).g;
	float d = rheo_fetch(source, tile, i + ivec2(1, 1)).g;
	return vec2(min(min(a, b), min(c, d)), max(max(a, b), max(c, d)));
}

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 shift = ivec2(params.shift_x, params.shift_y);
	ivec2 density_shift = ivec2(params.density_shift_x, params.density_shift_y);
	vec2 first = rheo_fetch(advected, tile, cell).rg;
	vec2 flow = vec2(0.0);
	uint bits = rheo_mask(mask, tile, cell);
	bool open_x = !rheo_has(bits, RHEO_MASK_CLOSED_LEFT);
	bool open_y = !rheo_has(bits, RHEO_MASK_CLOSED_LOWER);
	if (open_x) {
		vec2 at = vec2(cell) + vec2(0.0, 0.5);
		// The x component on its own face is a texel: one fetch gives the bilinear sample exactly.
		vec2 carried = vec2(rheo_fetch(source, tile, cell + shift).r, rheo_velocity_y(source, tile, at + vec2(shift)));
		vec2 back = at - carried * params.dt_over_dx;
		vec2 ahead = at + carried * params.dt_over_dx;
		flow.r = first.r;
		if (!rheo_is_wall(mask, tile, ivec2(floor(back))) && !rheo_is_wall(mask, tile, ivec2(floor(ahead)))) {
			float returned = rheo_velocity_x(advected, tile, ahead);
			vec2 range = range_x(tile, back + vec2(shift) + vec2(0.5, 0.0));
			flow.r = clamp(first.r + 0.5 * (carried.x - returned), range.x, range.y);
		}
		flow.r += rheo_downhill(ground, density, tile, cell, ivec2(1, 0), density_shift, params.downhill);
		flow.r = flow.r * params.damping;
	}
	if (open_y) {
		vec2 at = vec2(cell) + vec2(0.5, 0.0);
		vec2 carried = vec2(rheo_velocity_x(source, tile, at + vec2(shift)), rheo_fetch(source, tile, cell + shift).g);
		vec2 back = at - carried * params.dt_over_dx;
		vec2 ahead = at + carried * params.dt_over_dx;
		flow.g = first.g;
		if (!rheo_is_wall(mask, tile, ivec2(floor(back))) && !rheo_is_wall(mask, tile, ivec2(floor(ahead)))) {
			float returned = rheo_velocity_y(advected, tile, ahead);
			vec2 range = range_y(tile, back + vec2(shift) + vec2(0.0, 0.5));
			flow.g = clamp(first.g + 0.5 * (carried.y - returned), range.x, range.y);
		}
		flow.g += rheo_downhill(ground, density, tile, cell, ivec2(0, 1), density_shift, params.downhill);
		flow.g = flow.g * params.damping;
	}
	// The step's disturbers, both faces in one loop. A wall face stays closed.
	vec2 gathered = rheo_gather_faces(cell);
	if (open_x) {
		flow.r += gathered.x;
	}
	if (open_y) {
		flow.g += gathered.y;
	}
	imageStore(target, rheo_texel(tile, cell), vec4(flow, 0.0, 0.0));
}

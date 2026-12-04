#[versions]

velocity_half = "#define RHEO_VELOCITY\n#define RHEO_FORMAT rg16f";
velocity_full = "#define RHEO_VELOCITY\n#define RHEO_FORMAT rg32f";
scalar_rgba8 = "#define RHEO_FORMAT rgba8";
scalar_rg_half = "#define RHEO_FORMAT rg16f";
scalar_rg_full = "#define RHEO_FORMAT rg32f";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "advect": semi-Lagrangian advection (spec §5.3). Each value is traced back along the
// flow and read there, which is stable at any time step. A trace never reads from a wall cell: it
// keeps the value it started from.
//   velocity_*: the staggered velocity carries itself, then the downhill force and the damping are
//               added. The source is last step's velocity, read at the position plus the shift.
//   scalar_*:   a cell-centred layer (dye, foam, gas) is carried by this step's velocity, then
//               faded. The source is last step's layer, read at the position plus the shift.
// Each version also gathers the step's disturbers (spec §5.8) in the same pass, so a layer needs
// one pass per step where a separate inject pass and a separate fade pass would make three.
// rheo-includes: 2506d695fec06c2d
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;
#include "include/forces.glslinc"
#define RHEO_SEGMENTS_BINDING 1
#include "include/segments.glslinc"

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

#if defined(RHEO_VELOCITY)

layout(set = 0, binding = 2) uniform sampler2D source;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4) uniform sampler2D ground;
layout(set = 0, binding = 5) uniform sampler2D density;
layout(set = 0, binding = 6, RHEO_FORMAT) uniform restrict writeonly image2D target;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	ivec2 shift = ivec2(params.shift_x, params.shift_y);
	ivec2 density_shift = ivec2(params.density_shift_x, params.density_shift_y);
	vec2 flow = vec2(0.0);
	uint bits = rheo_mask(mask, tile, cell);
	bool open_x = !rheo_has(bits, RHEO_MASK_CLOSED_LEFT);
	bool open_y = !rheo_has(bits, RHEO_MASK_CLOSED_LOWER);
	if (open_x) {
		vec2 at = vec2(cell) + vec2(0.0, 0.5);
		// The x component on its own face is a texel: one fetch gives the bilinear sample exactly.
		vec2 carried = vec2(rheo_fetch(source, tile, cell + shift).r, rheo_velocity_y(source, tile, at + vec2(shift)));
		vec2 back = at - carried * params.dt_over_dx;
		flow.r = rheo_is_wall(mask, tile, ivec2(floor(back))) ? carried.x : rheo_velocity_x(source, tile, back + vec2(shift));
		flow.r += rheo_downhill(ground, density, tile, cell, ivec2(1, 0), density_shift, params.downhill);
		flow.r = flow.r * params.damping;
	}
	if (open_y) {
		vec2 at = vec2(cell) + vec2(0.5, 0.0);
		vec2 carried = vec2(rheo_velocity_x(source, tile, at + vec2(shift)), rheo_fetch(source, tile, cell + shift).g);
		vec2 back = at - carried * params.dt_over_dx;
		flow.g = rheo_is_wall(mask, tile, ivec2(floor(back))) ? carried.y : rheo_velocity_y(source, tile, back + vec2(shift));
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

#else

layout(set = 0, binding = 2) uniform sampler2D source;
layout(set = 0, binding = 3) uniform usampler2D mask;
layout(set = 0, binding = 4) uniform sampler2D velocity;
layout(set = 0, binding = 5, RHEO_FORMAT) uniform restrict writeonly image2D target;

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	vec4 value = vec4(0.0);
	if (!rheo_has(rheo_mask(mask, tile, cell), RHEO_MASK_WALL)) {
		vec2 shift = vec2(params.shift_x, params.shift_y);
		vec2 at = vec2(cell) + vec2(0.5);
		vec2 back = at - rheo_velocity_centre(velocity, tile, cell) * params.dt_over_dx;
		vec2 from = rheo_is_wall(mask, tile, ivec2(floor(back))) ? at : back;
		value = rheo_bilinear(source, tile, from + shift) + rheo_gather(at);
		vec4 amount = vec4(params.fade_r, params.fade_g, params.fade_b, params.fade_a);
		value = max(value * params.fade_factor - amount, vec4(0.0));
	}
	imageStore(target, rheo_texel(tile, cell), value);
}

#endif

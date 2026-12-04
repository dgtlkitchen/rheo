#[versions]

ripples_half = "#define RHEO_RIPPLES\n#define RHEO_FORMAT rg16f";
ripples_full = "#define RHEO_RIPPLES\n#define RHEO_FORMAT rg32f";
velocity_half = "#define RHEO_VELOCITY\n#define RHEO_FORMAT rg16f";
velocity_full = "#define RHEO_VELOCITY\n#define RHEO_FORMAT rg32f";
scalar = "#define RHEO_SCALAR\n#define RHEO_FORMAT rgba8";

#[compute]
#version 450

#VERSION_DEFINES

// Rheo kernel "inject": a gather splat on its own (spec §5.2 pass 3, §5.8), for a layer that has
// no pass of its own to fold it into. Ripples, velocity and scalars gather in their own pass
// (ripples.glsl, advect.glsl, maccormack.glsl). The source is last step's state, read at the cell
// plus the shift.
// rheo-includes: dda6fd3a5d62c5fe
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

#define RHEO_SEGMENTS_BINDING 1
#include "include/segments.glslinc"

layout(set = 0, binding = 2) uniform sampler2D source;
layout(set = 0, binding = 3, RHEO_FORMAT) uniform restrict writeonly image2D target;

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
	vec4 value = rheo_fetch(source, tile, cell + ivec2(params.shift_x, params.shift_y));
#if defined(RHEO_VELOCITY)
	value.rg += rheo_gather_faces(cell);
#elif defined(RHEO_RIPPLES)
	value.r += rheo_gather(vec2(cell) + vec2(0.5)).r;
#else
	value += rheo_gather(vec2(cell) + vec2(0.5));
#endif
#if defined(RHEO_SCALAR)
	value = clamp(value, vec4(0.0), vec4(1.0));
#endif
	imageStore(target, rheo_texel(tile, cell), value);
}

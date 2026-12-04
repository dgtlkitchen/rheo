#[versions]

rg16f = "#define FMT rg16f";
rg32f = "#define FMT rg32f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): semi-Lagrangian advection of the staggered velocity (spec 5.3), then
// the forces and the walls. Each face traces back along the velocity at its own position and
// takes the old value found there. A trace that ends in a wall cell is not followed.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D vel_src; // linear
layout(set = 0, binding = 3) uniform sampler2D input_tex; // linear
layout(set = 0, binding = 4) uniform sampler2D scal_tex; // linear
layout(set = 0, binding = 5, FMT) uniform restrict writeonly image2D dst;

#include "forces.glslinc"

// One velocity component at a grid position (cell units, this step's window frame). The name
// avoids "component": native Metal has its own `metal::component` and rejects the kernel.
float velocity_part(vec2 x, int axis) {
	vec2 xs = x + vec2(p.grid.zw);
	vec2 offset = axis == 0 ? vec2(0.5, 0.0) : vec2(0.0, 0.5);
	return pick(texture(vel_src, (xs + offset) / vec2(p.grid.xy)).rg, axis) * in_window(xs);
}

float advect_face(ivec2 c, int axis) {
	vec2 x = vec2(c) + (axis == 0 ? vec2(0.0, 0.5) : vec2(0.5, 0.0));
	vec2 vel = vec2(velocity_part(x, 0), velocity_part(x, 1));
	vec2 back = x - vel * p.step.x * p.step.z;
	if (wall_at(ivec2(floor(back)))) {
		back = x;
	}
	float value = velocity_part(back, axis) * p.flow.x;
	if (!flag(FLAG_FORCES_LATER)) {
		value += face_force(x, c, axis);
	}
	return face_walls(value, c, axis);
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	imageStore(dst, c, vec4(advect_face(c, 0), advect_face(c, 1), 0.0, 0.0));
}

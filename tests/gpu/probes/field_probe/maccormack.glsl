#[versions]

rg16f = "#define FMT rg16f";
rg32f = "#define FMT rg32f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): the MacCormack correction of High and up (spec 5.3). `hat_tex` is the
// semi-Lagrangian result. This pass traces it forward again, takes half of the error against
// the old field, and clamps the corrected value to the old values around the traced-back
// point, which keeps it bounded. Forces and walls come last.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D old_tex; // linear; still in the last window frame
layout(set = 0, binding = 3) uniform sampler2D input_tex;
layout(set = 0, binding = 4) uniform sampler2D scal_tex;
layout(set = 0, binding = 5) uniform sampler2D hat_tex; // linear
layout(set = 0, binding = 6, FMT) uniform restrict writeonly image2D dst;

#include "forces.glslinc"

float hat(vec2 x, int axis) {
	vec2 offset = axis == 0 ? vec2(0.5, 0.0) : vec2(0.0, 0.5);
	return pick(texture(hat_tex, (x + offset) / vec2(p.grid.xy)).rg, axis) * in_window(x);
}

float correct_face(ivec2 c, int axis) {
	vec2 x = vec2(c) + (axis == 0 ? vec2(0.0, 0.5) : vec2(0.5, 0.0));
	vec2 offset = axis == 0 ? vec2(0.5, 0.0) : vec2(0.0, 0.5);
	vec2 inv = 1.0 / vec2(p.grid.xy);
	vec2 vel = vec2(hat(x, 0), hat(x, 1));
	vec2 travel = vel * p.step.x * p.step.z;
	float own_hat = pick(texelFetch(hat_tex, c, 0).rg, axis);
	ivec2 s = c + p.grid.zw;
	float old = inside(s) ? pick(texelFetch(old_tex, s, 0).rg, axis) : 0.0;
	float value = own_hat + 0.5 * (old * p.flow.x - hat(x + travel, axis));
	vec2 back = x - travel + vec2(p.grid.zw);
	vec4 around = axis == 0
			? textureGather(old_tex, (back + offset) * inv, 0)
			: textureGather(old_tex, (back + offset) * inv, 1);
	float low = min(min(around.x, around.y), min(around.z, around.w));
	float high = max(max(around.x, around.y), max(around.z, around.w));
	value = clamp(value, low, high) * in_window(back);
	return face_walls(value + face_force(x, c, axis), c, axis);
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	imageStore(dst, c, vec4(correct_face(c, 0), correct_face(c, 1), 0.0, 0.0));
}

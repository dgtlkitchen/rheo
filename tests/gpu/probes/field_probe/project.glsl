#[versions]

rg16f = "#define FMT rg16f";
rg32f = "#define FMT rg32f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): subtracts the pressure gradient from the staggered velocity, in the
// same step as the solve (spec 5.3.1). A face next to a wall cell is closed. With
// half-resolution pressure (push x = 2) the coarse pressure is read with linear filtering.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D vel_tex;
layout(set = 0, binding = 3) uniform sampler2D pressure_tex; // linear
layout(set = 0, binding = 4, FMT) uniform restrict writeonly image2D dst;

layout(push_constant, std430) uniform Push {
	ivec4 pc;
};

float pressure(ivec2 f) {
	if (!inside(f)) {
		return 0.0;
	}
	if (pc.x == 1) {
		return texelFetch(pressure_tex, f, 0).r;
	}
	return texture(pressure_tex, (vec2(f) + 0.5) / vec2(p.grid.xy)).r;
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	vec2 v = texelFetch(vel_tex, c, 0).rg;
	float own = pressure(c);
	v.r -= own - pressure(c - ivec2(1, 0));
	v.g -= own - pressure(c - ivec2(0, 1));
	if (flag(FLAG_HARD_WALLS)) {
		bool here = wall_at(c);
		if (here || wall_at(c - ivec2(1, 0))) {
			v.r = 0.0;
		}
		if (here || wall_at(c - ivec2(0, 1))) {
			v.g = 0.0;
		}
	}
	imageStore(dst, c, vec4(v, 0.0, 0.0));
}

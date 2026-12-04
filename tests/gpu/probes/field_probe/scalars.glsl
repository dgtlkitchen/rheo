#[versions]

dye = "#define GAS 0\n#define FMT rgba8";
gas_rg16f = "#define GAS 1\n#define FMT rg16f";
gas_rg32f = "#define GAS 1\n#define FMT rg32f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): semi-Lagrangian advection of the cell-centred scalars (spec 5.2 pass 6).
// "dye": r = dye, g = foam, b = spare, a = density, each kept by a rate per step, fed by the
// input texture, with foam made where the flow is fast.
// "gas": r = density, g = temperature, with their own rates and one round emitter.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D vel_tex; // linear; already this step's result
layout(set = 0, binding = 3) uniform sampler2D src; // linear; still in the last window frame
layout(set = 0, binding = 4) uniform sampler2D input_tex;
layout(set = 0, binding = 5, FMT) uniform restrict writeonly image2D dst;

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	if (wall_at(c) && (flag(FLAG_HARD_WALLS) || flag(FLAG_WALL_MASK))) {
		imageStore(dst, c, vec4(0.0));
		return;
	}
	vec2 inv = 1.0 / vec2(p.grid.xy);
	vec2 x = vec2(c) + 0.5;
	vec2 vel = vec2(
			texture(vel_tex, (x + vec2(0.5, 0.0)) * inv).r,
			texture(vel_tex, (x + vec2(0.0, 0.5)) * inv).g);
	vec2 back = x - vel * p.step.x * p.step.z;
	if (wall_at(ivec2(floor(back)))) {
		back = x;
	}
	vec2 xs = back + vec2(p.grid.zw);
	vec4 value = texture(src, xs * inv) * in_window(xs);
#if GAS
	vec2 off = x - p.emit.xy;
	float q = max(1.0 - dot(off, off) / (p.emit.z * p.emit.z), 0.0);
	value.rg = value.rg * p.gas.zw + p.emit.w * q * q;
#else
	vec4 inputs = texelFetch(input_tex, c, 0);
	value *= p.flow.y;
	value.r += inputs.a;
	value.a += inputs.a;
	value.g += 0.02 * max(length(vel) - 1.0, 0.0);
#endif
	imageStore(dst, c, value);
}

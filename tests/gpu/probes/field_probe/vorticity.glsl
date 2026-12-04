#[versions]

curl = "#define STAGE_CURL 1";
apply_rg16f = "#define STAGE_CURL 0\n#define FMT rg16f";
apply_rg32f = "#define STAGE_CURL 0\n#define FMT rg32f";

#[compute]
#version 450

VERSION_DEFINES

// Field probe (WT-031): vorticity confinement for High and up (spec 5.2 pass 5), in two stages.
// Stage "curl" writes the curl at cell corners: texel (i, j) is the lower left corner of cell
// (i, j). Stage "apply" pushes each face along the gradient of the curl's size, times the curl.
// The gradient is not normalised: this is the cost of the pass, not a tuned look.
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D vel_tex;

#if STAGE_CURL
layout(set = 0, binding = 3, r32f) uniform restrict writeonly image2D dst;

vec2 vel(ivec2 c) {
	return inside(c) ? texelFetch(vel_tex, c, 0).rg : vec2(0.0);
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	vec2 own = vel(c);
	float w = (own.g - vel(c - ivec2(1, 0)).g) - (own.r - vel(c - ivec2(0, 1)).r);
	imageStore(dst, c, vec4(w));
}
#else
layout(set = 0, binding = 3) uniform sampler2D curl_tex;
layout(set = 0, binding = 4, FMT) uniform restrict writeonly image2D dst;

float curl(ivec2 c) {
	return inside(c) ? texelFetch(curl_tex, c, 0).r : 0.0;
}

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	vec2 v = texelFetch(vel_tex, c, 0).rg;
	float w00 = curl(c);
	float w01 = curl(c + ivec2(0, 1));
	float w10 = curl(c + ivec2(1, 0));
	float gain = p.press.w * p.step.x;
	// u face between corners (i, j) and (i, j + 1); v face between (i, j) and (i + 1, j).
	v.r += gain * (abs(w01) - abs(w00)) * 0.5 * (w00 + w01);
	v.g -= gain * (abs(w10) - abs(w00)) * 0.5 * (w00 + w10);
	imageStore(dst, c, vec4(v, 0.0, 0.0));
}
#endif

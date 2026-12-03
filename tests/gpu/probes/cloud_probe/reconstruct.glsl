#[compute]
#version 450

// Cloud cost probe (WT-081): rebuild the reconstruction buffer from this frame's sparse trace and
// the reprojected history. Camera reprojection only; history is clamped to the neighbourhood of
// the new samples and blended (research 14 §3.4, part one). Our own code (TQ-27). Not shipped.

#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 12) uniform sampler2D trace_color_tex;
layout(set = 0, binding = 13) uniform sampler2D trace_depth_tex;
layout(set = 0, binding = 14) uniform sampler2D history_prev;
layout(set = 0, binding = 15, rgba16f) uniform restrict writeonly image2D history_cur;
layout(set = 0, binding = 16, rgba16f) uniform restrict writeonly image2D output_img;

void main() {
	ivec2 rp = ivec2(gl_GlobalInvocationID.xy);
	ivec2 rsize = ivec2(p.sizes.xy);
	if (any(greaterThanEqual(rp, rsize))) {
		return;
	}
	int k = int(p.full.z);
	ivec2 tsize = ivec2(p.sizes.zw);
	ivec2 tp = min(rp / k, tsize - 1);
	bool fresh = (rp - tp * k) == ivec2(p.misc.zw);
	vec2 uv = (vec2(rp) + 0.5) / vec2(rsize);

	// The new samples around this pixel bound what the history may hold.
	vec4 lo = vec4(1e9);
	vec4 hi = vec4(-1e9);
	for (int y = -1; y <= 1; y++) {
		for (int x = -1; x <= 1; x++) {
			vec4 s = texelFetch(trace_color_tex, clamp(tp + ivec2(x, y), ivec2(0), tsize - 1), 0);
			lo = min(lo, s);
			hi = max(hi, s);
		}
	}
	vec4 upsampled = textureLod(trace_color_tex, uv, 0.0);
	vec4 newest = fresh ? texelFetch(trace_color_tex, tp, 0) : upsampled;

	float depth = textureLod(trace_depth_tex, uv, 0.0).r;
	vec3 wp = p.cam_pos.xyz + view_dir(uv) * depth;
	vec3 prev = previous_uv(wp);
	bool valid = prev.z > 0.0 && all(greaterThanEqual(prev.xy, vec2(0.0)))
			&& all(lessThanEqual(prev.xy, vec2(1.0))) && p.full.w > 0.0;

	vec4 result = newest;
	if (valid) {
		vec4 history = clamp(textureLod(history_prev, prev.xy, 0.0), lo, hi);
		result = mix(history, newest, fresh ? 0.5 : 0.08);
	}
	imageStore(history_cur, rp, result);
	imageStore(output_img, rp, result);
}

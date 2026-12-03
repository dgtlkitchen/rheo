#[compute]
#version 450

// Cloud cost probe (WT-081): which reconstruction pixels see any sky. A pixel sees sky if any
// full-resolution depth texel in its footprint is at the far plane (reverse Z: depth 0).
// The trace dilates this mask by one pixel (research 14 §3.1). Our own code (TQ-27).

#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 10) uniform sampler2D depth_tex;
layout(set = 0, binding = 11, r8) uniform restrict writeonly image2D mask_img;

void main() {
	ivec2 rp = ivec2(gl_GlobalInvocationID.xy);
	ivec2 rsize = ivec2(p.sizes.xy);
	if (any(greaterThanEqual(rp, rsize))) {
		return;
	}
	ivec2 full = ivec2(p.full.xy);
	ivec2 f = max(full / rsize, ivec2(1));
	float sky = 0.0;
	for (int y = 0; y < f.y; y++) {
		for (int x = 0; x < f.x; x++) {
			ivec2 q = min(rp * f + ivec2(x, y), full - 1);
			if (texelFetch(depth_tex, q, 0).r <= 0.0) {
				sky = 1.0;
			}
		}
	}
	imageStore(mask_img, rp, vec4(sky));
}

#[compute]
#version 450

// Field probe (WT-031): the publish pass (spec 5.2 pass 10). Copies what readers need into
// two textures that never change their RID: height, last height and the cell-centred velocity
// in one, the dye in the other. Readers blend the two heights by the step fraction (spec 5.7).
#include "common.glslinc"

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 2) uniform sampler2D ripple_tex;
layout(set = 0, binding = 3) uniform sampler2D vel_tex;
layout(set = 0, binding = 4) uniform sampler2D dye_tex;
layout(set = 0, binding = 5, rgba16f) uniform restrict writeonly image2D pub_img;
layout(set = 0, binding = 6, rgba8) uniform restrict writeonly image2D dye_img;

void main() {
	ivec2 c = ivec2(gl_GlobalInvocationID.xy);
	if (!inside(c)) {
		return;
	}
	vec2 own = texelFetch(vel_tex, c, 0).rg;
	ivec2 last = p.grid.xy - 1;
	float right = c.x < last.x ? texelFetch(vel_tex, c + ivec2(1, 0), 0).r : own.r;
	float top = c.y < last.y ? texelFetch(vel_tex, c + ivec2(0, 1), 0).g : own.g;
	vec2 heights = texelFetch(ripple_tex, c, 0).rg;
	imageStore(pub_img, c, vec4(heights, 0.5 * (own.r + right), 0.5 * (own.g + top)));
	imageStore(dye_img, c, texelFetch(dye_tex, c, 0));
}

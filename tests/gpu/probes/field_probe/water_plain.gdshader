// Field probe (WT-031): reader 1 without refraction: the same water surface as water.gdshader,
// but it reads neither the screen texture nor the depth texture, so Godot makes no screen copy.
// It shows what refraction costs (`refract=0`). Not shipped.
shader_type spatial;
render_mode blend_mix, cull_back, depth_draw_never;

#include "field_read.gdshaderinc"

// A flood patch: depth in r, drawn over its own ground (optional; zero size turns it off).
uniform sampler2D flood_depth : filter_linear, repeat_disable;
uniform vec4 flood_rect = vec4(0.0); // world x, z of the corner; 1 / width; on (1) or off (0)

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 xz = world_pos.xz;
	vec3 n = field_normal(xz, 0.12);
	float flood = 0.0;
	if (flood_rect.w > 0.5) {
		vec2 uv = (xz - flood_rect.xy) * flood_rect.z;
		float inside = float(all(greaterThan(uv, vec2(0.0))) && all(lessThan(uv, vec2(1.0))));
		flood = texture(flood_depth, uv).r * inside;
	}
	vec4 dye = field_dye_at(xz);
	float thickness = clamp(0.5 + flood * 4.0, 0.0, 1.0);
	vec3 behind = vec3(0.35, 0.4, 0.42) + n.xzx * 0.05;
	vec3 tint = mix(vec3(0.55, 0.75, 0.8), vec3(0.08, 0.25, 0.3), thickness);
	tint = mix(tint, vec3(0.6, 0.05, 0.04), clamp(dye.r * 2.0, 0.0, 1.0));
	ALBEDO = mix(behind * tint, vec3(0.92), clamp(dye.g * 3.0, 0.0, 1.0));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	ROUGHNESS = 0.06;
	METALLIC = 0.0;
	SPECULAR = 0.6;
	ALPHA = 0.85;
}

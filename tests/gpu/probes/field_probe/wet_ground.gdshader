// Field probe (WT-031): reader 2, an opaque wet-ground material. The field's ripples bend the
// normal and the dye stains the surface where the ground is wet. It measures what a field
// reader costs in the opaque pass; it is not the look (WT-063). Not shipped.
shader_type spatial;
render_mode cull_back;

#include "field_read.gdshaderinc"

uniform float wetness = 0.7;

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 xz = world_pos.xz;
	vec2 tile = floor(xz * 0.5);
	float check = mod(tile.x + tile.y, 2.0);
	float puddle = smoothstep(0.35, 0.65, 0.5 + 0.5 * sin(xz.x * 0.21) * sin(xz.y * 0.17)) * wetness;
	vec3 n = mix(vec3(0.0, 1.0, 0.0), field_normal(xz, 0.12), puddle);
	vec4 dye = field_dye_at(xz);
	vec3 base = mix(vec3(0.22, 0.22, 0.24), vec3(0.28, 0.28, 0.3), check);
	base = mix(base, vec3(0.5, 0.04, 0.03), clamp(dye.r * 2.0, 0.0, 1.0));
	ALBEDO = base * mix(1.0, 0.55, puddle);
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	ROUGHNESS = mix(0.85, 0.08, puddle);
	SPECULAR = 0.5;
}

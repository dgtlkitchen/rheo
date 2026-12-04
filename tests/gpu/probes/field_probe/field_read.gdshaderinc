// Field probe (WT-031): how a reader samples the published field (the shape of spec 5.9's
// include, without view slots): window origin, edge fade, interpolation between the last two
// states, and a passive pattern outside the window. Time comes in as a uniform, never TIME (E15).

uniform sampler2D field_pub : filter_linear, repeat_disable; // height, last height, velocity x, z
uniform sampler2D field_dye : filter_linear, repeat_disable; // dye, foam, spare, density
uniform vec4 field_window; // x, y = world x, z of the window's corner in m; z = 1 / width in m; w = cells
uniform vec2 field_time; // x = fraction of the next step that has passed; y = seconds from frames

vec2 field_uv(vec2 xz) {
	return (xz - field_window.xy) * field_window.z;
}

// 1 inside the window, falling to 0 across the 8-cell edge band (spec 5.5).
float field_fade(vec2 uv) {
	vec2 d = min(uv, 1.0 - uv) * field_window.w;
	return clamp(min(d.x, d.y) / 8.0, 0.0, 1.0);
}

float field_passive(vec2 xz) {
	return 0.003 * (sin(xz.x * 3.1 + field_time.y * 1.7) + sin(xz.y * 2.3 - field_time.y * 1.3));
}

float field_height(vec2 xz) {
	vec2 uv = field_uv(xz);
	vec2 h = texture(field_pub, uv).rg;
	return mix(field_passive(xz), mix(h.g, h.r, field_time.x), field_fade(uv));
}

vec3 field_normal(vec2 xz, float eps) {
	float dx = field_height(xz + vec2(eps, 0.0)) - field_height(xz - vec2(eps, 0.0));
	float dz = field_height(xz + vec2(0.0, eps)) - field_height(xz - vec2(0.0, eps));
	return normalize(vec3(-dx, 2.0 * eps, -dz));
}

vec2 field_velocity(vec2 xz) {
	vec2 uv = field_uv(xz);
	return texture(field_pub, uv).ba * field_fade(uv);
}

vec4 field_dye_at(vec2 xz) {
	vec2 uv = field_uv(xz);
	return texture(field_dye, uv) * field_fade(uv);
}

// Field probe (WT-031): the gas card of FQ-01 and FQ-03. A camera-facing card ray-marches the
// 2D gas density as a thickness field: the volume is the density map times a soft profile
// across the card's depth, so the view ray slides over the map as it goes deeper (parallax).
// Each sample takes a few steps toward one light for self-shadow; `light_steps` 0 is the unlit
// tier. Step counts are uniforms so one run can compare them. It measures cost, not the look
// (WT-067). Not shipped.
shader_type spatial;
render_mode blend_mix, cull_disabled, unshaded, depth_draw_never;

uniform sampler2D gas_tex : filter_linear, repeat_disable; // r = density, g = temperature
uniform int march_steps = 16;
uniform int light_steps = 2;
uniform float depth_half = 0.35; // half the volume's depth, in card widths
uniform float density_gain = 14.0;
uniform vec3 light_local = vec3(0.4, 0.8, 0.45); // toward the light, in card space

varying vec3 local_pos;
varying vec3 local_eye;

void vertex() {
	local_pos = VERTEX;
	local_eye = (inverse(MODELVIEW_MATRIX) * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
}

float density(vec3 q) {
	vec2 uv = q.xy + 0.5;
	float inside = float(all(greaterThan(uv, vec2(0.0))) && all(lessThan(uv, vec2(1.0))));
	float profile = max(1.0 - (q.z * q.z) / (depth_half * depth_half), 0.0);
	return texture(gas_tex, vec2(uv.x, 1.0 - uv.y)).r * profile * inside;
}

void fragment() {
	vec3 dir = normalize(local_pos - local_eye);
	float travel = 2.0 * depth_half / max(abs(dir.z), 0.05);
	vec3 start = local_pos - dir * travel * 0.5;
	float dt = travel / float(march_steps);
	vec3 to_light = normalize(light_local);
	float transmittance = 1.0;
	vec3 colour = vec3(0.0);
	for (int i = 0; i < march_steps; i++) {
		vec3 q = start + dir * dt * (float(i) + 0.5);
		float d = density(q) * density_gain;
		if (d < 0.001) {
			continue;
		}
		float shade = 1.0;
		for (int j = 1; j <= light_steps; j++) {
			shade *= exp(-density(q + to_light * 0.06 * float(j)) * density_gain * 0.06);
		}
		float a = 1.0 - exp(-d * dt);
		colour += transmittance * a * mix(vec3(0.12, 0.12, 0.14), vec3(0.85, 0.85, 0.9), shade);
		transmittance *= 1.0 - a;
	}
	ALBEDO = colour / max(1.0 - transmittance, 0.001);
	ALPHA = 1.0 - transmittance;
}

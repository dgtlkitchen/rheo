// Cloud cost probe (WT-081): a plain gradient sky that composites the probe's cloud texture by
// screen position (scattered light in rgb, transmittance in a). Not shipped; no TIME (E15).
shader_type sky;

uniform sampler2D clouds : filter_linear, repeat_disable, hint_default_black;
uniform bool composite = true;

void sky() {
	float y = max(EYEDIR.y, 0.0);
	vec3 col = mix(vec3(0.62, 0.72, 0.86), vec3(0.16, 0.34, 0.72), sqrt(y));
	col += vec3(20.0) * smoothstep(0.9994, 0.9997, dot(EYEDIR, LIGHT0_DIRECTION));
	if (composite && !AT_CUBEMAP_PASS && !AT_HALF_RES_PASS && !AT_QUARTER_RES_PASS) {
		vec4 c = texture(clouds, SCREEN_UV);
		col = col * c.a + c.rgb * 0.3;
	}
	COLOR = col;
}

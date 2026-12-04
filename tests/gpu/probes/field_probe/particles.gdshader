// Field probe (WT-031): reader 3, a particle process shader. Flecks ride the field: they drift
// with its velocity and sit on its height. It measures what a field reader costs in a particle
// pass. Time comes from the delta and a frame-count uniform, never TIME (E15). Not shipped.
shader_type particles;

#include "field_read.gdshaderinc"

uniform vec3 anchor; // flecks respawn around this world position
uniform float spread = 14.0;

// The PCG hash (O'Neill's PCG family, the output step RXS-M-XS; public), as Rheo uses elsewhere.
float hash(uint n) {
	uint state = n * 747796405u + 2891336453u;
	uint word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
	return float(((word >> 22u) ^ word) & 0xffffu) / 65535.0;
}

vec3 spawn(uint seed) {
	vec2 r = vec2(hash(seed), hash(seed * 7u + 3u)) * 2.0 - 1.0;
	return anchor + vec3(r.x, 0.0, r.y) * spread;
}

void start() {
	TRANSFORM[3].xyz = spawn(INDEX + NUMBER * 9781u);
	VELOCITY = vec3(0.0);
	CUSTOM.x = 0.0;
}

void process() {
	vec2 xz = TRANSFORM[3].xz;
	vec2 flow = field_velocity(xz);
	VELOCITY.xz = mix(VELOCITY.xz, flow, min(6.0 * DELTA, 1.0));
	TRANSFORM[3].y = anchor.y + field_height(xz) + 0.03;
	CUSTOM.x += DELTA;
	vec2 away = abs(xz - anchor.xz);
	if (max(away.x, away.y) > spread || CUSTOM.x > 6.0) {
		TRANSFORM[3].xyz = spawn(INDEX + NUMBER * 9781u + uint(CUSTOM.x * 1000.0));
		VELOCITY = vec3(0.0);
		CUSTOM.x = 0.0;
	}
	COLOR = vec4(vec3(0.9), clamp(0.3 + length(flow) * 0.5, 0.0, 1.0));
}

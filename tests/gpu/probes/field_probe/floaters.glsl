#[compute]
#version 450

// Field probe (WT-031): GPU floaters (spec 5.10) and the cheap mode of TQ-18.
// Full mode: gravity, buoyancy from the field's water height with vertical inertia, drag
// toward the field's velocity, a spin from the curl of the flow, and the ground as a floor.
// Cheap mode: the height comes straight from the field; only drift and spin are kept.
// The pass writes the transforms into the MultiMesh buffer itself (E12): three rows of four
// floats per instance, so nothing comes back to the CPU.
#define USE_GROUND
#include "common.glslinc"

layout(local_size_x = 64, local_size_y = 1, local_size_z = 1) in;

struct Floater {
	vec4 pos; // world x, y, z in m; w = radius in m
	vec4 vel; // m/s; w = density relative to water
	vec4 spin; // x = angle, y = turn rate; z, w spare
};

layout(set = 0, binding = 2) uniform sampler2D pub_tex; // linear: height, last height, velocity x, z
layout(set = 0, binding = 3, std430) restrict buffer Floaters {
	Floater f[];
} floaters;
layout(set = 0, binding = 4, std430) restrict writeonly buffer Transforms {
	float m[];
} transforms;

const float GRAVITY = 9.81;

void main() {
	int i = int(gl_GlobalInvocationID.x);
	if (i >= p.counts.y) {
		return;
	}
	Floater fl = floaters.f[i];
	float dt = p.step.x;
	vec2 cell = fl.pos.xz * p.step.z - vec2(p.world.xy);
	vec2 inv = 1.0 / vec2(p.grid.xy);
	float live = in_window(cell);
	vec4 field = texture(pub_tex, cell * inv) * live;
	vec2 texel = vec2(1.0, 0.0);
	float curl = (texture(pub_tex, (cell + texel.xy) * inv).a - texture(pub_tex, (cell - texel.xy) * inv).a)
			- (texture(pub_tex, (cell + texel.yx) * inv).b - texture(pub_tex, (cell - texel.yx) * inv).b);
	float radius = fl.pos.w;
	if (flag(FLAG_CHEAP_FLOATERS)) {
		fl.vel.xz = mix(fl.vel.xz, field.ba, min(4.0 * dt, 1.0));
		fl.pos.xz += fl.vel.xz * dt;
		fl.pos.y = field.r + radius * (1.0 - 2.0 * fl.vel.w);
	} else {
		float under = clamp((field.r - (fl.pos.y - radius)) / (2.0 * radius), 0.0, 1.0);
		fl.vel.y += dt * GRAVITY * (under / fl.vel.w - 1.0);
		fl.vel.xz += (field.ba - fl.vel.xz) * min(4.0 * dt * under, 1.0);
		fl.vel.y *= 1.0 - min(6.0 * dt * under, 1.0);
		fl.pos.xyz += fl.vel.xyz * dt;
		float ground_y = ground_at(ivec2(floor(cell)), 1).r - 0.3 + radius;
		if (fl.pos.y < ground_y) {
			fl.pos.y = ground_y;
			fl.vel.y = abs(fl.vel.y) * 0.3;
		}
	}
	fl.spin.y = mix(fl.spin.y, 0.5 * curl * p.step.z, min(2.0 * dt, 1.0));
	fl.spin.x += fl.spin.y * dt;
	floaters.f[i] = fl;
	float c = cos(fl.spin.x) * 2.0 * radius;
	float s = sin(fl.spin.x) * 2.0 * radius;
	int o = i * 12;
	transforms.m[o + 0] = c;
	transforms.m[o + 1] = 0.0;
	transforms.m[o + 2] = s;
	transforms.m[o + 3] = fl.pos.x;
	transforms.m[o + 4] = 0.0;
	transforms.m[o + 5] = 2.0 * radius;
	transforms.m[o + 6] = 0.0;
	transforms.m[o + 7] = fl.pos.y;
	transforms.m[o + 8] = -s;
	transforms.m[o + 9] = 0.0;
	transforms.m[o + 10] = c;
	transforms.m[o + 11] = fl.pos.z;
}

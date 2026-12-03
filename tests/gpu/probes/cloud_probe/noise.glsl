#[versions]

r8 = "#define NOISE_RGBA 0";
rgba8 = "#define NOISE_RGBA 1";

#[compute]
#version 450

VERSION_DEFINES

// Cloud cost probe (WT-081): generates the probe's tiling textures once, at start-up (not timed).
// mode 0: the 3D noise volume (r8: one pre-combined channel; rgba8: shape plus three detail
// octaves); mode 1: the 2D coverage map; mode 2: the 2D flow map (curl of a tiling potential).
// Our own noise: integer hash, tiling value noise and tiling cellular noise. Not shipped.

layout(local_size_x = 4, local_size_y = 4, local_size_z = 4) in;

#if NOISE_RGBA
layout(set = 0, binding = 0, rgba8) uniform restrict writeonly image3D noise_img;
#else
layout(set = 0, binding = 0, r8) uniform restrict writeonly image3D noise_img;
#endif
layout(set = 0, binding = 1, r8) uniform restrict writeonly image2D coverage_img;
layout(set = 0, binding = 2, rg16f) uniform restrict writeonly image2D flow_img;

layout(push_constant, std430) uniform Push {
	int mode;
	int size;
	int seed;
	int pad;
} pc;

// Integer hash: large odd multipliers of the kind common in public spatial hashes (source not
// traced; any odd constants would do) mix the coordinates, then the 32-bit finaliser
// "lowbias32" by Chris Wellons (hash-prospector, public domain) spreads the bits.
uint hash3(ivec3 c, int salt) {
	uint h = uint(c.x) * 0x8da6b343u ^ uint(c.y) * 0xd8163841u ^ uint(c.z) * 0xcb1ab31fu;
	h ^= uint(salt + pc.seed) * 0x2c1b3c6du;
	h ^= h >> 16;
	h *= 0x7feb352du;
	h ^= h >> 15;
	h *= 0x846ca68bu;
	h ^= h >> 16;
	return h;
}

float h01(ivec3 c, int salt) {
	return float(hash3(c, salt) & 0xffffffu) / 16777216.0;
}

// Value noise on a lattice of `period` cells per tile, at x in [0, 1) tile units.
float value_noise(vec3 x, int period, int salt) {
	vec3 g = x * float(period);
	ivec3 i = ivec3(floor(g));
	vec3 f = fract(g);
	vec3 u = f * f * (3.0 - 2.0 * f);
	float r = 0.0;
	for (int z = 0; z < 2; z++) {
		for (int y = 0; y < 2; y++) {
			for (int xx = 0; xx < 2; xx++) {
				ivec3 c = (i + ivec3(xx, y, z)) % period;
				vec3 w = mix(1.0 - u, u, vec3(xx, y, z));
				r += h01(c, salt) * w.x * w.y * w.z;
			}
		}
	}
	return r;
}

// Distance to the nearest feature point, one per cell, tiling; 1 near points, 0 far.
float cellular(vec3 x, int period, int salt) {
	vec3 g = x * float(period);
	ivec3 i = ivec3(floor(g));
	float best = 9.0;
	for (int z = -1; z <= 1; z++) {
		for (int y = -1; y <= 1; y++) {
			for (int xx = -1; xx <= 1; xx++) {
				ivec3 c = i + ivec3(xx, y, z);
				ivec3 w = ((c % period) + period) % period;
				vec3 pt = vec3(c) + vec3(h01(w, salt), h01(w, salt + 1), h01(w, salt + 2));
				best = min(best, length(pt - g));
			}
		}
	}
	return 1.0 - clamp(best, 0.0, 1.0);
}

float fbm(vec3 x, int period, int octaves, int salt) {
	float sum = 0.0;
	float amp = 0.5;
	float norm = 0.0;
	for (int o = 0; o < octaves; o++) {
		sum += amp * value_noise(x, period << o, salt + o * 7);
		norm += amp;
		amp *= 0.5;
	}
	return sum / norm;
}

void main() {
	ivec3 id = ivec3(gl_GlobalInvocationID);
	if (any(greaterThanEqual(id, ivec3(pc.size, pc.size, pc.mode == 0 ? pc.size : 1)))) {
		return;
	}
	vec3 x = (vec3(id) + 0.5) / float(pc.size);
	if (pc.mode == 0) {
		float shape_fbm = fbm(x, 4, 4, 11);
		float shape_cell = cellular(x, 4, 23);
		float shape = clamp((shape_fbm - (1.0 - shape_cell)) / max(shape_cell, 1e-3), 0.0, 1.0);
		shape = mix(shape_cell, shape, 0.6);
		float d1 = cellular(x, 8, 31);
		float d2 = cellular(x, 16, 37);
		float d3 = cellular(x, 32, 41);
#if NOISE_RGBA
		imageStore(noise_img, id, vec4(shape, d1, d2, d3));
#else
		float combined = dot(vec4(shape, d1, d2, d3), vec4(0.55, 0.25, 0.13, 0.07));
		imageStore(noise_img, id, vec4(combined));
#endif
	} else if (pc.mode == 1) {
		vec3 x2 = vec3(x.xy, 0.0);
		float c = fbm(x2, 6, 5, 53) * 0.75 + cellular(x2, 5, 59) * 0.25;
		imageStore(coverage_img, id.xy, vec4(clamp((c - 0.3) / 0.45, 0.0, 1.0)));
	} else {
		float e = 1.0 / float(pc.size);
		vec3 x2 = vec3(x.xy, 0.0);
		float px = fbm(x2 + vec3(e, 0.0, 0.0), 3, 3, 71) - fbm(x2 - vec3(e, 0.0, 0.0), 3, 3, 71);
		float py = fbm(x2 + vec3(0.0, e, 0.0), 3, 3, 71) - fbm(x2 - vec3(0.0, e, 0.0), 3, 3, 71);
		vec2 curl = vec2(py, -px) / (2.0 * e) * 0.05;
		imageStore(flow_img, id.xy, vec4(curl, 0.0, 0.0));
	}
}

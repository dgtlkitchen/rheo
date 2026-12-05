// View slots (spec §5.9): which view's field and clouds a reader draws. Include
// globals.gdshaderinc first; it declares rheo_view_state.
//
// More than one view can draw in a frame (play and a clip export), but global shader parameters
// are process-wide. So everything Rheo publishes is per slot:
// - rheo_view_state has one row per slot and 16 columns. Column 0 is the follow window: xy is the
//   world position of the corner of cell (0, 0), z the cell size in metres, w the cells per side.
//   Column 1: x is 1 while the slot is in use. Column 2 is world time: x the day, y the whole
//   seconds of the day, z the milliseconds of that second. Columns 3 and 4 are the directions
//   towards the sun and the moon (xyz, w 2 once written), every frame. Columns 5 to 7 are
//   reserved for wind. Columns 8 to 15 belong to the publish groups below.
// - a published texture is a sampler2DArray with two layers per slot, the current and the
//   previous state. Textures that are published together form a group, which steps at its own
//   rate: its column holds the share of its next step that has passed (x), which layer of the
//   pair is current (y), and 1 while the group has anything published (z). rheo_view_sample() blends the two layers, so slow motion plays smoothly
//   (spec §5.7).
//
// A spatial or canvas reader gets its slot per instance. A shader that has no instance uniforms
// (sky, fog, particles) defines RHEO_VIEW_SLOT_UNIFORM_OFF before the include and passes its own
// slot to the functions.
#ifndef RHEO_VIEW_SLOT_UNIFORM_OFF
instance uniform int rheo_view_slot = 0;
#endif

// The sun's and moon's columns (gpu/view_slots.rs).
const int RHEO_COLUMN_SUN = 3;
const int RHEO_COLUMN_MOON = 4;

// The publish groups' columns (gpu/view_slots.rs).
const int RHEO_GROUP_FIELD = 8;
const int RHEO_GROUP_CLOUDS = 9;
const int RHEO_GROUP_GAS = 10;

vec4 rheo_view_texel(int slot, int column) {
	return texelFetch(rheo_view_state, ivec2(column, slot), 0);
}

// Whether a slot is in use. The layers of a slot that is not in use do not exist.
bool rheo_view_live(int slot) {
	return rheo_view_texel(slot, 1).x > 0.5;
}

// A published texture of a group at uv, blended from the slot's previous state to its current
// one. A slot that is not in use, or a group that publishes nothing, gives 0.
vec4 rheo_view_sample(sampler2DArray layers, int slot, int group, vec2 uv) {
	vec4 blend = rheo_view_texel(slot, group);
	if (!rheo_view_live(slot) || blend.z < 0.5) {
		return vec4(0.0);
	}
	float current = float(slot * 2) + blend.y;
	float previous = float(slot * 2) + 1.0 - blend.y;
	return mix(texture(layers, vec3(uv, previous)), texture(layers, vec3(uv, current)), blend.x);
}

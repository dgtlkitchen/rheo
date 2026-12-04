shader_type canvas_item;
// Draws the stand-in field's dye for one view slot (spec §5.9, WT-078). The slot comes from the
// instance uniform rheo_view_slot; the dye is a global array with two layers per slot.
#include "res://addons/rheo/shaders/globals.gdshaderinc"
#include "res://addons/rheo/shaders/view_slot.gdshaderinc"

global uniform sampler2DArray rheo_stand_in_dye : filter_nearest, repeat_disable;

void fragment() {
	vec3 dye = rheo_view_sample(rheo_stand_in_dye, rheo_view_slot, RHEO_GROUP_FIELD, UV).rgb;
	COLOR = vec4(dye, 1.0);
}

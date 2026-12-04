shader_type canvas_item;
// Shows the stand-in field's stamp texture as it is, so a frame read back holds the serial that
// a compute pass wrote (spec §15.3, WT-078).
uniform sampler2D stamp : filter_nearest, repeat_disable;

void fragment() {
	COLOR = vec4(texture(stamp, UV).rgb, 1.0);
}

extends CompositorEffect
## Field probe (WT-031): runs the field's passes before the opaque pass of the probe's viewport,
## so the viewport's measured GPU time includes them and the materials of the same frame read
## the new state. The work itself is in field_sim.gd. A test, never shipped.

var sim: RefCounted
var active := true


func _init() -> void:
	effect_callback_type = EFFECT_CALLBACK_TYPE_PRE_OPAQUE


func _render_callback(_type: int, _render_data: RenderData) -> void:
	if active and sim != null:
		sim.run_frame()

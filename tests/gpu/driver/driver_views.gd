extends Node
## The scene of the driver tests (WT-078): the stand-in field drawn for two view slots at once.
## The main window is the play view (slot 0). A second window, somewhere else on the screen, is
## the clip-export view (slot 1). A third rectangle shows the stamp texture for the same-frame
## check. The tests in rheo_itest (src/gpu/driver.rs) drive RheoGpu and read the views back.

const STAMP_SHADER := preload("res://tests/gpu/driver/stamp.gdshader")
## Loaded after the stand-in field has started: its global must exist when the shader compiles.
const VIEW_SHADER_PATH := "res://tests/gpu/driver/view.gdshader"

var play_view: ColorRect
var export_view: ColorRect
var export_window: Window
var stamp_view: ColorRect


func _ready() -> void:
	play_view = _view(0)
	play_view.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(play_view)

	export_window = Window.new()
	export_window.title = "Rheo clip-export view (slot 1)"
	export_window.size = Vector2i(320, 180)
	export_window.position = Vector2i(40, 520)
	export_window.always_on_top = true
	export_window.unfocusable = true
	add_child(export_window)
	export_view = _view(1)
	export_view.set_anchors_preset(Control.PRESET_FULL_RECT)
	export_window.add_child(export_view)

	stamp_view = ColorRect.new()
	stamp_view.size = Vector2(32, 32)
	stamp_view.visible = false
	add_child(stamp_view)


func _view(slot: int) -> ColorRect:
	var rect := ColorRect.new()
	var material := ShaderMaterial.new()
	material.shader = load(VIEW_SHADER_PATH)
	rect.material = material
	rect.set_instance_shader_parameter(&"rheo_view_slot", slot)
	return rect


## Shows `texture` (the stamp) in the main window's corner.
func show_stamp(texture: Texture2D) -> void:
	var material := ShaderMaterial.new()
	material.shader = STAMP_SHADER
	material.set_shader_parameter(&"stamp", texture)
	stamp_view.material = material
	stamp_view.visible = true


## Hides the stamp again.
func hide_stamp() -> void:
	stamp_view.visible = false


## The stamp's colour in the last drawn frame of the main window.
func read_stamp() -> Color:
	return get_viewport().get_texture().get_image().get_pixel(8, 8)


## The last drawn frame of a view: 0 is the main window, 1 the second window.
func capture(slot: int) -> Image:
	if slot == 0:
		return get_viewport().get_texture().get_image()
	return export_window.get_texture().get_image()


## Where the two windows are on the screen, for the record.
func window_positions() -> String:
	return "%s and %s" % [get_window().position, export_window.position]

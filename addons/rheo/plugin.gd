@tool
extends EditorPlugin
## Enables and disables Rheo's editor side (RQ-29). Everything else lives in the Rust library.

var _rheo: RefCounted


func _enter_tree() -> void:
	if not ClassDB.class_exists(&"RheoEditorPlugin"):
		push_error("Rheo: the native library is not loaded. Run `cargo xtask build`.")
		return
	_rheo = ClassDB.instantiate(&"RheoEditorPlugin")
	_rheo.call(&"enable", self)


func _exit_tree() -> void:
	if _rheo != null:
		_rheo.call(&"disable", self)
		_rheo = null

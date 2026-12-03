@tool
extends EditorPlugin

const RUNTIME_AUTOLOAD_NAME := "godot_mcp"
const RUNTIME_AUTOLOAD_PATH := "res://addons/godot_mcp/runtime/runtime_bridge.gd"
const HANDLER_SCRIPTS := [
	preload("res://addons/godot_mcp/handlers/api.gd"),
	preload("res://addons/godot_mcp/handlers/editor.gd"),
	preload("res://addons/godot_mcp/handlers/execution.gd"),
	preload("res://addons/godot_mcp/handlers/export.gd"),
	preload("res://addons/godot_mcp/handlers/import.gd"),
	preload("res://addons/godot_mcp/handlers/project.gd"),
	preload("res://addons/godot_mcp/handlers/runtime.gd"),
	preload("res://addons/godot_mcp/handlers/scene.gd"),
	preload("res://addons/godot_mcp/handlers/scene_history.gd"),
	preload("res://addons/godot_mcp/handlers/script.gd"),
]

var _context: McpContext
var _dispatcher: McpDispatcher
var _sidecar: McpSidecar
var _debugger_bridge: McpDebuggerBridge
var _handlers: Array = []
var _owns_runtime_autoload := false
var _panel: VBoxContainer

func _enable_plugin() -> void:
	preload("res://addons/godot_mcp/core/settings.gd").register()

func _enter_tree() -> void:
	set_process(false)
	preload("res://addons/godot_mcp/core/settings.gd").register()
	_panel = preload("res://addons/godot_mcp/core/panel.gd").new()
	add_control_to_bottom_panel(_panel, "MCP")
	_context = McpContext.new(self)
	_dispatcher = McpDispatcher.new()
	for handler_script in HANDLER_SCRIPTS:
		_handlers.append(handler_script.new(_context))
	var registration := _dispatcher.register_handlers(_handlers)
	if not bool(registration.get("ok", false)):
		push_error("Cannot register Godot MCP editor handlers: %s" % registration)
		return
	_sidecar = McpSidecar.new()
	_panel.restart_requested.connect(_sidecar.restart)
	_sidecar.activity_received.connect(_panel.record)
	_debugger_bridge = McpDebuggerBridge.new()
	_dispatcher.set_debugger_bridge(_debugger_bridge)
	_dispatcher.set_response_sender(Callable(_sidecar, "send_message"))
	_sidecar.message_received.connect(_dispatcher.enqueue)
	_debugger_bridge.response_received.connect(_dispatcher.handle_runtime_response)
	add_debugger_plugin(_debugger_bridge)
	_install_runtime_autoload()
	_sidecar.start()
	set_process(true)

func _process(_delta: float) -> void:
	_sidecar.process_frame()
	_panel.update_status(_sidecar.connection_status())
	_dispatcher.process_frame()
	for handler in _handlers:
		handler.process_frame()

func _exit_tree() -> void:
	set_process(false)
	if _panel != null:
		remove_control_from_bottom_panel(_panel)
		_panel.queue_free()
		_panel = null
	for handler in _handlers:
		handler.shutdown()
	if _sidecar != null:
		var stop_result := _sidecar.stop()
		if not stop_result:
			push_error("Godot MCP sidecar shutdown failed: %s" % _sidecar.last_error())
	if _debugger_bridge != null:
		remove_debugger_plugin(_debugger_bridge)
	_remove_runtime_autoload()
	_context = null
	_handlers.clear()
	_dispatcher = null
	_sidecar = null
	_debugger_bridge = null

func _install_runtime_autoload() -> void:
	var setting_name := "autoload/" + RUNTIME_AUTOLOAD_NAME
	if ProjectSettings.has_setting(setting_name):
		return
	add_autoload_singleton(RUNTIME_AUTOLOAD_NAME, RUNTIME_AUTOLOAD_PATH)
	_owns_runtime_autoload = true

func _remove_runtime_autoload() -> void:
	if not _owns_runtime_autoload:
		return
	var setting_name := "autoload/" + RUNTIME_AUTOLOAD_NAME
	if not ProjectSettings.has_setting(setting_name):
		return
	var configured_path := String(ProjectSettings.get_setting(setting_name))
	var runtime_uid_path := "*" + ResourceUID.path_to_uid(RUNTIME_AUTOLOAD_PATH)
	if configured_path != RUNTIME_AUTOLOAD_PATH and configured_path != "*" + RUNTIME_AUTOLOAD_PATH and configured_path != runtime_uid_path:
		return
	remove_autoload_singleton(RUNTIME_AUTOLOAD_NAME)

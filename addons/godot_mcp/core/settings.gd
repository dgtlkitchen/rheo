@tool
class_name McpSettings
extends RefCounted

const PREFIX := "godot_mcp/"
const DEFAULTS := {
	"server/host": "127.0.0.1",
	"server/port": 5320,
	"server/request_timeout_ms": 30000,
	"server/response_mode": "auto",
	"execution/inline_mode": "editor_and_runtime",
	"health/heartbeat_seconds": 10,
	"health/restart_initial_seconds": 1,
	"health/restart_max_seconds": 60,
}

var host: String
var port: int
var request_timeout_ms: int
var response_mode: String
var inline_mode: String
var heartbeat_seconds: int
var restart_initial_seconds: int
var restart_max_seconds: int

static func register() -> void:
	for key in DEFAULTS:
		var setting: String = PREFIX + key
		if not ProjectSettings.has_setting(setting):
			ProjectSettings.set_setting(setting, DEFAULTS[key])
		ProjectSettings.set_initial_value(setting, DEFAULTS[key])
		var info := {"name": setting, "type": typeof(DEFAULTS[key])}
		match key:
			"server/host":
				info.merge({"hint": PROPERTY_HINT_ENUM, "hint_string": "127.0.0.1,localhost,::1"})
			"server/port":
				info.merge({"hint": PROPERTY_HINT_RANGE, "hint_string": "1,65535,1"})
			"server/response_mode":
				info.merge({"hint": PROPERTY_HINT_ENUM, "hint_string": "auto,json"})
			"execution/inline_mode":
				info.merge({"hint": PROPERTY_HINT_ENUM, "hint_string": "disabled,editor,editor_and_runtime"})
		ProjectSettings.add_property_info(info)
		ProjectSettings.set_as_basic(setting, key == "server/host" or key == "server/port" or key == "execution/inline_mode")

static func read() -> Dictionary:
	var value := {"server": {}, "health": {}, "execution": {}}
	for key in DEFAULTS:
		var parts: PackedStringArray = key.split("/")
		value[parts[0]][parts[1]] = ProjectSettings.get_setting(PREFIX + key, DEFAULTS[key])
	var error := validation_error(value)
	if not error.is_empty():
		return McpResult.error("CONFIG_VALIDATION_ERROR", error, "Correct Godot MCP in Project Settings, then press Restart")
	var settings := McpSettings.new()
	settings.host = value["server"]["host"]
	settings.port = value["server"]["port"]
	settings.request_timeout_ms = value["server"]["request_timeout_ms"]
	settings.response_mode = value["server"]["response_mode"]
	settings.inline_mode = value["execution"]["inline_mode"]
	settings.heartbeat_seconds = value["health"]["heartbeat_seconds"]
	settings.restart_initial_seconds = value["health"]["restart_initial_seconds"]
	settings.restart_max_seconds = value["health"]["restart_max_seconds"]
	return {"ok": true, "settings": settings}

func to_dictionary() -> Dictionary:
	return {
		"server": {"host": host, "port": port, "request_timeout_ms": request_timeout_ms, "response_mode": response_mode},
		"health": {"heartbeat_seconds": heartbeat_seconds, "restart_initial_seconds": restart_initial_seconds, "restart_max_seconds": restart_max_seconds},
		"execution": {"inline_mode": inline_mode},
	}

static func validation_error(value: Dictionary) -> String:
	var server: Dictionary = value["server"]
	if not server["host"] is String or server["host"] not in ["127.0.0.1", "localhost", "::1"]:
		return "Address must be 127.0.0.1, localhost, or ::1."
	if not server["port"] is int or server["port"] < 1 or server["port"] > 65535:
		return "Port must be an integer from 1 through 65535."
	if not server["request_timeout_ms"] is int or server["request_timeout_ms"] < 1 or server["request_timeout_ms"] > 2147483647:
		return "Request timeout must be an integer from 1 through 2147483647 milliseconds."
	if server["response_mode"] not in ["auto", "json"]:
		return "Response mode must be auto or json."
	if not value["execution"]["inline_mode"] is String or value["execution"]["inline_mode"] not in ["disabled", "editor", "editor_and_runtime"]:
		return "Inline mode must be disabled, editor, or editor_and_runtime."
	var health: Dictionary = value["health"]
	for key in health:
		if not health[key] is int or health[key] < 1 or health[key] > 2147483:
			return "%s must be an integer from 1 through 2147483 seconds." % key
	if health["restart_initial_seconds"] > health["restart_max_seconds"]:
		return "Initial restart delay must not exceed the maximum restart delay."
	return ""

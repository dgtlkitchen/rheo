@tool
class_name McpResult
extends RefCounted

const INVALID_REQUEST := "INVALID_REQUEST"
const INVALID_ARGUMENT := "INVALID_ARGUMENT"
const INVALID_PATH := "INVALID_PATH"
const NOT_FOUND := "NOT_FOUND"
const UNSUPPORTED := "UNSUPPORTED"
const RUNTIME_UNAVAILABLE := "RUNTIME_UNAVAILABLE"
const PROCESS_UNAVAILABLE := "PROCESS_UNAVAILABLE"
const PARSE_ERROR := "PARSE_ERROR"
const WRITE_FAILED := "WRITE_FAILED"
const INTERNAL_ERROR := "INTERNAL_ERROR"
const TIMEOUT := "TIMEOUT"

static func ok(data: Variant = {}) -> Dictionary:
	return {"ok": true, "data": McpTypeCodec.encode(data)}

static func error(code: String, message: String, hint: String = "", details: Variant = null) -> Dictionary:
	var result: Dictionary = {"ok": false, "error": {"code": code, "message": message}}
	if not hint.is_empty():
		result["error"]["hint"] = hint
	if details != null:
		result["error"]["details"] = McpTypeCodec.encode(details)
	return result

static func response(id: String, result: Dictionary) -> Dictionary:
	var output: Dictionary = {"kind": "response", "id": id}
	for key in result:
		output[key] = result[key]
	return output

static func pong(id: String) -> Dictionary:
	return {"kind": "pong", "id": id}

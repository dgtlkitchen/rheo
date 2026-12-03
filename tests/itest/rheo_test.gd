extends RefCounted
## The base of a GDScript integration test file. `runner.gd` calls every `test_*` method on a
## fresh instance; a method may await. Any engine or script error fails the test, unless the
## test calls `expect_error()`.

## The runner node: add nodes under it to run them in the tree.
var root: Node
## What went wrong, one line each.
var problems := PackedStringArray()
## Set by `expect_error()`.
var errors_expected := false

var _nodes: Array[Node] = []


func check(condition: bool, what: String) -> void:
	if not condition:
		problems.append(what)


func check_equal(actual: Variant, expected: Variant, what: String) -> void:
	check(
		typeof(actual) == typeof(expected) and actual == expected,
		"%s: got %s, expected %s" % [what, actual, expected]
	)


## This test must log at least one error.
func expect_error() -> void:
	errors_expected = true


## Frees `node` after the test.
func keep(node: Node) -> Node:
	_nodes.append(node)
	return node


func clean_up() -> void:
	for node in _nodes:
		if is_instance_valid(node):
			node.free()
	_nodes.clear()

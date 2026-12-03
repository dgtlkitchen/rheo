#!/usr/bin/env bash
# PostToolUse hook: format a Rust file right after Claude edits it (rustfmt.toml applies).
# Reads the hook JSON on stdin. Never blocks the edit: formatting errors are reported, exit 0.
set -u
file=$(jq -r '.tool_input.file_path // empty')
case "$file" in
  *.rs) ;;
  *) exit 0 ;;
esac
[ -f "$file" ] || exit 0
root="${CLAUDE_PROJECT_DIR:-$(git -C "$(dirname "$file")" rev-parse --show-toplevel 2>/dev/null)}"
cd "$root" 2>/dev/null || exit 0
if ! out=$(rustfmt --edition 2024 "$file" 2>&1); then
  echo "rustfmt could not format $file (fix the syntax; the edit was kept):" >&2
  echo "$out" | head -20 >&2
fi
exit 0

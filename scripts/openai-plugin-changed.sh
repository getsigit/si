#!/usr/bin/env bash
# Print "true" when the OpenAI plugin package differs between two git refs in a way
# that needs a new upload and review, "false" otherwise. The version and the
# publication block move with releases, so they are ignored.
# Usage: scripts/openai-plugin-changed.sh <old-ref> <new-ref>
set -euo pipefail

[ "$#" = 2 ] || { echo "usage: $0 <old-ref> <new-ref>" >&2; exit 2; }
for ref in "$1" "$2"; do
  git rev-parse --verify --quiet "$ref^{commit}" >/dev/null || { echo "error: unknown ref $ref" >&2; exit 2; }
done

pkg=packaging/openai-plugin
listing() {
  # A ref from before the package existed has nothing to compare.
  git cat-file -e "$1:$pkg/plugin.json" 2>/dev/null || return 0
  git show "$1:$pkg/plugin.json" | jq -S 'del(.version, .extensions["com.openai"].publication)'
  git show "$1:$pkg/mcp.json" | jq -S .
  git rev-parse "$1:$pkg/assets"
}

old=$(listing "$1")
new=$(listing "$2")
if [ "$old" = "$new" ]; then echo false; else echo true; fi

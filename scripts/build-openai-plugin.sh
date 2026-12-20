#!/usr/bin/env bash
# Build the OpenAI plugin ZIP with the package files at its root.
# Usage: scripts/build-openai-plugin.sh [output.zip]
set -euo pipefail

src="$(cd "$(dirname "$0")/../packaging/openai-plugin" && pwd)"
out="${1:-openai-plugin.zip}"
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac

fail() { echo "error: $*" >&2; exit 1; }

for f in plugin.json mcp.json assets/logo.png; do
  [ -f "$src/$f" ] || fail "missing $f"
done
jq empty "$src/plugin.json" "$src/mcp.json" || fail "invalid JSON"

[ "$(jq '.mcpServers | length' "$src/mcp.json")" = "1" ] || fail "mcp.json must declare exactly one server"
jq -e '.mcpServers[] | has("headers") or has("env") or has("command")' "$src/mcp.json" >/dev/null &&
  fail "mcp.json must not carry headers, env or a local command"

jq -e '.mcpServers[].extensions["com.openai"].auth | select(.type == "oauth") | .authorizationUrl and .tokenUrl and .registrationUrl' "$src/mcp.json" >/dev/null ||
  fail "mcp.json OAuth needs authorizationUrl, tokenUrl and registrationUrl"

if grep -rEiq 'client_secret|password|api[_-]?key|bearer |BEGIN [A-Z ]*PRIVATE KEY' "$src"/*.json; then
  fail "package files look like they contain a secret or credentials"
fi
if grep -Eiq 'si mcp|install .*(plugin|connector|server)|add .*mcp server' "$src"/*.json; then
  fail "package points users to another plugin, connector or server"
fi

short=$(jq -r '.extensions["com.openai"].interface.shortDescription' "$src/plugin.json")
display=$(jq -r '.extensions["com.openai"].interface.displayName' "$src/plugin.json")
[ "${#short}" -le 30 ] || fail "shortDescription is ${#short} characters, the limit is 30"
[ "${#display}" -le 30 ] || fail "displayName is ${#display} characters, the limit is 30"
[ "$(jq '.extensions["com.openai"].review.test_cases.positive | length' "$src/plugin.json")" = "5" ] || fail "need exactly 5 positive test cases"
[ "$(jq '.extensions["com.openai"].review.test_cases.negative | length' "$src/plugin.json")" = "3" ] || fail "need exactly 3 negative test cases"

rm -f "$out"
(cd "$src" && zip -qr -X "$out" plugin.json mcp.json assets)
echo "built $out"
unzip -l "$out"

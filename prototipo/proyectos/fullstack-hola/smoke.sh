#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18083
APP_DIR="$ROOT/prototipo/proyectos/fullstack-hola"
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
TMP="$(mktemp -d)"
cp -r "$APP_DIR"/* "$TMP"/
sed -i "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$TMP/app.bsk"
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/api/salud" >/dev/null 2>&1 && break; sleep 0.5; done
salud=$(curl -s "http://127.0.0.1:${PORT}/api/salud")
hola=$(curl -s "http://127.0.0.1:${PORT}/api/hola?nombre=Ana")
bad=$(curl -s "http://127.0.0.1:${PORT}/api/hola")
html=$(curl -s "http://127.0.0.1:${PORT}/" | head -1)
[ "$salud" = '{"ok":true}' ] || { echo "FAIL salud: $salud"; exit 1; }
[ "$hola" = '{"mensaje":"Hola, Ana"}' ] || { echo "FAIL hola: $hola"; exit 1; }
[ "$bad" = '{"error":"nombre requerido"}' ] || { echo "FAIL bad: $bad"; exit 1; }
echo "$html" | grep -q "<!doctype html>" || { echo "FAIL html: $html"; exit 1; }
echo "SMOKE FULLSTACK OK"

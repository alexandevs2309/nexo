#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18082
TPL="$ROOT/prototipo/plantillas/backend-api"
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
TMP="$(mktemp -d)"
cp "$TPL/app.bsk" "$TPL/util_http.bsk" "$TMP"/
sed -i "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$TMP/app.bsk"
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1 && break; sleep 0.5; done
salud=$(curl -s "http://127.0.0.1:${PORT}/salud")
hola=$(curl -s "http://127.0.0.1:${PORT}/hola?nombre=Ana")
hola2=$(curl -s "http://127.0.0.1:${PORT}/hola?nombre=Ana+Maria")
nf=$(curl -s "http://127.0.0.1:${PORT}/nope")
[ "$salud" = '{"ok":true}' ] || { echo "FAIL salud: $salud"; exit 1; }
[ "$hola" = '{"mensaje":"Hola, Ana"}' ] || { echo "FAIL hola: $hola"; exit 1; }
[ "$hola2" = '{"mensaje":"Hola, Ana Maria"}' ] || { echo "FAIL hola2: $hola2"; exit 1; }
[ "$nf" = '{"error":"ruta no encontrada"}' ] || { echo "FAIL 404: $nf"; exit 1; }
echo "SMOKE BACKEND TEMPLATE OK"

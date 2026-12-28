#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18080
BIN="${BASILISCO_BIN:-}"
APP="$ROOT/prototipo/ejemplos/backend-api/app.bsk"

cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT

# prepara app en puerto temporal
TMP="$(mktemp -d)"
sed "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$APP" > "$TMP/app.bsk"

if [ -n "$BIN" ]; then
  "$BIN" run "$TMP/app.bsk" >"$TMP/out.log" 2>&1 & PID=$!
else
  (cd "$ROOT/prototipo" && cargo run -q -p basilisco -- run "$TMP/app.bsk") >"$TMP/out.log" 2>&1 & PID=$!
fi

for i in $(seq 1 30); do
  if curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1; then break; fi
  sleep 0.5
done

salud=$(curl -s "http://127.0.0.1:${PORT}/salud")
hola=$(curl -s "http://127.0.0.1:${PORT}/hola")
eco=$(curl -s -X POST "http://127.0.0.1:${PORT}/eco" -d '{"x":1}')
nf=$(curl -s "http://127.0.0.1:${PORT}/nope")

[ "$salud" = '{"ok":true,"servicio":"basilisco-api"}' ] || { echo "FAIL salud: $salud"; exit 1; }
[ "$hola" = '{"mensaje":"Hola desde BASILISCO"}' ] || { echo "FAIL hola: $hola"; exit 1; }
[ "$eco" = '{"x":1}' ] || { echo "FAIL eco: $eco"; exit 1; }
[ "$nf" = '{"error":"ruta no encontrada"}' ] || { echo "FAIL 404: $nf"; exit 1; }

echo "SMOKE BACKEND OK"

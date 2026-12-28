#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18081
APP="$ROOT/prototipo/proyectos/backend-api/app.bsk"
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
TMP="$(mktemp -d)"
sed "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$APP" > "$TMP/app.bsk"
(cd "$ROOT/prototipo" && cargo run -q -p basilisco -- run "$TMP/app.bsk") >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 30); do curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1 && break; sleep 0.5; done
salud=$(curl -s "http://127.0.0.1:${PORT}/salud")
info=$(curl -s "http://127.0.0.1:${PORT}/info")
bad=$(curl -s -X POST "http://127.0.0.1:${PORT}/tareas" -d '')
ok=$(curl -s -X POST "http://127.0.0.1:${PORT}/tareas" -d '{"titulo":"x"}')
nf=$(curl -s "http://127.0.0.1:${PORT}/nope")
[ "$salud" = '{"ok":true,"servicio":"notas-api"}' ] || { echo "FAIL salud: $salud"; exit 1; }
[ "$info" = '{"nombre":"notas-api","version":"0.1"}' ] || { echo "FAIL info: $info"; exit 1; }
[ "$bad" = '{"error":"body requerido"}' ] || { echo "FAIL bad: $bad"; exit 1; }
[ "$ok" = '{"ok":true,"recibido":{"titulo":"x"}}' ] || { echo "FAIL ok: $ok"; exit 1; }
[ "$nf" = '{"error":"ruta no encontrada"}' ] || { echo "FAIL 404: $nf"; exit 1; }
echo "SMOKE PROYECTO BACKEND OK"

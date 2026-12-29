#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18084
APP_DIR="$ROOT/prototipo/proyectos/backend-tareas"
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
TMP="$(mktemp -d)"
cp "$APP_DIR/app.bsk" "$APP_DIR/util_http.bsk" "$TMP"/
sed -i "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$TMP/app.bsk"
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1 && break; sleep 0.5; done
salud=$(curl -s "http://127.0.0.1:${PORT}/salud")
vacio=$(curl -s "http://127.0.0.1:${PORT}/tareas")
creado=$(curl -s -X POST "http://127.0.0.1:${PORT}/tareas" -d '{"titulo":"uno"}')
lista=$(curl -s "http://127.0.0.1:${PORT}/tareas")
[ "$salud" = '{"ok":true}' ] || { echo "FAIL salud: $salud"; exit 1; }
[ "$vacio" = '[]' ] || { echo "FAIL vacio: $vacio"; exit 1; }
echo "$creado" | grep -q '"titulo":"uno"' || { echo "FAIL creado: $creado"; exit 1; }
echo "$lista" | grep -q '"titulo":"uno"' || { echo "FAIL lista: $lista"; exit 1; }
echo "SMOKE BACKEND TAREAS OK"

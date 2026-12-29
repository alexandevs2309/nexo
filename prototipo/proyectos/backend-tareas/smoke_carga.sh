#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18089
APP_DIR="$ROOT/prototipo/proyectos/backend-tareas"
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
TMP="$(mktemp -d)"
cp "$APP_DIR/app.bsk" "$APP_DIR/util_http.bsk" "$TMP"/
sed -i "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$TMP/app.bsk"
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1 && break; sleep 0.5; done
for i in $(seq 1 20); do
  r=$(curl -s "http://127.0.0.1:${PORT}/salud")
  [ "$r" = '{"ok":true}' ] || { echo "FAIL en $i: $r"; exit 1; }
done
echo "SMOKE CARGA OK"

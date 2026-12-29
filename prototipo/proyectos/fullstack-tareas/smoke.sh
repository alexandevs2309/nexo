#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18094
APP_DIR="$ROOT/prototipo/proyectos/fullstack-tareas"
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
TMP="$(mktemp -d)"
cp -r "$APP_DIR/app.bsk" "$APP_DIR/util_http.bsk" "$APP_DIR/public" "$TMP"/
sed -i "s/127.0.0.1\", 8080/127.0.0.1\", ${PORT}/" "$TMP/app.bsk"
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/api/salud" >/dev/null 2>&1 && break; sleep 0.5; done
[ "$(curl -s http://127.0.0.1:${PORT}/api/salud)" = '{"ok":true}' ] || { echo FAIL salud; exit 1; }
curl -s -X POST "http://127.0.0.1:${PORT}/api/tareas" -d '{"titulo":"uno"}' >/dev/null
curl -s -X POST "http://127.0.0.1:${PORT}/api/tareas" -d '{"titulo":"dos"}' >/dev/null
pids=()
for i in 3 4 5; do curl -s -X POST "http://127.0.0.1:${PORT}/api/tareas" -d "{\"titulo\":\"t$i\"}" >/dev/null & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
lista=$(curl -s "http://127.0.0.1:${PORT}/api/tareas")
echo "$lista" | grep -q '"titulo":"uno"' || { echo "FAIL lista: $lista"; exit 1; }
echo "$lista" | grep -q '"titulo":"dos"' || { echo "FAIL lista2: $lista"; exit 1; }
echo "$lista" | grep -q '"titulo":"t5"' || { echo "FAIL lista5: $lista"; exit 1; }
metrics=$(curl -s "http://127.0.0.1:${PORT}/api/metricas")
echo "$metrics" | grep -q 'requests_total' || { echo "FAIL metrics: $metrics"; exit 1; }
# auth
unauth=$(curl -s "http://127.0.0.1:${PORT}/api/privado")
echo "$unauth" | grep -q 'no autorizado' || { echo "FAIL auth: $unauth"; exit 1; }
auth=$(curl -s -H "Authorization: Bearer demo-token" "http://127.0.0.1:${PORT}/api/privado")
echo "$auth" | grep -q '"privado":true' || { echo "FAIL auth2: $auth"; exit 1; }
# jwt (token invalido)
jw=$(curl -s -H "Authorization: Bearer invalido" "http://127.0.0.1:${PORT}/api/privado_jwt")
echo "$jw" | grep -q 'token invalido' || { echo "FAIL jwt: $jw"; exit 1; }
html=$(curl -s "http://127.0.0.1:${PORT}/")
echo "$html" | grep -q 'Tareas' || { echo FAIL html; exit 1; }
echo "SMOKE FULLSTACK TAREAS OK"

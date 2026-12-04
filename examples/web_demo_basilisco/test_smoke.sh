#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BSK="${BSK:-$ROOT/prototipo/target/debug/bsk}"
PORT="${PORT:-8080}"
LOG="/tmp/basilisco-web-demo-smoke.log"
if [ ! -x "$BSK" ]; then
  echo "Falta binario: $BSK" >&2
  exit 1
fi
cd "$ROOT"
"$BSK" run examples/web_demo_basilisco/app.bsk > "$LOG" 2>&1 &
PID=$!
cleanup(){ kill "$PID" 2>/dev/null || true; wait "$PID" 2>/dev/null || true; }
trap cleanup EXIT

for i in $(seq 1 50); do
  grep -q "Basilisco web demo" "$LOG" && break
  sleep 0.2
done

echo "== HEALTH =="
curl -sf http://127.0.0.1:${PORT}/api/health; echo
echo "== INFO =="
curl -sf http://127.0.0.1:${PORT}/api/info; echo
echo "== PRODUCTS =="
curl -sf http://127.0.0.1:${PORT}/api/products; echo
echo "== PRODUCT 1 =="
curl -sf http://127.0.0.1:${PORT}/api/products/1; echo
echo "== PRODUCT 404 =="
curl -s http://127.0.0.1:${PORT}/api/products/999; echo
echo "== POST OK =="
curl -sf -X POST http://127.0.0.1:${PORT}/api/products -H "Content-Type: application/json" -d '{"nombre":"X","precio":1,"categoria":"demo"}'; echo
echo "== POST EMPTY =="
curl -s -X POST http://127.0.0.1:${PORT}/api/products -H "Content-Type: application/json" -d ''; echo
echo "== POST BAD JSON =="
curl -s -X POST http://127.0.0.1:${PORT}/api/products -H "Content-Type: application/json" -d '{bad json'; echo
echo "== METHOD 405 =="
curl -s -X PUT http://127.0.0.1:${PORT}/api/products; echo
echo "== ROOT STATUS =="
curl -s -o /tmp/basilisco-web-root.html -w "HTTP=%{http_code} SIZE=%{size_download}" http://127.0.0.1:${PORT}/; echo
echo "== CSS STATUS =="
curl -s -o /tmp/basilisco-web-style.css -w "HTTP=%{http_code} SIZE=%{size_download}" http://127.0.0.1:${PORT}/styles.css; echo
echo "== JS STATUS =="
curl -s -o /tmp/basilisco-web-app.js -w "HTTP=%{http_code} SIZE=%{size_download}" http://127.0.0.1:${PORT}/app.js; echo
echo "== 404 =="
curl -s http://127.0.0.1:${PORT}/nope; echo
echo "== SMOKE OK =="

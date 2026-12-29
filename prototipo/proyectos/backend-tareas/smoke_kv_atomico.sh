#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18092
TMP="$(mktemp -d)"
cat > "$TMP/app.bsk" << 'BSK'
usar "util_http.bsk" como http

funcion manejar(conn) {
  sea metodo = http_req_metodo(conn)
  sea ruta = http_req_path(conn)
  si (metodo == "GET" y ruta == "/salud") {
    http.responder_json(conn, 200, "{\"ok\":true}")
    retornar 0
  }
  si (metodo == "POST" y ruta == "/inc") {
    sea n = kv_sumar("contador", 1)
    http.responder_json(conn, 200, "{\"n\":" + texto(n) + "}")
    retornar 0
  }
  si (metodo == "GET" y ruta == "/valor") {
    http.responder_json(conn, 200, "{\"n\":" + kv_leer("contador") + "}")
    retornar 0
  }
  http.responder_json(conn, 404, "{\"error\":\"ruta\"}")
  retornar 0
}
funcion main() -> entero {
  sea server = http_escuchar("127.0.0.1", 18092)
  http_servir(server, "manejar", 30000, 4)
  retornar 0
}
BSK
cp "$ROOT/prototipo/plantillas/backend-api/util_http.bsk" "$TMP"/
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1 && break; sleep 0.5; done
pids=()
for i in $(seq 1 20); do curl -s -X POST "http://127.0.0.1:${PORT}/inc" >/dev/null & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
r=$(curl -s "http://127.0.0.1:${PORT}/valor")
echo "$r" | grep -q '"n":20' || { echo "FAIL: $r"; cat "$TMP/out.log" | tail -10; exit 1; }
echo "SMOKE KV ATOMICO OK"

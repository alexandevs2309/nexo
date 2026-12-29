#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=18091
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
  si (metodo == "POST" y ruta == "/poner") {
    sea cuerpo = http_req_cuerpo(conn)
    sea data = json_parsear(cuerpo)
    kv_guardar(texto(json_obtener(data, "clave")), texto(json_obtener(data, "valor")))
    http.responder_json(conn, 200, "{\"ok\":true}")
    retornar 0
  }
  si (metodo == "GET" y ruta == "/ver") {
    sea clave = http.query_param(conn, "clave")
    si (kv_existe(clave)) {
      http.responder_json(conn, 200, "{\"valor\":\"" + kv_leer(clave) + "\"}")
      retornar 0
    }
    http.responder_json(conn, 404, "{\"error\":\"no\"}")
    retornar 0
  }
  http.responder_json(conn, 404, "{\"error\":\"ruta\"}")
  retornar 0
}
funcion main() -> entero {
  sea server = http_escuchar("127.0.0.1", 18091)
  http_servir(server, "manejar", 30000, 2)
  retornar 0
}
BSK
cp "$ROOT/prototipo/plantillas/backend-api/util_http.bsk" "$TMP"/
cleanup() { kill "${PID:-0}" 2>/dev/null || true; wait "${PID:-0}" 2>/dev/null || true; }
trap cleanup EXIT
(cd "$TMP" && cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run app.bsk) >"$TMP/out.log" 2>&1 & PID=$!
for i in $(seq 1 40); do curl -s "http://127.0.0.1:${PORT}/salud" >/dev/null 2>&1 && break; sleep 0.5; done
curl -s -X POST "http://127.0.0.1:${PORT}/poner" -d '{"clave":"k","valor":"v1"}' >/dev/null
r=$(curl -s "http://127.0.0.1:${PORT}/ver?clave=k")
[ "$r" = '{"valor":"v1"}' ] || { echo "FAIL: $r"; exit 1; }
echo "SMOKE KV OK"

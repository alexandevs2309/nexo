# Contrato HTTP Nativo (BASILISCO) — v0 observado

Estado: experimental (documentación de primitivas observadas en runtime nativo).
No wasm32.

## Servidor
- `http_escuchar(host: texto, puerto: entero) -> servidor_http`
- `http_servir(server, handler_nombre: texto, opciones?)` (bloquea; handler por conexión)

## Request (sobre `conn`)
- `http_req_metodo(conn) -> texto`
- `http_req_ruta(conn) -> texto` (ruta completa)
- `http_req_path(conn) -> texto` (sin query)
- `http_req_query(conn) -> texto` (query string completa, sin `?`)
- `http_req_header(conn, nombre: texto) -> texto|nulo`
- `http_req_cuerpo(conn) -> texto`

## Response
- `http_responder(conn, status: entero, headers, body) -> ...`
  - `headers`: mapa u texto (ej. `"Content-Type: application/json; charset=utf-8"`)
  - `body`: texto o valor serializable (según runtime)

## Patrón mínimo recomendado
- Handler `manejar(conn)` con dispatch por método+ruta.
- Responder JSON con helper:
  - `http_responder(conn, 200, "Content-Type: application/json; charset=utf-8", body)`

## Nota
Este contrato documenta lo observado/validado por el ejemplo `prototipo/ejemplos/backend-api/`. Puede ampliarse, pero cambios incompatibles deben documentarse.

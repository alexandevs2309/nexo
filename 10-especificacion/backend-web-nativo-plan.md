# Plan: Backend Web Nativo (BASILISCO) — realista

Estado: BN-1..BN-5 completados localmente (v0 realista).
Enfoque: runtime nativo (no WASM/navegador). Objetivo: APIs/servicios pequeños.

## Meta
Hacer cómodo construir un backend/API pequeño en BASILISCO nativo.

## Sentido
- Dogfooding del lenguaje/runtime.
- Fortalecer BASILISCO como multipropósito.
- Aprovechar base nativa existente (HTTP, JSON, FS, DB, etc.).

## No meta (ahora)
- Competir con frameworks maduros (Nest/Laravel/Go frameworks).
- Escala/producción masiva.
- ORM completo, auth compleja, ecosistema de plugins.

## Alcance v0 (realista)
- Servidor HTTP básico.
- Router por método + ruta (`GET/POST/...`).
- Request/response simple (status, headers, body JSON/texto).
- Manejo de errores consistente (404 JSON).
- 1 ejemplo real pequeño.

## Fases

### BN-1 — Inventario base — HECHO
- Primitivas nativas ya disponibles (no wasm32):
  - Servidor: `http_escuchar`, `http_aceptar`, `http_cerrar_servidor`, `http_servir`.
  - Request: `http_req_metodo`, `http_req_ruta`, `http_req_cuerpo`, `http_req_header`, `http_req_query`, `http_req_path`.
  - Response: `http_responder`, `http_responder_archivo`, `http_responder_chunked`, `http_responder_inicio/enviar_chunk/fin`.
  - Cliente: `http_get`, `http_post`.
  - Extra: `http_siguiente`, `http_metricas`.
- Firmas clave observadas:
  - `http_escuchar(host, puerto)`
  - `http_servir(server, "handler", opciones?)` (handler recibe `conn`)
  - `http_responder(conn, status, headers, body)`
  - `http_req_query(conn)` devuelve query string completa.

### BN-2 — Núcleo servidor/router — HECHO (patrón mínimo)
- Router mínimo por `si` + `metodo/ruta` en BASILISCO.

### BN-3 — Middleware/errores — HECHO (mínimo)
- Helper `responder_json(conn, status, body)` y 404 JSON.

### BN-4 — Ejemplo real — VALIDADO
- `prototipo/ejemplos/backend-api/app.bsk` (GET /salud, GET /hola, POST /eco, 404).
- `bsk check` OK.
- Smoke manual OK (curl salud/hola/eco/404).

### BN-5 — Docs + smoke — HECHO
- README: `prototipo/ejemplos/backend-api/README.md`
- Smoke: `prototipo/ejemplos/backend-api/smoke.sh` (SMOKE BACKEND OK).

## Criterio de hecho
Se puede crear una API pequeña en BASILISCO nativo con rutas y JSON siguiendo docs, sin tocar internals.

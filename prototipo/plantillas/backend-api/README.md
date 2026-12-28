# Plantilla Backend API (BASILISCO nativo, experimental)

## Archivos
- `app.bsk` — API mínima (lista para copiar/ejecutar)
- `util_http.bsk` — helpers reutilizables (copiar en tu proyecto)
- `smoke.sh` — smoke de verificación

## Ejecutar
```bash
cargo run -q -p basilisco -- run prototipo/plantillas/backend-api/app.bsk
```

## Smoke
```bash
bash prototipo/plantillas/backend-api/smoke.sh
```

## Notas
- Usa primitivas nativas: `http_escuchar`, `http_servir`, `http_req_*`, `http_responder`.
- Incluye helpers: `responder_json`, `query_param`.
- `http_req_query(conn)` devuelve la query string completa; `query_param` la parsea (caso simple).

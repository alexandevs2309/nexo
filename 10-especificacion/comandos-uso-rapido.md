# Comandos de uso rápido (estable/experimental)

## Frontend web (experimental)
```bash
# construir pkg wasm (desde prototipo/)
./prototipo/scripts/web_app.sh build-pkg

# crear app desde plantilla
./prototipo/scripts/web_app.sh nueva /tmp/mi-app
./prototipo/scripts/web_app.sh servir /tmp/mi-app

# smoke estructura framework
./prototipo/scripts/web_app.sh smoke
```

## Backend nativo (experimental)
```bash
# plantilla
cargo run -q -p basilisco -- run prototipo/plantillas/backend-api/app.bsk

# ejemplo
cargo run -q -p basilisco -- run prototipo/ejemplos/backend-api/app.bsk

# smoke
bash prototipo/plantillas/backend-api/smoke.sh
bash prototipo/ejemplos/backend-api/smoke.sh
```

## Firmas HTTP (recordatorio)
- `http_escuchar(host, puerto)`
- `http_responder(conn, status, headers, body)`
- `http_req_query(conn)` devuelve query string completa

# Comandos de uso rápido (estable/experimental)

## Frontend web (experimental)
```bash
# construir pkg wasm (desde prototipo/)
wasm-pack build --target web --out-dir web/pkg -- --features wasm-web

# crear app desde plantilla
./prototipo/scripts/web_app.sh nueva /tmp/mi-app
./prototipo/scripts/web_app.sh servir /tmp/mi-app

# smoke estructura framework
node prototipo/web/smoke-framework.mjs
```

## Backend nativo (experimental)
```bash
# ejecutar ejemplo
cargo run -q -p basilisco -- run prototipo/ejemplos/backend-api/app.bsk

# smoke
bash prototipo/ejemplos/backend-api/smoke.sh
```

## Firmas HTTP (recordatorio)
- `http_escuchar(host, puerto)`
- `http_responder(conn, status, headers, body)`
- `http_req_query(conn)` devuelve query string completa

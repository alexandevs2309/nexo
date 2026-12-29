# Guía de despliegue (web/frontend y backend)

## Frontend (WASM)
- Construir pkg: `wasm-pack build --target web --out-dir web/pkg -- --features wasm-web` (en `prototipo/`).
- Servir estático: cualquier servidor estático apuntando al directorio web/app.
- Docker playground: `Dockerfile.playground` (construye pkg y sirve).

## Backend (nativo)
- Compilar: `cargo build --release -p basilisco` (en `prototipo/`).
- Ejecutar: `basilisco run app.bsk` (o binario release).
- Reverse proxy (nginx/caddy) delante para TLS/dominio.
- Estado en memoria: usar `max_workers 1` o almacenamiento externo.

## Límites
- No producción masiva.
- Revisar CORS/headers según despliegue.

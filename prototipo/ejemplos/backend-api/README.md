# Backend API (BASILISCO nativo, realista)

Ejemplo mínimo de API con runtime nativo.

## Rutas
- `GET /salud` -> JSON
- `GET /hola` -> JSON
- `POST /eco` -> devuelve el cuerpo recibido
- otras -> 404 JSON

## Ejecutar
```bash
# desde la raíz del repo
cargo run -q -p basilisco -- run prototipo/ejemplos/backend-api/app.bsk
```

## Probar
```bash
curl http://127.0.0.1:8080/salud
curl http://127.0.0.1:8080/hola
curl -X POST http://127.0.0.1:8080/eco -d '{"x":1}' -H 'Content-Type: application/json'
```

## Notas
- Usa primitivas nativas existentes: `http_escuchar/http_servir/http_req_*/http_responder`.
- Firma real observada: `http_escuchar(host, puerto)`, `http_responder(conn, status, headers, body)`.
- Sin estado mutable compartido (ejemplo simple y seguro).
- Experimental.

## Smoke
```bash
bash prototipo/ejemplos/backend-api/smoke.sh
```

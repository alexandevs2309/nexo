# Integraciones externas (base)

## DB (SQLite) — disponible
- `db_ejecutar(ruta_db, sql)` -> filas afectadas
- `db_consultar(ruta_db, sql)` -> JSON (lista de objetos)
- Motor: SQLite (rusqlite bundled). Uso local/embebido.

## Auth (JWT HS256) — disponible
- `jwt_firmar_hs256(claims_json, secreto)` -> token
- `jwt_verificar_hs256(token, secreto)` -> claims JSON o `""` si inválido
- Demo: endpoint `/api/privado_jwt` en `fullstack-tareas`.

## Observabilidad
- JSON: `http_metricas()` / `/api/metricas`
- Logs: `[basilisco-http]`

## Releases
- Ver `versionado-releases.md` y `CHANGELOG.md`.

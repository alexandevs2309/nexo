# Contrato API Backend v0 (experimental)

## Respuestas
- JSON: `Content-Type: application/json; charset=utf-8`
- Error: `{"error":"<mensaje>"}`
- Éxito: objeto/array JSON según endpoint.

## Helpers (`util_http.bsk`)
- `responder_json(conn, status, body)`
- `responder_error(conn, status, mensaje)`
- `query_param(conn, nombre)`
- `requerir_texto(valor, nombre, max_len)` -> `""` si ok, o mensaje de error
- `requerir_auth(conn, token_esperado)` -> `""` si ok, o `"no autorizado"`
- `rate_limit(conn, limite)` -> `""` si ok, o `"rate limit"` (contador KV por IP/header; sin TTL, mínimo)

## Seguridad/validación mínima
- Validar body/params requeridos y longitud.
- Auth por Bearer token (hook simple) cuando aplique.
- Límite body/headers lo aplica servidor (`http_servir` opciones).

## Observabilidad
- `http_metricas()` para métricas básicas.
- Logs `[basilisco-http]` en servidor.

## Limitaciones
- Sin framework router completo.
- Sin escape JSON completo para strings arbitrarios (usar patrones seguros/json_serializar cuando sea posible).

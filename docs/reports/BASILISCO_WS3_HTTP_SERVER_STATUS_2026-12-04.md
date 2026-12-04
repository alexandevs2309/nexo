# BASILISCO — Estado WS3 HTTP server (experimental)

> **Fecha:** 2026-12-04  
> **Estado:** Experimental / no productivo / no certificado  
> **Base:** commit `2595db5` + cambios locales sin commit  
> **Decisión:** usuario aprobó RFC-RT-001 y RFC-RT-002 para implementación WS3 experimental (2026-12-04)

## Alcance implementado

Builtins en TW+VM: `http_escuchar`, `http_aceptar`, `http_responder`, `http_cerrar_servidor`, `http_req_metodo`, `http_req_ruta`, `http_req_cuerpo`, `http_req_header`, `http_req_query`, `http_req_path`, `http_servir`, `http_siguiente`.
`iniciar_tarea` acepta args extra (dispatcher concurrente por conexión).

## Hardening/parser

- Request-line: método token ASCII, ruta `/`|`*`, `HTTP/1.0|1.1`, máx 8KB, sin tokens extra. Error => `400/414`.
- Headers: token RFC, máx 100, máx 8KB/línea, bloque >16KB o buffer 64KB => `431/400`.
- Body: `Content-Length` > 1MB => `413`; `Transfer-Encoding: chunked` => `501`.
- Timeout lectura headers => `408`. Conexión malformada/incompleta => `400` y server reintenta accept.
- Keep-alive HTTP/1.1 real: `http_responder` mantiene conexión cuando aplica, `http_siguiente` lee la siguiente request, y `http_servir` itera requests keep-alive por conexión.
- Respuesta: `Connection: keep-alive` o `close` según request/estado; `Content-Length` auto si falta.
- `http_aceptar` soporta `max_body_bytes` opcional (3er arg).

## Evidencia local

- `cargo check` PASS
- `cargo fmt --check` PASS
- `cargo clippy --all-targets --all-features -- -D warnings` PASS
- `cargo test --test diferencial_vm` PASS (154 passed, 0 failed)
- `cargo test --test http_server_ws3 -- --test-threads=1` PASS (19 passed, 0 failed; incluye 400/408/413/414/431/501, TW, resiliencia fuzz smoke, carga 50 req secuencial, concurrencia por tareas, límite body configurable, connection close, http_servir pool, keep-alive 2 requests, http_servir keep-alive)

## Límites / no reclamado

- No TLS, HTTP/2, keep-alive, chunked, multipart, streaming, websocket.
- Parser HTTP unificado en helper compartido (aceptar/servir/siguiente, TW+VM).
- Concurrencia: `http_servir(srv, handler, timeout_ms?, max_workers?)` con pool acotado/backpressure (TW+VM). También `iniciar_tarea("handler", conn)` manual.
- Sin fuzzing cargo-fuzz/afl; sin benchmark formal publicado; sin certificación multiplataforma.
- No registry productivo / D3 completo / D2 certificado. No modificar governance files.

# BASILISCO WS3 P2/P3 Status

Fecha: 2026-12-04
Estado: avance local honesto; P3 no cerrado por bloqueos externos/gobernanza.

## P2
### Streaming/chunked/archivos estáticos (parcial implementado)
- Implementado: `http_responder_archivo(conn, status, content_type, ruta)` en TW+VM (sirve archivo con Content-Length).
- Implementado: `http_responder_chunked(conn, status, content_type, body)` en TW (Transfer-Encoding: chunked).
- Chunked request: sigue rechazado con `501` (explícito, no silencioso).
- Falta: streaming real por chunks múltiples API, sendfile/zero-copy, static dir con hardening de paths.

### Observabilidad (básico implementado)
- Implementado: `http_metricas()` en TW+VM con contadores (`requests_total`, `responses_total`, `errors_total`, `active_connections`).
- Falta: logs estructurados, latencias/histogramas, export Prometheus/OTel.

### CI remoto verde + evidencia matriz
- Local: `cargo fmt/check/clippy` y tests WS3/diferencial_vm PASS en esta máquina.
- Remoto: no verificado en esta sesión (sin evidencia de run verde completo de matriz). No se declara CI verde.

## P3
### TLS/terminación segura (no implementado en runtime)
- No hay TLS nativo en runtime WS3.
- Despliegue seguro recomendado por ahora: terminación TLS en reverse proxy (Caddy/Nginx/Traefik) delante de `http_servir`.
- Para TLS nativo se requiere decisión de dependencia (rustls/native-tls), diseño y pruebas.

### D2 certificación multiplataforma (BLOQUEADO)
- Sin runners/evidencia reproducible Windows/macOS/Linux ARM64 en esta sesión.
- No se declara certificación.

### D3 registry/paquetes productivo (BLOQUEADO)
- Bloqueado por gobernanza/infra/decisión de producto.
- No se declara productivo.

## Validación local relacionada
- `http_responder_archivo` y `http_metricas` smoke manual OK.
- Suite WS3 20 PASS y diferencial_vm 154 PASS antes del último cambio pequeño; clippy/check/fmt OK después.

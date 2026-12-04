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
### TLS/terminación segura (implementado básico en runtime)
- Implementado: `https_escuchar(host, puerto, cert_pem, key_pem)` en TW+VM (rustls). `http_servir/http_aceptar` aceptan conexiones TLS.
- Smoke local: curl `https://127.0.0.1:18443/` con cert self-signed respondió `hola tls`.
- Limitación: configuración mínima (sin mTLS/SNI avanzado/reload de certs). Recomendado seguir soportando reverse proxy para despliegues complejos.

### D2 certificación multiplataforma (BLOQUEADO)
- Sin runners/evidencia reproducible Windows/macOS/Linux ARM64 en esta sesión.
- No se declara certificación.

### D3 registry/paquetes productivo (BLOQUEADO)
- Bloqueado por gobernanza/infra/decisión de producto.
- No se declara productivo.

## Validación local relacionada
- `http_responder_archivo` y `http_metricas` smoke manual OK.
- TLS smoke manual OK (`https_escuchar` + `curl -sk` => respuesta correcta).
- Suite WS3 20 PASS y diferencial_vm 154 PASS antes de TLS; clippy/check/fmt OK después del cambio TLS.

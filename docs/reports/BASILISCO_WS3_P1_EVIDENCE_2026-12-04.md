# BASILISCO WS3 P1 Evidence

Fecha: 2026-12-04
Estado: evidencia local (no CI remota, no certificación)

## Alcance P1 trabajado
- Límites configurables: `http_servir` acepta config mapa/posicional (`timeout_ms`, `max_workers`, `max_body_bytes`, `read_timeout_ms`, `max_header_bytes`, `max_headers`) en TW+VM. `http_aceptar` mantiene `max_body_bytes` opcional.
- DX: ejemplo framework `basilisco-web/app.bsk` (router por método/ruta, JSON/HTML, query, echo POST) usando `http_servir`.
- Bench reproducible: `basilisco-web/bench_p1.sh` (curl-loop, sin wrk/hey). 
- Fuzz harness: `prototipo/fuzz/` (cargo-fuzz target skeleton) + `http_parsear_request_bytes` + smoke test.

## Bench local (reproducible, limitado)
- Comando: `bash bench_p1.sh 18165 3 4`
- Resultado: `total=239 ok=239 errors=0 rps=79.7 latency_ms p50=47.65 p95=79.79 p99=90.84 avg=50.20 max=130.37`
- Método: loop de `curl` por request (overhead de proceso domina). No equivale a wrk/hey ni a rendimiento productivo.

## Fuzz
- `cargo-fuzz` target creado: `prototipo/fuzz/fuzz_targets/http_parse.rs`.
- Ejecución cargo-fuzz: no ejecutada en esta sesión (herramienta no verificada/instalada aquí).
- Smoke de parser bytes añadido en tests (`ws3_http_parser_bytes_smoke`).

## Pendientes P1
- Ejecutar fuzz real (cargo-fuzz/clusterfuzz) por tiempo sostenido.
- Bench con wrk/hey/k6 y perfil CPU/RAM; comparar con baseline.
- Exponer límites configurables también por config en `http_aceptar/http_siguiente` (API completa).
- DX framework: router/middleware/errores como librería BSK reutilizable (no solo ejemplo).

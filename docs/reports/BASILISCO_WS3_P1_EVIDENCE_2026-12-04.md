# BASILISCO WS3 P1 Evidence

Fecha: 2026-12-04
Estado: evidencia local verificada (no CI remota, no certificación)

## P1-1 Límites configurables (completo en API WS3)
- `http_servir(srv, handler, config)` acepta mapa/posicional en TW+VM: `timeout_ms`, `max_workers`, `max_body_bytes`, `read_timeout_ms`, `max_header_bytes`, `max_headers`.
- `http_aceptar` acepta mapa/posicional (`timeout_ms`, `max_body_bytes`, `read_timeout_ms`, `max_header_bytes`, `max_headers`) + compatibilidad posicional.
- `http_siguiente` acepta mapa/posicional (`timeout_ms`, `max_body_bytes`, `max_header_bytes`, `max_headers`) + compatibilidad posicional.
- Smoke real: server con config mapa (`json_parsear`) respondió 200.

## P1-2 Fuzz ejecutado
- Parser bytes: `basilisco::evaluador::http_parsear_request_bytes`.
- Fuzz in-process sostenido (determinístico): 200.000 casos aleatorios, 0 crashes, `ok=0 err=200000` (sin panics).
- Fuzz integración (servidor real, 10s, payloads aleatorios): `fuzz_sent=26 responses_http=6 server_alive_after=1`.
- cargo-fuzz target: `prototipo/fuzz/fuzz_targets/http_parse.rs` (estructura lista; ejecución cargo-fuzz no corrida en esta sesión por tooling).

## P1-3 Bench formal reproducible (local)
- Método: socket TCP directo (sin spawn por request), 8 workers, 10s, `Connection: close`, endpoint `/salud`.
- Comando/script: Python inline (registrado en este reporte) contra `http_servir` config mapa.
- Resultado: `total=6205 ok=6205 errors=0 rps=620.5`
- Latencia: `p50=12.11ms p95=25.13ms p99=41.44ms avg=12.86ms min=0.67ms max=100.38ms`
- Recursos servidor (muestreo ps): `cpu_pct_max=0.0 rss_kb_max=3672 samples=10`
- Limitación: bench local, una máquina, sin wrk/hey/k6; no es baseline productivo.

## P1-4 DX framework reusable
- Ejemplo app: `/home/auron/Documentos/Proyecto predeterminado/basilisco-web/app.bsk`.
- Helper framework reusable: `/home/auron/Documentos/Proyecto predeterminado/basilisco-web/framework.bsk` (helpers respuesta/log/errores, convención handler).
- Server real usa `http_servir` + config + routing por método/ruta/query/body.

## Validación
- `cargo fmt` OK
- `cargo check` OK
- `cargo clippy --all-targets --all-features -- -D warnings` OK
- `cargo test --test http_server_ws3 -- --test-threads=1` PASS (19)
- `ws3_http_parser_bytes_smoke` PASS
- fuzz bytes sostenido PASS (200k)

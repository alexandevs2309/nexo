# BASILISCO — Harness de benchmark para framework web (borrador)

> **Fecha:** 2026-12-04 | **Estado:** Borrador | **Aplica a:** WS3/WS6

## Objetivo
Medir de forma reproducible el MVP HTTP/framework sin hacer claims de producción.

## Métricas mínimas
- Throughput (req/s), latencia p50/p95/p99.
- Errores (4xx/5xx/timeouts).
- Uso CPU/memoria del proceso servidor.
- Estabilidad bajo carga sostenida (5-10 min).

## Escenarios
1. **GET /hola** texto plano.
2. **POST /echo** JSON pequeño (<=1KB).
3. **Payload límite** cercano a max body.
4. **Concurrencia**: 1, 10, 50, 100 conexiones (según límite definido).
5. **Malformed/slow**: request inválida, timeout.

## Entorno de reporte
- CPU/RAM/OS/kernel, commit, fecha, config límites.
- Comando exacto, herramienta (wrk/hey/ab), warmup, duración, repeticiones.

## Regla
No publicar comparativas con otros frameworks sin metodología equivalente y reproducible.

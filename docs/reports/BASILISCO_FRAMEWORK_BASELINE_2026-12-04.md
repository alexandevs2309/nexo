# BASILISCO — Baseline de readiness para microframework (WS1)

> **Fecha:** 2026-12-04  
> **Tipo:** baseline técnico (inventario + gaps + evidencia mínima)  
> **Estado:** Borrador de evidencia  
> **Commit:** `2595db5` (main local al momento del baseline)  
> **Relacionado:** `BASILISCO_FRAMEWORK_READINESS_PLAN_2026-12-04.md`, D3-A (sockets/HTTP server diferido hasta diseño aprobado)

## 1. Resumen ejecutivo

BASILISCO 0.8.0 tiene base de lenguaje/tooling suficiente para experimentar, pero **no está framework-ready**. Los bloqueantes principales para un microframework web son runtime de red/HTTP server (diferido por D3-A), modelo IO/async no definido para este caso, y falta de evidencia de rendimiento/seguridad/multiplataforma.

## 2. Baseline verificado (2026-12-04)

| Check | Comando | Resultado | Nota |
|---|---|---:|---|
| Compilación | `cd prototipo && cargo check` | PASS | Finished dev profile, 3.93s |
| Paridad TW↔VM | `cd prototipo && cargo test --test diferencial_vm` | PASS | 154 passed; 0 failed; 0 ignored |

Evidencia es local a este entorno/commit; no equivale a CI remoto verde.

## 3. Inventario relevante (resumen)

| Capacidad | Estado observado | Evidencia | Riesgo para framework |
|---|---|---|---|
| Sintaxis, funciones, control flujo | Implementado | diferencial_vm + stdlib/tests | Bajo |
| Tipos/genéricos/structs/enums/traits/coincidir | Implementado en 0.8.0 | docs/código | Medio (ergonomía/edge cases) |
| Colecciones/texto/JSON/numérico/fecha | Implementado/observado | C4.1 inventario, conformidad | Medio (contratos formales incompletos) |
| Archivos/FS | Implementado | C4.1, D1-A | Medio (sandbox/límites) |
| Errores con ubicación | Implementado | CLI/tests | Medio (consistencia categorías) |
| Concurrencia tareas/canales | Implementado | diferencial_vm | Medio (no es modelo HTTP async completo) |
| HTTP cliente (`http_get`, etc.) | Implementado/observado | inventario previo | Medio (API/errores/robustez) |
| HTTP server / sockets TCP | **Diferido (D3-A)** | decisión pendiente | **Alto/Bloqueante** |
| Paquetes BPK/registry | Implementado/aislado | D3 status | Alto (no productivo) |
| Multiplataforma certificada | Linux x64 verificado | D2 status | Alto |
| Seguridad/hardening web | No definido | — | **Alto/Bloqueante** |
| Benchmarks reproducibles | No establecidos | — | Alto |

## 4. Gaps por requisito de microframework web

| Requisito framework | Estado | Gap | Prioridad |
|---|---|---|---|
| Escuchar puerto HTTP | Falta | D3-A: diseño+implementación HTTP server | P0 |
| Routing por método/ruta | Falta | capa framework; depende de server | P0 |
| Request/response (headers/body/status) | Falta | API stdlib/runtime | P0 |
| JSON request/response | Parcial | JSON existe; faltan helpers HTTP/errores | P1 |
| Middleware simple | Falta | diseño en BASILISCO/stdlib | P1 |
| Manejo errores 4xx/5xx | Parcial | errores existen; falta convención HTTP | P1 |
| Logging/observabilidad | Parcial | `mostrar`/CLI; falta logging estructurado | P2 |
| Timeouts/límites | Falta | crítico para seguridad | P0 |
| Concurrencia por conexión | Parcial | tareas/canales existen; falta integración IO | P0 |
| Tests de integración HTTP | Falta | harness de server + cliente | P0 |
| Packaging framework | Parcial | BPK existe; registry no productivo | P1 |
| Docs “hello web” | Falta | depende de runtime | P1 |

## 5. Riesgos inmediatos

- **Diseño prematuro**: implementar HTTP server sin RFC aprobado crea deuda (D3-A).
- **Seguridad**: exponer server sin límites/timeouts/fuzz es riesgoso.
- **Paridad**: nuevas primitivas deben entrar con pruebas TW↔VM.
- **Expectativas**: no comunicar “framework ready”.

## 6. Recomendación inmediata

1. Aprobar RFC-FW-001 (alcance microframework).
2. Redactar/aprobar RFC-RT-001 (modelo IO) y RFC-RT-002 (TCP/HTTP server mínimo).
3. Solo tras aprobación, implementar WS3 MVP con tests/fuzz/diferencial.

## 7. Comandos de reproducción

```bash
cd prototipo
cargo check
cargo test --test diferencial_vm
```

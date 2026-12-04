# RFC-RT-001 — Modelo de IO para runtime web BASILISCO

> **Fecha:** 2026-12-04 (borrador v2)  
> **Estado:** Aprobado para implementación experimental WS3 (decisión usuario 2026-12-04)  
> **Tipo:** Diseño (sin implementación)  
> **Desbloquea:** RFC-RT-002 implementación solo tras aprobación explícita

## 1. Decisión propuesta

Para el MVP web, adoptar **Opción A: IO bloqueante + despacho por tarea limitada**, usando primitivas existentes de tareas/canales donde aplique, con timeouts y límites duros.

## 2. Por qué no async/await en MVP

- Requiere cambios profundos en runtime/lenguaje/diagnósticos.
- Aumenta superficie de bugs TW↔VM.
- 0.x necesita validar DX real antes de comprometer semántica async.

## 3. Modelo MVP

- `http_escuchar` crea socket listener.
- Loop de aceptación: `http_aceptar` con timeout.
- Cada conexión se procesa en tarea acotada o en modo secuencial configurable (MVP: secuencial por defecto, tarea opt-in).
- Toda lectura/escritura con timeout.
- Límite de concurrencia: `max_conexiones`, cola/backlog, rechazo 503/close.

## 4. API de errores (borrador)

Errores diagnósticos explícitos, sin panic por input externo:
- `TimeoutRed`, `ConexionCerrada`, `LimiteExcedido`, `SolicitudInvalida`, `ErrorIO`.

## 5. Requisitos de paridad

Toda builtin nueva expuesta al lenguaje: misma semántica en TW y VM, tests diferenciales + integración.

## 6. Criterios de aceptación

- Aprobación explícita.
- Tabla de límites por defecto documentada.
- Plan de pruebas (unit/integration/fuzz/carga básica).

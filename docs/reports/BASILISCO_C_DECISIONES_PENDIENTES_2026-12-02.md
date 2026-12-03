# BASILISCO C — Decisiones pendientes (propuesta)

> **Fecha:** 2026-12-02  
> **Estado:** APROBADO por humano 2026-12-02 — D1-A, D2-A, D3-A, D4-A. Implementación por slices con evidencia.  
> **Contexto:** hallazgos C1-C6.

## Decisión 1 — N6 Política de rutas (seguridad vs compatibilidad)
- **Hallazgo:** `abrir` no usa `validar_ruta_archivo`; `existe_archivo/leer_archivo/escribir_archivo` sí.
- **Opción A (recomendada):** unificar validación en `abrir` y documentar. Más seguro/consistente. **Riesgo:** rompe programas que abren rutas fuera de root/cwd.
- **Opción B:** mantener excepción de `abrir`, documentarla explícitamente como límite de seguridad.
- **Necesita:** decisión + política de migración si A.

## Decisión 2 — C2.2/C3.3 Diagnósticos de concurrencia/HTTP
- **Hallazgo:** errores concurrencia a menudo `NoSoportado`; HTTP/red mapeado a `FFIInvalido`.
- **Opción A (recomendada en 0.x, Política A):** introducir causas/códigos más específicos, con tabla de equivalencia y tests. API Rust no garantizada, pero diagnósticos pueden afectar tooling/usuarios.
- **Opción B:** conservar mapeo actual y solo mejorar mensajes.
- **Necesita:** decisión de compatibilidad de diagnósticos.

## Decisión 3 — C3.4 Sockets/HTTP server
- **Hallazgo:** no hay sockets/TCP/HTTP server; insuficiente para frameworks sobre red.
- **Opción A:** diferir implementación hasta diseño aprobado (recomendada ahora).
- **Opción B:** diseñar MVP mínimo (TCP listen/accept/read/write/close) con alcance y riesgos aprobados.
- **Necesita:** decisión de alcance/prioridad.

## Decisión 4 — R4 UTF-8 inválido en retorno FFI texto
- **Estado actual:** `to_string_lossy()` reemplaza; documentado en C1.1.
- **Opción A (recomendada por ahora):** mantener, documentado.
- **Opción B:** error en UTF-8 inválido. Más estricto, posible ruptura.
- **Necesita:** decisión de contrato.
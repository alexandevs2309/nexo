# Checklist de lanzamiento — BASILISCO

Checklist **interactivo** (Markdown). Marcar `[x]` solo cuando haya evidencia (comando, test, CI, doc, release).  
Regla: no marcar por opinión; enlazar evidencia en la columna “Evidencia”.

**Estado actual (2026-12-23):** base técnica fuerte (v0.8.1), pero no lista para 1.0 multipropósito. Objetivo inmediato: **Alpha honesta**.

## Cómo usar
- [ ] = pendiente
- [x] = completado con evidencia
- Al cerrar un ítem: agregar enlace/ruta/comando en “Evidencia”.
- Si un ítem se parte, crear subítems y mantener el original hasta cerrar todos.

---

## Fase 0 — Verificación base (orden inmediato)
- [x] `cargo fmt --check` en verde (local). Evidencia: ejecución 2026-12-23.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` en verde. Evidencia: ejecución 2026-12-23.
- [x] `cargo test --workspace --no-fail-fast` en verde (local). Evidencia: ejecución 2026-12-23 (sin FAILED en salida).
- [ ] CI verde en matriz declarada (Linux/macOS/Windows). Evidencia: ____ 
- [ ] Conteo de tests/estado registrado en reporte reproducible. Evidencia: ____ 

## Fase 1 — Contrato y corrección (Alpha)
- [x] ISS-001 div/mod por cero literal detectado en `analizar` (modo estricto). Evidencia: ISS-001 VERIFIED 2026-12-23 05:55
- [x] ISS-002 `longitud(42)` rechazado en `analizar`. Evidencia: ISS-002 VERIFIED 2026-12-23 05:55
- [x] ISS-003 llamada a no-función rechazada en `analizar`. Evidencia: ISS-003 VERIFIED 2026-12-23 05:55
- [x] ISS-004 `para cada` sobre no-iterable rechazado en `analizar`. Evidencia: ISS-004 VERIFIED 2026-12-23 05:55
- [x] ISS-005 índice literal fuera de rango rechazado (conservador). Evidencia: ISS-005 VERIFIED 2026-12-23 05:55
- [ ] BL-001: matriz completa de divergencias `analizar` vs `run` definida. Evidencia: ____ 
- [ ] BL-001: validación de firmas/tipos para builtins con firma clara (resto). Evidencia: ____ 
- [ ] Contrato documentado: qué valida `analizar` vs pipeline compartido. Evidencia: ____ 
- [ ] GAP-003/004/026: uso-antes-de-init, spans y diagnósticos consistentes (casos P1). Evidencia: ____ 
- [ ] GAP-028/029: límites/cobertura de verificadores HIR/MIR revalidados y documentados. Evidencia: ____ 

## Fase 2 — Documentación y “verdad única” (Alpha)
- [x] README alinea versión de manifiesto con `Cargo.toml` (0.8.1). Evidencia: `README.md`.
- [x] Registro de brechas/matriz reconciliados al estado observado v0.8.1. Evidencia: `10-especificacion/registro-de-brechas.md`, `matriz-capacidades-basilisco.md`.
- [ ] README/spec/estado sin contradicciones de versión/soporte. Evidencia: ____ 
- [ ] Documento de límites soportados/no soportados por release. Evidencia: ____ 
- [ ] Quickstart verificado desde cero (instalar → crear → run → test). Evidencia: ____ 

## Fase 3 — Empaquetado y operación (Alpha)
- [ ] Instalación Linux/macOS/Windows documentada y probada. Evidencia: ____ 
- [ ] Artefactos release reproducibles (checksums/firmas). Evidencia: ____ 
- [ ] `self-update`/doctor verificados end-to-end. Evidencia: ____ 
- [ ] Paquetes locales (`add/install/update/lock`) verificados en flujo limpio. Evidencia: ____ 
- [ ] Registry E2E reproducible en CI/harness sin pasos manuales (GAP-045). Evidencia: ____ 

## Fase 4 — Calidad de lenguaje (Beta)
- [ ] Modelo de memoria/recursos definido (GAP-011, ADR). Evidencia: ____ 
- [ ] Semántica de tipos/errores cerrada para núcleo estable. Evidencia: ____ 
- [ ] Stdlib núcleo estable y documentada (fs/io/json/texto/tiempo/proceso/red). Evidencia: ____ 
- [ ] Concurrencia con contrato final (cancelación/timeout o exclusión explícita) (GAP-053). Evidencia: ____ 
- [ ] FFI con política de seguridad y alcance claro (GAP-015). Evidencia: ____ 
- [ ] Suite de conformidad del núcleo publicada. Evidencia: ____ 

## Fase 5 — Ecosistema y DX (Beta)
- [ ] LSP estable (diagnósticos, go-to-def, hover, refs) con tests. Evidencia: ____ 
- [ ] DAP estable (breakpoints/step/vars) con tests. Evidencia: ____ 
- [ ] Linter/formatter con contrato claro. Evidencia: ____ 
- [ ] Extensión VSCode alineada a capacidades reales. Evidencia: ____ 
- [ ] Docs de API stdlib generadas/publicadas. Evidencia: ____ 

## Fase 6 — Producción / 1.0
- [ ] Backend nativo con subconjunto contractual y paridad probada (GAP-042). Evidencia: ____ 
- [ ] WASM con objetivo definido y soporte real/e2e (GAP-043). Evidencia: ____ 
- [ ] Benchmarks reproducibles y presupuesto de rendimiento. Evidencia: ____ 
- [ ] Sandbox/permisos/limites de recursos. Evidencia: ____ 
- [ ] Política de compatibilidad SemVer + migraciones. Evidencia: ____ 
- [ ] Release 1.0 con notas, artefactos, checksums y soporte declarado. Evidencia: ____ 

---

## Registro rápido de cierres
| Fecha | Ítem | Evidencia | Responsable/nota |
|---|---|---|---|
| 2026-12-23 | Fase 0 fmt/clippy/tests local | comandos locales OK | sesión auditoría/cierre ISS |
| 2026-12-23 | ISS-001..006 | tests semántico/cli/modulos_e2e + workspace | FIXED_UNVERIFIED→VERIFIED (local) |

# BASILISCO C5 — Auditoría Runtime/VM (estado actual)

> **Fecha:** 2026-12-02  
> **Bloque:** C5 Runtime/VM confiable (Fase C)  
> **Tipo:** auditoría rápida, sin cambios de comportamiento

## 1. Resumen ejecutivo

El runtime/VM tiene cobertura de paridad amplia (`diferencial_vm.rs` ~1590 líneas) y ha pasado por auditorías/fases previas. No se observan TODO/FIXME obvios en `vm.rs`/`evaluador.rs`. La confianza restante está en bordes, diagnósticos, y robustez ante entradas patológicas.

**Dictamen C5 actual:** **PARCIAL / RAZONABLE, CON BORDES POR ENDURECER**.

## 2. Evidencia observada

- `prototipo/tests/diferencial_vm.rs`: suite grande de paridad TW↔VM.
- `prototipo/tests/vm_debug_control.rs`: control/debug VM.
- Fase 14/15 cerradas con evidencia de workspace PASS.

## 3. Hallazgos

### R5-1 — Diagnósticos no uniformes entre dominios (MEDIO)
- Concurrencia/HTTP usan `NoSoportado`/`FFIInvalido` en casos no ideales (ya reportado en C2/C3).

### R5-2 — Uso de `unwrap()` en rutas de runtime (BAJO/MEDIO)
- Hay `unwrap()` en locks/canales/tareas; envenenamiento de mutex se maneja a veces con `unwrap_or_else(|e| e.into_inner())`, a veces con `unwrap()`. Riesgo de pánico en escenarios de poison.

### R5-3 — Límites de ejecución/recursos no totalmente documentados (MEDIO)
- Límite iteraciones mientras existe (`LIMITE_ITERACIONES`); otros límites (stack, memoria, tamaño colecciones, tareas/canales) no centralizados en doc de usuario.

### R5-4 — Rendimiento/memoria sin baseline reciente (BAJO)
- C5 pide medir solo donde haya evidencia de problema; no hay baseline en este audit.

## 4. Slices recomendados

1. **C5.1 Doc de límites de runtime**: iteraciones, concurrencia, archivos, errores.
2. **C5.2 Hardening de mutex poison**: normalizar `lock().unwrap_or_else(|e| e.into_inner())` en rutas críticas.
3. **C5.3 Casos borde diferenciales dirigidos**: solo si aparecen bugs reales.
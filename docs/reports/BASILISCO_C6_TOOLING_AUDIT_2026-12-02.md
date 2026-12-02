# BASILISCO C6 — Auditoría de tooling (estado actual)

> **Fecha:** 2026-12-02  
> **Bloque:** C6 Tooling confiable (Fase C)  
> **Tipo:** auditoría rápida, sin cambios de comportamiento

## 1. Resumen ejecutivo

El tooling tiene cobertura de tests significativa: CLI (1754 líneas), LSP (971), formateador (206), además de tests de VM/debug/editor E2E en el repo. La base es utilizable, pero "confiable día a día" requiere revisar consistencia de códigos de salida, mensajes accionables, y smoke LSP/DAP en matriz.

**Dictamen C6 actual:** **PARCIAL / BUENA BASE, FALTA ENDURECIMIENTO OPERATIVO**.

## 2. Evidencia observada

- `prototipo/tests/cli.rs` (1754 líneas)
- `prototipo/tests/lsp.rs` (971 líneas)
- `prototipo/tests/formateador.rs` (206 líneas)
- `editors/vscode-basilisco/test/suite/e2e.test.js` (ajustado en 0572cb0 para estabilidad)
- CLI en `prototipo/src/cli.rs`; LSP en `prototipo/src/lsp.rs`.

## 3. Hallazgos

### T6-1 — Códigos de salida/mensajes no auditados integralmente aquí (MEDIO)
- Hay tests CLI, pero falta una tabla explícita de comandos -> códigos de salida/errores esperados para usuarios.

### T6-2 — LSP/DAP smoke multiplataforma no certificado (MEDIO)
- LSP tiene tests; DAP/editor E2E depende de entorno. Estabilidad mejorada en e2e reciente, pero no certificación amplia.

### T6-3 — `doctor`/diagnósticos accionables (BAJO/MEDIO)
- Verificar que `doctor` cubra dependencias comunes (rustc, cc, wasm target, etc.) y dé remediación clara.

### T6-4 — Formateador cobertura limitada (BAJO)
- 206 líneas de tests; suficiente para base, puede tener bordes.

## 4. Slices recomendados

1. **C6.1 Inventario CLI/exit codes**: tabla y tests de contrato.
2. **C6.2 Smoke LSP/DAP**: casos básicos estables en CI.
3. **C6.3 Mensajes accionables**: revisar errores frecuentes (archivo no encontrado, toolchain faltante, ruta no permitida).
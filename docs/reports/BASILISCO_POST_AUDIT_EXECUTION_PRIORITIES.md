# BASILISCO — Prioridades de ejecución post-auditoría

**Fecha**: 2026-11-28  
**Base**: `docs/reports/BASILISCO_RUNTIME_PERFORMANCE_MEMORY_CONCURRENCY_AUDIT.md`  
**Estado**: Plan documental. **No autoriza implementación, no inicia fase, no modifica roadmap/estado.** Toda ejecución requiere autorización humana explícita y fase/tarea autorizada conforme a `AGENTS.md`.

## Regla de ejecución

No empezar implementando todas las recomendaciones al mismo tiempo. Establecer prioridades por **riesgo y evidencia**. Cada prioridad debe cerrarse o quedar claramente acotada con evidencia antes de ampliar alcance.

## Prioridad 1 — Memoria y concurrencia

**Objetivo**: reducir riesgo de retención, bloqueo y comportamiento no determinista antes de optimizar.

- Investigar ciclos de `Arc`, clones profundos, retención de entornos y finalización de tareas.
- Reproducir los riesgos antes de modificar la arquitectura.
- Evidencia mínima antes de cambiar código: caso reproducible, archivo/línea/flujo afectado, impacto observado, y prueba que falle o métrica que lo demuestre.
- En concurrencia, cubrir explícitamente: tareas bloqueadas, ausencia de join global al terminar `main`, cancelación/timeout (si se diseña), y determinismo contractual TW↔VM.

## Prioridad 2 — Rendimiento

**Objetivo**: medir con rigor antes de optimizar.

- Crear benchmarks reproducibles para VM, Tree-Walk y backend nativo, separando tiempo de compilación y ejecución.
- Registrar hardware, SO, versiones, flags, warmup, iteraciones, mediana y dispersión.
- Usar artefactos temporales aislados; no comparar con Python/JS/Go/Rust sin equivalencia funcional estricta.
- No declarar mejoras de rendimiento sin datos antes/después.

## Prioridad 3 — Optimizador

**Objetivo**: entender por qué existe pero no aporta al pipeline actual.

- Investigar por qué no está integrado, qué transformaciones son seguidas y qué pruebas de equivalencia hacen falta.
- Antes de integrarlo: definir alcance, flag/condición de activación, invariantes semánticas y suite diferencial TW/VM/backends afectados.
- No habilitar por defecto sin evidencia de equivalencia y no-regresión.

## Prioridad 4 — Backends

**Objetivo**: cerrar brechas reales de capacidad, no asumir portabilidad.

- Medir la brecha funcional entre VM, nativo y WASM.
- No declarar portabilidad completa hasta certificar cada plataforma.
- Mantener matriz explícita por capacidad: soportado / parcial / no soportado / no verificado, con prueba o rechazo explícito.

## Criterio de paso entre prioridades

- **P1 -> P2**: riesgos reproducidos, alcance de corrección definido, y estrategia de validación acordada.
- **P2 -> P3**: benchmarks reproducibles disponibles; baseline capturada.
- **P3 -> P4**: decisión documentada sobre optimizador (integrar/no integrar/parcial) con evidencia.
- **P4**: solo reclamar soporte por plataforma/capacidad con certificación y evidencia.

## Restricciones de gobernanza

- Preservar worktree sucio y cambios ajenos.
- No commits/push/merge/tags/releases/publicaciones.
- No modificar `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md` sin autorización explícita.
- No iniciar fase nueva sin autorización humana explícita.
- Toda prueba/benchmark debe ser no destructiva y aislada cuando corresponda.
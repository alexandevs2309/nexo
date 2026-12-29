# Plan v2: Framework Grande/Serio (BASILISCO)

Estado: CERRADO (v2 mínimo, 2026-12-29).  
Regla: no avanzar al siguiente bloque hasta cerrar el actual.

## Bloque 1 — Módulos/distribución real — CERRADO (2026-12-29)
- [x] Nativo: import real (`usar`) probado; plantilla backend importable.
- [x] Web: estrategia definida (bundle/empaquetado, sin FS runtime).
- [x] Resolución/lockfile: soportado por toolchain (`basilisco.lock`), documentado.

Evidencia:
- `prototipo/plantillas/backend-api/` (import real)
- `10-especificacion/modulos-uso-limites.md`
- `10-especificacion/distribucion-modulos.md`

## Bloque 2 — Async real (modelo estable) — CERRADO (2026-12-29)
- [x] Decisión: frontera JS explícita estable (VM sync).
- [x] Helpers: `obtenerJson`, `accionAsync`.
- [x] Demo real: `prototipo/ejemplos/web-async/`.

Evidencia: `10-especificacion/web-async-modelo.md`.

## Bloque 3 — Concurrencia/estado compartido (backend) — CERRADO (2026-12-29)
- [x] Modelo oficial documentado: single-worker para estado mutable / storage externo para concurrencia real.
- [x] Prueba de concurrencia: `prototipo/proyectos/backend-tareas/smoke_concurrencia.sh` OK.
- [x] API real: `prototipo/proyectos/backend-tareas/`.

Evidencia: `10-especificacion/backend-concurrencia-estado.md`.

## Bloque 4 — Framework APIs v1 (congelar) — CERRADO (2026-12-29)
- [x] Contrato frontend/backend documentado.
- [x] Regla de versionado/migración (cambio incompatible => v2).
- [x] Ejemplos alineados al contrato.

Evidencia: `10-especificacion/framework-api-v1.md`, `10-especificacion/wasm-abi-web-v1.md`.

## Bloque 5 — Calidad de producción mínima — CERRADO (2026-12-29, mínimo)
- [x] Carga básica: `smoke_carga.sh` OK.
- [x] Concurrencia: `smoke_concurrencia.sh` OK.
- [x] Seguridad básica documentada: `10-especificacion/seguridad-basica.md`.
- [x] Deploy: `10-especificacion/despliegue-web.md`.
- [x] CI cubre smokes críticos (incluye concurrencia/carga).

Nota: mínimo viable; falta hardening/auditoría/carga mayor.

## Bloque 6 — Dogfooding serio — CERRADO (2026-12-29, alcance pequeño)
- [x] Proyectos/apps de dogfooding registrados.
- [x] Smokes/evidencia asociados.

Evidencia: `10-especificacion/dogfooding.md`.
Nota: alcance pequeño/mediano inicial; para “serio completo” faltan apps medianas mantenidas por releases.
